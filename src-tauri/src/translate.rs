use crate::ai;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Duration;

const MYMEMORY_CHUNK_LIMIT_BYTES: usize = 420;
const USER_AGENT: &str = "HardcorezLearn/0.4.0 (Personal Offline Study Desk)";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationResult {
    pub asset_id: i64,
    pub target_lang: String,
    pub source_lang: String,
    pub provider: String,
    pub pairs: BTreeMap<String, String>,
    pub cached_count: usize,
    pub translated_count: usize,
    pub total_requested: usize,
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlossaryTerm {
    pub term: String,
    pub meaning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SentenceExplanation {
    pub original: String,
    pub translated: String,
    pub target_lang: String,
    pub provider: String,
    pub summary: String,
    pub terms: Vec<GlossaryTerm>,
}

pub fn validate_lang_code(code: &str) -> Result<String, String> {
    let trimmed = code.trim();
    let ok = trimmed.len() >= 2
        && trimmed.len() <= 8
        && trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-');
    if !ok {
        return Err(format!("Invalid language code: '{code}'"));
    }
    Ok(trimmed.to_string())
}

pub fn list_asset_translation_langs(conn: &Connection, asset_id: i64) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT target_lang FROM asset_translations WHERE asset_id = ?1 ORDER BY target_lang ASC",
        )
        .map_err(|e| format!("Failed to prepare translation langs query: {e}"))?;
    let rows: Vec<String> = stmt
        .query_map(params![asset_id], |row| row.get(0))
        .map_err(|e| format!("Failed to query translation langs: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to collect translation langs: {e}"))?;
    Ok(rows)
}

pub fn get_cached_translation(
    conn: &Connection,
    asset_id: i64,
    target_lang: &str,
) -> Result<Option<TranslationResult>, String> {
    let row: Option<(String, String, String)> = conn
        .query_row(
            "SELECT source_lang, provider, pairs_json
             FROM asset_translations
             WHERE asset_id = ?1 AND target_lang = ?2",
            params![asset_id, target_lang.trim()],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(|e| format!("Failed to query cached translation: {e}"))?;

    let Some((source_lang, provider, pairs_json)) = row else {
        return Ok(None);
    };
    let pairs: BTreeMap<String, String> = serde_json::from_str(&pairs_json).unwrap_or_default();
    let count = pairs.len();
    Ok(Some(TranslationResult {
        asset_id,
        target_lang: target_lang.trim().to_string(),
        source_lang,
        provider,
        pairs,
        cached_count: count,
        translated_count: 0,
        total_requested: count,
        warning: None,
    }))
}

pub fn save_cached_translation(
    conn: &Connection,
    asset_id: i64,
    target_lang: &str,
    source_lang: &str,
    provider: &str,
    pairs: &BTreeMap<String, String>,
) -> Result<(), String> {
    let json = serde_json::to_string(pairs)
        .map_err(|e| format!("Failed to serialize translation cache: {e}"))?;
    conn.execute(
        "INSERT INTO asset_translations (asset_id, target_lang, source_lang, provider, pairs_json, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(asset_id, target_lang) DO UPDATE SET
           source_lang = excluded.source_lang,
           provider = excluded.provider,
           pairs_json = excluded.pairs_json,
           created_at = excluded.created_at",
        params![
            asset_id,
            target_lang.trim(),
            source_lang.trim(),
            provider,
            json,
            Utc::now().to_rfc3339()
        ],
    )
    .map_err(|e| format!("Failed to persist translation cache: {e}"))?;
    Ok(())
}

pub fn chunk_sentences_by_bytes(sentences: &[String], max_bytes: usize) -> Vec<Vec<String>> {
    let mut chunks = Vec::new();
    let mut cur: Vec<String> = Vec::new();
    let mut cur_len = 0usize;

    for s in sentences {
        let trimmed = s.trim();
        if trimmed.is_empty() {
            continue;
        }
        // Conservative UTF-8 byte estimate for query-parameter safety
        let add_len = trimmed.len() + if cur.is_empty() { 0 } else { 3 };
        if !cur.is_empty() && cur_len + add_len > max_bytes {
            chunks.push(cur);
            cur = Vec::new();
            cur_len = 0;
        }
        cur.push(trimmed.to_string());
        cur_len += trimmed.len() + 3;
    }
    if !cur.is_empty() {
        chunks.push(cur);
    }
    chunks
}

fn build_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {e}"))
}

async fn translate_via_ollama(
    ollama_url: &str,
    model: &str,
    source_lang: &str,
    target_lang: &str,
    missing: &[String],
) -> Result<BTreeMap<String, String>, String> {
    let base = ai::validate_local_ollama_url(ollama_url)?;
    let client = build_client(60)?;
    let mut out = BTreeMap::new();

    for batch in missing.chunks(6) {
        let input_json = serde_json::to_string(batch).unwrap_or_else(|_| "[]".into());
        let prompt = format!(
            "Translate each sentence in the JSON array from '{source_lang}' to '{target_lang}'. \
             Keep technical identifiers (like SQL, XSS, SSRF, HTTP, JWT, CWE-200) intact. \
             Respond ONLY with a valid JSON array of exactly {} translated strings in the same order.\n\nInput:\n{input_json}",
            batch.len()
        );
        let body = serde_json::json!({
            "model": model,
            "prompt": prompt,
            "stream": false,
            "format": "json"
        });
        let resp = client
            .post(format!("{base}/api/generate"))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("Local Ollama unreachable: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Local Ollama returned HTTP {}", resp.status()));
        }
        let val: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| format!("Invalid Ollama response: {e}"))?;
        let raw_text = val.get("response").and_then(|v| v.as_str()).unwrap_or("");
        let arr: Vec<String> = serde_json::from_str(raw_text)
            .map_err(|e| format!("Ollama did not return a JSON string array: {e}"))?;
        if arr.len() != batch.len() {
            return Err("Ollama returned mismatched sentence count.".into());
        }
        for (src, tr) in batch.iter().zip(arr) {
            out.insert(src.clone(), tr.trim().to_string());
        }
    }
    Ok(out)
}

async fn mymemory_single(
    client: &reqwest::Client,
    text: &str,
    langpair: &str,
) -> Result<String, (bool, String)> {
    let resp = client
        .get("https://api.mymemory.translated.net/get")
        .query(&[("q", text), ("langpair", langpair)])
        .send()
        .await
        .map_err(|e| (false, format!("Network error contacting translation API: {e}")))?;

    if resp.status().as_u16() == 429 {
        return Err((
            true,
            "Free MyMemory daily quota reached — saved completed translations offline. Enable local Ollama in Settings for unlimited offline translation.".into(),
        ));
    }
    if !resp.status().is_success() {
        return Err((false, format!("Translation API returned HTTP {}.", resp.status())));
    }
    let val: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| (false, format!("Invalid translation JSON: {e}")))?;
    let status = val.get("responseStatus").and_then(|v| v.as_i64()).unwrap_or(200);
    let translated = val
        .get("responseData")
        .and_then(|v| v.get("translatedText"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if status == 429 || translated.starts_with("MYMEMORY WARNING") {
        return Err((
            true,
            "Free MyMemory daily quota reached — saved completed translations offline. Enable local Ollama in Settings for unlimited offline translation.".into(),
        ));
    }
    Ok(translated)
}

async fn translate_via_mymemory(
    source_lang: &str,
    target_lang: &str,
    missing: &[String],
) -> Result<(BTreeMap<String, String>, Option<String>), String> {
    let client = build_client(20)?;
    let src = if source_lang.eq_ignore_ascii_case(target_lang) {
        if target_lang.to_lowercase().starts_with("en") {
            "id"
        } else {
            "en"
        }
    } else {
        source_lang
    };
    let langpair = format!("{src}|{target_lang}");
    let chunks = chunk_sentences_by_bytes(missing, MYMEMORY_CHUNK_LIMIT_BYTES);
    let mut out = BTreeMap::new();
    let mut warning = None;

    for chunk in chunks {
        let joined = chunk.join("\n");
        match mymemory_single(&client, &joined, &langpair).await {
            Ok(tr_block) => {
                let lines: Vec<&str> = tr_block
                    .split('\n')
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .collect();
                if lines.len() == chunk.len() {
                    for (orig, tr) in chunk.iter().zip(lines) {
                        out.insert(orig.clone(), tr.to_string());
                    }
                } else {
                    for orig in chunk {
                        match mymemory_single(&client, &orig, &langpair).await {
                            Ok(single) => {
                                out.insert(orig, single);
                            }
                            Err((quota, msg)) => {
                                if quota {
                                    warning = Some(msg);
                                    return Ok((out, warning));
                                }
                            }
                        }
                    }
                }
            }
            Err((quota, msg)) => {
                if quota {
                    warning = Some(msg);
                    break;
                }
                if out.is_empty() {
                    return Err(msg);
                }
                warning = Some(msg);
                break;
            }
        }
    }

    Ok((out, warning))
}

pub async fn translate_missing_sentences(
    ai_enabled: bool,
    ollama_url: &str,
    ollama_model: &str,
    source_lang: &str,
    target_lang: &str,
    missing: &[String],
) -> Result<(BTreeMap<String, String>, String, Option<String>), String> {
    if missing.is_empty() {
        return Ok((BTreeMap::new(), "cache".into(), None));
    }
    let clean_target = validate_lang_code(target_lang)?;
    let clean_src = validate_lang_code(source_lang).unwrap_or_else(|_| "en".into());

    let mut fallback_note = None;
    if ai_enabled {
        match translate_via_ollama(ollama_url, ollama_model, &clean_src, &clean_target, missing)
            .await
        {
            Ok(map) => return Ok((map, format!("ollama:{ollama_model}"), None)),
            Err(err) => {
                fallback_note = Some(format!("Ollama unavailable ({err}); used MyMemory fallback."));
            }
        }
    }

    let (map, warning) = translate_via_mymemory(&clean_src, &clean_target, missing).await?;
    let merged_warn = match (fallback_note, warning) {
        (Some(a), Some(b)) => Some(format!("{a} {b}")),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    Ok((map, "mymemory".into(), merged_warn))
}

pub fn match_offline_glossary(original: &str, target_lang: &str) -> Vec<GlossaryTerm> {
    let lower = original.to_lowercase();
    let use_id = target_lang.to_lowercase().starts_with("id");

    const TERMS: &[(&str, &str, &str)] = &[
        ("broken access control", "Celah ketika pengguna bisa mengakses data atau aksi di luar hak izinnya (mis. baca akun orang lain).", "Flaw where users can access data or perform actions outside their intended permissions."),
        ("access control", "Mekanisme server untuk memastikan setiap request punya hak izin yang sah.", "Server-side enforcement ensuring every request is authorized."),
        ("least privilege", "Prinsip memberi hak akses seminimal mungkin yang memang dibutuhkan untuk tugas tertentu.", "Granting only the minimum permissions required for a task."),
        ("deny by default", "Menolak semua akses secara bawaan kecuali ada aturan izin eksplisit yang memperbolehkannya.", "Rejecting all access unless explicitly permitted by policy."),
        ("idor", "Insecure Direct Object Reference — celah mengubah ID di URL/API untuk membuka data milik orang lain.", "Modifying an object identifier in a request to access another user's record."),
        ("cors", "Cross-Origin Resource Sharing — aturan browser yang menentukan origin mana yang boleh membaca respons API.", "Browser policy controlling which cross-origin sites may read API responses."),
        ("csrf", "Cross-Site Request Forgery — memaksa browser korban mengirim request sah tanpa disadari.", "Tricking a victim's browser into sending an authenticated request unintentionally."),
        ("xss", "Cross-Site Scripting — menyuntikkan skrip berbahaya ke halaman web karena output tidak di-escape.", "Injecting executable script into web output due to missing context-aware escaping."),
        ("sql injection", "Menyisipkan perintah SQL lewat input pengguna karena query dibangun dengan penggabungan string.", "Injecting SQL commands through untrusted input concatenated into queries."),
        ("parameterized", "Memisahkan template query SQL dan data input (placeholder `?`) agar input tidak dieksekusi sebagai SQL.", "Separating SQL structure from user data via placeholders so input is never parsed as SQL."),
        ("ssrf", "Server-Side Request Forgery — memaksa server melakukan HTTP request ke alamat internal/metadata.", "Tricking a server into fetching attacker-chosen internal or cloud metadata URLs."),
        ("path traversal", "Memakai `../` atau path absolut untuk membaca/menulis file di luar folder yang diizinkan.", "Using `../` or absolute paths to escape an intended directory boundary."),
        ("jwt", "JSON Web Token — token bertanda tangan untuk membawa klaim identitas; wajib verifikasi signature dan masa berlaku.", "Signed token carrying identity claims; signature, algorithm, and expiry must be verified server-side."),
        ("salt", "Nilai acak unik per password yang digabung sebelum di-hash agar password sama menghasilkan hash berbeda.", "Unique random bytes combined with each password before hashing to block rainbow tables."),
        ("pbkdf2", "Key Derivation Function yang sengaja diperlambat dengan iterasi tinggi untuk hashing password.", "Slow, iterated Key Derivation Function used to protect stored passwords."),
        ("argon2", "Algoritma hashing password modern (memory-hard) yang direkomendasikan OWASP.", "OWASP-recommended modern memory-hard password hashing algorithm."),
        ("hash", "Ringkasan kriptografis satu arah dari data; untuk password wajib memakai salt dan KDF lambat.", "One-way cryptographic digest; passwords require salted slow KDFs."),
        ("entropy", "Tingkat keacakan yang cukup kuat agar token/kunci tidak mudah ditebak penyerang.", "Measure of unpredictability needed so secrets and tokens cannot be guessed."),
        ("tls", "Transport Layer Security — enkripsi koneksi jaringan (HTTPS) agar data tidak dikirim plaintext.", "Cryptographic protocol protecting data in transit (HTTPS) against eavesdropping."),
        ("cookie", "Data kecil di browser untuk sesi; lindungi dengan `HttpOnly`, `Secure`, dan `SameSite`.", "Browser-stored state often carrying sessions; protect with HttpOnly, Secure, and SameSite."),
        ("samesite", "Atribut cookie untuk membatasi pengiriman cookie lintas situs guna meredam CSRF.", "Cookie attribute restricting cross-site transmission to mitigate CSRF."),
        ("csp", "Content Security Policy — header HTTP untuk membatasi sumber skrip/resource yang boleh dijalankan browser.", "HTTP response header restricting which scripts and resources a browser may load."),
        ("rate limit", "Membatasi jumlah request per waktu tertentu agar brute-force dan abuse otomatis terhenti.", "Capping request frequency to slow down brute-force and automated abuse."),
        ("authentication", "Memverifikasi siapa pengguna tersebut (identitas), misalnya lewat password atau passkey.", "Verifying who a user is (identity), e.g., via password or passkey."),
        ("authorization", "Memverifikasi apa yang boleh dilakukan pengguna yang sudah login terhadap suatu resource.", "Verifying what an authenticated user is permitted to do on a resource."),
        ("integrity", "Jaminan bahwa data, update, atau kode tidak diubah diam-diam oleh pihak tak berwenang.", "Assurance that data, code, or updates have not been tampered with."),
        ("cwe", "Common Weakness Enumeration — katalog kode standar jenis kelemahan software (mis. CWE-89 SQLi).", "Standard taxonomy ID for a class of software weakness."),
        ("cve", "Common Vulnerabilities and Exposures — ID publik untuk kerentanan spesifik pada produk tertentu.", "Public identifier for a specific known vulnerability in a software product."),
        ("asvs", "Application Security Verification Standard — checklist persyaratan keamanan aplikasi yang bisa diuji.", "OWASP's testable checklist of application security verification requirements."),
        ("wstg", "Web Security Testing Guide — panduan metodologi pengujian keamanan aplikasi web dari OWASP.", "OWASP's methodology guide for web application security testing."),
        ("dns rebinding", "Trik mengubah hasil resolusi DNS setelah pengecekan awal agar request berbelok ke IP internal.", "Changing DNS resolution after validation so a subsequent connection hits an internal IP."),
        ("toctou", "Time-of-Check to Time-of-Use — kondisi race antara saat data dicek dan saat benar-benar dipakai.", "Race condition where state changes between validation and execution."),
        ("loopback", "Alamat jaringan lokal menuju mesin itu sendiri (`127.0.0.1` / `::1`).", "Network address referring back to the local machine itself."),
        ("link-local", "Alamat jaringan khusus lokal/metadata cloud seperti `169.254.169.254` yang tidak boleh diakses user.", "Non-routable local address range often hosting cloud metadata (`169.254.169.254`)."),
        ("sandbox", "Lingkungan eksekusi terisolasi dengan batas waktu/akses agar kode tak tepercaya tidak merusak sistem.", "Isolated runtime with strict limits to contain untrusted code execution."),
        ("encryption", "Mengubah data menjadi ciphertext agar hanya pemilik kunci yang sah yang dapat membacanya.", "Reversible transformation protecting confidentiality so only key holders can read data."),
        ("ownership", "Aturan Rust bahwa setiap nilai punya tepat satu pemilik; memori otomatis dilepas saat pemilik keluar scope.", "Rust rule giving each value a single owner; dropped automatically when out of scope."),
        ("borrowing", "Meminjam referensi data di Rust tanpa mengambil kepemilikan (banyak reader atau satu writer).", "Referencing data in Rust without taking ownership (shared or exclusive borrow)."),
        ("lifetime", "Jaminan waktu-kompilasi di Rust agar referensi tidak pernah menunjuk ke data yang sudah dihapus.", "Compile-time region ensuring references never dangle."),
        ("shell", "Antarmuka baris perintah (Bash/PowerShell) untuk menjalankan program dan mengotomatisasi sistem.", "Command-line interpreter used to launch programs and script workflows."),
        ("pipe", "Menghubungkan output teks satu perintah langsung menjadi input perintah berikutnya (`|`).", "Streaming one command's stdout directly into the next command's stdin."),
    ];

    let mut out = Vec::new();
    for (term, meaning_id, meaning_en) in TERMS {
        if lower.contains(term) {
            out.push(GlossaryTerm {
                term: term.to_string(),
                meaning: if use_id { meaning_id } else { meaning_en }.to_string(),
            });
            if out.len() >= 5 {
                break;
            }
        }
    }
    out
}

pub async fn explain_sentence(
    ai_enabled: bool,
    ollama_url: &str,
    ollama_model: &str,
    original: &str,
    translated: &str,
    target_lang: &str,
) -> Result<SentenceExplanation, String> {
    let terms = match_offline_glossary(original, target_lang);
    let use_id = target_lang.to_lowercase().starts_with("id");

    if ai_enabled {
        if let Ok(base) = ai::validate_local_ollama_url(ollama_url) {
            let prompt = if use_id {
                format!(
                    "Jelaskan kalimat teknis berikut dalam bahasa Indonesia yang natural dan mudah dipahami (2-3 kalimat saja, tanpa pembukaan panjang). \
                     Fokus meluruskan makna kalau terjemahan otomatis terasa kaku.\n\nAsli: {original}\nTerjemahan sementara: {translated}"
                )
            } else {
                format!(
                    "Explain this technical sentence simply in '{target_lang}' (2-3 clear sentences, no preamble), \
                     clarifying any awkward wording in the machine translation.\n\nOriginal: {original}\nDraft translation: {translated}"
                )
            };
            if let Ok(client) = build_client(45) {
                if let Ok(resp) = client
                    .post(format!("{base}/api/generate"))
                    .json(&serde_json::json!({
                        "model": ollama_model,
                        "prompt": prompt,
                        "stream": false
                    }))
                    .send()
                    .await
                {
                    if resp.status().is_success() {
                        if let Ok(val) = resp.json::<serde_json::Value>().await {
                            let text = val
                                .get("response")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .trim();
                            if !text.is_empty() {
                                return Ok(SentenceExplanation {
                                    original: original.to_string(),
                                    translated: translated.to_string(),
                                    target_lang: target_lang.to_string(),
                                    provider: format!("ollama:{ollama_model}"),
                                    summary: text.to_string(),
                                    terms,
                                });
                            }
                        }
                    }
                }
            }
        }
    }

    let summary = if !terms.is_empty() {
        let matched = terms
            .iter()
            .map(|t| t.term.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        if use_id {
            format!(
                "Kalimat asli mengandung istilah kunci: {matched}. Lihat arti setiap istilah di bawah, lalu bandingkan dengan kalimat aslinya agar makna teknisnya tidak meleset."
            )
        } else {
            format!(
                "The original sentence contains key technical terms: {matched}. Compare their definitions below with the exact original wording."
            )
        }
    } else if use_id {
        "Bandingkan terjemahan dengan kalimat asli di atas. Untuk penjelasan konteks mendalam secara offline penuh, aktifkan Ollama lokal di menu Sumber & Pengaturan.".to_string()
    } else {
        "Compare the translation with the verbatim original above. For deeper plain-language explanations offline, enable local Ollama in Sources & Settings.".to_string()
    };

    Ok(SentenceExplanation {
        original: original.to_string(),
        translated: translated.to_string(),
        target_lang: target_lang.to_string(),
        provider: "offline-glossary".into(),
        summary,
        terms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, CreateAssetInput, CreateCollectionInput};

    #[test]
    fn translation_cache_persists_and_lists_langs() {
        let conn = db::open_in_memory().unwrap();
        let sid = db::get_source_id_by_slug(&conn, "owasp").unwrap();
        let cid = db::create_collection(
            &conn,
            CreateCollectionInput {
                source_id: sid,
                title: "Test Col".into(),
                external_id: None,
                version_label: None,
                local_root_path: None,
            },
        )
        .unwrap();
        let aid = db::create_asset(
            &conn,
            CreateAssetInput {
                collection_id: cid,
                title: "Test".into(),
                asset_type: "markdown".into(),
                rel_path: "t.md".into(),
                checksum_sha256: None,
                meta_json: None,
                index_body: None,
                index_locator: None,
            },
        )
        .unwrap();

        let mut pairs = BTreeMap::new();
        pairs.insert("Hello world.".into(), "Halo dunia.".into());
        save_cached_translation(&conn, aid, "id", "en", "mymemory", &pairs).unwrap();

        let langs = list_asset_translation_langs(&conn, aid).unwrap();
        assert_eq!(langs, vec!["id".to_string()]);
        let cached = get_cached_translation(&conn, aid, "id").unwrap().unwrap();
        assert_eq!(cached.pairs.get("Hello world.").map(String::as_str), Some("Halo dunia."));
    }

    #[test]
    fn offline_glossary_matches_cybersec_terms_in_id_and_en() {
        let hits_id = match_offline_glossary(
            "Broken Access Control violates least privilege and allows SSRF.",
            "id",
        );
        assert!(hits_id.iter().any(|t| t.term == "broken access control"));
        assert!(hits_id.iter().any(|t| t.term == "least privilege"));
        assert!(hits_id.iter().any(|t| t.term == "ssrf"));

        let hits_en = match_offline_glossary("Use parameterized queries.", "en");
        assert!(hits_en.iter().any(|t| t.term == "parameterized"));
    }

    #[test]
    fn chunk_sentences_respects_byte_limit() {
        let sentences: Vec<String> = (0..10).map(|i| format!("Sentence number {i} is moderately long for chunk testing.")).collect();
        let chunks = chunk_sentences_by_bytes(&sentences, 150);
        assert!(chunks.len() >= 3);
        let total: usize = chunks.iter().map(|c| c.len()).sum();
        assert_eq!(total, 10);
    }
}
