use crate::models::UsageData;
use crate::native_interop::Color;
use crate::providers::{Provider, ProviderError};

pub struct ClaudeProvider;

impl Provider for ClaudeProvider {
    fn id(&self) -> &'static str {
        "claude"
    }

    fn display_name(&self) -> &'static str {
        "Claude Code"
    }

    fn session_label(&self) -> &'static str {
        "5h"
    }

    fn weekly_label(&self) -> &'static str {
        "7d"
    }

    fn accent_color(&self, _is_dark: bool) -> Color {
        Color::from_hex("#D97757")
    }

    fn usage_text_color(&self, is_dark: bool) -> Color {
        if is_dark {
            Color::from_hex("#F09A7A")
        } else {
            Color::from_hex("#A94F32")
        }
    }

    fn fetch_usage(&self) -> Result<UsageData, ProviderError> {
        Err(ProviderError::RequestFailed("Not yet implemented".to_string()))
    }

    fn auth_instructions(&self) -> &'static str {
        "Run 'claude login' to authenticate."
    }

    fn default_enabled(&self) -> bool {
        false
    }
}
