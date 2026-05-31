//! Text generation service (LLM) for report generation.
//!
//! Mirrors the embeddings module: speaks the **OpenAI-compatible** chat
//! completions wire format (`POST {base}/chat/completions`), so one client
//! covers local models (Ollama / llama.cpp) and cloud providers (OpenAI,
//! Gemini-compat, etc.) through a single code path.
//!
//! Used to generate the "surface" over memory: session/delta summaries and
//! topic/community reports. Generation is infrequent (per checkpoint / on
//! demand), so a small local model is an acceptable free default.
//!
//! # Configuration (environment)
//!
//! - `BRANEDB_GEN_BASE_URL`  Base URL of an OpenAI-compatible chat API.
//!                           Default `https://api.openai.com/v1`.
//!                           For local Ollama: `http://localhost:11434/v1`.
//! - `BRANEDB_GEN_MODEL`     Model name (default `gpt-4o-mini`; for Ollama e.g.
//!                           `llama3.2` / `qwen2.5` / `minicpm`).
//! - `BRANEDB_GEN_API_KEY`   API key (falls back to `OPENAI_API_KEY`). Optional
//!                           for local servers without auth.

use std::env;

#[derive(Debug, Clone)]
pub struct GenerationConfig {
    pub base_url: String,
    pub model: String,
    pub api_key: String,
}

fn default_base_url() -> String {
    "https://api.openai.com/v1".to_string()
}

impl GenerationConfig {
    /// Build from environment. Returns `None` only when there is no usable
    /// config (default cloud endpoint with no key). A custom `base_url` (local
    /// server) is always considered configured.
    pub fn from_env() -> Option<Self> {
        let base_url = env::var("BRANEDB_GEN_BASE_URL")
            .ok()
            .map(|s| s.trim_end_matches('/').to_string())
            .unwrap_or_else(default_base_url);

        let api_key = env::var("BRANEDB_GEN_API_KEY")
            .or_else(|_| env::var("OPENAI_API_KEY"))
            .unwrap_or_default();

        let is_default_endpoint = base_url == default_base_url();
        if is_default_endpoint && api_key.is_empty() {
            return None;
        }

        let model = env::var("BRANEDB_GEN_MODEL").unwrap_or_else(|_| "gpt-4o-mini".to_string());

        Some(Self {
            base_url,
            model,
            api_key,
        })
    }
}

#[derive(Debug)]
pub enum GenerationError {
    HttpError(String),
    ApiError { status: u16, message: String },
    ParseError(String),
}

impl std::fmt::Display for GenerationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HttpError(m) => write!(f, "HTTP error: {}", m),
            Self::ApiError { status, message } => write!(f, "API error ({}): {}", status, message),
            Self::ParseError(m) => write!(f, "Parse error: {}", m),
        }
    }
}

impl std::error::Error for GenerationError {}

/// Text generation service (OpenAI-compatible chat completions).
#[derive(Debug, Clone)]
pub struct GenerationService {
    config: GenerationConfig,
    client: reqwest::Client,
}

impl GenerationService {
    pub fn new(config: GenerationConfig) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
        }
    }

    /// Try to create from environment, returning None if not configured.
    pub fn try_from_env() -> Option<Self> {
        GenerationConfig::from_env().map(Self::new)
    }

    pub fn model(&self) -> &str {
        &self.config.model
    }

    pub fn base_url(&self) -> &str {
        &self.config.base_url
    }

    /// Generate a completion from a system + user prompt. Returns the text.
    pub async fn generate(&self, system: &str, user: &str) -> Result<String, GenerationError> {
        let url = format!("{}/chat/completions", self.config.base_url);
        let mut req = self
            .client
            .post(&url)
            .header("Content-Type", "application/json");
        if !self.config.api_key.is_empty() {
            req = req.header("Authorization", format!("Bearer {}", self.config.api_key));
        }

        let response = req
            .json(&serde_json::json!({
                "model": self.config.model,
                "messages": [
                    { "role": "system", "content": system },
                    { "role": "user", "content": user }
                ],
                "temperature": 0.2,
            }))
            .send()
            .await
            .map_err(|e| GenerationError::HttpError(e.to_string()))?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(GenerationError::ApiError {
                status: status.as_u16(),
                message: body,
            });
        }

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| GenerationError::ParseError(e.to_string()))?;

        data["choices"][0]["message"]["content"]
            .as_str()
            .map(|s| s.trim().to_string())
            .ok_or_else(|| GenerationError::ParseError("No content in completion response".into()))
    }
}
