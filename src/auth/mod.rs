use std::path::PathBuf;

pub struct KimiAuth {
    token: Option<String>,
}

impl KimiAuth {
    pub fn new() -> Self {
        Self { token: Self::load_token() }
    }

    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    pub fn reload(&mut self) {
        self.token = Self::load_token();
    }

    fn load_token() -> Option<String> {
        let path = Self::config_path();
        let content = match std::fs::read_to_string(&path) {
            Ok(c) => c,
            Err(e) => {
                crate::diagnose::log_error(&format!("unable to read settings at {}", path.display()), e);
                return None;
            }
        };
        let settings: serde_json::Value = match serde_json::from_str(&content) {
            Ok(v) => v,
            Err(e) => {
                crate::diagnose::log_error("unable to parse settings JSON", e);
                return None;
            }
        };
        let token = settings.get("kimi_auth_token")?.as_str()?;
        let cleaned = token.trim();
        if cleaned.is_empty() { None } else { Some(cleaned.to_string()) }
    }

    pub fn config_path() -> PathBuf {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(appdata)
            .join("KimiCodeUsageMonitor")
            .join("settings.json")
    }
}
