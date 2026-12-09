use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub search_engine: String,
    pub homepage: String,
    pub sidebar_left: bool,
    pub block_ads: bool,
    pub dark_mode: bool,
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
    #[serde(default)]
    pub last_tabs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub ts: i64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            search_engine: "https://duckduckgo.com/?q={}".into(),
            homepage: "about:blank".into(),
            sidebar_left: true,
            block_ads: true,
            dark_mode: false,
            bookmarks: vec![],
            history: vec![],
            last_tabs: vec![],
        }
    }
}

impl Config {
    fn dir() -> Option<PathBuf> {
        ProjectDirs::from("app", "search-browser", "search-browser").map(|d| d.config_dir().to_path_buf())
    }

    fn path() -> Option<PathBuf> {
        Self::dir().map(|d| d.join("config.json"))
    }

    pub fn load() -> Self {
        Self::path()
            .and_then(|p| fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(dir) = Self::dir() else { return };
        let _ = fs::create_dir_all(&dir);
        if let Some(path) = Self::path() {
            if let Ok(s) = serde_json::to_string_pretty(self) {
                let _ = fs::write(path, s);
            }
        }
    }

    pub fn add_history(&mut self, title: String, url: String) {
        if url.is_empty() || url == "about:blank" { return; }
        let ts = chrono::Utc::now().timestamp();
        if self.history.first().map(|h| h.url.as_str()) == Some(url.as_str()) {
            if let Some(h) = self.history.first_mut() { h.ts = ts; h.title = title; }
        } else {
            self.history.insert(0, HistoryEntry { title, url, ts });
        }
        self.history.truncate(500);
    }
}
