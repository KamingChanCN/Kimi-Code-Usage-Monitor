use crate::api;
use crate::auth::KimiAuth;
use crate::models::UsageData;
use crate::native_interop::Color;
use crate::providers::{Provider, ProviderError};

pub struct KimiProvider {
    auth: KimiAuth,
}

impl KimiProvider {
    pub fn new() -> Self {
        Self { auth: KimiAuth::new() }
    }

    pub fn reload_auth(&mut self) {
        self.auth.reload();
    }
}

impl Provider for KimiProvider {
    fn id(&self) -> &'static str {
        "kimi"
    }

    fn display_name(&self) -> &'static str {
        "Kimi"
    }

    fn session_label(&self) -> &'static str {
        "5h"
    }

    fn weekly_label(&self) -> &'static str {
        "Weekly"
    }

    fn accent_color(&self, _is_dark: bool) -> Color {
        Color::from_hex("#8B5CF6")
    }

    fn usage_text_color(&self, is_dark: bool) -> Color {
        if is_dark {
            Color::from_hex("#A78BFA")
        } else {
            Color::from_hex("#7C3AED")
        }
    }

    fn fetch_usage(&self) -> Result<UsageData, ProviderError> {
        let token = self.auth.token()
            .ok_or(ProviderError::NoCredentials)?;
        api::fetch_kimi_usage(token)
    }

    fn auth_instructions(&self) -> &'static str {
        "Add 'kimi_auth_token' to %APPDATA%\\KimiCodeUsageMonitor\\settings.json"
    }

    fn default_enabled(&self) -> bool {
        true
    }
}
