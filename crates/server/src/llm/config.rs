//! LLM configuration from environment variables

use std::env;

/// LLM provider selection
#[derive(Debug, Clone, PartialEq)]
pub enum LlmProvider {
    Gemini,
    // Future: OpenAI, Anthropic
}

impl LlmProvider {
    fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "gemini" => Some(LlmProvider::Gemini),
            _ => None,
        }
    }
}

/// Configuration for the LLM chat feature
#[derive(Debug, Clone)]
pub struct LlmConfig {
    /// Whether the LLM feature is enabled
    pub enabled: bool,
    /// Which LLM provider to use
    pub provider: LlmProvider,
    /// API key for the provider
    pub api_key: String,
    /// Model to use (e.g., "gemini-2.5-flash")
    pub model: String,
}

impl LlmConfig {
    /// Load configuration from environment variables
    ///
    /// Environment variables:
    /// - BRANEDB_LLM_ENABLED: "true" to enable (default: false)
    /// - BRANEDB_LLM_PROVIDER: "gemini" (default: gemini)
    /// - BRANEDB_GEMINI_API_KEY: API key for Gemini
    /// - BRANEDB_LLM_MODEL: Model name (default: gemini-2.5-flash)
    pub fn from_env() -> Self {
        let enabled = env::var("BRANEDB_LLM_ENABLED")
            .map(|v| v.to_lowercase() == "true")
            .unwrap_or(false);

        let provider = env::var("BRANEDB_LLM_PROVIDER")
            .ok()
            .and_then(|s| LlmProvider::from_str(&s))
            .unwrap_or(LlmProvider::Gemini);

        let api_key = match provider {
            LlmProvider::Gemini => env::var("BRANEDB_GEMINI_API_KEY").unwrap_or_default(),
        };

        // Debug: show if key was found (without revealing it)
        if api_key.is_empty() {
            eprintln!("DEBUG: BRANEDB_GEMINI_API_KEY not found or empty");
        } else {
            eprintln!("DEBUG: BRANEDB_GEMINI_API_KEY found ({} chars)", api_key.len());
        }

        let model = env::var("BRANEDB_LLM_MODEL").unwrap_or_else(|_| "gemini-2.5-flash".to_string());

        // Auto-enable if API key is present
        let enabled = enabled || !api_key.is_empty();

        Self {
            enabled,
            provider,
            api_key,
            model,
        }
    }

    /// Check if the LLM feature is properly configured and ready to use
    pub fn is_ready(&self) -> bool {
        self.enabled && !self.api_key.is_empty()
    }
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self::from_env()
    }
}
