use crate::adapters::local_pack::{self, ImportReport};
use crate::db;
use rusqlite::Connection;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use zip::ZipArchive;

const MAX_MANIFEST_BYTES: u64 = 5 * 1024 * 1024;
const MAX_IMSCC_ENTRY_BYTES: u64 = 250 * 1024 * 1024;

fn extract_tag_inner(xml: &str, open_prefix: &str, close_tag: &str) -> Option<String> {
    let start = xml.find(open_prefix)?;
    let after_open = &xml[start..];
    let gt_offset = after_open.find('>')?;
    let body = &after_open[gt_offset + 1..];
    let end = body.find(close_tag)?;
    let raw = body[..end].trim();
    if raw.is_empty() {
        None
    } else {
        Some(
            raw.replace("&amp;", "&")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\""),
        )
    }
}

pub fn extract_imscc_title(manifest_xml: &str) -> Option<String> {
    extract_tag_inner(manifest_xml, "<lomimscc:string", "</lomimscc:string>")
        .or_else(|| extract_tag_inner(manifest_xml, "<langstring", "</langstring>"))
        .or_else(|| extract_tag_inner(manifest_xml, "<title", "</title>"))
}

pub fn import_imscc_package(
    conn: &Connection,
    library_dir: &Path,
    source_id: Option<i64>,
    imscc_path: &Path,
) -> Result<ImportReport, String> {
    let file = File::open(imscc_path)
        .map_err(|e| format!("Failed to open .imscc package '{}': {e}", imscc_path.display()))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|e| format!("Invalid .imscc archive '{}': {e}", imscc_path.display()))?;

    let mut course_title = None;
    if let Ok(manifest) = archive.by_name("imsmanifest.xml") {
        let mut xml = String::new();
        let _ = manifest.take(MAX_MANIFEST_BYTES).read_to_string(&mut xml);
        course_title = extract_imscc_title(&xml);
    }

    let final_title = course_title.unwrap_or_else(|| {
        imscc_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Open Course Package")
            .replace(['_', '-'], " ")
    });

    let resolved_source_id = match source_id {
        Some(sid) => sid,
        None => db::get_source_id_by_slug(conn, "openlearn-imscc")?,
    };
    let source_slug: String = conn
        .query_row(
            "SELECT slug FROM sources WHERE id = ?1",
            [resolved_source_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("Source {resolved_source_id} not found: {e}"))?;

    let col_id = db::get_or_create_collection(conn, resolved_source_id, &final_title, Some(".imscc"))?;

    let mut report = ImportReport::default();
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Failed to read .imscc entry #{i}: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let Some(safe_rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            report.skipped_unsupported += 1;
            continue;
        };
        let fname = safe_rel
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("asset");
        if fname.eq_ignore_ascii_case("imsmanifest.xml")
            || fname.to_ascii_lowercase().ends_with(".xml")
        {
            continue;
        }
        let Some(asset_type) = local_pack::detect_asset_type(&safe_rel) else {
            report.skipped_unsupported += 1;
            continue;
        };
        if entry.size() > MAX_IMSCC_ENTRY_BYTES {
            report.skipped_unsupported += 1;
            continue;
        }
        let mut bytes = Vec::new();
        entry
            .by_ref()
            .take(MAX_IMSCC_ENTRY_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| format!("Failed to read .imscc entry '{fname}': {e}"))?;
        if bytes.len() as u64 > MAX_IMSCC_ENTRY_BYTES {
            report.skipped_unsupported += 1;
            continue;
        }

        match local_pack::store_and_index_bytes(
            conn,
            library_dir,
            &source_slug,
            col_id,
            fname,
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
    use std::fs;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::ZipWriter;

    #[test]
    fn imscc_import_extracts_title_indexes_lesson_and_blocks_zip_slip() {
        let base = std::env::temp_dir().join(format!(
            "hcl_imscc_{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let lib_dir = base.join("lib");
        fs::create_dir_all(&lib_dir).unwrap();
        let pkg_path = base.join("openlearn-sec.imscc");
        {
            let file = File::create(&pkg_path).unwrap();
            let mut w = ZipWriter::new(file);
            w.start_file("imsmanifest.xml", SimpleFileOptions::default())
                .unwrap();
            w.write_all(
                br#"<manifest><metadata><lomimscc:lom><lomimscc:general><lomimscc:title><lomimscc:string language="en">Network Security Essentials</lomimscc:string></lomimscc:title></lomimscc:general></lomimscc:lom></metadata></manifest>"#,
            )
            .unwrap();
            w.start_file("unit1/firewall.html", SimpleFileOptions::default())
                .unwrap();
            w.write_all(b"<html><body><h1>Packet Filtering</h1><p>Stateful firewall tracks active connections.</p></body></html>")
                .unwrap();
            w.start_file("../../escape.html", SimpleFileOptions::default())
                .unwrap();
            w.write_all(b"<html>evil</html>").unwrap();
            w.finish().unwrap();
        }

        let conn = db::open_in_memory().unwrap();
        let report = import_imscc_package(&conn, &lib_dir, None, &pkg_path).unwrap();
        assert_eq!(report.imported, 1);
        assert_eq!(report.skipped_unsupported, 1);
        assert!(!base.parent().unwrap().join("escape.html").exists());

        let detail = db::get_asset_detail(&conn, report.asset_ids[0]).unwrap();
        assert_eq!(detail.collection_title, "Network Security Essentials");

        let hits = db::search_fts(&conn, "Stateful firewall", 5).unwrap();
        assert!(!hits.is_empty());

        let _ = fs::remove_dir_all(&base);
    }
}
