use crate::db;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodingTaskRecord {
    pub id: i64,
    pub asset_id: i64,
    pub slug: String,
    pub title: String,
    pub domain_tag: String,
    pub language: String,
    pub difficulty: String,
    pub prompt_md: String,
    pub starter_code: String,
    pub test_harness: String,
    pub reference_source: String,
    pub license: String,
    pub origin_url: Option<String>,
    pub attempts_count: i64,
    pub passed_count: i64,
    pub last_passed: bool,
}

pub fn seed_verified_coding_labs(conn: &Connection) -> Result<i64, String> {
    let labs = [
        (
            "owasp-path-traversal-guard",
            "owasp",
            "OWASP Secure Coding Labs",
            "Path Traversal Guard (safe_join)",
            "cybersecurity",
            "python",
            "intermediate",
            "# Path Traversal Guard\n\nImplement `safe_join(base_dir: str, user_path: str) -> str` so untrusted relative paths can never escape `base_dir`.\n\n## Requirements\n- Reject empty paths, null bytes (`\\x00`), and absolute paths with `ValueError`.\n- Reject any path resolving outside `base_dir` (e.g., `../secret.txt` or `sub/../../secret.txt`) with `ValueError`.\n- Return the normalized resolved path inside `base_dir` for valid relative paths.\n\n*Reference: OWASP Path Traversal Prevention Cheat Sheet (CC BY-SA 4.0).*",
            "import os\n\ndef safe_join(base_dir: str, user_path: str) -> str:\n    # TODO: reject null bytes, empty/absolute paths, and escapes outside base_dir\n    raise NotImplementedError\n",
            r#"import os, tempfile
with tempfile.TemporaryDirectory() as base:
    ok_path = safe_join(base, "docs/guide.md")
    assert os.path.commonpath([os.path.realpath(base), os.path.realpath(ok_path)]) == os.path.realpath(base), "Valid path must stay inside base"
    for bad in ["../secret.txt", "docs/../../secret.txt", "", "a\x00b.txt", os.path.abspath("/etc/passwd")]:
        raised = False
        try:
            safe_join(base, bad)
        except ValueError:
            raised = True
        assert raised, f"Expected ValueError for {bad!r}"
print("PASS: All 6 path traversal security checks passed.")
"#,
            "OWASP Foundation — Path Traversal Prevention",
            "CC BY-SA 4.0",
            Some("https://cheatsheetseries.owasp.org/cheatsheets/Input_Validation_Cheat_Sheet.html"),
        ),
        (
            "owasp-constant-time-hmac",
            "owasp",
            "OWASP Secure Coding Labs",
            "Constant-Time Token Verify",
            "cybersecurity",
            "python",
            "beginner",
            "# Constant-Time Token Verification\n\nImplement `verify_token(expected_hex: str, provided_hex: str) -> bool` resistant to timing side-channel attacks.\n\n## Requirements\n- Return `False` if either argument is not a `str` or is empty.\n- Use constant-time comparison (`hmac.compare_digest`) rather than `==`.\n\n*Reference: OWASP Authentication & Cryptographic Storage Cheat Sheets (CC BY-SA 4.0).*",
            "import hmac\n\ndef verify_token(expected_hex: str, provided_hex: str) -> bool:\n    # TODO: validate inputs and compare in constant time\n    raise NotImplementedError\n",
            r#"assert verify_token("deadbeef", "deadbeef") is True
assert verify_token("deadbeef", "deadbeee") is False
assert verify_token("", "") is False
assert verify_token("abc", None) is False
assert verify_token(123, "123") is False
print("PASS: All 5 constant-time token checks passed.")
"#,
            "OWASP Foundation — Authentication Cheat Sheet",
            "CC BY-SA 4.0",
            Some("https://cheatsheetseries.owasp.org/cheatsheets/Authentication_Cheat_Sheet.html"),
        ),
        (
            "exercism-two-fer",
            "exercism",
            "Exercism Problem Specifications",
            "Two Fer",
            "stem",
            "javascript",
            "beginner",
            "# Two Fer\n\nImplement `twoFer(name)` returning a string with the message:\n\n`One for <name>, one for me.`\n\nWhen `name` is omitted or empty, default to `\"you\"`.\n\n*Reference: Exercism `problem-specifications` (MIT License).*",
            "export function twoFer(name) {\n  // TODO: return 'One for <name>, one for me.' (default 'you')\n  throw new Error('Not implemented');\n}\n",
            r#"import assert from "node:assert/strict";
assert.equal(twoFer(), "One for you, one for me.");
assert.equal(twoFer(""), "One for you, one for me.");
assert.equal(twoFer("Alice"), "One for Alice, one for me.");
assert.equal(twoFer("Bohdan"), "One for Bohdan, one for me.");
console.log("PASS: All 4 canonical Exercism two-fer tests passed.");
"#,
            "Exercism — problem-specifications (MIT)",
            "MIT License",
            Some("https://github.com/exercism/problem-specifications/tree/main/exercises/two-fer"),
        ),
        (
            "rust-safe-header-parser",
            "rust-book",
            "The Rust Book — Safety Labs",
            "Safe HTTP Header Parser",
            "cybersecurity",
            "rust",
            "intermediate",
            "# Safe HTTP Header Parser\n\nImplement `fn parse_header(line: &str) -> Option<(&str, &str)>` using Rust string slices without panicking on malformed input.\n\n## Requirements\n- Split on the **first** `:` only (values like `Host: localhost:8080` must keep `:8080`).\n- Trim whitespace around both key and value.\n- Return `None` if there is no `:`, or if either key or value is empty after trimming.\n\n*Reference: The Rust Programming Language, Ch. 4 Slices (Apache-2.0 / MIT).*",
            "fn parse_header(line: &str) -> Option<(&str, &str)> {\n    // TODO: split safely on the first ':', trim both sides, reject empties\n    None\n}\n",
            r#"fn main() {
    assert_eq!(parse_header("Content-Type: application/json"), Some(("Content-Type", "application/json")));
    assert_eq!(parse_header("Host: localhost:8080"), Some(("Host", "localhost:8080")));
    assert_eq!(parse_header("MalformedHeader"), None);
    assert_eq!(parse_header(" : value"), None);
    assert_eq!(parse_header("X-Empty:   "), None);
    println!("PASS: All 5 safe header parser checks passed.");
}
"#,
            "The Rust Project — The Rust Programming Language",
            "Apache-2.0 / MIT",
            Some("https://doc.rust-lang.org/book/ch04-03-slices.html"),
        ),
        (
            "owasp-sqli-login-patch",
            "owasp",
            "OWASP Secure Coding Labs",
            "Patch SQL Injection (Login Query)",
            "cybersecurity",
            "python",
            "beginner",
            "# Patch SQL Injection (Vulnerable-to-Patch)\n\nThe starter `login_user(conn, username, password)` function builds a SQL query with an f-string, letting attackers log in as admin using `' OR '1'='1' --`.\n\n## Task\n- Replace string interpolation with parameterized `?` placeholders so user input is always treated as data, never SQL.\n- Keep valid logins returning `(id, role)` and invalid logins returning `None`.\n\n*Reference: OWASP SQL Injection Prevention Cheat Sheet (CC BY-SA 4.0).*",
            "def login_user(conn, username: str, password: str):\n    # VULNERABLE: string interpolation allows SQL injection!\n    query = f\"SELECT id, role FROM users WHERE username = '{username}' AND password = '{password}'\"\n    cur = conn.execute(query)\n    return cur.fetchone()\n",
            r#"import sqlite3
conn = sqlite3.connect(":memory:")
conn.execute("CREATE TABLE users (id INTEGER PRIMARY KEY, username TEXT, password TEXT, role TEXT)")
conn.execute("INSERT INTO users (id, username, password, role) VALUES (1, 'alice', 's3cr3t!', 'admin')")
assert login_user(conn, "alice", "s3cr3t!") == (1, "admin"), "Valid login must succeed"
assert login_user(conn, "alice", "wrong") is None, "Wrong password must return None"
assert login_user(conn, "admin' OR '1'='1' --", "x") is None, "EXPLOIT SUCCEEDED: SQL injection bypassed authentication!"
assert login_user(conn, "alice' --", "anything") is None, "EXPLOIT SUCCEEDED: comment injection bypassed password check!"
print("PASS: SQLi exploit blocked and valid login preserved.")
"#,
            "OWASP Foundation — SQL Injection Prevention Cheat Sheet",
            "CC BY-SA 4.0",
            Some("https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html"),
        ),
        (
            "owasp-xss-output-escape",
            "owasp",
            "OWASP Secure Coding Labs",
            "Patch Stored XSS (HTML Escape)",
            "cybersecurity",
            "javascript",
            "beginner",
            "# Patch Stored XSS (Vulnerable-to-Patch)\n\nThe starter `renderComment(author, body)` inserts raw user text into HTML, allowing `<script>` execution and attribute breakout.\n\n## Task\n- Escape `&`, `<`, `>`, `\"`, and `'` into HTML entities (`&amp;`, `&lt;`, `&gt;`, `&quot;`, `&#39;`) for both `author` and `body`.\n- Preserve normal text rendering: `<div class=\"comment\"><strong>Alice</strong>: Hello</div>`.\n\n*Reference: OWASP Cross-Site Scripting Prevention Cheat Sheet (CC BY-SA 4.0).*",
            "export function renderComment(author, body) {\n  // VULNERABLE: unescaped HTML lets attackers inject scripts or attributes!\n  return `<div class=\"comment\"><strong>${author}</strong>: ${body}</div>`;\n}\n",
            r#"import assert from "node:assert/strict";
assert.equal(renderComment("Alice", "Hello"), '<div class="comment"><strong>Alice</strong>: Hello</div>');
const scriptOut = renderComment("Bob", "<script>alert(1)</script>");
assert.ok(!scriptOut.includes("<script>"), "EXPLOIT SUCCEEDED: raw <script> tag rendered!");
assert.ok(scriptOut.includes("&lt;script&gt;"), "Expected escaped script tag entities.");
const attrOut = renderComment('Eve" onmouseover="alert(1)', "hi");
assert.ok(!attrOut.includes('" onmouseover="'), "EXPLOIT SUCCEEDED: attribute quote breakout!");
const ampOut = renderComment("A & B", "it's ok");
assert.ok(ampOut.includes("&amp;") && ampOut.includes("&#39;"), "Expected & and ' to be escaped.");
console.log("PASS: XSS payloads neutralized and safe comments preserved.");
"#,
            "OWASP Foundation — XSS Prevention Cheat Sheet",
            "CC BY-SA 4.0",
            Some("https://cheatsheetseries.owasp.org/cheatsheets/Cross_Site_Scripting_Prevention_Cheat_Sheet.html"),
        ),
        (
            "owasp-password-hash-upgrade",
            "owasp",
            "OWASP Secure Coding Labs",
            "Patch Weak Password Hashing (PBKDF2 + Salt)",
            "cybersecurity",
            "python",
            "beginner",
            "# Patch Weak Password Hashing (Vulnerable-to-Patch)\n\nThe starter implementation hashes passwords with unsalted SHA-256 and compares with `==`. Identical passwords produce identical hashes and are trivial to crack with rainbow tables.\n\n## Task\n- Generate a unique random 16-byte salt per password with `os.urandom(16)`.\n- Derive the hash using `hashlib.pbkdf2_hmac('sha256', password.encode('utf-8'), salt, 100_000)`.\n- Store salt + hash together (e.g., `f\"{salt.hex()}${dk.hex()}\"`).\n- Verify using `hmac.compare_digest` in constant time.\n\n*Reference: OWASP Password Storage Cheat Sheet (CC BY-SA 4.0).*",
            "import hashlib\n\ndef hash_password(password: str) -> str:\n    # VULNERABLE: unsalted fast SHA-256\n    return hashlib.sha256(password.encode(\"utf-8\")).hexdigest()\n\ndef verify_password(password: str, stored: str) -> bool:\n    # VULNERABLE: non-constant-time comparison\n    return hash_password(password) == stored\n",
            r#"import hashlib
h1 = hash_password("CorrectHorse!")
h2 = hash_password("CorrectHorse!")
assert h1 != h2, "EXPLOIT SUCCEEDED: identical passwords share the same hash (missing random salt)!"
assert h1 != hashlib.sha256(b"CorrectHorse!").hexdigest(), "EXPLOIT SUCCEEDED: plain unsalted SHA-256 detected!"
assert verify_password("CorrectHorse!", h1) is True, "Valid password must verify True"
assert verify_password("CorrectHorse!", h2) is True, "Valid password must verify True against second salt"
assert verify_password("wrong-password", h1) is False, "Wrong password must verify False"
print("PASS: Salted PBKDF2 hashing and constant-time verify passed.")
"#,
            "OWASP Foundation — Password Storage Cheat Sheet",
            "CC BY-SA 4.0",
            Some("https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html"),
        ),
        (
            "owasp-ssrf-ip-guard",
            "owasp",
            "OWASP Secure Coding Labs",
            "Patch SSRF Outbound URL Guard",
            "cybersecurity",
            "python",
            "intermediate",
            "# Patch SSRF Outbound URL Guard (Vulnerable-to-Patch)\n\nThe starter `is_safe_outbound_url(url)` only checks `http://`/`https://`, allowing attackers to hit `127.0.0.1`, private RFC 1918 networks, or cloud metadata at `169.254.169.254`.\n\n## Task\n- Parse with `urllib.parse.urlparse`; allow only `http` and `https` schemes with a non-empty hostname.\n- Reject `localhost` and `.local` hostnames.\n- If the hostname parses as an IP literal (`ipaddress.ip_address`), reject loopback, private, link-local, multicast, unspecified, and reserved addresses.\n\n*Reference: OWASP Server-Side Request Forgery Prevention Cheat Sheet (CC BY-SA 4.0).*",
            "def is_safe_outbound_url(url: str) -> bool:\n    # VULNERABLE: allows loopback, private LAN, and cloud metadata IPs!\n    return isinstance(url, str) and url.startswith((\"http://\", \"https://\"))\n",
            r#"blocked = [
    "http://127.0.0.1/admin",
    "http://169.254.169.254/latest/meta-data/",
    "http://10.0.0.5/internal",
    "http://192.168.1.1/",
    "http://172.16.0.10/",
    "http://[::1]/",
    "http://localhost:8080/",
    "file:///etc/passwd",
    "",
]
for u in blocked:
    assert is_safe_outbound_url(u) is False, f"EXPLOIT SUCCEEDED: SSRF target allowed: {u}"
assert is_safe_outbound_url("https://owasp.org/www-project-top-ten/") is True, "Public HTTPS domain must be allowed"
assert is_safe_outbound_url("https://93.184.216.34/docs") is True, "Public IP must be allowed"
print("PASS: All 9 SSRF targets blocked and public URLs allowed.")
"#,
            "OWASP Foundation — SSRF Prevention Cheat Sheet",
            "CC BY-SA 4.0",
            Some("https://cheatsheetseries.owasp.org/cheatsheets/Server_Side_Request_Forgery_Prevention_Cheat_Sheet.html"),
        ),
    ];

    let mut created = 0i64;
    for (
        slug,
        source_slug,
        col_title,
        title,
        domain_tag,
        language,
        difficulty,
        prompt_md,
        starter_code,
        test_harness,
        reference_source,
        license,
        origin_url,
    ) in labs
    {
        let existing: Option<i64> = conn
            .query_row(
                "SELECT id FROM coding_tasks WHERE slug = ?1",
                params![slug],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| format!("Failed to check coding task '{slug}': {e}"))?;
        if existing.is_some() {
            continue;
        }

        let source_id = db::get_source_id_by_slug(conn, source_slug)?;
        let col_id = db::get_or_create_collection(conn, source_id, col_title, Some("Verified Labs"))?;
        let rel_path = format!("labs/{slug}");

        conn.execute(
            "INSERT INTO assets (collection_id, title, asset_type, rel_path, meta_json)
             VALUES (?1, ?2, 'coding_task', ?3, ?4)",
            params![
                col_id,
                title,
                rel_path,
                serde_json::json!({ "language": language, "difficulty": difficulty }).to_string()
            ],
        )
        .map_err(|e| format!("Failed to insert coding asset '{slug}': {e}"))?;
        let asset_id = conn.last_insert_rowid();

        conn.execute(
            "INSERT INTO coding_tasks
             (asset_id, slug, title, domain_tag, language, difficulty, prompt_md, starter_code, test_harness, reference_source, license, origin_url)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                asset_id,
                slug,
                title,
                domain_tag,
                language,
                difficulty,
                prompt_md,
                starter_code,
                test_harness,
                reference_source,
                license,
                origin_url
            ],
        )
        .map_err(|e| format!("Failed to insert coding task '{slug}': {e}"))?;
        created += 1;
    }

    Ok(created)
}

fn flatten_exercism_cases<'a>(
    cases: &'a [serde_json::Value],
    out: &mut Vec<&'a serde_json::Value>,
) {
    for c in cases {
        if let Some(sub) = c.get("cases").and_then(|v| v.as_array()) {
            flatten_exercism_cases(sub, out);
        } else {
            out.push(c);
        }
    }
}

pub fn import_exercism_canonical_json(
    conn: &Connection,
    json_text: &str,
    language: &str,
) -> Result<i64, String> {
    if !matches!(language, "python" | "javascript") {
        return Err("Exercism auto-import currently supports 'python' or 'javascript'.".to_string());
    }
    let root: serde_json::Value = serde_json::from_str(json_text)
        .map_err(|e| format!("Invalid Exercism canonical-data.json: {e}"))?;
    let exercise = root
        .get("exercise")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Missing 'exercise' field in canonical-data.json.".to_string())?;
    let raw_cases = root
        .get("cases")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Missing 'cases' array in canonical-data.json.".to_string())?;

    let mut cases = Vec::new();
    flatten_exercism_cases(raw_cases, &mut cases);
    if cases.is_empty() {
        return Err("No test cases found in canonical-data.json.".to_string());
    }

    let first_prop = cases[0]
        .get("property")
        .and_then(|v| v.as_str())
        .unwrap_or("solve");
    let title = exercise
        .split('-')
        .map(|w| {
            let mut ch = w.chars();
            match ch.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), ch.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");

    let fn_name_py: String = first_prop
        .chars()
        .flat_map(|c| {
            if c.is_ascii_uppercase() {
                vec!['_', c.to_ascii_lowercase()]
            } else {
                vec![c]
            }
        })
        .collect();

    let (starter_code, test_harness) = if language == "python" {
        let mut tests = String::new();
        for c in cases.iter().take(12) {
            let desc = c
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("case");
            let input_json = serde_json::to_string(c.get("input").unwrap_or(&serde_json::json!({})))
                .unwrap_or_else(|_| "{}".to_string());
            let expected_json = serde_json::to_string(c.get("expected").unwrap_or(&serde_json::Value::Null))
                .unwrap_or_else(|_| "null".to_string());
            tests.push_str(&format!(
                "assert {fn_name_py}(**__import__('json').loads({input_json:?})) == __import__('json').loads({expected_json:?}), {desc:?}\n"
            ));
        }
        tests.push_str(&format!("print('PASS: {} Exercism test(s) passed.')\n", cases.len().min(12)));
        (
            format!("def {fn_name_py}(**kwargs):\n    # TODO: implement {title}\n    raise NotImplementedError\n"),
            tests,
        )
    } else {
        let mut tests = String::from("import assert from 'node:assert/strict';\n");
        for c in cases.iter().take(12) {
            let desc = c
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("case");
            let input_json = serde_json::to_string(c.get("input").unwrap_or(&serde_json::json!({})))
                .unwrap_or_else(|_| "{}".to_string());
            let expected_json = serde_json::to_string(c.get("expected").unwrap_or(&serde_json::Value::Null))
                .unwrap_or_else(|_| "null".to_string());
            tests.push_str(&format!(
                "assert.deepEqual({first_prop}(...Object.values({input_json})), {expected_json}, {desc:?});\n"
            ));
        }
        tests.push_str(&format!(
            "console.log('PASS: {} Exercism test(s) passed.');\n",
            cases.len().min(12)
        ));
        (
            format!("export function {first_prop}(...args) {{\n  // TODO: implement {title}\n  throw new Error('Not implemented');\n}}\n"),
            tests,
        )
    };

    let slug = format!("exercism-{exercise}-{language}");
    let prompt_md = format!(
        "# {title}\n\nImported from official Exercism `problem-specifications` (`{exercise}`, MIT License).\n\nImplement function `{}` so all **{}** test case(s) pass.",
        if language == "python" { &fn_name_py } else { first_prop },
        cases.len().min(12)
    );

    let source_id = db::get_source_id_by_slug(conn, "exercism")?;
    let col_id = db::get_or_create_collection(
        conn,
        source_id,
        "Exercism Problem Specifications",
        Some("canonical-data.json"),
    )?;
    let origin_url = format!(
        "https://github.com/exercism/problem-specifications/tree/main/exercises/{exercise}"
    );

    conn.execute(
        "INSERT INTO assets (collection_id, title, asset_type, rel_path, meta_json)
         VALUES (?1, ?2, 'coding_task', ?3, ?4)",
        params![
            col_id,
            title,
            format!("exercism/{slug}"),
            serde_json::json!({ "language": language, "exercise": exercise }).to_string()
        ],
    )
    .map_err(|e| format!("Failed to insert Exercism asset: {e}"))?;
    let asset_id = conn.last_insert_rowid();

    conn.execute(
        "INSERT INTO coding_tasks
         (asset_id, slug, title, domain_tag, language, difficulty, prompt_md, starter_code, test_harness, reference_source, license, origin_url)
         VALUES (?1, ?2, ?3, 'stem', ?4, 'beginner', ?5, ?6, ?7, 'Exercism — problem-specifications (MIT)', 'MIT License', ?8)
         ON CONFLICT(slug) DO UPDATE SET
           prompt_md = excluded.prompt_md,
           starter_code = excluded.starter_code,
           test_harness = excluded.test_harness",
        params![
            asset_id,
            slug,
            title,
            language,
            prompt_md,
            starter_code,
            test_harness,
            origin_url
        ],
    )
    .map_err(|e| format!("Failed to save Exercism coding task: {e}"))?;

    let task_id: i64 = conn
        .query_row(
            "SELECT id FROM coding_tasks WHERE slug = ?1",
            params![slug],
            |row| row.get(0),
        )
        .map_err(|e| format!("Failed to lookup imported task ID: {e}"))?;
    Ok(task_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner;

    #[test]
    fn seed_labs_is_idempotent_and_reference_solutions_pass() {
        let conn = db::open_in_memory().unwrap();
        let first = seed_verified_coding_labs(&conn).unwrap();
        let second = seed_verified_coding_labs(&conn).unwrap();
        assert_eq!(first, 8);
        assert_eq!(second, 0);

        let tasks = db::list_coding_tasks(&conn, None, None).unwrap();
        assert_eq!(tasks.len(), 8);

        let t_path = tasks.iter().find(|t| t.slug == "owasp-path-traversal-guard").unwrap();
        let ref_path_sol = r#"
import os
def safe_join(base_dir: str, user_path: str) -> str:
    if not user_path or "\x00" in user_path or os.path.isabs(user_path):
        raise ValueError("Invalid path")
    root = os.path.realpath(base_dir)
    target = os.path.realpath(os.path.join(root, user_path))
    if os.path.commonpath([root, target]) != root:
        raise ValueError("Path traversal blocked")
    return target
"#;
        let r1 = runner::run_code("python", ref_path_sol, &t_path.test_harness, 5000).unwrap();
        assert!(r1.passed, "stderr: {}", r1.stderr);

        let t_hmac = tasks.iter().find(|t| t.slug == "owasp-constant-time-hmac").unwrap();
        let ref_hmac = "import hmac\ndef verify_token(a, b):\n    if not isinstance(a, str) or not isinstance(b, str) or not a or not b:\n        return False\n    return hmac.compare_digest(a, b)\n";
        let r2 = runner::run_code("python", ref_hmac, &t_hmac.test_harness, 5000).unwrap();
        assert!(r2.passed, "stderr: {}", r2.stderr);

        let t_twofer = tasks.iter().find(|t| t.slug == "exercism-two-fer").unwrap();
        let ref_js = "export function twoFer(name) { return `One for ${name || 'you'}, one for me.`; }";
        let r3 = runner::run_code("javascript", ref_js, &t_twofer.test_harness, 5000).unwrap();
        assert!(r3.passed, "stderr: {}", r3.stderr);

        // Verify the 4 Vulnerable-to-Patch labs FAIL on starter code (exploit succeeds) and PASS when patched
        let t_sqli = tasks.iter().find(|t| t.slug == "owasp-sqli-login-patch").unwrap();
        assert!(!runner::run_code("python", &t_sqli.starter_code, &t_sqli.test_harness, 5000).unwrap().passed);
        let ref_sqli = "def login_user(conn, username: str, password: str):\n    return conn.execute('SELECT id, role FROM users WHERE username = ? AND password = ?', (username, password)).fetchone()\n";
        let r4 = runner::run_code("python", ref_sqli, &t_sqli.test_harness, 5000).unwrap();
        assert!(r4.passed, "sqli stderr: {}", r4.stderr);

        let t_xss = tasks.iter().find(|t| t.slug == "owasp-xss-output-escape").unwrap();
        assert!(!runner::run_code("javascript", &t_xss.starter_code, &t_xss.test_harness, 5000).unwrap().passed);
        let ref_xss = "const esc = (s) => String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/\"/g,'&quot;').replace(/'/g,'&#39;');\nexport function renderComment(a, b) { return `<div class=\"comment\"><strong>${esc(a)}</strong>: ${esc(b)}</div>`; }";
        let r5 = runner::run_code("javascript", ref_xss, &t_xss.test_harness, 5000).unwrap();
        assert!(r5.passed, "xss stderr: {}", r5.stderr);

        let t_pwd = tasks.iter().find(|t| t.slug == "owasp-password-hash-upgrade").unwrap();
        assert!(!runner::run_code("python", &t_pwd.starter_code, &t_pwd.test_harness, 5000).unwrap().passed);
        let ref_pwd = "import os, hashlib, hmac\ndef hash_password(p: str) -> str:\n    s = os.urandom(16)\n    dk = hashlib.pbkdf2_hmac('sha256', p.encode('utf-8'), s, 100_000)\n    return f'{s.hex()}${dk.hex()}'\ndef verify_password(p: str, stored: str) -> bool:\n    sh, dh = stored.split('$', 1)\n    dk = hashlib.pbkdf2_hmac('sha256', p.encode('utf-8'), bytes.fromhex(sh), 100_000)\n    return hmac.compare_digest(dk.hex(), dh)\n";
        let r6 = runner::run_code("python", ref_pwd, &t_pwd.test_harness, 5000).unwrap();
        assert!(r6.passed, "pwd stderr: {}", r6.stderr);

        let t_ssrf = tasks.iter().find(|t| t.slug == "owasp-ssrf-ip-guard").unwrap();
        assert!(!runner::run_code("python", &t_ssrf.starter_code, &t_ssrf.test_harness, 5000).unwrap().passed);
        let ref_ssrf = "import ipaddress\nfrom urllib.parse import urlparse\ndef is_safe_outbound_url(url: str) -> bool:\n    if not isinstance(url, str) or not url:\n        return False\n    p = urlparse(url)\n    if p.scheme not in ('http', 'https') or not p.hostname:\n        return False\n    host = p.hostname.lower()\n    if host == 'localhost' or host.endswith('.local'):\n        return False\n    try:\n        ip = ipaddress.ip_address(host)\n    except ValueError:\n        return True\n    return not (ip.is_loopback or ip.is_private or ip.is_link_local or ip.is_multicast or ip.is_unspecified or ip.is_reserved)\n";
        let r7 = runner::run_code("python", ref_ssrf, &t_ssrf.test_harness, 5000).unwrap();
        assert!(r7.passed, "ssrf stderr: {}", r7.stderr);
    }

    #[test]
    fn import_exercism_json_generates_runnable_task() {
        let conn = db::open_in_memory().unwrap();
        let sample = r#"{
            "exercise": "two-fer",
            "cases": [
                {"description": "no name given", "property": "twoFer", "input": {"name": null}, "expected": "One for you, one for me."},
                {"description": "a name given", "property": "twoFer", "input": {"name": "Alice"}, "expected": "One for Alice, one for me."}
            ]
        }"#;
        let task_id = import_exercism_canonical_json(&conn, sample, "javascript").unwrap();
        let task = db::get_coding_task(&conn, task_id).unwrap();
        assert_eq!(task.slug, "exercism-two-fer-javascript");
        assert!(task.test_harness.contains("assert.deepEqual"));
    }
}
