use crate::fsrs;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendedSource {
    pub kind: String, // "catalog" | "external"
    pub channel_id: Option<String>,
    pub url: Option<String>,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillAssetItem {
    pub asset_id: i64,
    pub title: String,
    pub source_name: String,
    pub collection_title: String,
    pub asset_type: String,
    pub completed: bool,
    pub is_manual: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillCodingItem {
    pub task_id: i64,
    pub slug: String,
    pub title: String,
    pub language: String,
    pub difficulty: String,
    pub passed: bool,
    pub attempts: i64,
    pub is_manual: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RubricItem {
    pub label: String,
    pub met: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillEvidenceRecord {
    pub id: i64,
    pub skill_id: i64,
    pub evidence_type: String,
    pub title: String,
    pub notes: String,
    pub artifact_ref: Option<String>,
    pub rubric: Vec<RubricItem>,
    pub passed: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleSkillStatus {
    pub id: i64,
    pub role_id: i64,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub target_level: i64,
    pub current_level: f64,
    pub weight_read: f64,
    pub weight_retain: f64,
    pub weight_prove: f64,
    pub read_score: f64,
    pub retain_score: f64,
    pub prove_score: f64,
    pub stage: String,
    pub coverage_status: String,
    pub is_rusty: bool,
    pub assets_total: i64,
    pub assets_completed: i64,
    pub read_target: i64,
    pub cards_total: i64,
    pub avg_stability_days: f64,
    pub avg_retrievability_pct: f64,
    pub coding_total: i64,
    pub coding_passed: i64,
    pub proofs_completed: i64,
    pub prove_target: i64,
    pub matched_assets: Vec<SkillAssetItem>,
    pub matched_coding: Vec<SkillCodingItem>,
    pub evidences: Vec<SkillEvidenceRecord>,
    pub recommended_sources: Vec<RecommendedSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleDetail {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub domain_tag: String,
    pub description: String,
    pub is_builtin: bool,
    pub readiness_pct: f64,
    pub skills_total: i64,
    pub skills_mastered: i64,
    pub skills_covered: i64,
    pub skills_gap: i64,
    pub skills: Vec<RoleSkillStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRoleInput {
    pub name: String,
    pub domain_tag: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRoleSkillInput {
    pub role_id: i64,
    pub name: String,
    pub description: String,
    pub target_level: Option<i64>,
    pub weight_read: Option<f64>,
    pub weight_retain: Option<f64>,
    pub weight_prove: Option<f64>,
    pub match_patterns: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddSkillEvidenceInput {
    pub skill_id: i64,
    pub evidence_type: String,
    pub title: String,
    pub notes: String,
    pub artifact_ref: Option<String>,
    pub rubric: Vec<RubricItem>,
}

fn slugify(raw: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in raw.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "custom".to_string()
    } else {
        out
    }
}

fn parse_dt(raw: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

fn rec_catalog(channel_id: &str, label: &str) -> RecommendedSource {
    RecommendedSource {
        kind: "catalog".into(),
        channel_id: Some(channel_id.into()),
        url: None,
        label: label.into(),
    }
}

fn rec_external(url: &str, label: &str) -> RecommendedSource {
    RecommendedSource {
        kind: "external".into(),
        channel_id: None,
        url: Some(url.into()),
        label: label.into(),
    }
}

struct BuiltinSkillSeed {
    slug: &'static str,
    name: &'static str,
    description: &'static str,
    patterns: &'static [&'static str],
    recs: Vec<RecommendedSource>,
}

pub fn ensure_builtin_roles(conn: &Connection) -> Result<(), String> {
    let now = Utc::now().to_rfc3339();
    let role_specs = vec![
        (
            "beginner-cybersec-engineer",
            "Beginner Cybersecurity Engineer (AppSec & Web)",
            "cybersecurity",
            "Balanced path covering web vulnerabilities, cryptography hygiene, defensive coding patches, verification, and honest foundational gaps (Networking & Linux CLI).",
            vec![
                BuiltinSkillSeed {
                    slug: "access-control-auth",
                    name: "Access Control & Authentication",
                    description: "Enforce least privilege, deny-by-default authorization, record ownership checks, and safe session/token verification.",
                    patterns: &[
                        "a01_", "a07_", "broken_access", "authorization", "authentication",
                        "access_control", "session_management", "api1_", "api2_", "api5_",
                        "owasp-constant-time-hmac",
                    ],
                    recs: vec![
                        rec_catalog("owasp-top10", "OWASP Top 10:2021"),
                        rec_catalog("owasp-cheatsheets", "OWASP Cheat Sheet Series"),
                        rec_external("https://portswigger.net/web-security/access-control", "PortSwigger: Access Control Labs"),
                    ],
                },
                BuiltinSkillSeed {
                    slug: "cryptography-data",
                    name: "Cryptography & Secret Hygiene",
                    description: "Protect data in transit and at rest, hash passwords with per-user salts and KDFs, avoid weak algorithms and hard-coded secrets.",
                    patterns: &[
                        "a02_", "cryptographic", "password_storage", "key_management",
                        "transport_layer", "owasp-password-hash-upgrade",
                    ],
                    recs: vec![
                        rec_catalog("owasp-top10", "OWASP Top 10:2021"),
                        rec_catalog("owasp-cheatsheets", "OWASP Cheat Sheet Series"),
                        rec_catalog("wb-cryptography", "Wikibooks: Cryptography"),
                        rec_external("https://cryptohack.org/", "CryptoHack Interactive Challenges"),
                    ],
                },
                BuiltinSkillSeed {
                    slug: "injection-input",
                    name: "Injection & Input Defense",
                    description: "Prevent SQL injection, XSS, and path traversal using parameterized queries, context-aware output escaping, and strict canonicalization.",
                    patterns: &[
                        "a03_", "injection", "cross_site_scripting", "xss", "sql_injection",
                        "input_validation", "path_traversal", "owasp-path-traversal-guard",
                        "owasp-sqli-login-patch", "owasp-xss-output-escape",
                    ],
                    recs: vec![
                        rec_catalog("owasp-top10", "OWASP Top 10:2021"),
                        rec_catalog("owasp-cheatsheets", "OWASP Cheat Sheet Series"),
                        rec_external("https://portswigger.net/web-security/sql-injection", "PortSwigger: SQLi Labs"),
                    ],
                },
                BuiltinSkillSeed {
                    slug: "web-arch-ssrf",
                    name: "Secure Architecture, API & SSRF",
                    description: "Apply threat modeling, secure defaults, API hardening, and outbound URL/IP allowlisting to block server-side request forgery.",
                    patterns: &[
                        "a04_", "a05_", "a10_", "insecure_design", "misconfiguration", "ssrf",
                        "server_side_request", "server-side_request", "api7_", "api8_",
                        "owasp-ssrf-ip-guard", "rust-safe-header-parser",
                    ],
                    recs: vec![
                        rec_catalog("owasp-top10", "OWASP Top 10:2021"),
                        rec_catalog("owasp-api-top10", "OWASP API Security Top 10 (2023)"),
                        rec_external("https://portswigger.net/web-security/ssrf", "PortSwigger: SSRF Labs"),
                    ],
                },
                BuiltinSkillSeed {
                    slug: "testing-monitoring",
                    name: "Verification, Logging & Supply Chain",
                    description: "Verify controls with ASVS/WSTG, manage dependency integrity, detect abuse with actionable security logging, and map attacker tactics.",
                    patterns: &[
                        "a00_", "a06_", "a08_", "a09_", "nist-csf", "mitre-attack",
                        "logging", "monitoring", "integrity", "vulnerable_and_outdated", "asvs", "wstg",
                    ],
                    recs: vec![
                        rec_catalog("owasp-asvs", "OWASP ASVS 5.0"),
                        rec_catalog("owasp-wstg", "OWASP Web Security Testing Guide"),
                    ],
                },
                BuiltinSkillSeed {
                    slug: "networking-linux-foundations",
                    name: "Networking, HTTP & Linux CLI",
                    description: "Understand TCP/IP, DNS, HTTP/TLS headers, cookies, CORS, and Linux command-line inspection. Download MIT Missing Semester and MDN HTTP Guides from Course Catalog to fill this gap offline.",
                    patterns: &[
                        "networking", "tcp_ip", "linux", "bash", "shell", "course-shell",
                        "command-line", "data-wrangling", "debugging", "http", "cors",
                        "cookie", "csp", "tls", "headers", "caching", "proxies",
                        "wireshark", "dns",
                    ],
                    recs: vec![
                        rec_catalog("mit-missing-semester", "MIT Missing Semester (Linux & CLI)"),
                        rec_catalog("mdn-http-guides", "MDN HTTP & TLS Guides"),
                        rec_catalog("wb-linux-guide", "Wikibooks: Linux Guide"),
                        rec_external("https://missing.csail.mit.edu/", "MIT — The Missing Semester of Your CS Education"),
                        rec_external("https://overthewire.org/wargames/bandit/", "OverTheWire — Bandit Linux Wargame"),
                        rec_external("https://developer.mozilla.org/en-US/docs/Web/HTTP", "MDN — HTTP & Security Headers"),
                    ],
                },
            ],
        ),
        (
            "rust-systems-foundations",
            "Rust Systems Foundations",
            "stem",
            "Build memory-safe systems intuition with ownership, expressive error handling, traits, and fearless concurrency.",
            vec![
                BuiltinSkillSeed {
                    slug: "ownership-borrowing",
                    name: "Ownership, Borrowing & Lifetimes",
                    description: "Reason about moves, mutable vs shared references, slices, and lifetime bounds without fighting the borrow checker.",
                    patterns: &["ch04", "ch10", "ownership", "borrowing", "lifetime", "rust-safe-header-parser"],
                    recs: vec![
                        rec_catalog("rust-book", "The Rust Programming Language"),
                    ],
                },
                BuiltinSkillSeed {
                    slug: "types-error-handling",
                    name: "Types, Traits & Error Handling",
                    description: "Model invariants with structs, enums, Option/Result, pattern matching, and clean trait abstractions.",
                    patterns: &["ch05", "ch06", "ch09", "enum", "error", "trait"],
                    recs: vec![
                        rec_catalog("rust-book", "The Rust Programming Language"),
                        rec_catalog("rust-by-example", "Rust by Example"),
                    ],
                },
                BuiltinSkillSeed {
                    slug: "concurrency-testing",
                    name: "Testing & Fearless Concurrency",
                    description: "Write reliable unit/integration tests and coordinate threads safely using message passing and Send/Sync.",
                    patterns: &["ch11", "ch16", "concurrency", "thread", "testing"],
                    recs: vec![
                        rec_catalog("rust-book", "The Rust Programming Language"),
                        rec_catalog("rust-by-example", "Rust by Example"),
                    ],
                },
            ],
        ),
    ];

    for (slug, name, domain_tag, desc, skills) in role_specs {
        conn.execute(
            "INSERT OR IGNORE INTO roles (slug, name, domain_tag, description, is_builtin, created_at)
             VALUES (?1, ?2, ?3, ?4, 1, ?5)",
            params![slug, name, domain_tag, desc, now],
        )
        .map_err(|e| format!("Failed to seed role '{slug}': {e}"))?;

        let role_id: i64 = conn
            .query_row("SELECT id FROM roles WHERE slug = ?1", params![slug], |r| {
                r.get(0)
            })
            .map_err(|e| format!("Failed to query role '{slug}': {e}"))?;

        for (idx, sk) in skills.iter().enumerate() {
            let pat_json = serde_json::to_string(sk.patterns).unwrap_or_else(|_| "[]".into());
            let rec_json = serde_json::to_string(&sk.recs).unwrap_or_else(|_| "[]".into());
            conn.execute(
                "INSERT OR IGNORE INTO role_skills
                 (role_id, slug, name, description, target_level, weight_read, weight_retain, weight_prove, match_patterns_json, recommended_sources_json, sort_order)
                 VALUES (?1, ?2, ?3, ?4, 10, 2.0, 3.0, 5.0, ?5, ?6, ?7)",
                params![role_id, sk.slug, sk.name, sk.description, pat_json, rec_json, idx as i64],
            )
            .map_err(|e| format!("Failed to seed skill '{}': {e}", sk.slug))?;

            if slug == "beginner-cybersec-engineer"
                && (sk.slug == "networking-linux-foundations" || sk.slug == "cryptography-data")
            {
                conn.execute(
                    "UPDATE role_skills SET description = ?1, match_patterns_json = ?2, recommended_sources_json = ?3
                     WHERE role_id = ?4 AND slug = ?5",
                    params![sk.description, pat_json, rec_json, role_id, sk.slug],
                )
                .map_err(|e| format!("Failed to refresh built-in skill seed '{}': {e}", sk.slug))?;
            }
        }
    }
    Ok(())
}

struct AssetSnapshot {
    id: i64,
    title: String,
    rel_path_lower: String,
    title_lower: String,
    source_name: String,
    collection_title: String,
    asset_type: String,
    completed: bool,
}

struct CodingSnapshot {
    id: i64,
    slug: String,
    slug_lower: String,
    title: String,
    title_lower: String,
    language: String,
    difficulty: String,
    attempts: i64,
    passed: bool,
}

struct CardSnapshot {
    asset_id: i64,
    last_reviewed_at: Option<String>,
    stability: f64,
    state: i64,
}

pub fn list_roles_detailed(conn: &Connection, now: DateTime<Utc>) -> Result<Vec<RoleDetail>, String> {
    let mut r_stmt = conn
        .prepare("SELECT id, slug, name, domain_tag, description, is_builtin FROM roles ORDER BY is_builtin DESC, id ASC")
        .map_err(|e| format!("Failed to prepare roles query: {e}"))?;
    let role_rows: Vec<(i64, String, String, String, String, bool)> = r_stmt
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get::<_, i64>(5)? != 0,
            ))
        })
        .map_err(|e| format!("Failed to query roles: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect roles: {e}"))?;

    let mut a_stmt = conn
        .prepare(
            "SELECT a.id, a.title, a.rel_path, s.name, c.title, a.asset_type, ap.completed_at IS NOT NULL
             FROM assets a
             JOIN collections c ON c.id = a.collection_id
             JOIN sources s ON s.id = c.source_id
             LEFT JOIN asset_progress ap ON ap.asset_id = a.id
             WHERE a.asset_type != 'coding_task'
             ORDER BY a.rel_path ASC, a.id ASC",
        )
        .map_err(|e| format!("Failed to prepare asset snapshot query: {e}"))?;
    let assets: Vec<AssetSnapshot> = a_stmt
        .query_map([], |row| {
            let title: String = row.get(1)?;
            let rel: String = row.get(2)?;
            Ok(AssetSnapshot {
                id: row.get(0)?,
                title_lower: title.to_lowercase(),
                title,
                rel_path_lower: rel.to_lowercase(),
                source_name: row.get(3)?,
                collection_title: row.get(4)?,
                asset_type: row.get(5)?,
                completed: row.get::<_, i64>(6)? != 0,
            })
        })
        .map_err(|e| format!("Failed to query asset snapshots: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect asset snapshots: {e}"))?;

    let mut ct_stmt = conn
        .prepare(
            "SELECT ct.id, ct.slug, ct.title, ct.language, ct.difficulty,
                    (SELECT COUNT(*) FROM coding_attempts ca WHERE ca.task_id = ct.id),
                    EXISTS(SELECT 1 FROM coding_attempts ca WHERE ca.task_id = ct.id AND ca.passed = 1)
             FROM coding_tasks ct
             ORDER BY ct.id ASC",
        )
        .map_err(|e| format!("Failed to prepare coding snapshots query: {e}"))?;
    let coding_tasks: Vec<CodingSnapshot> = ct_stmt
        .query_map([], |row| {
            let slug: String = row.get(1)?;
            let title: String = row.get(2)?;
            Ok(CodingSnapshot {
                id: row.get(0)?,
                slug_lower: slug.to_lowercase(),
                slug,
                title_lower: title.to_lowercase(),
                title,
                language: row.get(3)?,
                difficulty: row.get(4)?,
                attempts: row.get(5)?,
                passed: row.get::<_, i64>(6)? != 0,
            })
        })
        .map_err(|e| format!("Failed to query coding snapshots: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect coding snapshots: {e}"))?;

    let mut card_stmt = conn
        .prepare(
            "SELECT li.asset_id, fc.last_reviewed_at, fc.stability, fc.state
             FROM learning_items li
             JOIN fsrs_cards fc ON fc.item_id = li.id
             WHERE li.verify_status = 'verified'",
        )
        .map_err(|e| format!("Failed to prepare card snapshots query: {e}"))?;
    let cards_by_asset: BTreeMap<i64, Vec<CardSnapshot>> = {
        let rows: Vec<CardSnapshot> = card_stmt
            .query_map([], |row| {
                Ok(CardSnapshot {
                    asset_id: row.get(0)?,
                    last_reviewed_at: row.get(1)?,
                    stability: row.get(2)?,
                    state: row.get(3)?,
                })
            })
            .map_err(|e| format!("Failed to query card snapshots: {e}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("Failed to collect card snapshots: {e}"))?;
        let mut map: BTreeMap<i64, Vec<CardSnapshot>> = BTreeMap::new();
        for c in rows {
            map.entry(c.asset_id).or_default().push(c);
        }
        map
    };

    let mut link_stmt = conn
        .prepare("SELECT skill_id, link_type, target_id FROM skill_links")
        .map_err(|e| format!("Failed to prepare skill links query: {e}"))?;
    let mut manual_assets_by_skill: BTreeMap<i64, HashSet<i64>> = BTreeMap::new();
    let mut manual_coding_by_skill: BTreeMap<i64, HashSet<i64>> = BTreeMap::new();
    {
        let rows: Vec<(i64, String, i64)> = link_stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .map_err(|e| format!("Failed to query skill links: {e}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("Failed to collect skill links: {e}"))?;
        for (sid, lt, tid) in rows {
            if lt == "asset" {
                manual_assets_by_skill.entry(sid).or_default().insert(tid);
            } else if lt == "coding_task" {
                manual_coding_by_skill.entry(sid).or_default().insert(tid);
            }
        }
    }

    let mut ev_stmt = conn
        .prepare(
            "SELECT id, skill_id, evidence_type, title, notes, artifact_ref, rubric_json, passed, created_at
             FROM skill_evidences
             ORDER BY created_at DESC, id DESC",
        )
        .map_err(|e| format!("Failed to prepare evidences query: {e}"))?;
    let mut evidences_by_skill: BTreeMap<i64, Vec<SkillEvidenceRecord>> = BTreeMap::new();
    {
        let rows: Vec<SkillEvidenceRecord> = ev_stmt
            .query_map([], |row| {
                let r_json: String = row.get(6)?;
                let rubric: Vec<RubricItem> = serde_json::from_str(&r_json).unwrap_or_default();
                Ok(SkillEvidenceRecord {
                    id: row.get(0)?,
                    skill_id: row.get(1)?,
                    evidence_type: row.get(2)?,
                    title: row.get(3)?,
                    notes: row.get(4)?,
                    artifact_ref: row.get(5)?,
                    rubric,
                    passed: row.get::<_, i64>(7)? != 0,
                    created_at: row.get(8)?,
                })
            })
            .map_err(|e| format!("Failed to query evidences: {e}"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("Failed to collect evidences: {e}"))?;
        for ev in rows {
            evidences_by_skill.entry(ev.skill_id).or_default().push(ev);
        }
    }

    let mut sk_stmt = conn
        .prepare(
            "SELECT id, role_id, slug, name, description, target_level, weight_read, weight_retain, weight_prove,
                    match_patterns_json, recommended_sources_json
             FROM role_skills
             ORDER BY sort_order ASC, id ASC",
        )
        .map_err(|e| format!("Failed to prepare role_skills query: {e}"))?;
    struct RawSkill {
        id: i64,
        role_id: i64,
        slug: String,
        name: String,
        description: String,
        target_level: i64,
        weight_read: f64,
        weight_retain: f64,
        weight_prove: f64,
        patterns: Vec<String>,
        recs: Vec<RecommendedSource>,
    }
    let raw_skills: Vec<RawSkill> = sk_stmt
        .query_map([], |row| {
            let pat_json: String = row.get(9)?;
            let rec_json: String = row.get(10)?;
            let patterns: Vec<String> = serde_json::from_str::<Vec<String>>(&pat_json)
                .unwrap_or_default()
                .into_iter()
                .map(|p| p.trim().to_lowercase())
                .filter(|p| !p.is_empty())
                .collect();
            let recs: Vec<RecommendedSource> = serde_json::from_str(&rec_json).unwrap_or_default();
            Ok(RawSkill {
                id: row.get(0)?,
                role_id: row.get(1)?,
                slug: row.get(2)?,
                name: row.get(3)?,
                description: row.get(4)?,
                target_level: row.get(5)?,
                weight_read: row.get(6)?,
                weight_retain: row.get(7)?,
                weight_prove: row.get(8)?,
                patterns,
                recs,
            })
        })
        .map_err(|e| format!("Failed to query role_skills: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect role_skills: {e}"))?;

    let mut skills_by_role: BTreeMap<i64, Vec<RoleSkillStatus>> = BTreeMap::new();
    for sk in raw_skills {
        let manual_assets = manual_assets_by_skill.get(&sk.id);
        let manual_coding = manual_coding_by_skill.get(&sk.id);

        let mut matched_assets = Vec::new();
        for a in &assets {
            let is_manual = manual_assets.map(|set| set.contains(&a.id)).unwrap_or(false);
            let is_auto = sk
                .patterns
                .iter()
                .any(|p| a.rel_path_lower.contains(p) || a.title_lower.contains(p));
            if is_manual || is_auto {
                matched_assets.push(SkillAssetItem {
                    asset_id: a.id,
                    title: a.title.clone(),
                    source_name: a.source_name.clone(),
                    collection_title: a.collection_title.clone(),
                    asset_type: a.asset_type.clone(),
                    completed: a.completed,
                    is_manual,
                });
            }
        }

        let mut matched_coding = Vec::new();
        for ct in &coding_tasks {
            let is_manual = manual_coding.map(|set| set.contains(&ct.id)).unwrap_or(false);
            let is_auto = sk
                .patterns
                .iter()
                .any(|p| ct.slug_lower.contains(p) || ct.title_lower.contains(p));
            if is_manual || is_auto {
                matched_coding.push(SkillCodingItem {
                    task_id: ct.id,
                    slug: ct.slug.clone(),
                    title: ct.title.clone(),
                    language: ct.language.clone(),
                    difficulty: ct.difficulty.clone(),
                    passed: ct.passed,
                    attempts: ct.attempts,
                    is_manual,
                });
            }
        }

        let evidences = evidences_by_skill.remove(&sk.id).unwrap_or_default();
        let assets_total = matched_assets.len() as i64;
        let assets_completed = matched_assets.iter().filter(|a| a.completed).count() as i64;
        let read_target = if assets_total == 0 {
            0
        } else {
            assets_total.min(3)
        };
        let read_score = if read_target == 0 || sk.weight_read <= 0.0 {
            0.0
        } else {
            sk.weight_read * (assets_completed as f64 / read_target as f64).clamp(0.0, 1.0)
        };

        let mut cards_total = 0i64;
        let mut reviewed_count = 0i64;
        let mut stab_sum = 0.0f64;
        let mut ret_sum = 0.0f64;
        let mut strength_sum = 0.0f64;
        for a in &matched_assets {
            if let Some(cs) = cards_by_asset.get(&a.asset_id) {
                for c in cs {
                    cards_total += 1;
                    stab_sum += c.stability;
                    if c.state != 0 {
                        reviewed_count += 1;
                        let elapsed_days = c
                            .last_reviewed_at
                            .as_deref()
                            .map(|raw| ((now - parse_dt(raw)).num_seconds() as f64 / 86_400.0).max(0.0))
                            .unwrap_or(0.0);
                        let r = fsrs::retrievability(elapsed_days, c.stability);
                        let maturity = (c.stability / 14.0).clamp(0.0, 1.0);
                        ret_sum += r * 100.0;
                        strength_sum += maturity * r;
                    }
                }
            }
        }
        let avg_stability_days = if cards_total > 0 {
            stab_sum / cards_total as f64
        } else {
            0.0
        };
        let avg_retrievability_pct = if reviewed_count > 0 {
            ret_sum / reviewed_count as f64
        } else {
            0.0
        };
        let is_rusty = reviewed_count > 0 && avg_retrievability_pct < 75.0;
        let retain_score = if sk.weight_retain <= 0.0 {
            0.0
        } else {
            sk.weight_retain * (strength_sum / 3.0).clamp(0.0, 1.0)
        };

        let coding_total = matched_coding.len() as i64;
        let coding_passed = matched_coding.iter().filter(|c| c.passed).count() as i64;
        let passed_evidences = evidences.iter().filter(|e| e.passed).count() as i64;
        let proofs_completed = coding_passed + passed_evidences;
        let prove_target = if sk.weight_prove <= 0.0 {
            0
        } else {
            2.max(coding_total.min(3))
        };
        let prove_score = if prove_target == 0 {
            0.0
        } else {
            sk.weight_prove * (proofs_completed as f64 / prove_target as f64).clamp(0.0, 1.0)
        };

        let weight_sum = (sk.weight_read + sk.weight_retain + sk.weight_prove).max(0.001);
        let current_level = ((read_score + retain_score + prove_score) / weight_sum
            * sk.target_level as f64)
            .clamp(0.0, sk.target_level as f64);

        let coverage_status = if matched_assets.is_empty()
            && matched_coding.is_empty()
            && evidences.is_empty()
        {
            "gap"
        } else if matched_assets.is_empty()
            || (sk.weight_prove > 0.0 && matched_coding.is_empty() && evidences.is_empty())
        {
            "partial"
        } else {
            "covered"
        };

        let stage = if coverage_status == "gap" {
            "gap"
        } else if current_level < 0.05 {
            "not_started"
        } else if retain_score < 0.05 && prove_score < 0.05 {
            "exposure"
        } else if sk.weight_prove > 0.0 && prove_score < 0.05 {
            "theory"
        } else if current_level >= sk.target_level as f64 * 0.85
            && (sk.weight_prove <= 0.0 || proofs_completed > 0)
        {
            "mastered"
        } else {
            "practicing"
        };

        skills_by_role
            .entry(sk.role_id)
            .or_default()
            .push(RoleSkillStatus {
                id: sk.id,
                role_id: sk.role_id,
                slug: sk.slug,
                name: sk.name,
                description: sk.description,
                target_level: sk.target_level,
                current_level,
                weight_read: sk.weight_read,
                weight_retain: sk.weight_retain,
                weight_prove: sk.weight_prove,
                read_score,
                retain_score,
                prove_score,
                stage: stage.into(),
                coverage_status: coverage_status.into(),
                is_rusty,
                assets_total,
                assets_completed,
                read_target,
                cards_total,
                avg_stability_days,
                avg_retrievability_pct,
                coding_total,
                coding_passed,
                proofs_completed,
                prove_target,
                matched_assets,
                matched_coding,
                evidences,
                recommended_sources: sk.recs,
            });
    }

    let mut out = Vec::with_capacity(role_rows.len());
    for (id, slug, name, domain_tag, description, is_builtin) in role_rows {
        let skills = skills_by_role.remove(&id).unwrap_or_default();
        let skills_total = skills.len() as i64;
        let skills_mastered = skills.iter().filter(|s| s.stage == "mastered").count() as i64;
        let skills_gap = skills.iter().filter(|s| s.coverage_status == "gap").count() as i64;
        let skills_covered = skills
            .iter()
            .filter(|s| s.coverage_status == "covered")
            .count() as i64;
        let readiness_pct = if skills.is_empty() {
            0.0
        } else {
            let sum_ratio: f64 = skills
                .iter()
                .map(|s| {
                    if s.target_level > 0 {
                        (s.current_level / s.target_level as f64).clamp(0.0, 1.0)
                    } else {
                        0.0
                    }
                })
                .sum();
            sum_ratio / skills.len() as f64 * 100.0
        };
        out.push(RoleDetail {
            id,
            slug,
            name,
            domain_tag,
            description,
            is_builtin,
            readiness_pct,
            skills_total,
            skills_mastered,
            skills_covered,
            skills_gap,
            skills,
        });
    }
    Ok(out)
}

pub fn create_role(conn: &Connection, input: CreateRoleInput) -> Result<i64, String> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("Role name is required.".into());
    }
    let raw_domain = input.domain_tag.trim();
    let domain: String = if raw_domain.is_empty() {
        "other".into()
    } else {
        raw_domain.chars().take(40).collect()
    };
    let base_slug = slugify(name);
    let mut slug = base_slug.clone();
    let mut n = 2;
    while conn
        .query_row("SELECT 1 FROM roles WHERE slug = ?1", params![slug], |r| {
            r.get::<_, i64>(0)
        })
        .optional()
        .map_err(|e| format!("Failed to check role slug: {e}"))?
        .is_some()
    {
        slug = format!("{base_slug}-{n}");
        n += 1;
    }

    conn.execute(
        "INSERT INTO roles (slug, name, domain_tag, description, is_builtin, created_at)
         VALUES (?1, ?2, ?3, ?4, 0, ?5)",
        params![slug, name, domain, input.description.trim(), Utc::now().to_rfc3339()],
    )
    .map_err(|e| format!("Failed to create role: {e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn delete_role(conn: &Connection, role_id: i64) -> Result<(), String> {
    let is_builtin: Option<i64> = conn
        .query_row(
            "SELECT is_builtin FROM roles WHERE id = ?1",
            params![role_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| format!("Failed to lookup role: {e}"))?;
    match is_builtin {
        None => Err("Role not found.".into()),
        Some(1) => Err("Built-in starter roles cannot be deleted.".into()),
        Some(_) => {
            conn.execute("DELETE FROM roles WHERE id = ?1", params![role_id])
                .map_err(|e| format!("Failed to delete role: {e}"))?;
            Ok(())
        }
    }
}

pub fn create_role_skill(conn: &Connection, input: CreateRoleSkillInput) -> Result<i64, String> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("Skill name is required.".into());
    }
    let target_level = input.target_level.unwrap_or(10).clamp(1, 20);
    let wr = input.weight_read.unwrap_or(2.0).max(0.0);
    let wret = input.weight_retain.unwrap_or(3.0).max(0.0);
    let wp = input.weight_prove.unwrap_or(5.0).max(0.0);
    if wr + wret + wp <= 0.0 {
        return Err("At least one gate weight (Read, Retain, or Prove) must be greater than 0.".into());
    }

    let base_slug = slugify(name);
    let mut slug = base_slug.clone();
    let mut n = 2;
    while conn
        .query_row(
            "SELECT 1 FROM role_skills WHERE role_id = ?1 AND slug = ?2",
            params![input.role_id, slug],
            |r| r.get::<_, i64>(0),
        )
        .optional()
        .map_err(|e| format!("Failed to check skill slug: {e}"))?
        .is_some()
    {
        slug = format!("{base_slug}-{n}");
        n += 1;
    }

    let next_order: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM role_skills WHERE role_id = ?1",
            params![input.role_id],
            |r| r.get(0),
        )
        .map_err(|e| format!("Failed to query skill sort order: {e}"))?;

    let patterns: Vec<String> = input
        .match_patterns
        .unwrap_or_default()
        .into_iter()
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();
    let pat_json = serde_json::to_string(&patterns).unwrap_or_else(|_| "[]".into());

    conn.execute(
        "INSERT INTO role_skills
         (role_id, slug, name, description, target_level, weight_read, weight_retain, weight_prove, match_patterns_json, recommended_sources_json, sort_order)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, '[]', ?10)",
        params![
            input.role_id,
            slug,
            name,
            input.description.trim(),
            target_level,
            wr,
            wret,
            wp,
            pat_json,
            next_order
        ],
    )
    .map_err(|e| format!("Failed to create skill: {e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn delete_role_skill(conn: &Connection, skill_id: i64) -> Result<(), String> {
    let deleted = conn
        .execute("DELETE FROM role_skills WHERE id = ?1", params![skill_id])
        .map_err(|e| format!("Failed to delete skill: {e}"))?;
    if deleted == 0 {
        return Err("Skill not found.".into());
    }
    Ok(())
}

pub fn link_skill_target(
    conn: &Connection,
    skill_id: i64,
    link_type: &str,
    target_id: i64,
) -> Result<(), String> {
    if !matches!(link_type, "asset" | "coding_task") {
        return Err("link_type must be 'asset' or 'coding_task'.".into());
    }
    conn.execute(
        "INSERT OR IGNORE INTO skill_links (skill_id, link_type, target_id) VALUES (?1, ?2, ?3)",
        params![skill_id, link_type, target_id],
    )
    .map_err(|e| format!("Failed to link target to skill: {e}"))?;
    Ok(())
}

pub fn unlink_skill_target(
    conn: &Connection,
    skill_id: i64,
    link_type: &str,
    target_id: i64,
) -> Result<(), String> {
    conn.execute(
        "DELETE FROM skill_links WHERE skill_id = ?1 AND link_type = ?2 AND target_id = ?3",
        params![skill_id, link_type, target_id],
    )
    .map_err(|e| format!("Failed to unlink target from skill: {e}"))?;
    Ok(())
}

pub fn add_skill_evidence(conn: &Connection, input: AddSkillEvidenceInput) -> Result<i64, String> {
    let et = input.evidence_type.trim();
    if !matches!(et, "rubric_artifact" | "external_proof") {
        return Err("evidence_type must be 'rubric_artifact' or 'external_proof'.".into());
    }
    let title = input.title.trim();
    if title.is_empty() {
        return Err("Proof title is required.".into());
    }
    let notes = input.notes.trim();
    if notes.chars().count() < 20 {
        return Err(
            "Add at least 20 characters of concrete notes/findings so this proof is meaningful."
                .into(),
        );
    }
    let clean_rubric: Vec<RubricItem> = input
        .rubric
        .into_iter()
        .map(|r| RubricItem {
            label: r.label.trim().to_string(),
            met: r.met,
        })
        .filter(|r| !r.label.is_empty())
        .collect();

    let passed = if et == "rubric_artifact" {
        if clean_rubric.is_empty() {
            return Err("Include at least one rubric criterion for an artifact proof.".into());
        }
        clean_rubric.iter().all(|r| r.met)
    } else {
        true
    };

    let artifact_ref = input
        .artifact_ref
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let rubric_json = serde_json::to_string(&clean_rubric).unwrap_or_else(|_| "[]".into());

    conn.execute(
        "INSERT INTO skill_evidences (skill_id, evidence_type, title, notes, artifact_ref, rubric_json, passed, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            input.skill_id,
            et,
            title,
            notes,
            artifact_ref,
            rubric_json,
            if passed { 1 } else { 0 },
            Utc::now().to_rfc3339()
        ],
    )
    .map_err(|e| format!("Failed to save skill proof: {e}"))?;
    Ok(conn.last_insert_rowid())
}

pub fn delete_skill_evidence(conn: &Connection, evidence_id: i64) -> Result<(), String> {
    conn.execute("DELETE FROM skill_evidences WHERE id = ?1", params![evidence_id])
        .map_err(|e| format!("Failed to delete skill proof: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, CreateAssetInput, CreateCollectionInput, CreateItemInput};
    use chrono::Duration;

    #[test]
    fn builtin_roles_seed_idempotently_and_show_honest_coverage_gap() {
        let conn = db::open_in_memory().unwrap();
        ensure_builtin_roles(&conn).unwrap();
        let roles = list_roles_detailed(&conn, Utc::now()).unwrap();
        assert_eq!(roles.len(), 2);

        let cyber = roles.iter().find(|r| r.slug == "beginner-cybersec-engineer").unwrap();
        assert_eq!(cyber.skills.len(), 6);
        let net = cyber.skills.iter().find(|s| s.slug == "networking-linux-foundations").unwrap();
        assert_eq!(net.coverage_status, "gap");
        assert_eq!(net.stage, "gap");

        let rust = roles.iter().find(|r| r.slug == "rust-systems-foundations").unwrap();
        assert_eq!(rust.skills.len(), 3);
    }

    #[test]
    fn gated_mastery_enforces_read_and_theory_caps() {
        let conn = db::open_in_memory().unwrap();
        let now = Utc::now();
        let owasp_sid = db::get_source_id_by_slug(&conn, "owasp").unwrap();
        let col_id = db::get_or_create_collection(&conn, owasp_sid, "OWASP Top 10:2021", None).unwrap();
        let asset_id = db::create_asset(
            &conn,
            CreateAssetInput {
                collection_id: col_id,
                title: "A03:2021 Injection".into(),
                asset_type: "markdown".into(),
                rel_path: "media/owasp/A03_2021-Injection.md".into(),
                checksum_sha256: None,
                meta_json: None,
                index_body: Some("Use parameterized queries to prevent SQL injection.".into()),
                index_locator: Some(r#"{"section":"How to Prevent"}"#.into()),
            },
        )
        .unwrap();
        crate::adapters::coding_curriculum::seed_verified_coding_labs(&conn).unwrap();

        // Gate 1: Read only -> hard capped at 2.0 / 10 (exposure)
        db::set_asset_completed(&conn, asset_id, true, now).unwrap();
        let r1 = list_roles_detailed(&conn, now).unwrap();
        let inj1 = r1
            .iter()
            .find(|r| r.slug == "beginner-cybersec-engineer")
            .unwrap()
            .skills
            .iter()
            .find(|s| s.slug == "injection-input")
            .unwrap()
            .clone();
        assert!((inj1.current_level - 2.0).abs() < 0.01);
        assert_eq!(inj1.stage, "exposure");

        // Gate 2: Add strong FSRS cards without passing any labs -> capped <= 5.0 (theory)
        for i in 0..3 {
            let iid = db::create_learning_item(
                &conn,
                CreateItemInput {
                    asset_id,
                    item_type: "flashcard".into(),
                    prompt: format!("Injection check {i}?"),
                    answer: "Use parameterized queries.".into(),
                    locator_json: "{}".into(),
                    verbatim_quote: "Use parameterized queries to prevent SQL injection.".into(),
                    origin: Some("human".into()),
                    verify_status: Some("verified".into()),
                },
                now,
            )
            .unwrap();
            conn.execute(
                "UPDATE fsrs_cards SET state = 2, stability = 30.0, reps = 5, last_reviewed_at = ?1 WHERE item_id = ?2",
                params![(now - Duration::hours(2)).to_rfc3339(), iid],
            )
            .unwrap();
        }
        let r2 = list_roles_detailed(&conn, now).unwrap();
        let inj2 = r2
            .iter()
            .find(|r| r.slug == "beginner-cybersec-engineer")
            .unwrap()
            .skills
            .iter()
            .find(|s| s.slug == "injection-input")
            .unwrap()
            .clone();
        assert!(inj2.current_level <= 5.01 && inj2.current_level > 4.5);
        assert_eq!(inj2.stage, "theory");

        // Gate 3: Pass 3 matching labs -> unlocks mastered (> 8.5 / 10)
        let tasks = db::list_coding_tasks(&conn, Some("cybersecurity"), None).unwrap();
        for slug in [
            "owasp-path-traversal-guard",
            "owasp-sqli-login-patch",
            "owasp-xss-output-escape",
        ] {
            let t = tasks.iter().find(|t| t.slug == slug).unwrap();
            db::record_coding_attempt(&conn, t.id, true, 50, Some(0), false, "patched", now).unwrap();
        }
        let r3 = list_roles_detailed(&conn, now).unwrap();
        let inj3 = r3
            .iter()
            .find(|r| r.slug == "beginner-cybersec-engineer")
            .unwrap()
            .skills
            .iter()
            .find(|s| s.slug == "injection-input")
            .unwrap()
            .clone();
        assert!(inj3.current_level >= 9.5);
        assert_eq!(inj3.stage, "mastered");
    }

    #[test]
    fn custom_non_tech_role_scales_to_elementary_math_teacher() {
        let conn = db::open_in_memory().unwrap();
        let now = Utc::now();
        let role_id = create_role(
            &conn,
            CreateRoleInput {
                name: "Guru Matematika SD".into(),
                domain_tag: "Education".into(),
                description: "Mengajar konsep pecahan, geometri dasar, dan pemecahan masalah SD.".into(),
            },
        )
        .unwrap();
        let skill_id = create_role_skill(
            &conn,
            CreateRoleSkillInput {
                role_id,
                name: "Konsep Pecahan & Desimal".into(),
                description: "Menjelaskan pecahan senilai secara visual dan menangani miskonsepsi murid.".into(),
                target_level: Some(10),
                weight_read: Some(2.0),
                weight_retain: Some(3.0),
                weight_prove: Some(5.0),
                match_patterns: None,
            },
        )
        .unwrap();

        let src_id = db::get_source_id_by_slug(&conn, "openstax").unwrap();
        let col_id = db::create_collection(
            &conn,
            CreateCollectionInput {
                source_id: src_id,
                title: "Modul Pecahan SD".into(),
                external_id: None,
                version_label: None,
                local_root_path: None,
            },
        )
        .unwrap();
        let asset_id = db::create_asset(
            &conn,
            CreateAssetInput {
                collection_id: col_id,
                title: "Pecahan Senilai".into(),
                asset_type: "pdf".into(),
                rel_path: "math/pecahan.pdf".into(),
                checksum_sha256: None,
                meta_json: None,
                index_body: None,
                index_locator: None,
            },
        )
        .unwrap();
        link_skill_target(&conn, skill_id, "asset", asset_id).unwrap();
        db::set_asset_completed(&conn, asset_id, true, now).unwrap();

        // Reject trivial proof notes
        let bad = add_skill_evidence(
            &conn,
            AddSkillEvidenceInput {
                skill_id,
                evidence_type: "rubric_artifact".into(),
                title: "RPP".into(),
                notes: "done".into(),
                artifact_ref: None,
                rubric: vec![RubricItem { label: "Jelas".into(), met: true }],
            },
        );
        assert!(bad.is_err());

        // Accept real rubric artifact
        add_skill_evidence(
            &conn,
            AddSkillEvidenceInput {
                skill_id,
                evidence_type: "rubric_artifact".into(),
                title: "RPP Visual Pecahan Kelas 4".into(),
                notes: "Menggunakan lipatan kertas 1/2 = 2/4 = 4/8 dan latihan miskonsepsi penyebut.".into(),
                artifact_ref: Some("docs/rpp-pecahan.md".into()),
                rubric: vec![
                    RubricItem { label: "Contoh konkret sesuai usia SD".into(), met: true },
                    RubricItem { label: "Menangani miskonsepsi umum murid".into(), met: true },
                ],
            },
        )
        .unwrap();

        let roles = list_roles_detailed(&conn, now).unwrap();
        let math = roles.iter().find(|r| r.id == role_id).unwrap();
        assert_eq!(math.domain_tag, "Education");
        let sk = math.skills.iter().find(|s| s.id == skill_id).unwrap();
        assert_eq!(sk.coverage_status, "covered");
        assert!(sk.current_level >= 4.4);
        assert_eq!(sk.evidences.len(), 1);
    }
}
