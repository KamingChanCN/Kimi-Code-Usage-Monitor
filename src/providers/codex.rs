use crate::models::UsageData;
use crate::native_interop::Color;
use crate::providers::{Provider, ProviderError};

pub struct CodexProvider;

impl Provider for CodexProvider {
    fn id(&self) -> &'static str {
        "codex"
    }

    fn display_name(&self) -> &'static str {
        "Codex"
    }

    fn session_label(&self) -> &'static str {
        "5h"
    }

    fn weekly_label(&self) -> &'static str {
        "7d"
    }

    fn accent_color(&self, is_dark: bool) -> Color {
        if is_dark {
            Color::from_hex("#F5F5F5")
        } else {
            Color::from_hex("#1F1F1F")
        }
    }

    fn usage_text_color(&self, is_dark: bool) -> Color {
        if is_dark {
            Color::from_hex("#F5F5F5")
        } else {
            Color::from_hex("#1F1F1F")
        }
    }

    fn fetch_usage(&self) -> Result<UsageData, ProviderError> {
        Err(ProviderError::RequestFailed("Not yet implemented".to_string()))
    }

    fn auth_instructions(&self) -> &'static str {
        "Run 'codex login' to authenticate."
    }

    fn default_enabled(&self) -> bool {
        false
    }
}
