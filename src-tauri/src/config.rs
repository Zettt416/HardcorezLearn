use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_LIBRARY_DIR: &str = r"D:\HardcorezLearnData";

fn default_ollama_url() -> String {
    "http://127.0.0.1:11434".to_string()
}

fn default_ai_model() -> String {
    "llama3.2:3b".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub library_dir: String,
    pub language: String,
    pub theme: String,
    pub daily_new_limit: i64,
    pub daily_review_limit: i64,
    pub leech_threshold: i64,
    pub desired_retention: f64,
    #[serde(default)]
    pub ai_enabled: bool,
    #[serde(default = "default_ollama_url")]
    pub ai_ollama_url: String,
    #[serde(default = "default_ai_model")]
    pub ai_model: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            library_dir: DEFAULT_LIBRARY_DIR.to_string(),
            language: "en".to_string(),
            theme: "light".to_string(),
            daily_new_limit: 20,
            daily_review_limit: 100,
            leech_threshold: 5,
            desired_retention: 0.90,
            ai_enabled: false,
            ai_ollama_url: default_ollama_url(),
            ai_model: default_ai_model(),
        }
    }
}

impl AppSettings {
    pub fn validate_and_normalize(&mut self) -> Result<(), String> {
        let dir = self.library_dir.trim();
        if dir.is_empty() {
            return Err("Library directory cannot be empty.".to_string());
        }
        self.library_dir = dir.to_string();

        if self.language != "en" && self.language != "id" {
            self.language = "en".to_string();
        }
        if self.theme != "light" && self.theme != "dark" {
            self.theme = "light".to_string();
        }
        self.daily_new_limit = self.daily_new_limit.clamp(1, 500);
        self.daily_review_limit = self.daily_review_limit.clamp(1, 1000);
        self.leech_threshold = self.leech_threshold.clamp(2, 50);
        self.desired_retention = self.desired_retention.clamp(0.75, 0.98);
        if self.ai_ollama_url.trim().is_empty() {
            self.ai_ollama_url = default_ollama_url();
        }
        if self.ai_model.trim().is_empty() {
            self.ai_model = default_ai_model();
        }
        Ok(())
    }

    pub fn db_path(&self) -> PathBuf {
        PathBuf::from(&self.library_dir).join("hardcorez_learn.db")
    }
}

pub fn settings_file_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("HardcorezLearn").join("settings.json")
}

pub fn ensure_library_dirs(library_dir: &str) -> Result<PathBuf, String> {
    let root = Path::new(library_dir);
    let media = root.join("media");
    fs::create_dir_all(&media).map_err(|e| {
        format!(
            "Failed to create library directory '{}': {e}",
            root.display()
        )
    })?;
    Ok(root.to_path_buf())
}

pub fn load_settings() -> AppSettings {
    let path = settings_file_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return AppSettings::default();
    };
    match serde_json::from_str::<AppSettings>(&raw) {
        Ok(mut parsed) => {
            let _ = parsed.validate_and_normalize();
            parsed
        }
        Err(_) => AppSettings::default(),
    }
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let path = settings_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create settings directory: {e}"))?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Failed to write settings file: {e}"))
}
