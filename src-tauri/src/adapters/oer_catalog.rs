use serde::{Deserialize, Serialize};
use std::time::Duration;

const MAX_DOWNLOAD_BYTES: usize = 50 * 1024 * 1024;
const USER_AGENT: &str = "HardcorezLearn/0.5.0 (Personal Offline Study Desk)";

const ALLOWED_URL_PREFIXES: &[&str] = &[
    "https://api.github.com/repos/OWASP/CheatSheetSeries/",
    "https://raw.githubusercontent.com/OWASP/CheatSheetSeries/",
    "https://api.github.com/repos/OWASP/Top10/",
    "https://raw.githubusercontent.com/OWASP/Top10/",
    "https://api.github.com/repos/OWASP/API-Security/",
    "https://raw.githubusercontent.com/OWASP/API-Security/",
    "https://api.github.com/repos/OWASP/ASVS/",
    "https://raw.githubusercontent.com/OWASP/ASVS/",
    "https://api.github.com/repos/OWASP/wstg/",
    "https://raw.githubusercontent.com/OWASP/wstg/",
    "https://api.github.com/repos/OWASP/mastg/",
    "https://raw.githubusercontent.com/OWASP/mastg/",
    "https://api.github.com/repos/missing-semester/missing-semester/",
    "https://raw.githubusercontent.com/missing-semester/missing-semester/",
    "https://api.github.com/repos/mdn/content/",
    "https://raw.githubusercontent.com/mdn/content/",
    "https://api.github.com/repos/trekhleb/javascript-algorithms/",
    "https://raw.githubusercontent.com/trekhleb/javascript-algorithms/",
    "https://api.github.com/repos/rust-lang/book/",
    "https://raw.githubusercontent.com/rust-lang/book/",
    "https://api.github.com/repos/rust-lang/rust-by-example/",
    "https://raw.githubusercontent.com/rust-lang/rust-by-example/",
    "https://raw.githubusercontent.com/mitre-attack/attack-stix-data/",
    "https://open.umn.edu/opentextbooks/",
    "https://nvlpubs.nist.gov/",
    "https://csrc.nist.gov/",
];

struct ChannelSpec {
    id: &'static str,
    title: &'static str,
    source_slug: &'static str,
    collection_title: &'static str,
    verifier_org: &'static str,
    license: &'static str,
    domain_tag: &'static str,
    description: &'static str,
    approx_chapters: &'static str,
    owner: &'static str,
    repo: &'static str,
    branch: &'static str,
    path_prefix: &'static str,
    use_subtree: bool,
    kind: &'static str,
}

const CHANNELS: &[ChannelSpec] = &[
    ChannelSpec {
        id: "owasp-top10",
        title: "OWASP Top 10:2021",
        source_slug: "owasp",
        collection_title: "OWASP Top 10:2021",
        verifier_org: "OWASP Foundation",
        license: "CC BY-SA 4.0",
        domain_tag: "cybersecurity",
        description: "Standard awareness document covering the ten most critical web application security risks (A01–A10).",
        approx_chapters: "~14 chapters",
        owner: "OWASP",
        repo: "Top10",
        branch: "master",
        path_prefix: "2021/docs/en/",
        use_subtree: false,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "owasp-top10-id",
        title: "OWASP Top 10:2021 (Bahasa Indonesia)",
        source_slug: "owasp",
        collection_title: "OWASP Top 10:2021 (ID)",
        verifier_org: "OWASP Foundation",
        license: "CC BY-SA 4.0",
        domain_tag: "cybersecurity",
        description: "Official Indonesian translation of OWASP Top 10:2021 web application security risks (A01–A10).",
        approx_chapters: "~17 chapters",
        owner: "OWASP",
        repo: "Top10",
        branch: "master",
        path_prefix: "2021/docs/id/",
        use_subtree: false,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "owasp-api-top10",
        title: "OWASP API Security Top 10 (2023)",
        source_slug: "owasp",
        collection_title: "OWASP API Security Top 10 (2023)",
        verifier_org: "OWASP Foundation",
        license: "CC BY-SA 4.0",
        domain_tag: "cybersecurity",
        description: "Top 10 API-specific risks including BOLA, broken authentication, SSRF, and unsafe API consumption.",
        approx_chapters: "~16 chapters",
        owner: "OWASP",
        repo: "API-Security",
        branch: "master",
        path_prefix: "editions/2023/en/",
        use_subtree: false,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "owasp-asvs",
        title: "OWASP ASVS 5.0",
        source_slug: "owasp",
        collection_title: "OWASP ASVS 5.0",
        verifier_org: "OWASP Foundation",
        license: "CC BY-SA 4.0",
        domain_tag: "cybersecurity",
        description: "Application Security Verification Standard — architectural, authentication, crypto, and session requirements.",
        approx_chapters: "~26 chapters",
        owner: "OWASP",
        repo: "ASVS",
        branch: "master",
        path_prefix: "5.0/en/",
        use_subtree: false,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "owasp-cheatsheets",
        title: "OWASP Cheat Sheet Series",
        source_slug: "owasp",
        collection_title: "OWASP Cheat Sheet Series",
        verifier_org: "OWASP Foundation",
        license: "CC BY-SA 4.0",
        domain_tag: "cybersecurity",
        description: "Concise, actionable application security guides (Access Control, SQLi, XSS, Auth, Session, CSRF, Docker, K8s).",
        approx_chapters: "~110 guides",
        owner: "OWASP",
        repo: "CheatSheetSeries",
        branch: "master",
        path_prefix: "cheatsheets/",
        use_subtree: false,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "owasp-wstg",
        title: "OWASP Web Security Testing Guide",
        source_slug: "owasp",
        collection_title: "OWASP WSTG",
        verifier_org: "OWASP Foundation",
        license: "CC BY-SA 4.0",
        domain_tag: "cybersecurity",
        description: "Comprehensive penetration testing methodology for web apps: recon, auth, authz, injection, API, and logic testing.",
        approx_chapters: "~115 guides",
        owner: "OWASP",
        repo: "wstg",
        branch: "master",
        path_prefix: "document/4-Web_Application_Security_Testing/",
        use_subtree: false,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "owasp-mastg",
        title: "OWASP MASTG (Mobile Security)",
        source_slug: "owasp",
        collection_title: "OWASP MASTG",
        verifier_org: "OWASP Foundation",
        license: "CC BY-SA 4.0",
        domain_tag: "cybersecurity",
        description: "Mobile Application Security Testing Guide for Android & iOS: reverse engineering, storage, crypto, and network checks.",
        approx_chapters: "~37 guides",
        owner: "OWASP",
        repo: "mastg",
        branch: "master",
        path_prefix: "Document/",
        use_subtree: false,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "mit-missing-semester",
        title: "MIT Missing Semester (Linux & CLI)",
        source_slug: "mit-missing-semester",
        collection_title: "MIT Missing Semester",
        verifier_org: "MIT CSAIL",
        license: "CC BY-NC-SA 4.0",
        domain_tag: "cybersecurity",
        description: "Shell, command-line environment, data wrangling, Git, debugging, profiling, and security fundamentals from MIT.",
        approx_chapters: "~11 lectures",
        owner: "missing-semester",
        repo: "missing-semester",
        branch: "master",
        path_prefix: "_2020/",
        use_subtree: false,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "mdn-http-guides",
        title: "MDN Web Docs — HTTP & TLS Guides",
        source_slug: "mdn-web-docs",
        collection_title: "MDN HTTP Guides",
        verifier_org: "Mozilla / MDN Contributors",
        license: "CC BY-SA 2.5",
        domain_tag: "cybersecurity",
        description: "Foundational HTTP protocol guides: messages, cookies, CORS, CSP, caching, proxies, authentication, and connection security.",
        approx_chapters: "~48 guides",
        owner: "mdn",
        repo: "content",
        branch: "main",
        path_prefix: "files/en-us/web/http/guides/",
        use_subtree: true,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "mdn-web-security",
        title: "MDN Web Docs — Web Security",
        source_slug: "mdn-web-docs",
        collection_title: "MDN Web Security",
        verifier_org: "Mozilla / MDN Contributors",
        license: "CC BY-SA 2.5",
        domain_tag: "cybersecurity",
        description: "Practical browser & web defense guides: attacks, authentication, defenses, same-origin policy, and implementation checklists.",
        approx_chapters: "~46 guides",
        owner: "mdn",
        repo: "content",
        branch: "main",
        path_prefix: "files/en-us/web/security/",
        use_subtree: true,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "wb-cryptography",
        title: "Wikibooks: Cryptography",
        source_slug: "wikibooks",
        collection_title: "Wikibooks: Cryptography",
        verifier_org: "Wikimedia Foundation Contributors",
        license: "CC BY-SA 4.0",
        domain_tag: "cybersecurity",
        description: "Open textbook covering classical ciphers, AES, RSA, public-key crypto, hashing, and cryptographic protocols.",
        approx_chapters: "~35 chapters",
        owner: "en",
        repo: "Cryptography",
        branch: "",
        path_prefix: "",
        use_subtree: false,
        kind: "wikibooks",
    },
    ChannelSpec {
        id: "wb-linux-guide",
        title: "Wikibooks: Linux Guide",
        source_slug: "wikibooks",
        collection_title: "Wikibooks: Linux Guide",
        verifier_org: "Wikimedia Foundation Contributors",
        license: "CC BY-SA 4.0",
        domain_tag: "cybersecurity",
        description: "Practical Linux handbook covering commands, file systems, permissions, networking, and system administration.",
        approx_chapters: "~35 chapters",
        owner: "en",
        repo: "Linux Guide",
        branch: "",
        path_prefix: "",
        use_subtree: false,
        kind: "wikibooks",
    },
    ChannelSpec {
        id: "rust-book",
        title: "The Rust Programming Language",
        source_slug: "rust-book",
        collection_title: "The Rust Programming Language",
        verifier_org: "The Rust Project",
        license: "Apache-2.0 / MIT",
        domain_tag: "stem",
        description: "Official book chapters covering ownership, borrowing, error handling, concurrency, and memory safety.",
        approx_chapters: "~100 chapters",
        owner: "rust-lang",
        repo: "book",
        branch: "main",
        path_prefix: "src/",
        use_subtree: false,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "rust-by-example",
        title: "Rust by Example",
        source_slug: "rust-book",
        collection_title: "Rust by Example",
        verifier_org: "The Rust Project",
        license: "Apache-2.0 / MIT",
        domain_tag: "stem",
        description: "Hands-on runnable examples covering Rust syntax, types, traits, lifetimes, error handling, and stdlib.",
        approx_chapters: "~180 pages",
        owner: "rust-lang",
        repo: "rust-by-example",
        branch: "master",
        path_prefix: "src/",
        use_subtree: false,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "mdn-learn-web",
        title: "MDN Learn Web Development (HTML/CSS/JS)",
        source_slug: "mdn-web-docs",
        collection_title: "MDN Learn Web Dev",
        verifier_org: "Mozilla / MDN Contributors",
        license: "CC BY-SA 2.5",
        domain_tag: "stem",
        description: "Structured web fundamentals covering HTML structure, CSS layout, JavaScript core, accessibility, and forms.",
        approx_chapters: "~149 guides",
        owner: "mdn",
        repo: "content",
        branch: "main",
        path_prefix: "files/en-us/learn_web_development/core/",
        use_subtree: true,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "js-algorithms",
        title: "JavaScript Algorithms & Data Structures",
        source_slug: "js-algorithms",
        collection_title: "JS Algorithms & Data Structures",
        verifier_org: "Oleksii Trekhleb & Contributors",
        license: "MIT License",
        domain_tag: "stem",
        description: "Illustrated algorithm explanations covering sorting, search, graphs, trees, math, crypto, and dynamic programming.",
        approx_chapters: "~91 guides",
        owner: "trekhleb",
        repo: "javascript-algorithms",
        branch: "master",
        path_prefix: "src/algorithms/",
        use_subtree: true,
        kind: "github_tree",
    },
    ChannelSpec {
        id: "wb-python",
        title: "Wikibooks: Python Programming",
        source_slug: "wikibooks",
        collection_title: "Wikibooks: Python Programming",
        verifier_org: "Wikimedia Foundation Contributors",
        license: "CC BY-SA 4.0",
        domain_tag: "stem",
        description: "Beginner-to-intermediate Python textbook covering syntax, data structures, OOP, files, and modules.",
        approx_chapters: "~35 chapters",
        owner: "en",
        repo: "Python Programming",
        branch: "",
        path_prefix: "",
        use_subtree: false,
        kind: "wikibooks",
    },
    ChannelSpec {
        id: "wb-linear-algebra",
        title: "Wikibooks: Linear Algebra",
        source_slug: "wikibooks",
        collection_title: "Wikibooks: Linear Algebra",
        verifier_org: "Wikimedia Foundation Contributors",
        license: "CC BY-SA 4.0",
        domain_tag: "stem",
        description: "University-level linear algebra covering vectors, matrices, determinants, vector spaces, and eigenvalues.",
        approx_chapters: "~35 chapters",
        owner: "en",
        repo: "Linear Algebra",
        branch: "",
        path_prefix: "",
        use_subtree: false,
        kind: "wikibooks",
    },
    ChannelSpec {
        id: "wb-calculus",
        title: "Wikibooks: Calculus",
        source_slug: "wikibooks",
        collection_title: "Wikibooks: Calculus",
        verifier_org: "Wikimedia Foundation Contributors",
        license: "CC BY-SA 4.0",
        domain_tag: "stem",
        description: "Limits, derivatives, integrals, sequences, and series for high school & undergraduate STEM.",
        approx_chapters: "~35 chapters",
        owner: "en",
        repo: "Calculus",
        branch: "",
        path_prefix: "",
        use_subtree: false,
        kind: "wikibooks",
    },
    ChannelSpec {
        id: "wb-japanese",
        title: "Wikibooks: Japanese Course",
        source_slug: "wikibooks",
        collection_title: "Wikibooks: Japanese",
        verifier_org: "Wikimedia Foundation Contributors",
        license: "CC BY-SA 4.0",
        domain_tag: "language",
        description: "Structured Japanese lessons covering kana, grammar, vocabulary, particles, and everyday conversation.",
        approx_chapters: "~35 chapters",
        owner: "en",
        repo: "Japanese",
        branch: "",
        path_prefix: "",
        use_subtree: false,
        kind: "wikibooks",
    },
    ChannelSpec {
        id: "wb-english",
        title: "Wikibooks: English in Use",
        source_slug: "wikibooks",
        collection_title: "Wikibooks: English in Use",
        verifier_org: "Wikimedia Foundation Contributors",
        license: "CC BY-SA 4.0",
        domain_tag: "language",
        description: "Comprehensive English grammar, parts of speech, sentence structure, punctuation, and writing clarity.",
        approx_chapters: "~35 chapters",
        owner: "en",
        repo: "English in Use",
        branch: "",
        path_prefix: "",
        use_subtree: false,
        kind: "wikibooks",
    },
    ChannelSpec {
        id: "wb-arithmetic",
        title: "Wikibooks: Arithmetic & Fractions (Elementary Math)",
        source_slug: "wikibooks",
        collection_title: "Wikibooks: Arithmetic",
        verifier_org: "Wikimedia Foundation Contributors",
        license: "CC BY-SA 4.0",
        domain_tag: "education",
        description: "Clear elementary math chapters covering addition, fractions, decimals, ratios, and number sense.",
        approx_chapters: "~35 chapters",
        owner: "en",
        repo: "Arithmetic",
        branch: "",
        path_prefix: "",
        use_subtree: false,
        kind: "wikibooks",
    },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogChannel {
    pub id: String,
    pub title: String,
    pub source_slug: String,
    pub collection_title: String,
    pub verifier_org: String,
    pub license: String,
    pub domain_tag: String,
    pub description: String,
    pub kind: String,
    pub approx_chapters: String,
    pub saved_count: i64,
    pub first_asset_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub id: String,
    pub title: String,
    pub filename: String,
    pub asset_type: String,
    pub download_url: String,
    pub size_bytes: u64,
    pub channel_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OerBookSummary {
    pub id: String,
    pub title: String,
    pub authors: String,
    pub license: String,
    pub subjects: String,
    pub url: String,
    pub pdf_url: Option<String>,
    pub description: String,
}

pub fn validate_verified_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") {
        return Err("Only HTTPS URLs from verified Tier-1 institutions are allowed.".to_string());
    }
    if ALLOWED_URL_PREFIXES
        .iter()
        .any(|prefix| trimmed.starts_with(prefix))
    {
        Ok(())
    } else {
        Err(format!(
            "URL is not on the verified Tier-1 source allowlist: {trimmed}"
        ))
    }
}

fn spec_to_channel(spec: &ChannelSpec) -> CatalogChannel {
    CatalogChannel {
        id: spec.id.to_string(),
        title: spec.title.to_string(),
        source_slug: spec.source_slug.to_string(),
        collection_title: spec.collection_title.to_string(),
        verifier_org: spec.verifier_org.to_string(),
        license: spec.license.to_string(),
        domain_tag: spec.domain_tag.to_string(),
        description: spec.description.to_string(),
        kind: spec.kind.to_string(),
        approx_chapters: spec.approx_chapters.to_string(),
        saved_count: 0,
        first_asset_id: None,
    }
}

pub fn list_catalog_channels() -> Vec<CatalogChannel> {
    CHANNELS.iter().map(spec_to_channel).collect()
}

fn spec_by_id(channel_id: &str) -> Result<&'static ChannelSpec, String> {
    CHANNELS
        .iter()
        .find(|c| c.id == channel_id)
        .ok_or_else(|| format!("Unknown verified catalog channel '{channel_id}'."))
}

pub fn channel_by_id(channel_id: &str) -> Result<CatalogChannel, String> {
    spec_by_id(channel_id).map(spec_to_channel)
}

fn humanize_rel_path(channel_id: &str, rel_path: &str) -> String {
    let stem = rel_path
        .strip_suffix("/index.md")
        .or_else(|| rel_path.strip_suffix("/README.md"))
        .or_else(|| rel_path.strip_suffix("/readme.md"))
        .or_else(|| rel_path.strip_suffix(".md"))
        .or_else(|| rel_path.strip_suffix(".markdown"))
        .unwrap_or(rel_path);

    let cleaned = match channel_id {
        "owasp-cheatsheets" => stem.replace("_Cheat_Sheet", "").replace('_', " "),
        "owasp-wstg" | "mdn-http-guides" | "mdn-web-security" | "mdn-learn-web" | "js-algorithms" => {
            stem.replace('/', " — ").replace(['_', '-'], " ")
        }
        "rust-book" | "rust-by-example" => stem.replace('/', " — ").replace('-', " "),
        _ => stem.replace('/', " — ").replace(['_', '-'], " "),
    };

    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn should_include_rel_path(channel_id: &str, rel_path: &str) -> bool {
    let lower_rel = rel_path.to_ascii_lowercase();
    if !lower_rel.ends_with(".md") && !lower_rel.ends_with(".markdown") {
        return false;
    }
    let fname = rel_path.rsplit('/').next().unwrap_or(rel_path);
    let lower = fname.to_ascii_lowercase();
    if matches!(channel_id, "mdn-http-guides" | "mdn-web-security" | "mdn-learn-web") {
        return lower == "index.md" && rel_path.contains('/');
    }
    if channel_id == "js-algorithms" {
        return lower == "readme.md" && rel_path.contains('/');
    }
    if matches!(lower.as_str(), "readme.md" | "summary.md" | "index.md") {
        return false;
    }
    match channel_id {
        "owasp-cheatsheets" => !fname.starts_with("Index"),
        "owasp-top10" | "owasp-top10-id" => fname.starts_with('A') || fname.starts_with("0x"),
        "owasp-api-top10" => {
            !matches!(
                lower.as_str(),
                "0x00-header.md" | "0x00-notice.md" | "0x00-toc.md"
            )
        }
        "owasp-asvs" => !lower.starts_with("0x00-"),
        "rust-book" => fname.starts_with("ch") || fname == "title-page.md",
        _ => true,
    }
}

pub fn parse_github_subtree_json(
    channel_id: &str,
    owner: &str,
    repo: &str,
    branch: &str,
    path_prefix: &str,
    raw_json: &str,
) -> Result<Vec<CatalogEntry>, String> {
    let root: serde_json::Value = serde_json::from_str(raw_json)
        .map_err(|e| format!("Failed to parse GitHub subtree JSON: {e}"))?;
    let Some(tree) = root.get("tree").and_then(|v| v.as_array()) else {
        return Ok(Vec::new());
    };
    let mut entries = Vec::new();
    for item in tree {
        if item.get("type").and_then(|v| v.as_str()) != Some("blob") {
            continue;
        }
        let Some(rel_path) = item.get("path").and_then(|v| v.as_str()) else {
            continue;
        };
        if !should_include_rel_path(channel_id, rel_path) {
            continue;
        }
        let full_path = format!("{path_prefix}{rel_path}");
        let dl_url = format!(
            "https://raw.githubusercontent.com/{owner}/{repo}/{branch}/{}",
            encode_url_path(&full_path)
        );
        if validate_verified_url(&dl_url).is_err() {
            continue;
        }
        let flat_filename = rel_path.replace('/', "__");
        let size_bytes = item.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
        entries.push(CatalogEntry {
            id: format!("{channel_id}:{flat_filename}"),
            title: humanize_rel_path(channel_id, rel_path),
            filename: flat_filename,
            asset_type: "markdown".to_string(),
            download_url: dl_url,
            size_bytes,
            channel_id: channel_id.to_string(),
        });
    }
    entries.sort_by_key(|a| a.filename.to_lowercase());
    Ok(entries)
}

fn encode_url_path(path: &str) -> String {
    path.replace(' ', "%20")
}

pub fn parse_github_tree_json(
    channel_id: &str,
    owner: &str,
    repo: &str,
    branch: &str,
    path_prefix: &str,
    raw_json: &str,
) -> Result<Vec<CatalogEntry>, String> {
    let root: serde_json::Value = serde_json::from_str(raw_json)
        .map_err(|e| format!("Failed to parse GitHub tree JSON: {e}"))?;
    let Some(tree) = root.get("tree").and_then(|v| v.as_array()) else {
        return Ok(Vec::new());
    };

    let mut entries = Vec::new();
    for item in tree {
        if item.get("type").and_then(|v| v.as_str()) != Some("blob") {
            continue;
        }
        let Some(full_path) = item.get("path").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(rel_path) = full_path.strip_prefix(path_prefix) else {
            continue;
        };
        if !should_include_rel_path(channel_id, rel_path) {
            continue;
        }
        let dl_url = format!(
            "https://raw.githubusercontent.com/{owner}/{repo}/{branch}/{}",
            encode_url_path(full_path)
        );
        if validate_verified_url(&dl_url).is_err() {
            continue;
        }
        let flat_filename = rel_path.replace('/', "__");
        let size_bytes = item.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
        entries.push(CatalogEntry {
            id: format!("{channel_id}:{flat_filename}"),
            title: humanize_rel_path(channel_id, rel_path),
            filename: flat_filename,
            asset_type: "markdown".to_string(),
            download_url: dl_url,
            size_bytes,
            channel_id: channel_id.to_string(),
        });
    }
    entries.sort_by_key(|a| a.filename.to_lowercase());
    Ok(entries)
}

pub fn parse_open_textbooks_json(raw_json: &str, query: &str) -> Result<Vec<OerBookSummary>, String> {
    let root: serde_json::Value = serde_json::from_str(raw_json)
        .map_err(|e| format!("Failed to parse Open Textbook Library JSON: {e}"))?;
    let Some(items) = root.get("data").and_then(|v| v.as_array()) else {
        return Ok(Vec::new());
    };

    let needle = query.trim().to_lowercase();
    let mut out = Vec::new();
    for item in items {
        let title = item
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if title.is_empty() {
            continue;
        }
        let description = item
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let license = item
            .get("license")
            .and_then(|v| v.as_str())
            .unwrap_or("OER / See Source")
            .trim()
            .to_string();
        let url = item
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let authors = item
            .get("contributors")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|c| {
                        let first = c.get("first_name").and_then(|v| v.as_str()).unwrap_or("");
                        let last = c.get("last_name").and_then(|v| v.as_str()).unwrap_or("");
                        let full = format!("{first} {last}").trim().to_string();
                        if full.is_empty() { None } else { Some(full) }
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let subjects = item
            .get("subjects")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|s| s.get("name").and_then(|v| v.as_str()))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();

        if !needle.is_empty()
            && !format!("{title} {authors} {subjects} {description}")
                .to_lowercase()
                .contains(&needle)
        {
            continue;
        }

        let id = item
            .get("id")
            .map(|v| v.to_string().trim_matches('"').to_string())
            .unwrap_or_else(|| title.clone());
        let pdf_url = item
            .get("formats")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                arr.iter().find_map(|f| {
                    let ftype = f.get("type").and_then(|v| v.as_str()).unwrap_or("");
                    let furl = f.get("url").and_then(|v| v.as_str()).unwrap_or("").trim();
                    if ftype.eq_ignore_ascii_case("pdf") && furl.starts_with("https://") {
                        Some(furl.to_string())
                    } else {
                        None
                    }
                })
            });

        out.push(OerBookSummary {
            id,
            title,
            authors,
            license,
            subjects,
            url,
            pdf_url,
            description: description.chars().take(280).collect(),
        });
        if out.len() >= 25 {
            break;
        }
    }
    Ok(out)
}

fn build_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| format!("Failed to initialize HTTP client: {e}"))
}

pub async fn fetch_channel_entries(channel_id: &str) -> Result<Vec<CatalogEntry>, String> {
    let spec = spec_by_id(channel_id)?;
    if spec.kind == "wikibooks" {
        let chapters =
            crate::adapters::wikimedia::list_wikibook_chapters(spec.owner, spec.repo, 35).await?;
        let entries = chapters
            .into_iter()
            .enumerate()
            .map(|(idx, title)| {
                let safe_stem = title
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' })
                    .collect::<String>();
                let filename = format!("{:02}_{}.md", idx + 1, safe_stem.trim_matches('_'));
                CatalogEntry {
                    id: format!("{channel_id}:{filename}"),
                    title: title.replace('/', " — "),
                    filename,
                    asset_type: "markdown".to_string(),
                    download_url: format!("wikibooks://{}/{}", spec.owner, title),
                    size_bytes: 0,
                    channel_id: channel_id.to_string(),
                }
            })
            .collect();
        return Ok(entries);
    }

    let url = if spec.use_subtree {
        let trimmed_prefix = spec.path_prefix.trim_end_matches('/');
        format!(
            "https://api.github.com/repos/{}/{}/git/trees/{}:{}?recursive=1",
            spec.owner, spec.repo, spec.branch, trimmed_prefix
        )
    } else {
        format!(
            "https://api.github.com/repos/{}/{}/git/trees/{}?recursive=1",
            spec.owner, spec.repo, spec.branch
        )
    };
    validate_verified_url(&url)?;
    let client = build_client(20)?;
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Network error fetching catalog '{channel_id}': {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "Catalog endpoint returned HTTP {} for '{channel_id}'.",
            resp.status()
        ));
    }
    let text = resp
        .text()
        .await
        .map_err(|e| format!("Failed to read catalog response: {e}"))?;
    if spec.use_subtree {
        parse_github_subtree_json(
            spec.id,
            spec.owner,
            spec.repo,
            spec.branch,
            spec.path_prefix,
            &text,
        )
    } else {
        parse_github_tree_json(
            spec.id,
            spec.owner,
            spec.repo,
            spec.branch,
            spec.path_prefix,
            &text,
        )
    }
}

fn is_valid_github_segment(seg: &str) -> bool {
    !seg.is_empty()
        && seg.len() <= 100
        && !seg.contains("..")
        && seg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'))
}

pub fn parse_github_repo_ref(raw: &str) -> Result<(String, String), String> {
    let trimmed = raw
        .trim()
        .trim_end_matches('/')
        .trim_end_matches(".git");
    let rest = trimmed
        .strip_prefix("https://github.com/")
        .or_else(|| trimmed.strip_prefix("http://github.com/"))
        .unwrap_or(trimmed);
    let mut parts = rest.split('/').filter(|s| !s.is_empty());
    let owner = parts.next().unwrap_or("");
    let repo = parts.next().unwrap_or("");
    if !is_valid_github_segment(owner) || !is_valid_github_segment(repo) {
        return Err("Enter a valid public GitHub repository like 'owner/repo' or 'https://github.com/owner/repo'.".into());
    }
    Ok((owner.to_string(), repo.to_string()))
}

pub fn sanitize_subpath(raw: Option<&str>) -> Result<String, String> {
    let Some(s) = raw else { return Ok(String::new()); };
    let clean = s.trim().trim_matches('/');
    if clean.is_empty() {
        return Ok(String::new());
    }
    if clean.contains("..") || clean.contains('\\') || clean.chars().any(|c| c.is_control()) {
        return Err("Subfolder path contains invalid characters.".into());
    }
    Ok(format!("{clean}/"))
}

pub async fn fetch_custom_github_entries(
    repo_input: &str,
    branch_override: Option<&str>,
    subpath_raw: Option<&str>,
) -> Result<(String, String, String, Vec<CatalogEntry>), String> {
    let (owner, repo) = parse_github_repo_ref(repo_input)?;
    let subpath = sanitize_subpath(subpath_raw)?;
    let client = build_client(20)?;

    let branch = match branch_override.map(str::trim).filter(|s| !s.is_empty()) {
        Some(b) => b.to_string(),
        None => {
            let meta_url = format!("https://api.github.com/repos/{owner}/{repo}");
            let meta_resp = client
                .get(&meta_url)
                .send()
                .await
                .map_err(|e| format!("Failed to reach GitHub repository '{owner}/{repo}': {e}"))?;
            if !meta_resp.status().is_success() {
                return Err(format!(
                    "GitHub returned HTTP {} for '{owner}/{repo}'. Check that the repository is public.",
                    meta_resp.status()
                ));
            }
            let meta_json: serde_json::Value = meta_resp
                .json()
                .await
                .map_err(|e| format!("Invalid GitHub metadata JSON: {e}"))?;
            meta_json
                .get("default_branch")
                .and_then(|v| v.as_str())
                .unwrap_or("main")
                .to_string()
        }
    };

    let tree_url = if subpath.is_empty() {
        format!("https://api.github.com/repos/{owner}/{repo}/git/trees/{branch}?recursive=1")
    } else {
        format!(
            "https://api.github.com/repos/{owner}/{repo}/git/trees/{branch}:{}?recursive=1",
            subpath.trim_end_matches('/')
        )
    };
    let resp = client
        .get(&tree_url)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch GitHub file tree: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "GitHub file tree returned HTTP {}. Check the branch and subfolder path.",
            resp.status()
        ));
    }
    let root: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Failed to parse GitHub file tree JSON: {e}"))?;
    let Some(tree) = root.get("tree").and_then(|v| v.as_array()) else {
        return Ok((owner, repo, branch, Vec::new()));
    };

    let mut entries = Vec::new();
    for item in tree {
        if item.get("type").and_then(|v| v.as_str()) != Some("blob") {
            continue;
        }
        let Some(rel_path) = item.get("path").and_then(|v| v.as_str()) else {
            continue;
        };
        let lower = rel_path.to_ascii_lowercase();
        if (!lower.ends_with(".md") && !lower.ends_with(".markdown"))
            || lower.contains("node_modules/")
            || lower.contains(".github/")
        {
            continue;
        }
        let full_path = format!("{subpath}{rel_path}");
        let dl_url = format!(
            "https://raw.githubusercontent.com/{owner}/{repo}/{branch}/{}",
            encode_url_path(&full_path)
        );
        let flat_filename = rel_path.replace('/', "__");
        let size_bytes = item.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
        entries.push(CatalogEntry {
            id: format!("custom:{owner}/{repo}:{flat_filename}"),
            title: humanize_rel_path("custom", rel_path),
            filename: flat_filename,
            asset_type: "markdown".to_string(),
            download_url: dl_url,
            size_bytes,
            channel_id: "custom-github".to_string(),
        });
        if entries.len() >= 120 {
            break;
        }
    }
    entries.sort_by_key(|a| a.filename.to_lowercase());
    Ok((owner, repo, branch, entries))
}

pub async fn download_github_raw_file(url: &str) -> Result<Vec<u8>, String> {
    if !url.trim().starts_with("https://raw.githubusercontent.com/") {
        return Err("Custom repo downloads only allow https://raw.githubusercontent.com/ URLs.".into());
    }
    let client = build_client(30)?;
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Failed to download '{url}': {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Download returned HTTP {} for '{url}'.", resp.status()));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed to read downloaded bytes: {e}"))?;
    if bytes.len() > MAX_DOWNLOAD_BYTES {
        return Err("File exceeds the 50 MB download safety cap.".into());
    }
    Ok(bytes.to_vec())
}

pub async fn download_pdf_bytes(url: &str) -> Result<Vec<u8>, String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") {
        return Err("Only HTTPS textbook PDF links are allowed.".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    for blocked in ["localhost", "127.", "10.", "192.168.", "169.254.", "[::1]"] {
        if lower.contains(blocked) {
            return Err("Blocked private or loopback URL.".into());
        }
    }
    let client = build_client(45)?;
    let resp = client
        .get(trimmed)
        .send()
        .await
        .map_err(|e| format!("Failed to download PDF: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("PDF endpoint returned HTTP {}.", resp.status()));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed to read PDF response: {e}"))?;
    if bytes.len() > MAX_DOWNLOAD_BYTES {
        return Err("PDF exceeds the 50 MB direct download safety cap.".into());
    }
    if !bytes.starts_with(b"%PDF-") {
        return Err("This link points to a web page rather than a direct PDF file. Click View Official Page to download the PDF, then import it via Import Local.".into());
    }
    Ok(bytes.to_vec())
}

pub async fn download_catalog_file(url: &str) -> Result<Vec<u8>, String> {
    if let Some(rest) = url.strip_prefix("wikibooks://") {
        let Some((lang, title)) = rest.split_once('/') else {
            return Err("Invalid wikibooks:// reference.".into());
        };
        let md = crate::adapters::wikimedia::fetch_page_markdown("wikibooks", lang, title).await?;
        return match md {
            Some(text) => Ok(text.into_bytes()),
            None => Err("Skipped empty or stub Wikibooks page.".into()),
        };
    }
    validate_verified_url(url)?;
    let client = build_client(30)?;
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Failed to download '{url}': {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "Download returned HTTP {} for '{url}'.",
            resp.status()
        ));
    }
    if let Some(len) = resp.content_length() {
        if len as usize > MAX_DOWNLOAD_BYTES {
            return Err("File exceeds the 50 MB download safety cap.".to_string());
        }
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed to read downloaded bytes: {e}"))?;
    if bytes.len() > MAX_DOWNLOAD_BYTES {
        return Err("File exceeds the 50 MB download safety cap.".to_string());
    }
    Ok(bytes.to_vec())
}

pub async fn search_open_textbooks(query: &str) -> Result<Vec<OerBookSummary>, String> {
    let trimmed = query.trim();
    let slug = match trimmed.to_lowercase().as_str() {
        "cyber" | "cybersecurity" | "security" | "cs" | "computer science" | "" => {
            "computer-science"
        }
        "math" | "mathematics" => "mathematics",
        "physics" | "science" => "natural-sciences",
        _ => "computer-science",
    };
    let url = format!("https://open.umn.edu/opentextbooks/textbooks.json?subject={slug}");
    validate_verified_url(&url)?;

    let client = build_client(20)?;
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Failed to query Open Textbook Library: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!(
            "Open Textbook Library API returned HTTP {}.",
            resp.status()
        ));
    }
    let text = resp
        .text()
        .await
        .map_err(|e| format!("Failed to read Open Textbook Library response: {e}"))?;
    let filter_term = if ["computer-science", "mathematics", "natural-sciences"].contains(&trimmed)
        || matches!(
            trimmed.to_lowercase().as_str(),
            "cs" | "math" | "science" | "computer science" | "mathematics" | "physics" | ""
        )
    {
        ""
    } else {
        trimmed
    };
    parse_open_textbooks_json(&text, filter_term)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_accepts_tier1_and_rejects_unverified_urls() {
        assert!(validate_verified_url(
            "https://raw.githubusercontent.com/OWASP/CheatSheetSeries/master/cheatsheets/Access_Control_Cheat_Sheet.md"
        )
        .is_ok());
        assert!(validate_verified_url(
            "https://raw.githubusercontent.com/OWASP/API-Security/master/editions/2023/en/0xa1-broken-object-level-authorization.md"
        )
        .is_ok());
        assert!(validate_verified_url(
            "https://raw.githubusercontent.com/OWASP/ASVS/master/5.0/en/0x10-V1-Encoding-and-Sanitization.md"
        )
        .is_ok());
        assert!(validate_verified_url(
            "https://raw.githubusercontent.com/OWASP/wstg/master/document/4-Web_Application_Security_Testing/07-Input_Validation_Testing/05-Testing_for_SQL_Injection.md"
        )
        .is_ok());
        assert!(validate_verified_url(
            "https://raw.githubusercontent.com/rust-lang/rust-by-example/master/src/hello.md"
        )
        .is_ok());
        assert!(validate_verified_url("http://raw.githubusercontent.com/OWASP/Top10/master/a.md").is_err());
        assert!(validate_verified_url("https://example.com/notes.md").is_err());
        assert!(validate_verified_url("https://raw.githubusercontent.com/random/repo/main/a.md").is_err());
    }

    #[test]
    fn parse_github_tree_handles_nested_wstg_and_filters() {
        let sample = r#"{"tree":[
            {"path":"document/4-Web_Application_Security_Testing/README.md","type":"blob","size":100},
            {"path":"document/4-Web_Application_Security_Testing/07-Input_Validation_Testing","type":"tree"},
            {"path":"document/4-Web_Application_Security_Testing/07-Input_Validation_Testing/05-Testing_for_SQL_Injection.md","type":"blob","size":8420},
            {"path":"document/4-Web_Application_Security_Testing/01-Information_Gathering/01-Conduct_Search_Engine_Discovery.md","type":"blob","size":3210},
            {"path":"other/ignore.md","type":"blob","size":50}
        ]}"#;
        let entries = parse_github_tree_json(
            "owasp-wstg",
            "OWASP",
            "wstg",
            "master",
            "document/4-Web_Application_Security_Testing/",
            sample,
        )
        .unwrap();
        assert_eq!(entries.len(), 2);
        assert!(entries[0].filename.starts_with("01-Information_Gathering__"));
        assert!(entries[1].filename.starts_with("07-Input_Validation_Testing__"));
        assert!(entries[1].download_url.contains("05-Testing_for_SQL_Injection.md"));
    }

    #[test]
    fn parse_open_textbooks_handles_valid_and_missing_fields() {
        let sample = r#"{"data":[
            {"id":42,"title":"Computer Security Basics","contributors":[{"first_name":"Jane","last_name":"Doe"}],"license":"CC BY 4.0","subjects":[{"name":"Computer Science"}],"url":"https://open.umn.edu/opentextbooks/textbooks/42","description":"Intro to defensive security."},
            {"id":43,"title":"Calculus I","license":"CC BY-SA","url":"https://open.umn.edu/opentextbooks/textbooks/43"}
        ]}"#;
        let all = parse_open_textbooks_json(sample, "").unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].authors, "Jane Doe");
        let filtered = parse_open_textbooks_json(sample, "security").unwrap();
        assert_eq!(filtered.len(), 1);
    }

    #[test]
    fn mdn_subtree_parser_handles_nested_index_md() {
        let sample = r#"{"tree":[
            {"path":"index.md","type":"blob","size":100},
            {"path":"cookies/index.md","type":"blob","size":4200},
            {"path":"headers/csp/index.md","type":"blob","size":6100}
        ]}"#;
        let entries = parse_github_subtree_json(
            "mdn-http-guides",
            "mdn",
            "content",
            "main",
            "files/en-us/web/http/guides/",
            sample,
        )
        .unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].title, "cookies");
        assert!(entries[1]
            .download_url
            .ends_with("files/en-us/web/http/guides/headers/csp/index.md"));
    }

    #[test]
    fn custom_github_ref_validation_accepts_clean_and_rejects_traversal() {
        let (o, r) = parse_github_repo_ref("https://github.com/rust-lang/book/").unwrap();
        assert_eq!(o, "rust-lang");
        assert_eq!(r, "book");
        let (o2, r2) = parse_github_repo_ref("progit/progit2").unwrap();
        assert_eq!((o2.as_str(), r2.as_str()), ("progit", "progit2"));
        assert!(parse_github_repo_ref("../evil/repo").is_err());
        assert!(sanitize_subpath(Some("book/en")).unwrap() == "book/en/");
        assert!(sanitize_subpath(Some("../secret")).is_err());
    }

    #[test]
    fn parse_open_textbooks_extracts_pdf_url() {
        let sample = r#"{"data":[
            {"id":7,"title":"Intro Algebra","url":"https://open.umn.edu/7","formats":[{"type":"Online","url":"https://example.org"},{"type":"PDF","url":"https://example.org/algebra.pdf"}]}
        ]}"#;
        let out = parse_open_textbooks_json(sample, "").unwrap();
        assert_eq!(out[0].pdf_url.as_deref(), Some("https://example.org/algebra.pdf"));
    }
}
