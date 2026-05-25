pub mod claude;
pub mod codex;
pub mod kimi;

pub use claude::ClaudeProvider;
pub use codex::CodexProvider;
pub use kimi::KimiProvider;

use crate::models::UsageData;
use crate::native_interop::Color;

pub trait Provider: Send + Sync {
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn session_label(&self) -> &'static str;
    fn weekly_label(&self) -> &'static str;
    fn accent_color(&self, is_dark: bool) -> Color;
    fn usage_text_color(&self, is_dark: bool) -> Color;
    fn fetch_usage(&self) -> Result<UsageData, ProviderError>;
    fn auth_instructions(&self) -> &'static str;
    fn default_enabled(&self) -> bool;
}

#[derive(Debug)]
pub enum ProviderError {
    AuthRequired,
    NoCredentials,
    TokenExpired,
    RequestFailed(String),
}

pub struct ProviderRegistry {
    providers: Vec<Box<dyn Provider>>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self { providers: Vec::new() }
    }

    pub fn register(&mut self, provider: Box<dyn Provider>) {
        self.providers.push(provider);
    }

    pub fn all(&self) -> &[Box<dyn Provider>] {
        &self.providers
    }
}
