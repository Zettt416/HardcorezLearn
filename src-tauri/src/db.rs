use crate::fsrs::{self, FsrsCardState, IntervalPreview};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceRecord {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub verifier_org: String,
    pub trust_tier: String,
    pub license: String,
    pub origin_url: Option<String>,
    pub adapter_type: String,
    pub domain_tag: String,
    pub synced_at: Option<String>,
    pub collection_count: i64,
    pub item_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateSourceInput {
    pub slug: String,
    pub name: String,
    pub verifier_org: String,
    pub trust_tier: String,
    pub license: String,
    pub origin_url: Option<String>,
    pub adapter_type: String,
    pub domain_tag: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionRecord {
    pub id: i64,
    pub source_id: i64,
    pub source_name: String,
    pub title: String,
    pub external_id: Option<String>,
    pub version_label: Option<String>,
    pub local_root_path: Option<String>,
    pub asset_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCollectionInput {
    pub source_id: i64,
    pub title: String,
    pub external_id: Option<String>,
    pub version_label: Option<String>,
    pub local_root_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetRecord {
    pub id: i64,
    pub collection_id: i64,
    pub collection_title: String,
    pub source_id: i64,
    pub source_name: String,
    pub title: String,
    pub asset_type: String,
    pub rel_path: String,
    pub checksum_sha256: Option<String>,
    pub meta_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetDetail {
    pub id: i64,
    pub collection_id: i64,
    pub collection_title: String,
    pub source_id: i64,
    pub source_slug: String,
    pub source_name: String,
    pub verifier_org: String,
    pub trust_tier: String,
    pub license: String,
    pub origin_url: Option<String>,
    pub domain_tag: String,
    pub title: String,
    pub asset_type: String,
    pub rel_path: String,
    pub checksum_sha256: Option<String>,
    pub meta_json: Option<String>,
    pub item_count: i64,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAssetInput {
    pub collection_id: i64,
    pub title: String,
    pub asset_type: String,
    pub rel_path: String,
    pub checksum_sha256: Option<String>,
    pub meta_json: Option<String>,
    pub index_body: Option<String>,
    pub index_locator: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningItemDetail {
    pub id: i64,
    pub asset_id: i64,
    pub asset_title: String,
    pub asset_type: String,
    pub asset_rel_path: String,
    pub collection_id: i64,
    pub collection_title: String,
    pub source_id: i64,
    pub source_slug: String,
    pub source_name: String,
    pub verifier_org: String,
    pub trust_tier: String,
    pub license: String,
    pub origin_url: Option<String>,
    pub domain_tag: String,
    pub item_type: String,
    pub prompt: String,
    pub answer: String,
    pub locator_json: String,
    pub verbatim_quote: String,
    pub origin: String,
    pub verify_status: String,
    pub flag_reason: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub due_at: String,
    pub last_reviewed_at: Option<String>,
    pub stability: f64,
    pub difficulty: f64,
    pub reps: i64,
    pub lapses: i64,
    pub state: i64,
    pub is_leech: bool,
    pub previews: Vec<IntervalPreview>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateItemInput {
    pub asset_id: i64,
    pub item_type: String,
    pub prompt: String,
    pub answer: String,
    pub locator_json: String,
    pub verbatim_quote: String,
    pub origin: Option<String>,
    pub verify_status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateItemInput {
    pub id: i64,
    pub item_type: String,
    pub prompt: String,
    pub answer: String,
    pub locator_json: String,
    pub verbatim_quote: String,
    pub verify_status: Option<String>,
    pub clear_leech: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewResult {
    pub item_id: i64,
    pub rating: i64,
    pub next_due_at: String,
    pub interval_seconds: i64,
    pub interval_label: String,
    pub stability: f64,
    pub difficulty: f64,
    pub reps: i64,
    pub lapses: i64,
    pub state: i64,
    pub is_leech: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainCount {
    pub domain_tag: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSummary {
    pub due_total: i64,
    pub due_new: i64,
    pub due_review: i64,
    pub reviewed_today: i64,
    pub total_items: i64,
    pub verified_items: i64,
    pub leech_count: i64,
    pub flagged_count: i64,
    pub draft_count: i64,
    pub source_count: i64,
    pub asset_count: i64,
    pub domain_counts: Vec<DomainCount>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FtsSearchHit {
    pub asset_id: i64,
    pub title: String,
    pub locator: String,
    pub snippet: String,
    pub source_name: String,
    pub verifier_org: String,
    pub collection_title: String,
    pub domain_tag: String,
    pub asset_type: String,
}

pub fn ensure_builtin_sources(conn: &Connection) -> Result<(), String> {
    let extras = [
        (
            "rust-book",
            "The Rust Programming Language",
            "The Rust Project",
            "tier1",
            "Apache-2.0 / MIT",
            "https://doc.rust-lang.org/book/",
            "oer_git",
            "stem",
        ),
        (
            "open-textbook-library",
            "Open Textbook Library",
            "University of Minnesota",
            "tier1",
            "CC BY / Open Textbook Terms",
            "https://open.umn.edu/opentextbooks/",
            "oer_git",
            "stem",
        ),
        (
            "exercism",
            "Exercism Problem Specifications",
            "Exercism",
            "tier1",
            "MIT License",
            "https://github.com/exercism/problem-specifications",
            "coding",
            "stem",
        ),
        (
            "kolibri",
            "Kolibri Offline Channels",
            "Learning Equality (Khan Academy / CK-12 / PhET)",
            "tier1",
            "CC BY-NC-SA / Channel License",
            "https://learningequality.org/kolibri/",
            "kolibri",
            "stem",
        ),
        (
            "openlearn-imscc",
            "OpenLearn & Saylor Open Courses (.imscc)",
            "The Open University / Saylor Academy",
            "tier1",
            "CC BY / CC BY-NC-SA",
            "https://www.open.edu/openlearn/",
            "imscc",
            "stem",
        ),
        (
            "mit-missing-semester",
            "MIT — The Missing Semester of Your CS Education",
            "MIT CSAIL",
            "tier1",
            "CC BY-NC-SA 4.0",
            "https://missing.csail.mit.edu/",
            "oer_git",
            "cybersecurity",
        ),
        (
            "mdn-web-docs",
            "MDN Web Docs (HTTP & Security)",
            "Mozilla / MDN Contributors",
            "tier1",
            "CC BY-SA 2.5",
            "https://developer.mozilla.org/en-US/docs/Web/HTTP",
            "oer_git",
            "cybersecurity",
        ),
        (
            "custom-github",
            "Custom GitHub Docs",
            "User Selected Repository",
            "personal",
            "Repository License",
            "",
            "oer_git",
            "other",
        ),
        (
            "wikibooks",
            "Wikibooks Open Textbooks",
            "Wikimedia Foundation Contributors",
            "tier1",
            "CC BY-SA 4.0",
            "https://en.wikibooks.org/",
            "oer_git",
            "stem",
        ),
        (
            "wikipedia",
            "Wikipedia Reference Articles",
            "Wikimedia Foundation Contributors",
            "tier1",
            "CC BY-SA 4.0",
            "https://en.wikipedia.org/",
            "oer_git",
            "other",
        ),
        (
            "js-algorithms",
            "JavaScript Algorithms & Data Structures",
            "Oleksii Trekhleb & Contributors",
            "tier1",
            "MIT License",
            "https://github.com/trekhleb/javascript-algorithms",
            "oer_git",
            "stem",
        ),
    ];
    for (slug, name, verifier, tier, license, url, adapter, domain) in extras {
        conn.execute(
            "INSERT OR IGNORE INTO sources (slug, name, verifier_org, trust_tier, license, origin_url, adapter_type, domain_tag)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![slug, name, verifier, tier, license, url, adapter, domain],
        )
        .map_err(|e| format!("Failed to ensure built-in source '{slug}': {e}"))?;
    }
    Ok(())
}

pub fn get_source_id_by_slug(conn: &Connection, slug: &str) -> Result<i64, String> {
    conn.query_row(
        "SELECT id FROM sources WHERE slug = ?1",
        params![slug],
        |row| row.get(0),
    )
    .map_err(|e| format!("Source '{slug}' not found: {e}"))
}

pub fn get_or_create_collection(
    conn: &Connection,
    source_id: i64,
    title: &str,
    version_label: Option<&str>,
) -> Result<i64, String> {
    if let Some(existing) = conn
        .query_row(
            "SELECT id FROM collections WHERE source_id = ?1 AND title = ?2 LIMIT 1",
            params![source_id, title.trim()],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| format!("Failed to lookup collection: {e}"))?
    {
        return Ok(existing);
    }
    conn.execute(
        "INSERT INTO collections (source_id, title, version_label) VALUES (?1, ?2, ?3)",
        params![source_id, title.trim(), version_label],
    )
    .map_err(|e| format!("Failed to create collection '{title}': {e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn get_saved_collection_stats(
    conn: &Connection,
    source_slug: &str,
    collection_title: &str,
) -> Result<(i64, Option<i64>, Vec<String>), String> {
    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.rel_path
             FROM assets a
             JOIN collections c ON c.id = a.collection_id
             JOIN sources s ON s.id = c.source_id
             WHERE s.slug = ?1 AND c.title = ?2
             ORDER BY a.rel_path ASC, a.id ASC",
        )
        .map_err(|e| format!("Failed to prepare collection stats query: {e}"))?;
    let rows: Vec<(i64, String)> = stmt
        .query_map(params![source_slug, collection_title], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .map_err(|e| format!("Failed to query collection stats: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect collection stats: {e}"))?;

    let count = rows.len() as i64;
    let first_id = rows.first().map(|(id, _)| *id);
    let filenames = rows
        .into_iter()
        .filter_map(|(_, rel)| rel.rsplit('/').next().map(|s| s.to_string()))
        .collect();
    Ok((count, first_id, filenames))
}

pub fn mark_source_synced(conn: &Connection, source_id: i64, now: DateTime<Utc>) -> Result<(), String> {
    conn.execute(
        "UPDATE sources SET synced_at = ?1 WHERE id = ?2",
        params![now.to_rfc3339(), source_id],
    )
    .map_err(|e| format!("Failed to update synced_at: {e}"))?;
    Ok(())
}

pub fn open_db(path: &Path) -> Result<Connection, String> {
    let conn =
        Connection::open(path).map_err(|e| format!("Failed to open SQLite database: {e}"))?;
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;",
    )
    .map_err(|e| format!("Failed to configure SQLite pragmas: {e}"))?;
    migrate(&conn)?;
    seed_default_sources(&conn)?;
    ensure_builtin_sources(&conn)?;
    crate::roles::ensure_builtin_roles(&conn)?;
    Ok(conn)
}

#[cfg(test)]
pub fn open_in_memory() -> Result<Connection, String> {
    let conn = Connection::open_in_memory()
        .map_err(|e| format!("Failed to open in-memory SQLite database: {e}"))?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|e| format!("Failed to enable foreign keys: {e}"))?;
    migrate(&conn)?;
    seed_default_sources(&conn)?;
    ensure_builtin_sources(&conn)?;
    crate::roles::ensure_builtin_roles(&conn)?;
    Ok(conn)
}

pub fn migrate(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL
        );",
    )
    .map_err(|e| format!("Failed to create schema_migrations table: {e}"))?;

    let applied: Option<i64> = conn
        .query_row(
            "SELECT MAX(version) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .map_err(|e| format!("Failed to query schema_migrations: {e}"))?;

    if applied.unwrap_or(0) < 1 {
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| format!("Failed to start migration transaction: {e}"))?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS sources (
                id INTEGER PRIMARY KEY,
                slug TEXT UNIQUE NOT NULL,
                name TEXT NOT NULL,
                verifier_org TEXT NOT NULL,
                trust_tier TEXT NOT NULL CHECK (trust_tier IN ('tier1', 'personal')),
                license TEXT NOT NULL,
                origin_url TEXT,
                adapter_type TEXT NOT NULL,
                domain_tag TEXT NOT NULL DEFAULT 'stem',
                synced_at TEXT
            );

            CREATE TABLE IF NOT EXISTS collections (
                id INTEGER PRIMARY KEY,
                source_id INTEGER NOT NULL REFERENCES sources(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                external_id TEXT,
                version_label TEXT,
                local_root_path TEXT
            );

            CREATE TABLE IF NOT EXISTS assets (
                id INTEGER PRIMARY KEY,
                collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
                title TEXT NOT NULL,
                asset_type TEXT NOT NULL,
                rel_path TEXT NOT NULL,
                checksum_sha256 TEXT,
                meta_json TEXT
            );

            CREATE TABLE IF NOT EXISTS learning_items (
                id INTEGER PRIMARY KEY,
                asset_id INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
                item_type TEXT NOT NULL,
                prompt TEXT NOT NULL,
                answer TEXT NOT NULL,
                locator_json TEXT NOT NULL,
                verbatim_quote TEXT NOT NULL,
                origin TEXT NOT NULL,
                verify_status TEXT NOT NULL,
                flag_reason TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS fsrs_cards (
                item_id INTEGER PRIMARY KEY REFERENCES learning_items(id) ON DELETE CASCADE,
                due_at TEXT NOT NULL,
                last_reviewed_at TEXT,
                stability REAL NOT NULL DEFAULT 0,
                difficulty REAL NOT NULL DEFAULT 0,
                reps INTEGER NOT NULL DEFAULT 0,
                lapses INTEGER NOT NULL DEFAULT 0,
                state INTEGER NOT NULL DEFAULT 0,
                is_leech INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS review_logs (
                id INTEGER PRIMARY KEY,
                item_id INTEGER NOT NULL REFERENCES learning_items(id) ON DELETE CASCADE,
                rating INTEGER NOT NULL,
                reviewed_at TEXT NOT NULL,
                elapsed_ms INTEGER
            );

            CREATE VIRTUAL TABLE IF NOT EXISTS assets_fts USING fts5(
                asset_id UNINDEXED,
                title,
                locator,
                body
            );

            CREATE INDEX IF NOT EXISTS idx_fsrs_cards_due_leech ON fsrs_cards(due_at, is_leech);
            CREATE INDEX IF NOT EXISTS idx_learning_items_status_asset ON learning_items(verify_status, asset_id);
            CREATE INDEX IF NOT EXISTS idx_review_logs_reviewed_at ON review_logs(reviewed_at);
            ",
        )
        .map_err(|e| format!("Failed to run migration v1: {e}"))?;

        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (1, ?1)",
            params![Utc::now().to_rfc3339()],
        )
        .map_err(|e| format!("Failed to record migration v1: {e}"))?;
        tx.commit()
            .map_err(|e| format!("Failed to commit migration v1: {e}"))?;
    }

    if applied.unwrap_or(0) < 2 {
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| format!("Failed to start migration v2 transaction: {e}"))?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS coding_tasks (
                id INTEGER PRIMARY KEY,
                asset_id INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
                slug TEXT UNIQUE NOT NULL,
                title TEXT NOT NULL,
                domain_tag TEXT NOT NULL DEFAULT 'cybersecurity',
                language TEXT NOT NULL CHECK (language IN ('python', 'javascript', 'rust')),
                difficulty TEXT NOT NULL DEFAULT 'beginner',
                prompt_md TEXT NOT NULL,
                starter_code TEXT NOT NULL,
                test_harness TEXT NOT NULL,
                reference_source TEXT NOT NULL,
                license TEXT NOT NULL,
                origin_url TEXT
            );

            CREATE TABLE IF NOT EXISTS coding_attempts (
                id INTEGER PRIMARY KEY,
                task_id INTEGER NOT NULL REFERENCES coding_tasks(id) ON DELETE CASCADE,
                passed INTEGER NOT NULL,
                duration_ms INTEGER NOT NULL,
                exit_code INTEGER,
                timed_out INTEGER NOT NULL DEFAULT 0,
                submitted_code TEXT NOT NULL,
                attempted_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_coding_attempts_task ON coding_attempts(task_id, attempted_at);
            ",
        )
        .map_err(|e| format!("Failed to run migration v2: {e}"))?;

        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (2, ?1)",
            params![Utc::now().to_rfc3339()],
        )
        .map_err(|e| format!("Failed to record migration v2: {e}"))?;
        tx.commit()
            .map_err(|e| format!("Failed to commit migration v2: {e}"))?;
    }

    if applied.unwrap_or(0) < 3 {
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| format!("Failed to start migration v3 transaction: {e}"))?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS asset_progress (
                asset_id INTEGER PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
                completed_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS roles (
                id INTEGER PRIMARY KEY,
                slug TEXT UNIQUE NOT NULL,
                name TEXT NOT NULL,
                domain_tag TEXT NOT NULL DEFAULT 'cybersecurity',
                description TEXT NOT NULL DEFAULT '',
                is_builtin INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS role_skills (
                id INTEGER PRIMARY KEY,
                role_id INTEGER NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
                slug TEXT NOT NULL,
                name TEXT NOT NULL,
                description TEXT NOT NULL DEFAULT '',
                target_level INTEGER NOT NULL DEFAULT 10,
                weight_read REAL NOT NULL DEFAULT 2.0,
                weight_retain REAL NOT NULL DEFAULT 3.0,
                weight_prove REAL NOT NULL DEFAULT 5.0,
                match_patterns_json TEXT NOT NULL DEFAULT '[]',
                recommended_sources_json TEXT NOT NULL DEFAULT '[]',
                sort_order INTEGER NOT NULL DEFAULT 0,
                UNIQUE(role_id, slug)
            );

            CREATE TABLE IF NOT EXISTS skill_links (
                id INTEGER PRIMARY KEY,
                skill_id INTEGER NOT NULL REFERENCES role_skills(id) ON DELETE CASCADE,
                link_type TEXT NOT NULL CHECK (link_type IN ('asset', 'coding_task')),
                target_id INTEGER NOT NULL,
                UNIQUE(skill_id, link_type, target_id)
            );

            CREATE TABLE IF NOT EXISTS skill_evidences (
                id INTEGER PRIMARY KEY,
                skill_id INTEGER NOT NULL REFERENCES role_skills(id) ON DELETE CASCADE,
                evidence_type TEXT NOT NULL CHECK (evidence_type IN ('rubric_artifact', 'external_proof')),
                title TEXT NOT NULL,
                notes TEXT NOT NULL,
                artifact_ref TEXT,
                rubric_json TEXT NOT NULL DEFAULT '[]',
                passed INTEGER NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_role_skills_role ON role_skills(role_id, sort_order);
            CREATE INDEX IF NOT EXISTS idx_skill_links_skill ON skill_links(skill_id);
            CREATE INDEX IF NOT EXISTS idx_skill_evidences_skill ON skill_evidences(skill_id);
            ",
        )
        .map_err(|e| format!("Failed to run migration v3: {e}"))?;

        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (3, ?1)",
            params![Utc::now().to_rfc3339()],
        )
        .map_err(|e| format!("Failed to record migration v3: {e}"))?;
        tx.commit()
            .map_err(|e| format!("Failed to commit migration v3: {e}"))?;
    }

    if applied.unwrap_or(0) < 4 {
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| format!("Failed to start migration v4 transaction: {e}"))?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS asset_translations (
                id INTEGER PRIMARY KEY,
                asset_id INTEGER NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
                target_lang TEXT NOT NULL,
                source_lang TEXT NOT NULL DEFAULT 'en',
                provider TEXT NOT NULL,
                pairs_json TEXT NOT NULL,
                created_at TEXT NOT NULL,
                UNIQUE(asset_id, target_lang)
            );

            CREATE INDEX IF NOT EXISTS idx_asset_translations_asset ON asset_translations(asset_id, target_lang);
            ",
        )
        .map_err(|e| format!("Failed to run migration v4: {e}"))?;

        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (4, ?1)",
            params![Utc::now().to_rfc3339()],
        )
        .map_err(|e| format!("Failed to record migration v4: {e}"))?;
        tx.commit()
            .map_err(|e| format!("Failed to commit migration v4: {e}"))?;
    }

    if applied.unwrap_or(0) < 5 {
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| format!("Failed to start migration v5 transaction: {e}"))?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS study_schedules (
                id INTEGER PRIMARY KEY,
                title TEXT NOT NULL,
                recurrence TEXT NOT NULL,
                days_mask INTEGER NOT NULL DEFAULT 0,
                one_time_date TEXT,
                start_time TEXT NOT NULL,
                end_time TEXT NOT NULL,
                target_kind TEXT NOT NULL,
                target_id INTEGER,
                target_count INTEGER NOT NULL DEFAULT 1,
                unlock_mode TEXT NOT NULL DEFAULT 'both',
                min_active_minutes INTEGER NOT NULL DEFAULT 10,
                enabled INTEGER NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS focus_sessions (
                id INTEGER PRIMARY KEY,
                schedule_id INTEGER REFERENCES study_schedules(id) ON DELETE SET NULL,
                schedule_date TEXT,
                title TEXT NOT NULL,
                target_kind TEXT NOT NULL,
                target_id INTEGER,
                target_count INTEGER NOT NULL DEFAULT 1,
                unlock_mode TEXT NOT NULL,
                planned_duration_secs INTEGER NOT NULL DEFAULT 0,
                min_active_secs INTEGER NOT NULL DEFAULT 0,
                started_at TEXT NOT NULL,
                ends_at TEXT,
                ended_at TEXT,
                status TEXT NOT NULL,
                active_secs INTEGER NOT NULL DEFAULT 0,
                escape_attempts INTEGER NOT NULL DEFAULT 0,
                break_reason TEXT
            );

            CREATE INDEX IF NOT EXISTS idx_focus_sessions_status ON focus_sessions(status, started_at);
            CREATE INDEX IF NOT EXISTS idx_focus_sessions_sched_date ON focus_sessions(schedule_id, schedule_date);
            ",
        )
        .map_err(|e| format!("Failed to run migration v5: {e}"))?;

        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (5, ?1)",
            params![Utc::now().to_rfc3339()],
        )
        .map_err(|e| format!("Failed to record migration v5: {e}"))?;
        tx.commit()
            .map_err(|e| format!("Failed to commit migration v5: {e}"))?;
    }
    Ok(())
}

pub fn seed_default_sources(conn: &Connection) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM sources", [], |row| row.get(0))
        .map_err(|e| format!("Failed to count sources: {e}"))?;
    if count > 0 {
        return Ok(());
    }

    let defaults = [
        (
            "nist-csf",
            "NIST Cybersecurity Framework 2.0",
            "National Institute of Standards and Technology (NIST)",
            "tier1",
            "Public Domain (U.S. Gov Work)",
            "https://www.nist.gov/cyberframework",
            "local_pack",
            "cybersecurity",
        ),
        (
            "owasp",
            "OWASP Top 10 & Security Guides",
            "OWASP Foundation",
            "tier1",
            "CC BY-SA 4.0",
            "https://owasp.org/www-project-top-ten/",
            "oer_git",
            "cybersecurity",
        ),
        (
            "mitre-attack",
            "MITRE ATT&CK Enterprise",
            "The MITRE Corporation",
            "tier1",
            "Apache 2.0 / MITRE Terms",
            "https://attack.mitre.org/",
            "oer_git",
            "cybersecurity",
        ),
        (
            "openstax",
            "OpenStax Textbooks",
            "Rice University",
            "tier1",
            "CC BY 4.0",
            "https://openstax.org/",
            "oer_git",
            "stem",
        ),
        (
            "japan-foundation-irodori",
            "Irodori: Japanese for Life in Japan",
            "The Japan Foundation",
            "tier1",
            "CC BY-NC-SA 4.0 (Personal Offline)",
            "https://www.irodori.jpf.go.jp/en/",
            "local_pack",
            "language",
        ),
    ];

    for (slug, name, verifier, tier, license, url, adapter, domain) in defaults {
        conn.execute(
            "INSERT INTO sources (slug, name, verifier_org, trust_tier, license, origin_url, adapter_type, domain_tag)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![slug, name, verifier, tier, license, url, adapter, domain],
        )
        .map_err(|e| format!("Failed to seed default source '{slug}': {e}"))?;
    }
    Ok(())
}

fn starter_markdown_doc(rel_path: &str) -> &'static str {
    match rel_path {
        "starter/cybersec/nist-csf-2-govern.md" => "\
# NIST Cybersecurity Framework 2.0 (CSWP 29)

Official reference: National Institute of Standards and Technology (NIST), February 2024. License: Public Domain (U.S. Government Work).

## 2.1 Core Functions

The CSF Core organizes cybersecurity outcomes into six high-level Functions: **Govern**, **Identify**, **Protect**, **Detect**, **Respond**, and **Recover**.

> The Govern (GV) Function establishes and monitors the organization's cybersecurity risk management strategy, expectations, and policy.

## Why Govern Matters

Unlike CSF 1.1 (which had five Functions), CSF 2.0 elevates governance to a cross-cutting Function informing how an organization prioritizes and achieves outcomes across all other Functions.
",
        "starter/cybersec/owasp-top10-2021-a01.md" => "\
# A01:2021 – Broken Access Control

Official reference: OWASP Top 10:2021. License: CC BY-SA 4.0.

## A01:2021 Overview

> Broken Access Control moves up from the fifth position; 94% of applications were tested for some form of broken access control with the average incidence rate of 3.81%.

Access control enforces policy such that users cannot act outside of their intended permissions. Failures typically lead to unauthorized information disclosure, modification, or destruction of all data.

## Key Prevention Controls

- Except for public resources, deny by default.
- Implement access control mechanisms once and re-use them throughout the application.
- Enforce record ownership and server-side authorization checks on every request.
",
        _ => "\
# MITRE ATT&CK Design & Philosophy

Official reference: The MITRE Corporation (ATT&CK Enterprise). License: Apache 2.0 / MITRE Terms.

## Core Concepts

> Tactics represent the \"why\" of an ATT&CK technique or sub-technique. It is the adversary's tactical goal: the reason for performing an action.

**Techniques** represent \"how\" an adversary achieves a tactical goal by performing an action (for example, dumping credentials to achieve Credential Access). Sub-techniques describe more specific behaviors used to carry out a technique.

## Practical Usage

Mapping detections and threat reports to Tactics and Techniques creates a shared vocabulary between defenders, researchers, and red/purple teams.
",
    }
}

pub fn seed_cybersec_starter(
    conn: &Connection,
    library_dir: Option<&Path>,
    now: DateTime<Utc>,
) -> Result<i64, String> {
    let existing: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM assets WHERE rel_path LIKE 'starter/cybersec/%'",
            [],
            |row| row.get(0),
        )
        .map_err(|e| format!("Failed to check starter assets: {e}"))?;
    if existing > 0 {
        if let Some(root) = library_dir {
            for rel in [
                "starter/cybersec/nist-csf-2-govern.md",
                "starter/cybersec/owasp-top10-2021-a01.md",
                "starter/cybersec/mitre-attack-tactics-techniques.md",
            ] {
                let target = root.join(rel);
                if !target.exists() {
                    if let Some(parent) = target.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    let _ = std::fs::write(&target, starter_markdown_doc(rel));
                }
            }
        }
        return Ok(0);
    }

    let get_source_id = |slug: &str| -> Result<i64, String> {
        conn.query_row(
            "SELECT id FROM sources WHERE slug = ?1",
            params![slug],
            |row| row.get(0),
        )
        .map_err(|e| format!("Required Tier-1 source '{slug}' not found: {e}"))
    };

    let nist_id = get_source_id("nist-csf")?;
    let owasp_id = get_source_id("owasp")?;
    let mitre_id = get_source_id("mitre-attack")?;
    let now_str = now.to_rfc3339();

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| format!("Failed to start starter transaction: {e}"))?;

    let entries = [
        (
            nist_id,
            "NIST CSF 2.0 (CSWP 29)",
            "CSWP 29",
            "2.0 (Feb 2024)",
            "NIST CSF 2.0 Core Functions",
            "markdown",
            "starter/cybersec/nist-csf-2-govern.md",
            r#"{"section":"2.1 Core Functions","page":6}"#,
            "What new top-level Function was introduced in NIST CSF 2.0 to emphasize cybersecurity risk management strategy and oversight?",
            "Govern (GV) — added alongside Identify, Protect, Detect, Respond, and Recover to establish, communicate, and monitor the organization's cybersecurity risk management strategy, expectations, and policy.",
            "The Govern (GV) Function establishes and monitors the organization's cybersecurity risk management strategy, expectations, and policy.",
            "flashcard",
        ),
        (
            owasp_id,
            "OWASP Top 10:2021",
            "Top 10:2021",
            "2021",
            "A01:2021 – Broken Access Control",
            "markdown",
            "starter/cybersec/owasp-top10-2021-a01.md",
            r#"{"section":"A01:2021 Overview"}"#,
            "In OWASP Top 10:2021, {{c1::Broken Access Control}} moved up from fifth position to rank #1.",
            "Broken Access Control — enforces policy such that users cannot act outside of their intended permissions; failures typically lead to unauthorized information disclosure, modification, or destruction of data.",
            "Broken Access Control moves up from the fifth position; 94% of applications were tested for some form of broken access control with the average incidence rate of 3.81%.",
            "cloze",
        ),
        (
            mitre_id,
            "MITRE ATT&CK Design & Philosophy",
            "ATT&CK Enterprise",
            "v15",
            "Tactics vs. Techniques",
            "markdown",
            "starter/cybersec/mitre-attack-tactics-techniques.md",
            r#"{"section":"Core Concepts"}"#,
            "In MITRE ATT&CK, how do Tactics differ from Techniques?",
            "Tactics represent the adversary's tactical goal (the 'why' of an action, e.g., Persistence or Lateral Movement), while Techniques represent 'how' an adversary achieves that tactical goal by performing an action.",
            "Tactics represent the \"why\" of an ATT&CK technique or sub-technique. It is the adversary's tactical goal: the reason for performing an action.",
            "flashcard",
        ),
    ];

    let mut created = 0;
    for (
        source_id,
        col_title,
        ext_id,
        ver,
        asset_title,
        asset_type,
        rel_path,
        locator,
        prompt,
        answer,
        quote,
        item_type,
    ) in entries
    {
        let col_id: i64 = tx
            .query_row(
                "SELECT id FROM collections WHERE source_id = ?1 AND title = ?2",
                params![source_id, col_title],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| format!("Failed to lookup collection: {e}"))?
            .map_or_else(
                || -> Result<i64, String> {
                    tx.execute(
                        "INSERT INTO collections (source_id, title, external_id, version_label)
                         VALUES (?1, ?2, ?3, ?4)",
                        params![source_id, col_title, ext_id, ver],
                    )
                    .map_err(|e| format!("Failed to insert starter collection: {e}"))?;
                    Ok(tx.last_insert_rowid())
                },
                Ok,
            )?;

        if let Some(root) = library_dir {
            let target = root.join(rel_path);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create starter directory: {e}"))?;
            }
            std::fs::write(&target, starter_markdown_doc(rel_path))
                .map_err(|e| format!("Failed to write starter file '{rel_path}': {e}"))?;
        }

        tx.execute(
            "INSERT INTO assets (collection_id, title, asset_type, rel_path)
             VALUES (?1, ?2, ?3, ?4)",
            params![col_id, asset_title, asset_type, rel_path],
        )
        .map_err(|e| format!("Failed to insert starter asset: {e}"))?;
        let asset_id = tx.last_insert_rowid();

        tx.execute(
            "INSERT INTO assets_fts (asset_id, title, locator, body)
             VALUES (?1, ?2, ?3, ?4)",
            params![asset_id, asset_title, locator, quote],
        )
        .map_err(|e| format!("Failed to index starter asset in FTS5: {e}"))?;

        tx.execute(
            "INSERT INTO learning_items
             (asset_id, item_type, prompt, answer, locator_json, verbatim_quote, origin, verify_status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'official', 'verified', ?7, ?7)",
            params![asset_id, item_type, prompt, answer, locator, quote, now_str],
        )
        .map_err(|e| format!("Failed to insert starter learning item: {e}"))?;
        let item_id = tx.last_insert_rowid();

        tx.execute(
            "INSERT INTO fsrs_cards (item_id, due_at, stability, difficulty, reps, lapses, state, is_leech)
             VALUES (?1, ?2, 0, 0, 0, 0, 0, 0)",
            params![item_id, now_str],
        )
        .map_err(|e| format!("Failed to insert starter fsrs card: {e}"))?;

        created += 1;
    }

    tx.commit()
        .map_err(|e| format!("Failed to commit starter deck: {e}"))?;
    Ok(created)
}

fn validate_item_fields(
    item_type: &str,
    prompt: &str,
    answer: &str,
    verbatim_quote: &str,
    locator_json: &str,
) -> Result<(), String> {
    if !["flashcard", "cloze", "listening", "coding"].contains(&item_type) {
        return Err(format!("Unsupported item type '{item_type}'."));
    }
    if prompt.trim().is_empty() {
        return Err("Prompt cannot be empty.".to_string());
    }
    if answer.trim().is_empty() {
        return Err("Answer cannot be empty.".to_string());
    }
    if verbatim_quote.trim().is_empty() {
        return Err(
            "Verbatim quote is required so every card stays tied to its verified source."
                .to_string(),
        );
    }
    serde_json::from_str::<serde_json::Value>(locator_json)
        .map_err(|e| format!("Locator must be valid JSON: {e}"))?;
    Ok(())
}

fn parse_dt(raw: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(raw)
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

fn row_to_item_detail(
    row: &rusqlite::Row<'_>,
    now: DateTime<Utc>,
    desired_retention: f64,
    leech_threshold: i64,
) -> rusqlite::Result<LearningItemDetail> {
    let due_at: String = row.get(24)?;
    let last_reviewed_at: Option<String> = row.get(25)?;
    let stability: f64 = row.get(26)?;
    let difficulty: f64 = row.get(27)?;
    let reps: i64 = row.get(28)?;
    let lapses: i64 = row.get(29)?;
    let state: i64 = row.get(30)?;
    let is_leech = row.get::<_, i64>(31)? != 0;

    let card_state = FsrsCardState {
        due_at: parse_dt(&due_at),
        last_reviewed_at: last_reviewed_at.as_deref().map(parse_dt),
        stability,
        difficulty,
        reps,
        lapses,
        state,
        is_leech,
    };

    let previews = fsrs::preview_intervals(&card_state, now, desired_retention, leech_threshold);

    Ok(LearningItemDetail {
        id: row.get(0)?,
        asset_id: row.get(1)?,
        asset_title: row.get(2)?,
        asset_type: row.get(3)?,
        asset_rel_path: row.get(4)?,
        collection_id: row.get(5)?,
        collection_title: row.get(6)?,
        source_id: row.get(7)?,
        source_slug: row.get(8)?,
        source_name: row.get(9)?,
        verifier_org: row.get(10)?,
        trust_tier: row.get(11)?,
        license: row.get(12)?,
        origin_url: row.get(13)?,
        domain_tag: row.get(14)?,
        item_type: row.get(15)?,
        prompt: row.get(16)?,
        answer: row.get(17)?,
        locator_json: row.get(18)?,
        verbatim_quote: row.get(19)?,
        origin: row.get(20)?,
        verify_status: row.get(21)?,
        flag_reason: row.get(22)?,
        created_at: row.get(23)?,
        updated_at: row.get(32)?,
        due_at,
        last_reviewed_at,
        stability,
        difficulty,
        reps,
        lapses,
        state,
        is_leech,
        previews,
    })
}

const ITEM_DETAIL_SELECT: &str = "
    SELECT
        li.id, li.asset_id, a.title, a.asset_type, a.rel_path,
        c.id, c.title,
        s.id, s.slug, s.name, s.verifier_org, s.trust_tier, s.license, s.origin_url, s.domain_tag,
        li.item_type, li.prompt, li.answer, li.locator_json, li.verbatim_quote,
        li.origin, li.verify_status, li.flag_reason, li.created_at,
        fc.due_at, fc.last_reviewed_at, fc.stability, fc.difficulty,
        fc.reps, fc.lapses, fc.state, fc.is_leech,
        li.updated_at
    FROM learning_items li
    JOIN assets a ON a.id = li.asset_id
    JOIN collections c ON c.id = a.collection_id
    JOIN sources s ON s.id = c.source_id
    JOIN fsrs_cards fc ON fc.item_id = li.id
";

pub fn get_dashboard_summary(
    conn: &Connection,
    now: DateTime<Utc>,
) -> Result<DashboardSummary, String> {
    let now_str = now.to_rfc3339();
    let day_start = now.date_naive().and_hms_opt(0, 0, 0).unwrap().and_utc().to_rfc3339();

    let (due_new, due_review): (i64, i64) = conn
        .query_row(
            "SELECT
                COALESCE(SUM(CASE WHEN fc.state = 0 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN fc.state != 0 THEN 1 ELSE 0 END), 0)
             FROM fsrs_cards fc
             JOIN learning_items li ON li.id = fc.item_id
             WHERE li.verify_status = 'verified' AND fc.due_at <= ?1",
            params![now_str],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|e| format!("Failed to query due counts: {e}"))?;

    let reviewed_today: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM review_logs WHERE reviewed_at >= ?1",
            params![day_start],
            |row| row.get(0),
        )
        .map_err(|e| format!("Failed to query reviewed today count: {e}"))?;

    let (total_items, verified_items, leech_count, flagged_count, draft_count): (i64, i64, i64, i64, i64) = conn
        .query_row(
            "SELECT
                COUNT(*),
                COALESCE(SUM(CASE WHEN li.verify_status = 'verified' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN fc.is_leech = 1 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN li.verify_status = 'flagged' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN li.verify_status = 'draft' THEN 1 ELSE 0 END), 0)
             FROM learning_items li
             JOIN fsrs_cards fc ON fc.item_id = li.id",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
        )
        .map_err(|e| format!("Failed to query item counts: {e}"))?;

    let source_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM sources", [], |row| row.get(0))
        .map_err(|e| format!("Failed to count sources: {e}"))?;
    let asset_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM assets", [], |row| row.get(0))
        .map_err(|e| format!("Failed to count assets: {e}"))?;

    let mut stmt = conn
        .prepare(
            "SELECT s.domain_tag, COUNT(li.id)
             FROM learning_items li
             JOIN assets a ON a.id = li.asset_id
             JOIN collections c ON c.id = a.collection_id
             JOIN sources s ON s.id = c.source_id
             GROUP BY s.domain_tag
             ORDER BY COUNT(li.id) DESC",
        )
        .map_err(|e| format!("Failed to prepare domain count query: {e}"))?;

    let domain_counts = stmt
        .query_map([], |row| {
            Ok(DomainCount {
                domain_tag: row.get(0)?,
                count: row.get(1)?,
            })
        })
        .map_err(|e| format!("Failed to map domain counts: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect domain counts: {e}"))?;

    Ok(DashboardSummary {
        due_total: due_new + due_review,
        due_new,
        due_review,
        reviewed_today,
        total_items,
        verified_items,
        leech_count,
        flagged_count,
        draft_count,
        source_count,
        asset_count,
        domain_counts,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn get_due_queue(
    conn: &Connection,
    now: DateTime<Utc>,
    domain_filter: Option<&str>,
    source_id_filter: Option<i64>,
    daily_new_limit: i64,
    daily_review_limit: i64,
    desired_retention: f64,
    leech_threshold: i64,
) -> Result<Vec<LearningItemDetail>, String> {
    let now_str = now.to_rfc3339();
    let mut sql = format!(
        "{ITEM_DETAIL_SELECT}
         WHERE li.verify_status = 'verified'
           AND fc.due_at <= ?1"
    );
    let mut bind_values: Vec<rusqlite::types::Value> = vec![now_str.into()];

    if let Some(domain) = domain_filter {
        if !domain.trim().is_empty() && domain != "all" {
            bind_values.push(domain.trim().to_string().into());
            sql.push_str(&format!(" AND s.domain_tag = ?{}", bind_values.len()));
        }
    }
    if let Some(sid) = source_id_filter {
        bind_values.push(sid.into());
        sql.push_str(&format!(" AND s.id = ?{}", bind_values.len()));
    }

    sql.push_str(" ORDER BY CASE WHEN fc.state = 0 THEN 1 ELSE 0 END ASC, fc.due_at ASC, li.id ASC");

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Failed to prepare due queue query: {e}"))?;

    let rows = stmt
        .query_map(rusqlite::params_from_iter(bind_values.iter()), |row| {
            row_to_item_detail(row, now, desired_retention, leech_threshold)
        })
        .map_err(|e| format!("Failed to query due queue: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect due queue rows: {e}"))?;

    let mut new_used = 0i64;
    let mut review_used = 0i64;
    let mut filtered = Vec::new();
    for item in rows {
        if item.state == 0 {
            if new_used < daily_new_limit {
                new_used += 1;
                filtered.push(item);
            }
        } else if review_used < daily_review_limit {
            review_used += 1;
            filtered.push(item);
        }
    }

    Ok(filtered)
}

pub fn submit_review(
    conn: &Connection,
    item_id: i64,
    rating: i64,
    elapsed_ms: Option<i64>,
    now: DateTime<Utc>,
    desired_retention: f64,
    leech_threshold: i64,
) -> Result<ReviewResult, String> {
    let tx = conn
        .unchecked_transaction()
        .map_err(|e| format!("Failed to start review transaction: {e}"))?;

    type FsrsCardRow = (String, Option<String>, f64, f64, i64, i64, i64, i64);
    let row: Option<FsrsCardRow> = tx
        .query_row(
            "SELECT fc.due_at, fc.last_reviewed_at, fc.stability, fc.difficulty,
                    fc.reps, fc.lapses, fc.state, fc.is_leech
             FROM fsrs_cards fc
             JOIN learning_items li ON li.id = fc.item_id
             WHERE fc.item_id = ?1 AND li.verify_status = 'verified'",
            params![item_id],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                ))
            },
        )
        .optional()
        .map_err(|e| format!("Failed to load FSRS card {item_id}: {e}"))?;

    let Some((due_at, last_rev, stability, difficulty, reps, lapses, state, is_leech)) = row else {
        return Err(format!("Verified learning item {item_id} not found."));
    };

    let current = FsrsCardState {
        due_at: parse_dt(&due_at),
        last_reviewed_at: last_rev.as_deref().map(parse_dt),
        stability,
        difficulty,
        reps,
        lapses,
        state,
        is_leech: is_leech != 0,
    };

    let outcome = fsrs::schedule(&current, rating, now, desired_retention, leech_threshold)?;
    let next = &outcome.next_state;
    let next_due_str = next.due_at.to_rfc3339();
    let now_str = now.to_rfc3339();

    tx.execute(
        "UPDATE fsrs_cards
         SET due_at = ?1,
             last_reviewed_at = ?2,
             stability = ?3,
             difficulty = ?4,
             reps = ?5,
             lapses = ?6,
             state = ?7,
             is_leech = ?8
         WHERE item_id = ?9",
        params![
            next_due_str,
            now_str,
            next.stability,
            next.difficulty,
            next.reps,
            next.lapses,
            next.state,
            if next.is_leech { 1 } else { 0 },
            item_id
        ],
    )
    .map_err(|e| format!("Failed to update FSRS card: {e}"))?;

    tx.execute(
        "INSERT INTO review_logs (item_id, rating, reviewed_at, elapsed_ms)
         VALUES (?1, ?2, ?3, ?4)",
        params![item_id, rating, now_str, elapsed_ms],
    )
    .map_err(|e| format!("Failed to insert review log: {e}"))?;

    tx.commit()
        .map_err(|e| format!("Failed to commit review transaction: {e}"))?;

    Ok(ReviewResult {
        item_id,
        rating,
        next_due_at: next_due_str,
        interval_seconds: outcome.interval_seconds,
        interval_label: outcome.interval_label,
        stability: next.stability,
        difficulty: next.difficulty,
        reps: next.reps,
        lapses: next.lapses,
        state: next.state,
        is_leech: next.is_leech,
    })
}

pub fn flag_item(conn: &Connection, item_id: i64, reason: &str) -> Result<(), String> {
    let trimmed = reason.trim();
    if trimmed.is_empty() {
        return Err("Please provide a reason when flagging an item.".to_string());
    }
    let changed = conn
        .execute(
            "UPDATE learning_items
             SET verify_status = 'flagged', flag_reason = ?1, updated_at = ?2
             WHERE id = ?3",
            params![trimmed, Utc::now().to_rfc3339(), item_id],
        )
        .map_err(|e| format!("Failed to flag item: {e}"))?;
    if changed == 0 {
        return Err(format!("Learning item {item_id} not found."));
    }
    Ok(())
}

pub fn unflag_item(conn: &Connection, item_id: i64) -> Result<(), String> {
    let changed = conn
        .execute(
            "UPDATE learning_items
             SET verify_status = 'verified', flag_reason = NULL, updated_at = ?1
             WHERE id = ?2",
            params![Utc::now().to_rfc3339(), item_id],
        )
        .map_err(|e| format!("Failed to unflag item: {e}"))?;
    if changed == 0 {
        return Err(format!("Learning item {item_id} not found."));
    }
    Ok(())
}

pub fn list_sources(conn: &Connection) -> Result<Vec<SourceRecord>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT
                s.id, s.slug, s.name, s.verifier_org, s.trust_tier, s.license,
                s.origin_url, s.adapter_type, s.domain_tag, s.synced_at,
                (SELECT COUNT(*) FROM collections c WHERE c.source_id = s.id) AS collection_count,
                (SELECT COUNT(*) FROM learning_items li
                 JOIN assets a ON a.id = li.asset_id
                 JOIN collections c ON c.id = a.collection_id
                 WHERE c.source_id = s.id) AS item_count
             FROM sources s
             ORDER BY CASE s.domain_tag WHEN 'cybersecurity' THEN 0 WHEN 'stem' THEN 1 ELSE 2 END, s.name ASC",
        )
        .map_err(|e| format!("Failed to prepare list_sources: {e}"))?;

    let rows = stmt
        .query_map([], |row| {
            Ok(SourceRecord {
                id: row.get(0)?,
                slug: row.get(1)?,
                name: row.get(2)?,
                verifier_org: row.get(3)?,
                trust_tier: row.get(4)?,
                license: row.get(5)?,
                origin_url: row.get(6)?,
                adapter_type: row.get(7)?,
                domain_tag: row.get(8)?,
                synced_at: row.get(9)?,
                collection_count: row.get(10)?,
                item_count: row.get(11)?,
            })
        })
        .map_err(|e| format!("Failed to query sources: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect sources: {e}"))?;
    Ok(rows)
}

pub fn create_source(conn: &Connection, input: CreateSourceInput) -> Result<i64, String> {
    let slug = input.slug.trim().to_lowercase();
    if slug.is_empty() || input.name.trim().is_empty() || input.verifier_org.trim().is_empty() {
        return Err("Slug, name, and verifying institution are required.".to_string());
    }
    if input.trust_tier != "tier1" && input.trust_tier != "personal" {
        return Err("Trust tier must be 'tier1' or 'personal'.".to_string());
    }
    if input.license.trim().is_empty() {
        return Err("License information is required.".to_string());
    }
    let domain = if input.domain_tag.trim().is_empty() {
        "cybersecurity"
    } else {
        input.domain_tag.trim()
    };
    let adapter = if input.adapter_type.trim().is_empty() {
        "local_pack"
    } else {
        input.adapter_type.trim()
    };

    conn.execute(
        "INSERT INTO sources (slug, name, verifier_org, trust_tier, license, origin_url, adapter_type, domain_tag)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            slug,
            input.name.trim(),
            input.verifier_org.trim(),
            input.trust_tier,
            input.license.trim(),
            input.origin_url.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            adapter,
            domain
        ],
    )
    .map_err(|e| format!("Failed to create source: {e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn list_collections(
    conn: &Connection,
    source_id: Option<i64>,
) -> Result<Vec<CollectionRecord>, String> {
    let mut sql = "
        SELECT c.id, c.source_id, s.name, c.title, c.external_id, c.version_label, c.local_root_path,
               (SELECT COUNT(*) FROM assets a WHERE a.collection_id = c.id) AS asset_count
        FROM collections c
        JOIN sources s ON s.id = c.source_id
    "
    .to_string();
    let mut bind_values: Vec<rusqlite::types::Value> = Vec::new();
    if let Some(sid) = source_id {
        bind_values.push(sid.into());
        sql.push_str(" WHERE c.source_id = ?1");
    }
    sql.push_str(" ORDER BY s.name ASC, c.title ASC");

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Failed to prepare list_collections: {e}"))?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(bind_values.iter()), |row| {
            Ok(CollectionRecord {
                id: row.get(0)?,
                source_id: row.get(1)?,
                source_name: row.get(2)?,
                title: row.get(3)?,
                external_id: row.get(4)?,
                version_label: row.get(5)?,
                local_root_path: row.get(6)?,
                asset_count: row.get(7)?,
            })
        })
        .map_err(|e| format!("Failed to query collections: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect collections: {e}"))?;
    Ok(rows)
}

pub fn create_collection(conn: &Connection, input: CreateCollectionInput) -> Result<i64, String> {
    if input.title.trim().is_empty() {
        return Err("Collection title cannot be empty.".to_string());
    }
    conn.execute(
        "INSERT INTO collections (source_id, title, external_id, version_label, local_root_path)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            input.source_id,
            input.title.trim(),
            input.external_id.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            input.version_label.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            input.local_root_path.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        ],
    )
    .map_err(|e| format!("Failed to create collection: {e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn list_assets(
    conn: &Connection,
    collection_id: Option<i64>,
) -> Result<Vec<AssetRecord>, String> {
    let mut sql = "
        SELECT a.id, a.collection_id, c.title, s.id, s.name, a.title, a.asset_type, a.rel_path,
               a.checksum_sha256, a.meta_json
        FROM assets a
        JOIN collections c ON c.id = a.collection_id
        JOIN sources s ON s.id = c.source_id
    "
    .to_string();
    let mut bind_values: Vec<rusqlite::types::Value> = Vec::new();
    if let Some(cid) = collection_id {
        bind_values.push(cid.into());
        sql.push_str(" WHERE a.collection_id = ?1");
    }
    sql.push_str(" ORDER BY s.name ASC, c.title ASC, a.title ASC");

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Failed to prepare list_assets: {e}"))?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(bind_values.iter()), |row| {
            Ok(AssetRecord {
                id: row.get(0)?,
                collection_id: row.get(1)?,
                collection_title: row.get(2)?,
                source_id: row.get(3)?,
                source_name: row.get(4)?,
                title: row.get(5)?,
                asset_type: row.get(6)?,
                rel_path: row.get(7)?,
                checksum_sha256: row.get(8)?,
                meta_json: row.get(9)?,
            })
        })
        .map_err(|e| format!("Failed to query assets: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect assets: {e}"))?;
    Ok(rows)
}

pub fn set_asset_completed(
    conn: &Connection,
    asset_id: i64,
    completed: bool,
    now: DateTime<Utc>,
) -> Result<(), String> {
    if completed {
        conn.execute(
            "INSERT OR REPLACE INTO asset_progress (asset_id, completed_at) VALUES (?1, ?2)",
            params![asset_id, now.to_rfc3339()],
        )
        .map_err(|e| format!("Failed to mark asset completed: {e}"))?;
    } else {
        conn.execute(
            "DELETE FROM asset_progress WHERE asset_id = ?1",
            params![asset_id],
        )
        .map_err(|e| format!("Failed to clear asset completion: {e}"))?;
    }
    Ok(())
}

pub fn get_asset_detail(conn: &Connection, asset_id: i64) -> Result<AssetDetail, String> {
    conn.query_row(
        "SELECT
            a.id, a.collection_id, c.title,
            s.id, s.slug, s.name, s.verifier_org, s.trust_tier, s.license, s.origin_url, s.domain_tag,
            a.title, a.asset_type, a.rel_path, a.checksum_sha256, a.meta_json,
            (SELECT COUNT(*) FROM learning_items li WHERE li.asset_id = a.id) AS item_count,
            ap.completed_at
         FROM assets a
         JOIN collections c ON c.id = a.collection_id
         JOIN sources s ON s.id = c.source_id
         LEFT JOIN asset_progress ap ON ap.asset_id = a.id
         WHERE a.id = ?1",
        params![asset_id],
        |row| {
            Ok(AssetDetail {
                id: row.get(0)?,
                collection_id: row.get(1)?,
                collection_title: row.get(2)?,
                source_id: row.get(3)?,
                source_slug: row.get(4)?,
                source_name: row.get(5)?,
                verifier_org: row.get(6)?,
                trust_tier: row.get(7)?,
                license: row.get(8)?,
                origin_url: row.get(9)?,
                domain_tag: row.get(10)?,
                title: row.get(11)?,
                asset_type: row.get(12)?,
                rel_path: row.get(13)?,
                checksum_sha256: row.get(14)?,
                meta_json: row.get(15)?,
                item_count: row.get(16)?,
                completed_at: row.get(17)?,
            })
        },
    )
    .map_err(|e| format!("Asset {asset_id} not found: {e}"))
}

pub fn list_assets_detailed(
    conn: &Connection,
    domain_filter: Option<&str>,
    source_id_filter: Option<i64>,
) -> Result<Vec<AssetDetail>, String> {
    let mut sql = "
        SELECT
            a.id, a.collection_id, c.title,
            s.id, s.slug, s.name, s.verifier_org, s.trust_tier, s.license, s.origin_url, s.domain_tag,
            a.title, a.asset_type, a.rel_path, a.checksum_sha256, a.meta_json,
            (SELECT COUNT(*) FROM learning_items li WHERE li.asset_id = a.id) AS item_count,
            ap.completed_at
        FROM assets a
        JOIN collections c ON c.id = a.collection_id
        JOIN sources s ON s.id = c.source_id
        LEFT JOIN asset_progress ap ON ap.asset_id = a.id
        WHERE 1=1
    "
    .to_string();
    let mut bind_values: Vec<rusqlite::types::Value> = Vec::new();
    if let Some(domain) = domain_filter {
        if !domain.trim().is_empty() && domain != "all" {
            bind_values.push(domain.trim().to_string().into());
            sql.push_str(&format!(" AND s.domain_tag = ?{}", bind_values.len()));
        }
    }
    if let Some(sid) = source_id_filter {
        bind_values.push(sid.into());
        sql.push_str(&format!(" AND s.id = ?{}", bind_values.len()));
    }
    sql.push_str(" ORDER BY CASE s.domain_tag WHEN 'cybersecurity' THEN 0 WHEN 'stem' THEN 1 ELSE 2 END, s.name ASC, a.id DESC");

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Failed to prepare list_assets_detailed: {e}"))?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(bind_values.iter()), |row| {
            Ok(AssetDetail {
                id: row.get(0)?,
                collection_id: row.get(1)?,
                collection_title: row.get(2)?,
                source_id: row.get(3)?,
                source_slug: row.get(4)?,
                source_name: row.get(5)?,
                verifier_org: row.get(6)?,
                trust_tier: row.get(7)?,
                license: row.get(8)?,
                origin_url: row.get(9)?,
                domain_tag: row.get(10)?,
                title: row.get(11)?,
                asset_type: row.get(12)?,
                rel_path: row.get(13)?,
                checksum_sha256: row.get(14)?,
                meta_json: row.get(15)?,
                item_count: row.get(16)?,
                completed_at: row.get(17)?,
            })
        })
        .map_err(|e| format!("Failed to query detailed assets: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect detailed assets: {e}"))?;
    Ok(rows)
}

pub fn delete_asset(conn: &Connection, asset_id: i64) -> Result<String, String> {
    let tx = conn
        .unchecked_transaction()
        .map_err(|e| format!("Failed to start delete_asset transaction: {e}"))?;
    let rel_path: String = tx
        .query_row(
            "SELECT rel_path FROM assets WHERE id = ?1",
            params![asset_id],
            |row| row.get(0),
        )
        .map_err(|e| format!("Asset {asset_id} not found: {e}"))?;
    tx.execute("DELETE FROM assets_fts WHERE asset_id = ?1", params![asset_id])
        .map_err(|e| format!("Failed to remove FTS5 rows for asset: {e}"))?;
    tx.execute("DELETE FROM assets WHERE id = ?1", params![asset_id])
        .map_err(|e| format!("Failed to delete asset: {e}"))?;
    tx.commit()
        .map_err(|e| format!("Failed to commit delete_asset: {e}"))?;
    Ok(rel_path)
}

pub fn create_asset(conn: &Connection, input: CreateAssetInput) -> Result<i64, String> {
    if input.title.trim().is_empty() || input.rel_path.trim().is_empty() {
        return Err("Asset title and path/reference are required.".to_string());
    }
    let asset_type = input.asset_type.trim();
    if !["pdf", "markdown", "html", "audio", "video", "coding_task"].contains(&asset_type) {
        return Err(format!("Unsupported asset type '{asset_type}'."));
    }

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| format!("Failed to start create_asset transaction: {e}"))?;
    tx.execute(
        "INSERT INTO assets (collection_id, title, asset_type, rel_path, checksum_sha256, meta_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            input.collection_id,
            input.title.trim(),
            asset_type,
            input.rel_path.trim(),
            input.checksum_sha256.as_deref().map(str::trim).filter(|s| !s.is_empty()),
            input.meta_json.as_deref().map(str::trim).filter(|s| !s.is_empty()),
        ],
    )
    .map_err(|e| format!("Failed to create asset: {e}"))?;
    let asset_id = tx.last_insert_rowid();

    if let Some(body) = input.index_body.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        tx.execute(
            "INSERT INTO assets_fts (asset_id, title, locator, body) VALUES (?1, ?2, ?3, ?4)",
            params![
                asset_id,
                input.title.trim(),
                input.index_locator.as_deref().unwrap_or(""),
                body
            ],
        )
        .map_err(|e| format!("Failed to index asset in FTS5: {e}"))?;
    }

    tx.commit()
        .map_err(|e| format!("Failed to commit create_asset: {e}"))?;
    Ok(asset_id)
}

pub fn create_learning_item(
    conn: &Connection,
    input: CreateItemInput,
    now: DateTime<Utc>,
) -> Result<i64, String> {
    let item_type = input.item_type.trim();
    validate_item_fields(
        item_type,
        &input.prompt,
        &input.answer,
        &input.verbatim_quote,
        &input.locator_json,
    )?;

    let origin = input.origin.unwrap_or_else(|| "human".to_string());
    if !["human", "official", "ai_assisted"].contains(&origin.as_str()) {
        return Err(format!("Unsupported origin '{origin}'."));
    }
    let verify_status = input.verify_status.unwrap_or_else(|| {
        if origin == "ai_assisted" {
            "draft".to_string()
        } else {
            "verified".to_string()
        }
    });
    if !["draft", "verified", "flagged"].contains(&verify_status.as_str()) {
        return Err(format!("Unsupported verify_status '{verify_status}'."));
    }

    let now_str = now.to_rfc3339();
    let tx = conn
        .unchecked_transaction()
        .map_err(|e| format!("Failed to start create_learning_item transaction: {e}"))?;

    tx.execute(
        "INSERT INTO learning_items
         (asset_id, item_type, prompt, answer, locator_json, verbatim_quote, origin, verify_status, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
        params![
            input.asset_id,
            item_type,
            input.prompt.trim(),
            input.answer.trim(),
            input.locator_json.trim(),
            input.verbatim_quote.trim(),
            origin,
            verify_status,
            now_str
        ],
    )
    .map_err(|e| format!("Failed to insert learning item: {e}"))?;
    let item_id = tx.last_insert_rowid();

    tx.execute(
        "INSERT INTO fsrs_cards (item_id, due_at, stability, difficulty, reps, lapses, state, is_leech)
         VALUES (?1, ?2, 0, 0, 0, 0, 0, 0)",
        params![item_id, now_str],
    )
    .map_err(|e| format!("Failed to initialize FSRS card: {e}"))?;

    // Index the quote into FTS5 so new cards remain searchable offline immediately.
    let asset_title: String = tx
        .query_row(
            "SELECT title FROM assets WHERE id = ?1",
            params![input.asset_id],
            |row| row.get(0),
        )
        .unwrap_or_default();
    tx.execute(
        "INSERT INTO assets_fts (asset_id, title, locator, body) VALUES (?1, ?2, ?3, ?4)",
        params![
            input.asset_id,
            asset_title,
            input.locator_json.trim(),
            input.verbatim_quote.trim()
        ],
    )
    .map_err(|e| format!("Failed to update FTS5 index: {e}"))?;

    tx.commit()
        .map_err(|e| format!("Failed to commit create_learning_item: {e}"))?;
    Ok(item_id)
}

pub fn update_learning_item(conn: &Connection, input: UpdateItemInput) -> Result<(), String> {
    let item_type = input.item_type.trim();
    validate_item_fields(
        item_type,
        &input.prompt,
        &input.answer,
        &input.verbatim_quote,
        &input.locator_json,
    )?;

    let tx = conn
        .unchecked_transaction()
        .map_err(|e| format!("Failed to start update transaction: {e}"))?;

    let status = input.verify_status.as_deref();
    if let Some(st) = status {
        if !["draft", "verified", "flagged"].contains(&st) {
            return Err(format!("Unsupported verify_status '{st}'."));
        }
        let flag_reason_reset = st == "verified";
        let changed = tx
            .execute(
                "UPDATE learning_items
                 SET item_type = ?1, prompt = ?2, answer = ?3, locator_json = ?4, verbatim_quote = ?5,
                     verify_status = ?6,
                     flag_reason = CASE WHEN ?7 = 1 THEN NULL ELSE flag_reason END,
                     updated_at = ?8
                 WHERE id = ?9",
                params![
                    item_type,
                    input.prompt.trim(),
                    input.answer.trim(),
                    input.locator_json.trim(),
                    input.verbatim_quote.trim(),
                    st,
                    if flag_reason_reset { 1 } else { 0 },
                    Utc::now().to_rfc3339(),
                    input.id
                ],
            )
            .map_err(|e| format!("Failed to update learning item: {e}"))?;
        if changed == 0 {
            return Err(format!("Learning item {} not found.", input.id));
        }
    } else {
        let changed = tx
            .execute(
                "UPDATE learning_items
                 SET item_type = ?1, prompt = ?2, answer = ?3, locator_json = ?4, verbatim_quote = ?5,
                     updated_at = ?6
                 WHERE id = ?7",
                params![
                    item_type,
                    input.prompt.trim(),
                    input.answer.trim(),
                    input.locator_json.trim(),
                    input.verbatim_quote.trim(),
                    Utc::now().to_rfc3339(),
                    input.id
                ],
            )
            .map_err(|e| format!("Failed to update learning item: {e}"))?;
        if changed == 0 {
            return Err(format!("Learning item {} not found.", input.id));
        }
    }

    if input.clear_leech.unwrap_or(false) {
        tx.execute(
            "UPDATE fsrs_cards SET is_leech = 0, lapses = 0 WHERE item_id = ?1",
            params![input.id],
        )
        .map_err(|e| format!("Failed to clear leech status: {e}"))?;
    }

    tx.commit()
        .map_err(|e| format!("Failed to commit update_learning_item: {e}"))?;
    Ok(())
}

pub fn delete_learning_item(conn: &Connection, item_id: i64) -> Result<(), String> {
    let changed = conn
        .execute("DELETE FROM learning_items WHERE id = ?1", params![item_id])
        .map_err(|e| format!("Failed to delete learning item: {e}"))?;
    if changed == 0 {
        return Err(format!("Learning item {item_id} not found."));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn list_items(
    conn: &Connection,
    status_filter: Option<&str>,
    domain_filter: Option<&str>,
    source_id_filter: Option<i64>,
    search: Option<&str>,
    now: DateTime<Utc>,
    desired_retention: f64,
    leech_threshold: i64,
) -> Result<Vec<LearningItemDetail>, String> {
    let mut sql = format!("{ITEM_DETAIL_SELECT} WHERE 1=1");
    let mut bind_values: Vec<rusqlite::types::Value> = Vec::new();

    if let Some(status) = status_filter {
        match status {
            "verified" | "flagged" | "draft" => {
                bind_values.push(status.to_string().into());
                sql.push_str(&format!(" AND li.verify_status = ?{}", bind_values.len()));
            }
            "leech" => {
                sql.push_str(" AND fc.is_leech = 1");
            }
            _ => {}
        }
    }

    if let Some(domain) = domain_filter {
        if !domain.trim().is_empty() && domain != "all" {
            bind_values.push(domain.trim().to_string().into());
            sql.push_str(&format!(" AND s.domain_tag = ?{}", bind_values.len()));
        }
    }

    if let Some(sid) = source_id_filter {
        bind_values.push(sid.into());
        sql.push_str(&format!(" AND s.id = ?{}", bind_values.len()));
    }

    if let Some(q) = search.map(str::trim).filter(|s| !s.is_empty()) {
        let pattern = format!("%{q}%");
        bind_values.push(pattern.clone().into());
        let idx = bind_values.len();
        bind_values.push(pattern.clone().into());
        bind_values.push(pattern.clone().into());
        bind_values.push(pattern.clone().into());
        bind_values.push(pattern.into());
        sql.push_str(&format!(
            " AND (li.prompt LIKE ?{i1} OR li.answer LIKE ?{i2} OR li.verbatim_quote LIKE ?{i3}
                   OR s.name LIKE ?{i4} OR a.title LIKE ?{i5})",
            i1 = idx,
            i2 = idx + 1,
            i3 = idx + 2,
            i4 = idx + 3,
            i5 = idx + 4
        ));
    }

    sql.push_str(" ORDER BY fc.is_leech DESC, CASE li.verify_status WHEN 'flagged' THEN 0 WHEN 'draft' THEN 1 ELSE 2 END, li.updated_at DESC");

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Failed to prepare list_items: {e}"))?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(bind_values.iter()), |row| {
            row_to_item_detail(row, now, desired_retention, leech_threshold)
        })
        .map_err(|e| format!("Failed to query items: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect items: {e}"))?;
    Ok(rows)
}

pub fn search_fts(conn: &Connection, query: &str, limit: i64) -> Result<Vec<FtsSearchHit>, String> {
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(|w| w.replace('"', ""))
        .filter(|w| !w.is_empty())
        .map(|w| format!("\"{w}\"*"))
        .collect();
    if tokens.is_empty() {
        return Ok(Vec::new());
    }
    let fts_query = tokens.join(" AND ");

    let mut stmt = conn
        .prepare(
            "SELECT
                f.asset_id,
                f.title,
                f.locator,
                snippet(assets_fts, 3, '[', ']', ' ... ', 22),
                COALESCE(s.name, ''),
                COALESCE(s.verifier_org, ''),
                COALESCE(c.title, ''),
                COALESCE(s.domain_tag, 'other'),
                COALESCE(a.asset_type, 'markdown')
             FROM assets_fts f
             JOIN assets a ON a.id = f.asset_id
             JOIN collections c ON c.id = a.collection_id
             JOIN sources s ON s.id = c.source_id
             WHERE assets_fts MATCH ?1
             ORDER BY bm25(assets_fts)
             LIMIT ?2",
        )
        .map_err(|e| format!("Failed to prepare FTS5 query: {e}"))?;

    let rows = stmt
        .query_map(params![fts_query, limit.clamp(1, 100)], |row| {
            Ok(FtsSearchHit {
                asset_id: row.get(0)?,
                title: row.get(1)?,
                locator: row.get(2)?,
                snippet: row.get(3)?,
                source_name: row.get(4)?,
                verifier_org: row.get(5)?,
                collection_title: row.get(6)?,
                domain_tag: row.get(7)?,
                asset_type: row.get(8)?,
            })
        })
        .map_err(|e| format!("Failed to run FTS5 query: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect FTS5 hits: {e}"))?;
    Ok(rows)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainMastery {
    pub domain_tag: String,
    pub total_cards: i64,
    pub mastered_cards: i64,
    pub reviewing_cards: i64,
    pub new_cards: i64,
    pub leech_cards: i64,
    pub avg_stability_days: f64,
    pub avg_retrievability_pct: f64,
    pub coding_tasks_total: i64,
    pub coding_tasks_passed: i64,
    pub mastery_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceMastery {
    pub source_id: i64,
    pub source_name: String,
    pub verifier_org: String,
    pub domain_tag: String,
    pub license: String,
    pub total_cards: i64,
    pub mastered_cards: i64,
    pub due_cards: i64,
    pub leech_cards: i64,
    pub avg_stability_days: f64,
    pub mastery_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasteryReport {
    pub overall_mastery_pct: f64,
    pub total_verified_cards: i64,
    pub mastered_cards: i64,
    pub avg_stability_days: f64,
    pub coding_tasks_total: i64,
    pub coding_tasks_passed: i64,
    pub domains: Vec<DomainMastery>,
    pub sources: Vec<SourceMastery>,
}

pub fn get_mastery_report(conn: &Connection, now: DateTime<Utc>) -> Result<MasteryReport, String> {
    use std::collections::BTreeMap;

    let now_str = now.to_rfc3339();
    let mut stmt = conn
        .prepare(
            "SELECT
                s.id, s.name, s.verifier_org, s.domain_tag, s.license,
                fc.due_at, fc.last_reviewed_at, fc.stability, fc.state, fc.is_leech
             FROM learning_items li
             JOIN assets a ON a.id = li.asset_id
             JOIN collections c ON c.id = a.collection_id
             JOIN sources s ON s.id = c.source_id
             JOIN fsrs_cards fc ON fc.item_id = li.id
             WHERE li.verify_status = 'verified'",
        )
        .map_err(|e| format!("Failed to prepare mastery cards query: {e}"))?;

    struct CardRow {
        source_id: i64,
        source_name: String,
        verifier_org: String,
        domain_tag: String,
        license: String,
        due_at: String,
        last_reviewed_at: Option<String>,
        stability: f64,
        state: i64,
        is_leech: bool,
    }

    let cards: Vec<CardRow> = stmt
        .query_map([], |row| {
            Ok(CardRow {
                source_id: row.get(0)?,
                source_name: row.get(1)?,
                verifier_org: row.get(2)?,
                domain_tag: row.get(3)?,
                license: row.get(4)?,
                due_at: row.get(5)?,
                last_reviewed_at: row.get(6)?,
                stability: row.get(7)?,
                state: row.get(8)?,
                is_leech: row.get::<_, i64>(9)? != 0,
            })
        })
        .map_err(|e| format!("Failed to query mastery cards: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect mastery cards: {e}"))?;

    #[derive(Default)]
    struct DomainAgg {
        total: i64,
        mastered: i64,
        reviewing: i64,
        new_cards: i64,
        leeches: i64,
        stab_sum: f64,
        ret_sum: f64,
        score_sum: f64,
        coding_total: i64,
        coding_passed: i64,
    }

    struct SrcAgg {
        name: String,
        verifier: String,
        domain: String,
        license: String,
        total: i64,
        mastered: i64,
        due: i64,
        leeches: i64,
        stab_sum: f64,
        score_sum: f64,
    }

    let mut dom_map: BTreeMap<String, DomainAgg> = BTreeMap::new();
    let mut src_map: BTreeMap<i64, SrcAgg> = BTreeMap::new();

    let mut total_verified = 0i64;
    let mut total_mastered = 0i64;
    let mut total_stab = 0.0f64;
    let mut total_score = 0.0f64;

    for c in cards {
        let elapsed_days = c
            .last_reviewed_at
            .as_deref()
            .map(|raw| ((now - parse_dt(raw)).num_seconds() as f64 / 86_400.0).max(0.0))
            .unwrap_or(0.0);
        let r = if c.state == 0 {
            0.0
        } else {
            fsrs::retrievability(elapsed_days, c.stability)
        };
        let maturity = (c.stability / 21.0).clamp(0.0, 1.0);
        let score = if c.state == 0 { 0.0 } else { maturity * r };
        let is_mastered = c.state == 2 && c.stability >= 21.0;

        total_verified += 1;
        if is_mastered {
            total_mastered += 1;
        }
        total_stab += c.stability;
        total_score += score;

        let d = dom_map.entry(c.domain_tag.clone()).or_default();
        d.total += 1;
        if is_mastered {
            d.mastered += 1;
        } else if c.state == 0 {
            d.new_cards += 1;
        } else {
            d.reviewing += 1;
        }
        if c.is_leech {
            d.leeches += 1;
        }
        d.stab_sum += c.stability;
        d.ret_sum += r * 100.0;
        d.score_sum += score;

        let s = src_map.entry(c.source_id).or_insert_with(|| SrcAgg {
            name: c.source_name.clone(),
            verifier: c.verifier_org.clone(),
            domain: c.domain_tag.clone(),
            license: c.license.clone(),
            total: 0,
            mastered: 0,
            due: 0,
            leeches: 0,
            stab_sum: 0.0,
            score_sum: 0.0,
        });
        s.total += 1;
        if is_mastered {
            s.mastered += 1;
        }
        if c.due_at <= now_str {
            s.due += 1;
        }
        if c.is_leech {
            s.leeches += 1;
        }
        s.stab_sum += c.stability;
        s.score_sum += score;
    }

    let mut c_stmt = conn
        .prepare(
            "SELECT
                ct.domain_tag,
                EXISTS(SELECT 1 FROM coding_attempts ca WHERE ca.task_id = ct.id AND ca.passed = 1) AS ever_passed
             FROM coding_tasks ct",
        )
        .map_err(|e| format!("Failed to query coding mastery: {e}"))?;
    let coding_rows: Vec<(String, bool)> = c_stmt
        .query_map([], |row| Ok((row.get(0)?, row.get::<_, i64>(1)? != 0)))
        .map_err(|e| format!("Failed to map coding mastery: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect coding mastery: {e}"))?;

    let mut coding_tasks_total = 0i64;
    let mut coding_tasks_passed = 0i64;
    for (domain, passed) in coding_rows {
        coding_tasks_total += 1;
        if passed {
            coding_tasks_passed += 1;
        }
        let d = dom_map.entry(domain).or_default();
        d.coding_total += 1;
        if passed {
            d.coding_passed += 1;
        }
    }

    let mut domains: Vec<DomainMastery> = dom_map
        .into_iter()
        .map(|(domain_tag, d)| {
            let avg_stab = if d.total > 0 { d.stab_sum / d.total as f64 } else { 0.0 };
            let avg_ret = if d.total > 0 { d.ret_sum / d.total as f64 } else { 0.0 };
            let card_pct = if d.total > 0 { d.score_sum / d.total as f64 * 100.0 } else { 0.0 };
            let code_pct = if d.coding_total > 0 {
                d.coding_passed as f64 / d.coding_total as f64 * 100.0
            } else {
                0.0
            };
            let mastery_pct = match (d.total > 0, d.coding_total > 0) {
                (true, true) => card_pct * 0.65 + code_pct * 0.35,
                (true, false) => card_pct,
                (false, true) => code_pct,
                (false, false) => 0.0,
            };
            DomainMastery {
                domain_tag,
                total_cards: d.total,
                mastered_cards: d.mastered,
                reviewing_cards: d.reviewing,
                new_cards: d.new_cards,
                leech_cards: d.leeches,
                avg_stability_days: avg_stab,
                avg_retrievability_pct: avg_ret,
                coding_tasks_total: d.coding_total,
                coding_tasks_passed: d.coding_passed,
                mastery_pct,
            }
        })
        .collect();
    domains.sort_by_key(|d| match d.domain_tag.as_str() {
        "cybersecurity" => 0,
        "stem" => 1,
        "language" => 2,
        _ => 3,
    });

    let mut sources: Vec<SourceMastery> = src_map
        .into_iter()
        .map(|(source_id, s)| SourceMastery {
            source_id,
            source_name: s.name,
            verifier_org: s.verifier,
            domain_tag: s.domain,
            license: s.license,
            total_cards: s.total,
            mastered_cards: s.mastered,
            due_cards: s.due,
            leech_cards: s.leeches,
            avg_stability_days: if s.total > 0 { s.stab_sum / s.total as f64 } else { 0.0 },
            mastery_pct: if s.total > 0 { s.score_sum / s.total as f64 * 100.0 } else { 0.0 },
        })
        .collect();
    sources.sort_by(|a, b| b.mastery_pct.partial_cmp(&a.mastery_pct).unwrap_or(std::cmp::Ordering::Equal));

    let overall_card_pct = if total_verified > 0 {
        total_score / total_verified as f64 * 100.0
    } else {
        0.0
    };
    let overall_code_pct = if coding_tasks_total > 0 {
        coding_tasks_passed as f64 / coding_tasks_total as f64 * 100.0
    } else {
        0.0
    };
    let overall_mastery_pct = match (total_verified > 0, coding_tasks_total > 0) {
        (true, true) => overall_card_pct * 0.65 + overall_code_pct * 0.35,
        (true, false) => overall_card_pct,
        (false, true) => overall_code_pct,
        (false, false) => 0.0,
    };

    Ok(MasteryReport {
        overall_mastery_pct,
        total_verified_cards: total_verified,
        mastered_cards: total_mastered,
        avg_stability_days: if total_verified > 0 {
            total_stab / total_verified as f64
        } else {
            0.0
        },
        coding_tasks_total,
        coding_tasks_passed,
        domains,
        sources,
    })
}

pub fn list_coding_tasks(
    conn: &Connection,
    domain_filter: Option<&str>,
    language_filter: Option<&str>,
) -> Result<Vec<crate::adapters::coding_curriculum::CodingTaskRecord>, String> {
    let mut sql = "
        SELECT
            ct.id, ct.asset_id, ct.slug, ct.title, ct.domain_tag, ct.language, ct.difficulty,
            ct.prompt_md, ct.starter_code, ct.test_harness, ct.reference_source, ct.license, ct.origin_url,
            (SELECT COUNT(*) FROM coding_attempts ca WHERE ca.task_id = ct.id) AS attempts_count,
            (SELECT COALESCE(SUM(CASE WHEN ca.passed = 1 THEN 1 ELSE 0 END), 0) FROM coding_attempts ca WHERE ca.task_id = ct.id) AS passed_count,
            COALESCE((SELECT ca.passed FROM coding_attempts ca WHERE ca.task_id = ct.id ORDER BY ca.attempted_at DESC, ca.id DESC LIMIT 1), 0) AS last_passed
        FROM coding_tasks ct
        WHERE 1=1
    "
    .to_string();
    let mut bind_values: Vec<rusqlite::types::Value> = Vec::new();
    if let Some(domain) = domain_filter {
        if !domain.trim().is_empty() && domain != "all" {
            bind_values.push(domain.trim().to_string().into());
            sql.push_str(&format!(" AND ct.domain_tag = ?{}", bind_values.len()));
        }
    }
    if let Some(lang) = language_filter {
        if !lang.trim().is_empty() && lang != "all" {
            bind_values.push(lang.trim().to_string().into());
            sql.push_str(&format!(" AND ct.language = ?{}", bind_values.len()));
        }
    }
    sql.push_str(" ORDER BY CASE ct.domain_tag WHEN 'cybersecurity' THEN 0 WHEN 'stem' THEN 1 ELSE 2 END, ct.id ASC");

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Failed to prepare list_coding_tasks: {e}"))?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(bind_values.iter()), |row| {
            Ok(crate::adapters::coding_curriculum::CodingTaskRecord {
                id: row.get(0)?,
                asset_id: row.get(1)?,
                slug: row.get(2)?,
                title: row.get(3)?,
                domain_tag: row.get(4)?,
                language: row.get(5)?,
                difficulty: row.get(6)?,
                prompt_md: row.get(7)?,
                starter_code: row.get(8)?,
                test_harness: row.get(9)?,
                reference_source: row.get(10)?,
                license: row.get(11)?,
                origin_url: row.get(12)?,
                attempts_count: row.get(13)?,
                passed_count: row.get(14)?,
                last_passed: row.get::<_, i64>(15)? != 0,
            })
        })
        .map_err(|e| format!("Failed to query coding tasks: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect coding tasks: {e}"))?;
    Ok(rows)
}

pub fn get_coding_task(
    conn: &Connection,
    task_id: i64,
) -> Result<crate::adapters::coding_curriculum::CodingTaskRecord, String> {
    conn.query_row(
        "SELECT
            ct.id, ct.asset_id, ct.slug, ct.title, ct.domain_tag, ct.language, ct.difficulty,
            ct.prompt_md, ct.starter_code, ct.test_harness, ct.reference_source, ct.license, ct.origin_url,
            (SELECT COUNT(*) FROM coding_attempts ca WHERE ca.task_id = ct.id),
            (SELECT COALESCE(SUM(CASE WHEN ca.passed = 1 THEN 1 ELSE 0 END), 0) FROM coding_attempts ca WHERE ca.task_id = ct.id),
            COALESCE((SELECT ca.passed FROM coding_attempts ca WHERE ca.task_id = ct.id ORDER BY ca.attempted_at DESC, ca.id DESC LIMIT 1), 0)
         FROM coding_tasks ct
         WHERE ct.id = ?1",
        params![task_id],
        |row| {
            Ok(crate::adapters::coding_curriculum::CodingTaskRecord {
                id: row.get(0)?,
                asset_id: row.get(1)?,
                slug: row.get(2)?,
                title: row.get(3)?,
                domain_tag: row.get(4)?,
                language: row.get(5)?,
                difficulty: row.get(6)?,
                prompt_md: row.get(7)?,
                starter_code: row.get(8)?,
                test_harness: row.get(9)?,
                reference_source: row.get(10)?,
                license: row.get(11)?,
                origin_url: row.get(12)?,
                attempts_count: row.get(13)?,
                passed_count: row.get(14)?,
                last_passed: row.get::<_, i64>(15)? != 0,
            })
        },
    )
    .map_err(|e| format!("Coding task {task_id} not found: {e}"))
}

#[allow(clippy::too_many_arguments)]
pub fn record_coding_attempt(
    conn: &Connection,
    task_id: i64,
    passed: bool,
    duration_ms: u64,
    exit_code: Option<i32>,
    timed_out: bool,
    submitted_code: &str,
    now: DateTime<Utc>,
) -> Result<(), String> {
    conn.execute(
        "INSERT INTO coding_attempts (task_id, passed, duration_ms, exit_code, timed_out, submitted_code, attempted_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            task_id,
            if passed { 1 } else { 0 },
            duration_ms as i64,
            exit_code,
            if timed_out { 1 } else { 0 },
            submitted_code,
            now.to_rfc3339()
        ],
    )
    .map_err(|e| format!("Failed to record coding attempt: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn migration_is_idempotent_and_seeds_tier1_sources() {
        let conn = open_in_memory().unwrap();
        migrate(&conn).unwrap();
        seed_default_sources(&conn).unwrap();
        ensure_builtin_sources(&conn).unwrap();
        let sources = list_sources(&conn).unwrap();
        assert!(sources.len() >= 7);
        assert!(sources.iter().any(|s| s.slug == "nist-csf"));
        assert!(sources.iter().any(|s| s.slug == "owasp"));
        assert!(sources.iter().any(|s| s.slug == "mitre-attack"));
        assert!(sources.iter().any(|s| s.slug == "rust-book"));
        assert!(sources.iter().any(|s| s.slug == "open-textbook-library"));
        assert!(sources.iter().any(|s| s.slug == "exercism"));
        assert!(sources.iter().any(|s| s.slug == "kolibri"));
        assert!(sources.iter().any(|s| s.slug == "openlearn-imscc"));
    }

    #[test]
    fn mastery_report_reflects_fsrs_stability_and_coding_passes() {
        let conn = open_in_memory().unwrap();
        let t0 = Utc::now();
        let empty = get_mastery_report(&conn, t0).unwrap();
        assert_eq!(empty.total_verified_cards, 0);
        assert_eq!(empty.overall_mastery_pct, 0.0);

        seed_cybersec_starter(&conn, None, t0).unwrap();
        crate::adapters::coding_curriculum::seed_verified_coding_labs(&conn).unwrap();
        let queue = get_due_queue(&conn, t0, None, None, 20, 100, 0.9, 5).unwrap();
        submit_review(&conn, queue[0].id, 4, Some(1500), t0, 0.9, 5).unwrap();

        let tasks = list_coding_tasks(&conn, Some("cybersecurity"), None).unwrap();
        record_coding_attempt(&conn, tasks[0].id, true, 80, Some(0), false, "ok", t0).unwrap();

        let report = get_mastery_report(&conn, t0).unwrap();
        assert_eq!(report.total_verified_cards, 3);
        assert_eq!(report.coding_tasks_total, 8);
        assert_eq!(report.coding_tasks_passed, 1);
        assert!(report.overall_mastery_pct > 0.0);
        assert!(report.domains.iter().any(|d| d.domain_tag == "cybersecurity"));
    }

    #[test]
    fn migration_v2_records_coding_attempts() {
        let conn = open_in_memory().unwrap();
        crate::adapters::coding_curriculum::seed_verified_coding_labs(&conn).unwrap();
        let tasks = list_coding_tasks(&conn, None, None).unwrap();
        let tid = tasks[0].id;
        record_coding_attempt(&conn, tid, false, 120, Some(1), false, "pass", Utc::now()).unwrap();
        record_coding_attempt(&conn, tid, true, 95, Some(0), false, "ok", Utc::now()).unwrap();
        let updated = get_coding_task(&conn, tid).unwrap();
        assert_eq!(updated.attempts_count, 2);
        assert_eq!(updated.passed_count, 1);
        assert!(updated.last_passed);
    }

    #[test]
    fn provenance_validation_rejects_empty_quote() {
        let conn = open_in_memory().unwrap();
        let sources = list_sources(&conn).unwrap();
        let col_id = create_collection(
            &conn,
            CreateCollectionInput {
                source_id: sources[0].id,
                title: "NIST SP 800-53".into(),
                external_id: None,
                version_label: Some("Rev. 5".into()),
                local_root_path: None,
            },
        )
        .unwrap();
        let asset_id = create_asset(
            &conn,
            CreateAssetInput {
                collection_id: col_id,
                title: "AC-2 Account Management".into(),
                asset_type: "markdown".into(),
                rel_path: "nist/ac-2.md".into(),
                checksum_sha256: None,
                meta_json: None,
                index_body: Some("Define and document the types of accounts allowed.".into()),
                index_locator: Some(r#"{"section":"AC-2"}"#.into()),
            },
        )
        .unwrap();

        let err = create_learning_item(
            &conn,
            CreateItemInput {
                asset_id,
                item_type: "flashcard".into(),
                prompt: "What does AC-2 cover?".into(),
                answer: "Account Management".into(),
                locator_json: r#"{"section":"AC-2"}"#.into(),
                verbatim_quote: "   ".into(),
                origin: Some("human".into()),
                verify_status: Some("verified".into()),
            },
            Utc::now(),
        )
        .unwrap_err();
        assert!(err.contains("Verbatim quote"));
    }

    #[test]
    fn starter_deck_is_idempotent_and_fts_searchable() {
        let conn = open_in_memory().unwrap();
        let now = Utc::now();
        let first = seed_cybersec_starter(&conn, None, now).unwrap();
        let second = seed_cybersec_starter(&conn, None, now).unwrap();
        assert_eq!(first, 3);
        assert_eq!(second, 0);

        let hits = search_fts(&conn, "Govern", 10).unwrap();
        assert!(!hits.is_empty());
        assert!(hits[0].title.contains("NIST"));

        let detailed = list_assets_detailed(&conn, Some("cybersecurity"), None).unwrap();
        assert_eq!(detailed.len(), 3);
        let removed_rel = delete_asset(&conn, detailed[0].id).unwrap();
        assert!(removed_rel.starts_with("starter/cybersec/"));
        let remaining = list_assets_detailed(&conn, None, None).unwrap();
        assert_eq!(remaining.len(), 2);
    }

    #[test]
    fn review_flag_unflag_and_leech_flow() {
        let conn = open_in_memory().unwrap();
        let t0 = Utc::now();
        seed_cybersec_starter(&conn, None, t0).unwrap();

        let queue = get_due_queue(&conn, t0, None, None, 20, 100, 0.9, 5).unwrap();
        assert_eq!(queue.len(), 3);
        let target_id = queue[0].id;

        // First review Good, then 5 lapses across days -> leech triggered
        let r1 = submit_review(&conn, target_id, 3, Some(1800), t0, 0.9, 5).unwrap();
        assert_eq!(r1.reps, 1);
        assert!(!r1.is_leech);

        let mut t = t0;
        let mut is_leech = false;
        for _ in 0..5 {
            t += Duration::days(2);
            let res = submit_review(&conn, target_id, 1, Some(2200), t, 0.9, 5).unwrap();
            is_leech = res.is_leech;
        }
        assert!(is_leech);

        let leeches = list_items(&conn, Some("leech"), None, None, None, t, 0.9, 5).unwrap();
        assert_eq!(leeches.len(), 1);
        assert_eq!(leeches[0].id, target_id);

        // Flag removes item from due queue; unflag restores it
        flag_item(&conn, target_id, "Verify wording against latest PDF").unwrap();
        let q_flagged = get_due_queue(&conn, t + Duration::hours(1), None, None, 20, 100, 0.9, 5).unwrap();
        assert!(q_flagged.iter().all(|i| i.id != target_id));

        unflag_item(&conn, target_id).unwrap();
        let q_restored = get_due_queue(&conn, t + Duration::hours(1), None, None, 20, 100, 0.9, 5).unwrap();
        assert!(q_restored.iter().any(|i| i.id == target_id));
    }
}
