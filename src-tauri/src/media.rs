use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};
use tauri::http::{header, Response, StatusCode};

const MAX_FULL_RESPONSE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_RANGE_CHUNK_BYTES: u64 = 4 * 1024 * 1024;

pub fn resolve_asset_path(library_dir: &Path, rel_path: &str) -> Result<PathBuf, String> {
    let trimmed = rel_path.trim();
    if trimmed.is_empty() {
        return Err("Asset path cannot be empty.".to_string());
    }

    let rel = Path::new(trimmed);
    if rel.is_absolute() {
        return Err("Asset path must be relative to the library directory.".to_string());
    }

    for comp in rel.components() {
        match comp {
            Component::ParentDir | Component::Prefix(_) | Component::RootDir => {
                return Err("Asset path contains disallowed traversal or root components.".to_string());
            }
            Component::Normal(_) | Component::CurDir => {}
        }
    }

    let joined = library_dir.join(rel);
    if joined.exists() && library_dir.exists() {
        let canon_root = library_dir
            .canonicalize()
            .map_err(|e| format!("Failed to resolve library directory: {e}"))?;
        let canon_target = joined
            .canonicalize()
            .map_err(|e| format!("Failed to resolve asset path: {e}"))?;
        if !canon_target.starts_with(&canon_root) {
            return Err("Asset path escapes the library directory.".to_string());
        }
        Ok(canon_target)
    } else {
        Ok(joined)
    }
}

pub fn mime_for_asset(rel_path: &str, asset_type: &str) -> &'static str {
    let ext = Path::new(rel_path)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "pdf" => "application/pdf",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "m4a" => "audio/mp4",
        "flac" => "audio/flac",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "html" | "htm" => "text/html; charset=utf-8",
        "md" | "markdown" | "txt" => "text/plain; charset=utf-8",
        _ => match asset_type {
            "pdf" => "application/pdf",
            "audio" => "audio/mpeg",
            "video" => "video/mp4",
            "html" => "text/html; charset=utf-8",
            _ => "application/octet-stream",
        },
    }
}

/// Parses an RFC 9110 single byte-range header like `bytes=0-99`, `bytes=50-`, or `bytes=-20`.
pub fn parse_byte_range(header_value: &str, total_len: u64) -> Option<(u64, u64)> {
    if total_len == 0 {
        return None;
    }
    let spec = header_value.trim().strip_prefix("bytes=")?;
    if spec.contains(',') {
        return None;
    }
    let (start_str, end_str) = spec.split_once('-')?;
    let start_str = start_str.trim();
    let end_str = end_str.trim();

    if start_str.is_empty() {
        // Suffix range: bytes=-N
        let suffix: u64 = end_str.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = total_len.saturating_sub(suffix);
        return Some((start, total_len - 1));
    }

    let start: u64 = start_str.parse().ok()?;
    if start >= total_len {
        return None;
    }

    let end = if end_str.is_empty() {
        (start.saturating_add(MAX_RANGE_CHUNK_BYTES - 1)).min(total_len - 1)
    } else {
        let parsed: u64 = end_str.parse().ok()?;
        if parsed < start {
            return None;
        }
        parsed.min(total_len - 1)
    };

    Some((start, end))
}

fn empty_response(status: StatusCode, msg: &str) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(msg.as_bytes().to_vec())
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

pub fn serve_media_request(
    library_dir: &Path,
    rel_path: &str,
    asset_type: &str,
    range_header: Option<&str>,
) -> Response<Vec<u8>> {
    let path = match resolve_asset_path(library_dir, rel_path) {
        Ok(p) => p,
        Err(e) => return empty_response(StatusCode::FORBIDDEN, &e),
    };

    let mut file = match File::open(&path) {
        Ok(f) => f,
        Err(_) => return empty_response(StatusCode::NOT_FOUND, "Media asset file not found."),
    };

    let total_len = match file.metadata() {
        Ok(m) => m.len(),
        Err(_) => return empty_response(StatusCode::INTERNAL_SERVER_ERROR, "Failed to read file metadata."),
    };

    let mime = mime_for_asset(rel_path, asset_type);

    if let Some(raw_range) = range_header {
        let Some((start, end)) = parse_byte_range(raw_range, total_len) else {
            return Response::builder()
                .status(StatusCode::RANGE_NOT_SATISFIABLE)
                .header(header::CONTENT_RANGE, format!("bytes */{total_len}"))
                .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
                .body(Vec::new())
                .unwrap_or_else(|_| Response::new(Vec::new()));
        };

        let chunk_len = end.saturating_sub(start).saturating_add(1).min(MAX_RANGE_CHUNK_BYTES);
        let actual_end = start + chunk_len - 1;
        let mut buf = vec![0u8; chunk_len as usize];
        if file.seek(SeekFrom::Start(start)).is_err() || file.read_exact(&mut buf).is_err() {
            return empty_response(StatusCode::INTERNAL_SERVER_ERROR, "Failed to read media byte range.");
        }

        return Response::builder()
            .status(StatusCode::PARTIAL_CONTENT)
            .header(header::CONTENT_TYPE, mime)
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::CONTENT_RANGE, format!("bytes {start}-{actual_end}/{total_len}"))
            .header(header::CONTENT_LENGTH, chunk_len.to_string())
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .body(buf)
            .unwrap_or_else(|_| Response::new(Vec::new()));
    }

    if total_len > MAX_FULL_RESPONSE_BYTES {
        let chunk_len = MAX_RANGE_CHUNK_BYTES.min(total_len);
        let mut buf = vec![0u8; chunk_len as usize];
        if file.read_exact(&mut buf).is_err() {
            return empty_response(StatusCode::INTERNAL_SERVER_ERROR, "Failed to read media file.");
        }
        return Response::builder()
            .status(StatusCode::PARTIAL_CONTENT)
            .header(header::CONTENT_TYPE, mime)
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::CONTENT_RANGE, format!("bytes 0-{}/{total_len}", chunk_len - 1))
            .header(header::CONTENT_LENGTH, chunk_len.to_string())
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .body(buf)
            .unwrap_or_else(|_| Response::new(Vec::new()));
    }

    let mut buf = Vec::with_capacity(total_len as usize);
    if file.read_to_end(&mut buf).is_err() {
        return empty_response(StatusCode::INTERNAL_SERVER_ERROR, "Failed to read media file.");
    }

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, total_len.to_string())
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(buf)
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_asset_path_rejects_traversal_and_absolute() {
        let root = Path::new(r"D:\HardcorezLearnData");
        assert!(resolve_asset_path(root, "../secret.txt").is_err());
        assert!(resolve_asset_path(root, "foo/../../bar.md").is_err());
        assert!(resolve_asset_path(root, r"C:\Windows\System32\cmd.exe").is_err());
        assert!(resolve_asset_path(root, "").is_err());
        assert!(resolve_asset_path(root, "starter/cybersec/nist-csf-2-govern.md").is_ok());
    }

    #[test]
    fn parse_byte_range_handles_standard_and_invalid_ranges() {
        assert_eq!(parse_byte_range("bytes=0-99", 1000), Some((0, 99)));
        assert_eq!(parse_byte_range("bytes=50-", 100), Some((50, 99)));
        assert_eq!(parse_byte_range("bytes=-20", 100), Some((80, 99)));
        assert_eq!(parse_byte_range("bytes=100-120", 100), None);
        assert_eq!(parse_byte_range("bytes=50-20", 100), None);
        assert_eq!(parse_byte_range("bytes=-0", 100), None);
        assert_eq!(parse_byte_range("items=0-5", 100), None);
    }
}
