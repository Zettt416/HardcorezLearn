use crate::adapters::local_pack::{self, ImportReport};
use crate::db;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const MAX_KOLIBRI_FILE_BYTES: u64 = 250 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KolibriChannelSummary {
    pub channel_id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    pub version: i64,
    pub total_nodes: i64,
    pub available_files: i64,
}

fn is_safe_channel_id(channel_id: &str) -> bool {
    !channel_id.is_empty()
        && channel_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn databases_dir(content_dir: &Path) -> PathBuf {
    let nested = content_dir.join("databases");
    if nested.is_dir() {
        nested
    } else {
        content_dir.to_path_buf()
    }
}

fn storage_root(content_dir: &Path) -> PathBuf {
    let direct = content_dir.join("storage");
    if direct.is_dir() {
        return direct;
    }
    if content_dir
        .file_name()
        .and_then(|s| s.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("databases"))
    {
        if let Some(parent) = content_dir.parent() {
            return parent.join("storage");
        }
    }
    direct
}

fn read_channel_summary(db_path: &Path) -> Result<KolibriChannelSummary, String> {
    let kconn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("Failed to open Kolibri DB '{}': {e}", db_path.display()))?;

    let (channel_id, name, description, author, version): (String, String, String, String, i64) =
        kconn
            .query_row(
                "SELECT id, name, COALESCE(description, ''), COALESCE(author, ''), COALESCE(version, 0)
                 FROM content_channelmetadata LIMIT 1",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .map_err(|e| format!("Invalid Kolibri channel metadata in '{}': {e}", db_path.display()))?;

    let total_nodes: i64 = kconn
        .query_row("SELECT COUNT(*) FROM content_contentnode", [], |r| r.get(0))
        .unwrap_or(0);
    let available_files: i64 = kconn
        .query_row(
            "SELECT COUNT(*) FROM content_localfile WHERE available = 1",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    Ok(KolibriChannelSummary {
        channel_id,
        name,
        description,
        author,
        version,
        total_nodes,
        available_files,
    })
}

pub fn scan_kolibri_channels(content_dir: &Path) -> Result<Vec<KolibriChannelSummary>, String> {
    let db_dir = databases_dir(content_dir);
    if !db_dir.is_dir() {
        return Err(format!(
            "Kolibri content database folder not found: '{}'.",
            db_dir.display()
        ));
    }

    let mut channels = Vec::new();
    let entries = fs::read_dir(&db_dir)
        .map_err(|e| format!("Failed to read Kolibri databases folder: {e}"))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("sqlite3") {
            continue;
        }
        if let Ok(summary) = read_channel_summary(&path) {
            channels.push(summary);
        }
    }
    channels.sort_by_key(|a| a.name.to_lowercase());
    Ok(channels)
}

pub fn import_kolibri_channel(
    conn: &Connection,
    library_dir: &Path,
    content_dir: &Path,
    channel_id: &str,
    max_items: usize,
) -> Result<ImportReport, String> {
    if !is_safe_channel_id(channel_id) {
        return Err("Invalid Kolibri channel ID.".to_string());
    }
    let db_path = databases_dir(content_dir).join(format!("{channel_id}.sqlite3"));
    if !db_path.is_file() {
        return Err(format!("Kolibri channel database not found: {channel_id}.sqlite3"));
    }

    let summary = read_channel_summary(&db_path)?;
    let kconn = Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("Failed to open Kolibri channel read-only: {e}"))?;

    let limit = max_items.clamp(1, 200) as i64;
    let mut stmt = kconn
        .prepare(
            "SELECT cn.title, lf.id, lf.extension
             FROM content_contentnode cn
             JOIN content_file cf ON cf.contentnode_id = cn.id
             JOIN content_localfile lf ON lf.id = cf.local_file_id
             WHERE lf.available = 1
             ORDER BY cn.title ASC
             LIMIT ?1",
        )
        .map_err(|e| format!("Failed to query Kolibri content nodes: {e}"))?;

    let candidates: Vec<(String, String, String)> = stmt
        .query_map([limit], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .map_err(|e| format!("Failed to map Kolibri files: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect Kolibri files: {e}"))?;

    let source_id = db::get_source_id_by_slug(conn, "kolibri")?;
    let col_id = db::get_or_create_collection(
        conn,
        source_id,
        &summary.name,
        Some(&format!("v{}", summary.version)),
    )?;
    let store_dir = storage_root(content_dir);
    let mut report = ImportReport::default();

    for (title, file_id, ext) in candidates {
        if file_id.len() < 2 || !is_safe_channel_id(&file_id) || !is_safe_channel_id(&ext) {
            report.skipped_unsupported += 1;
            continue;
        }
        let shard1 = &file_id[0..1];
        let shard2 = &file_id[1..2];
        let src_path = store_dir
            .join(shard1)
            .join(shard2)
            .join(format!("{file_id}.{ext}"));
        if !src_path.is_file() {
            report.skipped_unsupported += 1;
            continue;
        }
        let Some(asset_type) = local_pack::detect_asset_type(&src_path) else {
            report.skipped_unsupported += 1;
            continue;
        };
        let meta = match fs::metadata(&src_path) {
            Ok(m) => m,
            Err(_) => {
                report.skipped_unsupported += 1;
                continue;
            }
        };
        if meta.len() > MAX_KOLIBRI_FILE_BYTES {
            report.skipped_unsupported += 1;
            continue;
        }
        let bytes = fs::read(&src_path)
            .map_err(|e| format!("Failed to read Kolibri storage file: {e}"))?;
        let filename = format!("{}.{ext}", local_pack::sanitize_filename(&title));
        match local_pack::store_and_index_bytes(
            conn,
            library_dir,
            "kolibri",
            col_id,
            &filename,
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

    #[test]
    fn scans_and_imports_synthetic_kolibri_channel_read_only() {
        let base = std::env::temp_dir().join(format!(
            "hcl_kolibri_{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let db_dir = base.join("databases");
        let file_id = "ab1234567890";
        let shard_dir = base.join("storage").join("a").join("b");
        let lib_dir = base.join("lib");
        fs::create_dir_all(&db_dir).unwrap();
        fs::create_dir_all(&shard_dir).unwrap();
        fs::create_dir_all(&lib_dir).unwrap();

        let channel_id = "chan1234";
        let kdb_path = db_dir.join(format!("{channel_id}.sqlite3"));
        {
            let kconn = Connection::open(&kdb_path).unwrap();
            kconn
                .execute_batch(
                    "CREATE TABLE content_channelmetadata (id TEXT, name TEXT, description TEXT, author TEXT, version INTEGER);
                     CREATE TABLE content_contentnode (id TEXT, title TEXT);
                     CREATE TABLE content_localfile (id TEXT, extension TEXT, available INTEGER);
                     CREATE TABLE content_file (contentnode_id TEXT, local_file_id TEXT);
                     INSERT INTO content_channelmetadata VALUES ('chan1234', 'Khan Academy Security Basics', 'Intro lessons', 'Khan Academy', 3);
                     INSERT INTO content_contentnode VALUES ('node1', 'Intro to Cryptography');
                     INSERT INTO content_localfile VALUES ('ab1234567890', 'md', 1);
                     INSERT INTO content_file VALUES ('node1', 'ab1234567890');",
                )
                .unwrap();
        }
        fs::write(
            shard_dir.join(format!("{file_id}.md")),
            "# Cryptography\nSymmetric encryption uses a shared secret key.",
        )
        .unwrap();

        let channels = scan_kolibri_channels(&base).unwrap();
        assert_eq!(channels.len(), 1);
        assert_eq!(channels[0].name, "Khan Academy Security Basics");
        assert_eq!(channels[0].available_files, 1);

        let conn = db::open_in_memory().unwrap();
        let report = import_kolibri_channel(&conn, &lib_dir, &base, channel_id, 20).unwrap();
        assert_eq!(report.imported, 1);

        let hits = db::search_fts(&conn, "shared secret", 5).unwrap();
        assert!(!hits.is_empty());

        let _ = fs::remove_dir_all(&base);
    }
}
