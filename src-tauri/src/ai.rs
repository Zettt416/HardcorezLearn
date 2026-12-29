use serde::{Deserialize, Serialize};
use std::time::Duration;

const MAX_EXCERPT_CHARS: usize = 12_000;
const MIN_QUOTE_CHARS: usize = 12;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifiedAiCandidate {
    pub item_type: String,
    pub prompt: String,
    pub answer: String,
    pub verbatim_quote: String,
    pub locator_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiDraftReport {
    pub created_drafts: i64,
    pub rejected_ungrounded: i64,
    pub created_ids: Vec<i64>,
}

pub fn validate_local_ollama_url(url: &str) -> Result<String, String> {
    let trimmed = url.trim().trim_end_matches('/');
    if trimmed.starts_with("http://127.0.0.1:") || trimmed.starts_with("http://localhost:") {
        Ok(trimmed.to_string())
    } else {
        Err("For privacy and zero-credential safety, local AI only allows http://127.0.0.1:<port> or http://localhost:<port>.".to_string())
    }
}

fn normalize_ws(input: &str) -> String {
    input
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn verify_grounding(source_text: &str, verbatim_quote: &str) -> bool {
    let norm_quote = normalize_ws(verbatim_quote);
    if norm_quote.len() < MIN_QUOTE_CHARS {
        return false;
    }
    let norm_source = normalize_ws(source_text);
    norm_source.contains(&norm_quote)
}

fn strip_code_fences(raw: &str) -> &str {
    let trimmed = raw.trim();
    if let Some(after_start) = trimmed.strip_prefix("```json") {
        after_start.trim().strip_suffix("```").unwrap_or(after_start).trim()
    } else if let Some(after_start) = trimmed.strip_prefix("```") {
        after_start.trim().strip_suffix("```").unwrap_or(after_start).trim()
    } else {
        trimmed
    }
}

pub fn parse_and_verify_ai_candidates(
    source_text: &str,
    raw_output: &str,
) -> (Vec<VerifiedAiCandidate>, i64) {
    let cleaned = strip_code_fences(raw_output);
    let Ok(value) = serde_json::from_str::<serde_json::Value>(cleaned) else {
        return (Vec::new(), 0);
    };

    let arr = if let Some(a) = value.as_array() {
        a.clone()
    } else if let Some(a) = value.get("cards").and_then(|v| v.as_array()) {
        a.clone()
    } else {
        return (Vec::new(), 0);
    };

    let mut accepted = Vec::new();
    let mut rejected = 0i64;

    for item in arr {
        let prompt = item
            .get("prompt")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let answer = item
            .get("answer")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let quote = item
            .get("verbatim_quote")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let item_type = item
            .get("item_type")
            .and_then(|v| v.as_str())
            .unwrap_or("flashcard")
            .trim()
            .to_string();
        let section = item
            .get("section")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let valid_type = matches!(item_type.as_str(), "flashcard" | "cloze");
        if prompt.is_empty()
            || answer.is_empty()
            || quote.is_empty()
            || !valid_type
            || !verify_grounding(source_text, &quote)
        {
            rejected += 1;
            continue;
        }

        let locator_json = match section {
            Some(sec) => serde_json::json!({ "section": sec }).to_string(),
            None => "{}".to_string(),
        };

        accepted.push(VerifiedAiCandidate {
            item_type,
            prompt,
            answer,
            verbatim_quote: quote,
            locator_json,
        });
    }

    (accepted, rejected)
}

pub async fn request_ollama_drafts(
    ollama_url: &str,
    model: &str,
    asset_title: &str,
    source_text: &str,
) -> Result<String, String> {
    let base_url = validate_local_ollama_url(ollama_url)?;
    let excerpt: String = source_text.chars().take(MAX_EXCERPT_CHARS).collect();
    let prompt = format!(
        "You generate strictly grounded study flashcards ONLY from the source excerpt below.\n\
         Return ONLY valid JSON: {{\"cards\":[{{\"item_type\":\"flashcard\",\"prompt\":\"...\",\"answer\":\"...\",\"verbatim_quote\":\"EXACT substring copied verbatim from the excerpt\",\"section\":\"optional heading\"}}]}}.\n\
         Generate at most 3 cards. Never invent facts outside the excerpt.\n\n\
         Source Title: {asset_title}\n\
         Excerpt:\n{excerpt}"
    );

    let endpoint = format!("{base_url}/api/generate");
    let body = serde_json::json!({
        "model": model.trim(),
        "prompt": prompt,
        "stream": false,
        "format": "json"
    });

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| format!("Failed to build local AI HTTP client: {e}"))?;

    let resp = client
        .post(&endpoint)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Could not reach local Ollama at '{endpoint}': {e}"))?;

    if !resp.status().is_success() {
        return Err(format!(
            "Local Ollama returned HTTP {}.",
            resp.status()
        ));
    }

    let json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Invalid JSON response from Ollama: {e}"))?;
    json.get("response")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "Ollama response missing 'response' field.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_ollama_url_guard_blocks_remote_hosts() {
        assert!(validate_local_ollama_url("http://127.0.0.1:11434").is_ok());
        assert!(validate_local_ollama_url("http://localhost:11434/").is_ok());
        assert!(validate_local_ollama_url("https://api.openai.com/v1").is_err());
        assert!(validate_local_ollama_url("http://10.0.0.5:11434").is_err());
    }

    #[test]
    fn verify_grounding_accepts_verbatim_and_rejects_hallucinations() {
        let src = "The Govern (GV) Function establishes and monitors the organization's cybersecurity risk management strategy.";
        assert!(verify_grounding(
            src,
            "establishes and monitors the organization's cybersecurity risk management"
        ));
        assert!(!verify_grounding(
            src,
            "This sentence was hallucinated by the model."
        ));
        assert!(!verify_grounding(src, "short"));
    }

    #[test]
    fn parse_and_verify_drops_ungrounded_candidates() {
        let src = "# Access Control\nDeny by default except for public resources across all endpoints.";
        let llm_out = r#"```json
        {"cards":[
            {"item_type":"flashcard","prompt":"What should access control do by default?","answer":"Deny by default","verbatim_quote":"Deny by default except for public resources","section":"Access Control"},
            {"item_type":"flashcard","prompt":"Fake?","answer":"Fake","verbatim_quote":"Completely invented quote not in the document"}
        ]}
        ```"#;
        let (ok, rejected) = parse_and_verify_ai_candidates(src, llm_out);
        assert_eq!(ok.len(), 1);
        assert_eq!(rejected, 1);
        assert!(ok[0].locator_json.contains("Access Control"));
    }
}
