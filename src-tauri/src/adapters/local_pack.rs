use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

const MAX_ZIP_ENTRY_BYTES: u64 = 250 * 1024 * 1024;
const MAX_FOLDER_DEPTH: usize = 6;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImportReport {
    pub imported: i64,
    pub skipped_duplicates: i64,
    pub skipped_unsupported: i64,
    pub asset_ids: Vec<i64>,
}

pub fn detect_asset_type(path: &Path) -> Option<&'static str> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())?;
    match ext.as_str() {
        "pdf" => Some("pdf"),
        "md" | "markdown" | "txt" => Some("markdown"),
        "html" | "htm" => Some("html"),
        "mp3" | "wav" | "ogg" | "m4a" | "flac" => Some("audio"),
        "mp4" | "webm" | "mkv" => Some("video"),
        _ => None,
    }
}

pub fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches(|c| c == '.' || c == '_' || c == ' ');
    if trimmed.is_empty() {
        "asset.bin".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub fn chunk_markdown_for_fts(text: &str) -> Vec<(String, String)> {
    let mut chunks = Vec::new();
    let mut current_heading = String::new();
    let mut buf = String::new();

    for line in text.lines() {
        let trimmed = line.trim();
        let is_heading = trimmed.starts_with('#')
            && trimmed
                .chars()
                .take_while(|c| *c == '#')
                .count()
                <= 3
            && trimmed
                .chars()
                .find(|c| *c != '#')
                == Some(' ');

        if is_heading {
            if !buf.trim().is_empty() {
                let loc = serde_json::json!({ "section": current_heading }).to_string();
                chunks.push((loc, buf.trim().to_string()));
                buf.clear();
            }
            current_heading = trimmed.trim_start_matches('#').trim().to_string();
        } else if !trimmed.is_empty() {
            if !buf.is_empty() {
                buf.push('\n');
            }
            buf.push_str(trimmed);
        }
    }

    if !buf.trim().is_empty() || (!current_heading.is_empty() && chunks.is_empty()) {
        let loc = if current_heading.is_empty() {
            "{}".to_string()
        } else {
            serde_json::json!({ "section": current_heading }).to_string()
        };
        chunks.push((loc, buf.trim().to_string()));
    }
    chunks
}

fn source_slug_for(conn: &Connection, source_id: i64) -> Result<String, String> {
    conn.query_row(
        "SELECT slug FROM sources WHERE id = ?1",
        params![source_id],
        |row| row.get(0),
    )
    .map_err(|e| format!("Source {source_id} not found: {e}"))
}

fn is_duplicate_checksum(
    conn: &Connection,
    collection_id: i64,
    checksum: &str,
) -> Result<bool, String> {
    let found: Option<i64> = conn
        .query_row(
            "SELECT id FROM assets WHERE collection_id = ?1 AND checksum_sha256 = ?2 LIMIT 1",
            params![collection_id, checksum],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| format!("Failed to check duplicate asset: {e}"))?;
    Ok(found.is_some())
}

fn unique_dest_path(target_dir: &Path, filename: &str) -> (PathBuf, String) {
    let sanitized = sanitize_filename(filename);
    let candidate = target_dir.join(&sanitized);
    if !candidate.exists() {
        return (candidate, sanitized);
    }
    let p = Path::new(&sanitized);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("asset");
    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
    for idx in 1..=9999 {
        let next_name = if ext.is_empty() {
            format!("{stem}_{idx}")
        } else {
            format!("{stem}_{idx}.{ext}")
        };
        let next_path = target_dir.join(&next_name);
        if !next_path.exists() {
            return (next_path, next_name);
        }
    }
    (candidate, sanitized)
}

pub(crate) fn store_and_index_bytes(
    conn: &Connection,
    library_dir: &Path,
    slug: &str,
    collection_id: i64,
    original_name: &str,
    asset_type: &str,
    bytes: &[u8],
) -> Result<Option<i64>, String> {
    let checksum = sha256_hex(bytes);
    if is_duplicate_checksum(conn, collection_id, &checksum)? {
        return Ok(None);
    }

    let safe_slug = sanitize_filename(slug);
    let target_dir = library_dir
        .join("media")
        .join(&safe_slug)
        .join(collection_id.to_string());
    fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Failed to create media folder '{}': {e}", target_dir.display()))?;

    let (dest_path, stored_name) = unique_dest_path(&target_dir, original_name);
    fs::write(&dest_path, bytes)
        .map_err(|e| format!("Failed to write imported file '{}': {e}", dest_path.display()))?;

    let rel_path = format!("media/{safe_slug}/{collection_id}/{stored_name}");
    let title = Path::new(original_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.replace(['_', '-'], " ").trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| original_name.to_string());
    let meta_json = serde_json::json!({
        "size_bytes": bytes.len(),
        "original_name": original_name,
    })
    .to_string();

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| format!("Failed to start import transaction: {e}"))?;
    tx.execute(
        "INSERT INTO assets (collection_id, title, asset_type, rel_path, checksum_sha256, meta_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![collection_id, title, asset_type, rel_path, checksum, meta_json],
    )
    .map_err(|e| format!("Failed to record imported asset: {e}"))?;
    let asset_id = tx.last_insert_rowid();

    if asset_type == "markdown" || asset_type == "html" {
        let text = String::from_utf8_lossy(bytes);
        if asset_type == "markdown" {
            for (locator, body) in chunk_markdown_for_fts(&text) {
                if !body.is_empty() {
                    tx.execute(
                        "INSERT INTO assets_fts (asset_id, title, locator, body) VALUES (?1, ?2, ?3, ?4)",
                        params![asset_id, title, locator, body],
                    )
                    .map_err(|e| format!("Failed to index markdown chunk: {e}"))?;
                }
            }
        } else if !text.trim().is_empty() {
            let truncated: String = text.chars().take(120_000).collect();
            tx.execute(
                "INSERT INTO assets_fts (asset_id, title, locator, body) VALUES (?1, ?2, '{}', ?3)",
                params![asset_id, title, truncated],
            )
            .map_err(|e| format!("Failed to index html asset: {e}"))?;
        }
    }

    tx.commit()
        .map_err(|e| format!("Failed to commit import transaction: {e}"))?;
    Ok(Some(asset_id))
}

pub fn import_local_paths(
    conn: &Connection,
    library_dir: &Path,
    source_id: i64,
    collection_id: i64,
    paths: &[PathBuf],
) -> Result<ImportReport, String> {
    let slug = source_slug_for(conn, source_id)?;
    let mut report = ImportReport::default();

    for path in paths {
        if !path.is_file() {
            report.skipped_unsupported += 1;
            continue;
        }
        let Some(asset_type) = detect_asset_type(path) else {
            report.skipped_unsupported += 1;
            continue;
        };
        let original_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("asset");
        let bytes = fs::read(path)
            .map_err(|e| format!("Failed to read file '{}': {e}", path.display()))?;

        match store_and_index_bytes(
            conn,
            library_dir,
            &slug,
            collection_id,
            original_name,
            asset_type,
            &bytes,
        )? {
            Some(id) => {
                report.imported += 1;
                report.asset_ids.push(id);
            }
            None => report.skipped_duplicates += 1,
        }
    }

    Ok(report)
}

fn collect_files_recursive(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if depth > MAX_FOLDER_DEPTH {
        return Ok(());
    }
    let entries = fs::read_dir(dir)
        .map_err(|e| format!("Failed to read directory '{}': {e}", dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            collect_files_recursive(&path, depth + 1, out)?;
        } else if path.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

pub fn import_local_folder(
    conn: &Connection,
    library_dir: &Path,
    source_id: i64,
    collection_id: i64,
    folder: &Path,
) -> Result<ImportReport, String> {
    if !folder.is_dir() {
        return Err(format!("Selected folder '{}' does not exist.", folder.display()));
    }
    let mut files = Vec::new();
    collect_files_recursive(folder, 0, &mut files)?;
    files.sort();
    import_local_paths(conn, library_dir, source_id, collection_id, &files)
}

pub fn import_local_zip(
    conn: &Connection,
    library_dir: &Path,
    source_id: i64,
    collection_id: i64,
    zip_path: &Path,
) -> Result<ImportReport, String> {
    let slug = source_slug_for(conn, source_id)?;
    let file = File::open(zip_path)
        .map_err(|e| format!("Failed to open ZIP '{}': {e}", zip_path.display()))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| format!("Invalid ZIP archive '{}': {e}", zip_path.display()))?;

    let mut report = ImportReport::default();
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed to read ZIP entry #{i}: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        // Zip-Slip protection: reject any entry with `..` or absolute/drive components.
        let Some(safe_rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            report.skipped_unsupported += 1;
            continue;
        };
        if entry.size() > MAX_ZIP_ENTRY_BYTES {
            report.skipped_unsupported += 1;
            continue;
        }
        let Some(asset_type) = detect_asset_type(&safe_rel) else {
            report.skipped_unsupported += 1;
            continue;
        };
        let original_name = safe_rel
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("asset");

        let mut bytes = Vec::new();
        entry
            .by_ref()
            .take(MAX_ZIP_ENTRY_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("Failed to extract ZIP entry '{original_name}': {e}"))?;
        if bytes.len() as u64 > MAX_ZIP_ENTRY_BYTES {
            report.skipped_unsupported += 1;
            continue;
        }

        match store_and_index_bytes(
            conn,
            library_dir,
            &slug,
            collection_id,
            original_name,
            asset_type,
            &bytes,
        )? {
            Some(id) => {
                report.imported += 1;
                report.asset_ids.push(id);
            }
            None => report.skipped_duplicates += 1,
        }
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    fn temp_test_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "hcl_test_{label}_{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn local_markdown_import_hashes_indexes_and_deduplicates() {
        let lib_dir = temp_test_dir("md_import");
        let src_dir = temp_test_dir("md_src");
        let md_path = src_dir.join("nist-ac2.md");
        fs::write(
            &md_path,
            "# Overview\nIntro line.\n\n## AC-2 Account Management\nDefine and document allowed accounts.\n",
        )
        .unwrap();

        let conn = db::open_in_memory().unwrap();
        let sources = db::list_sources(&conn).unwrap();
        let col_id = db::create_collection(
            &conn,
            db::CreateCollectionInput {
                source_id: sources[0].id,
                title: "NIST SP 800-53".into(),
                external_id: None,
                version_label: Some("Rev 5".into()),
                local_root_path: None,
            },
        )
        .unwrap();

        let r1 = import_local_paths(&conn, &lib_dir, sources[0].id, col_id, std::slice::from_ref(&md_path))
            .unwrap();
        assert_eq!(r1.imported, 1);
        assert_eq!(r1.skipped_duplicates, 0);

        let r2 = import_local_paths(&conn, &lib_dir, sources[0].id, col_id, &[md_path]).unwrap();
        assert_eq!(r2.imported, 0);
        assert_eq!(r2.skipped_duplicates, 1);

        let asset = db::get_asset_detail(&conn, r1.asset_ids[0]).unwrap();
        assert_eq!(asset.checksum_sha256.as_deref().map(str::len), Some(64));

        let hits = db::search_fts(&conn, "allowed accounts", 5).unwrap();
        assert!(!hits.is_empty());
        assert!(hits[0].locator.contains("AC-2 Account Management"));

        let _ = fs::remove_dir_all(&lib_dir);
        let _ = fs::remove_dir_all(&src_dir);
    }

    #[test]
    fn zip_import_blocks_zip_slip_and_imports_valid_entry() {
        let lib_dir = temp_test_dir("zip_import");
        let zip_path = lib_dir.join("pack.zip");
        {
            let file = File::create(&zip_path).unwrap();
            let mut writer = ZipWriter::new(file);
            writer
                .start_file("../../evil.md", SimpleFileOptions::default())
                .unwrap();
            writer.write_all(b"# Evil\nTraversal payload").unwrap();
            writer
                .start_file("safe/owasp-note.md", SimpleFileOptions::default())
                .unwrap();
            writer
                .write_all(b"# Access Control\nDeny by default.")
                .unwrap();
            writer.finish().unwrap();
        }

        let conn = db::open_in_memory().unwrap();
        let sources = db::list_sources(&conn).unwrap();
        let col_id = db::create_collection(
            &conn,
            db::CreateCollectionInput {
                source_id: sources[0].id,
                title: "Zip Pack Test".into(),
                external_id: None,
                version_label: None,
                local_root_path: None,
            },
        )
        .unwrap();

        let report = import_local_zip(&conn, &lib_dir, sources[0].id, col_id, &zip_path).unwrap();
        assert_eq!(report.imported, 1);
        assert_eq!(report.skipped_unsupported, 1);
        assert!(!lib_dir.parent().unwrap().join("evil.md").exists());

        let _ = fs::remove_dir_all(&lib_dir);
    }
}
