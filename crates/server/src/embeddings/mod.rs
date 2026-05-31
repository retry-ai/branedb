//! Embeddings service for generating vector embeddings from text.
//!
//! Speaks the **OpenAI-compatible** embeddings wire format (`POST {base}/embeddings`
//! with `{input, model}` -> `{data: [{embedding}]}`). Because that format is the
//! de-facto standard, a single client covers:
//!
//!   - **Local** models via Ollama / llama.cpp / LM Studio (OpenAI-compatible
//!     servers) — the free, no-API-key default.
//!   - **Commercial** providers: OpenAI, Gemini (OpenAI-compat endpoint), etc.
//!
//! The same service is used by both the REST API and the admin UI, and the MCP
//! memory server delegates to it — so a query is always embedded with the exact
//! same model/pipeline as the stored vectors (no cross-implementation drift).
//!
//! # Configuration (environment)
//!
//! - `BRANEDB_EMBED_BASE_URL`  Base URL of an OpenAI-compatible API.
//!                             Default `https://api.openai.com/v1`.
//!                             For local Ollama: `http://localhost:11434/v1`.
//! - `BRANEDB_EMBED_MODEL`     Model name (default `text-embedding-3-small`;
//!                             for Ollama e.g. `bge-small` / `nomic-embed-text`).
//! - `BRANEDB_EMBED_API_KEY`   API key (falls back to `OPENAI_API_KEY`). Optional
//!                             for local servers that don't require auth.
//! - `BRANEDB_EMBED_DIMENSIONS`        Optional expected dimension (validation).
//! - `BRANEDB_EMBED_QUERY_PREFIX`      Instruction prepended to *queries* only
//!                             (bge models want one). Empty to disable.
//! - `BRANEDB_EMBED_NORMALIZE` `true`/`false` (default true): L2-normalize vectors
//!                             so cosine == dot product, matching local models.
//!
//! Legacy `OPENAI_API_KEY` / `EMBEDDING_MODEL` are still honored as fallbacks.

use serde::{Deserialize, Serialize};
use std::env;

/// What the text is being embedded for. bge-style models embed queries with an
/// instruction prefix but passages without one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbedKind {
    Document,
    Query,
}

/// Configuration for the embedding service (OpenAI-compatible).
#[derive(Debug, Clone)]
pub struct EmbeddingConfig {
    /// Base URL of an OpenAI-compatible embeddings API (no trailing slash).
    pub base_url: String,
    pub model: String,
    /// API key; empty string is allowed for local servers without auth.
    pub api_key: String,
    pub dimensions: Option<usize>,
    /// Prefix prepended to queries only (e.g. bge retrieval instruction).
    pub query_prefix: String,
    /// L2-normalize returned vectors.
    pub normalize: bool,
}

fn default_base_url() -> String {
    "https://api.openai.com/v1".to_string()
}

const DEFAULT_QUERY_PREFIX: &str =
    "Represent this sentence for searching relevant passages: ";

impl EmbeddingConfig {
    /// Build configuration from environment variables.
    ///
    /// Returns `None` only when there is no usable configuration: i.e. the
    /// default (OpenAI) endpoint with no API key. A custom `base_url` (e.g. a
    /// local Ollama) is always considered configured.
    pub fn from_env() -> Option<Self> {
        let base_url = env::var("BRANEDB_EMBED_BASE_URL")
            .ok()
            .map(|s| s.trim_end_matches('/').to_string())
            .unwrap_or_else(default_base_url);

        let api_key = env::var("BRANEDB_EMBED_API_KEY")
            .or_else(|_| env::var("OPENAI_API_KEY"))
            .unwrap_or_default();

        // Not configured: default cloud endpoint but no key. A custom base_url
        // (local server) is fine without a key.
        let is_default_endpoint = base_url == default_base_url();
        if is_default_endpoint && api_key.is_empty() {
            return None;
        }

        let model = env::var("BRANEDB_EMBED_MODEL")
            .or_else(|_| env::var("EMBEDDING_MODEL"))
            .unwrap_or_else(|_| "text-embedding-3-small".to_string());

        let dimensions = env::var("BRANEDB_EMBED_DIMENSIONS")
            .or_else(|_| env::var("EMBEDDING_DIMENSIONS"))
            .ok()
            .and_then(|s| s.parse().ok());

        let query_prefix =
            env::var("BRANEDB_EMBED_QUERY_PREFIX").unwrap_or_else(|_| DEFAULT_QUERY_PREFIX.to_string());

        let normalize = env::var("BRANEDB_EMBED_NORMALIZE")
            .map(|v| v != "false" && v != "0")
            .unwrap_or(true);

        Some(Self {
            base_url,
            model,
            api_key,
            dimensions,
            query_prefix,
            normalize,
        })
    }

    /// Create configuration with explicit values (cloud OpenAI defaults).
    pub fn new(model: String, api_key: String) -> Self {
        Self {
            base_url: default_base_url(),
            model,
            api_key,
            dimensions: None,
            query_prefix: DEFAULT_QUERY_PREFIX.to_string(),
            normalize: true,
        }
    }

    /// Set expected dimensions (for validation).
    pub fn with_dimensions(mut self, dims: usize) -> Self {
        self.dimensions = Some(dims);
        self
    }
}

/// Errors that can occur during embedding generation
#[derive(Debug)]
pub enum EmbeddingError {
    /// HTTP request failed
    HttpError(String),
    /// API returned an error
    ApiError { status: u16, message: String },
    /// Failed to parse response
    ParseError(String),
    /// Dimension mismatch
    DimensionMismatch { expected: usize, actual: usize },
    /// Provider not configured
    NotConfigured,
}

impl std::fmt::Display for EmbeddingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HttpError(msg) => write!(f, "HTTP error: {}", msg),
            Self::ApiError { status, message } => {
                write!(f, "API error ({}): {}", status, message)
            }
            Self::ParseError(msg) => write!(f, "Parse error: {}", msg),
            Self::DimensionMismatch { expected, actual } => {
                write!(
                    f,
                    "Dimension mismatch: expected {}, got {}",
                    expected, actual
                )
            }
            Self::NotConfigured => write!(f, "Embedding service not configured"),
        }
    }
}

impl std::error::Error for EmbeddingError {}

/// Result of embedding generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddingResult {
    /// The embedding vector
    pub embedding: Vec<f32>,
    /// Model used to generate the embedding
    pub model: String,
    /// Number of tokens in the input
    pub token_count: Option<usize>,
}

/// Embedding service for generating vectors from text
#[derive(Debug, Clone)]
pub struct EmbeddingService {
    config: EmbeddingConfig,
    client: reqwest::Client,
}

impl EmbeddingService {
    /// Create a new embedding service with the given configuration
    pub fn new(config: EmbeddingConfig) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
        }
    }

    /// Try to create from environment, returning None if not configured.
    pub fn try_from_env() -> Option<Self> {
        EmbeddingConfig::from_env().map(Self::new)
    }

    /// Get the model being used.
    pub fn model(&self) -> &str {
        &self.config.model
    }

    /// Get the configured base URL.
    pub fn base_url(&self) -> &str {
        &self.config.base_url
    }

    /// Apply the query prefix for query-kind text.
    fn prepare(&self, text: &str, kind: EmbedKind) -> String {
        match kind {
            EmbedKind::Query if !self.config.query_prefix.is_empty() => {
                format!("{}{}", self.config.query_prefix, text)
            }
            _ => text.to_string(),
        }
    }

    fn maybe_normalize(&self, mut v: Vec<f32>) -> Vec<f32> {
        if self.config.normalize {
            let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
            if norm > 0.0 {
                for x in &mut v {
                    *x /= norm;
                }
            }
        }
        v
    }

    fn check_dims(&self, len: usize) -> Result<(), EmbeddingError> {
        if let Some(expected) = self.config.dimensions {
            if len != expected {
                return Err(EmbeddingError::DimensionMismatch {
                    expected,
                    actual: len,
                });
            }
        }
        Ok(())
    }

    /// Generate an embedding for a single text.
    pub async fn embed(&self, text: &str, kind: EmbedKind) -> Result<EmbeddingResult, EmbeddingError> {
        let prepared = self.prepare(text, kind);
        let mut results = self.embed_request(&[prepared]).await?;
        results
            .pop()
            .ok_or_else(|| EmbeddingError::ParseError("Empty embedding response".into()))
    }

    /// Generate embeddings for multiple texts in a single request.
    pub async fn embed_batch(
        &self,
        texts: &[&str],
        kind: EmbedKind,
    ) -> Result<Vec<EmbeddingResult>, EmbeddingError> {
        if texts.is_empty() {
            return Ok(vec![]);
        }
        let prepared: Vec<String> = texts.iter().map(|t| self.prepare(t, kind)).collect();
        self.embed_request(&prepared).await
    }

    /// POST to the OpenAI-compatible `/embeddings` endpoint.
    async fn embed_request(&self, inputs: &[String]) -> Result<Vec<EmbeddingResult>, EmbeddingError> {
        let url = format!("{}/embeddings", self.config.base_url);
        let mut req = self
            .client
            .post(&url)
            .header("Content-Type", "application/json");
        // Local servers (e.g. Ollama) may run without auth; only send a bearer
        // token when we actually have a key.
        if !self.config.api_key.is_empty() {
            req = req.header("Authorization", format!("Bearer {}", self.config.api_key));
        }

        let response = req
            .json(&serde_json::json!({ "input": inputs, "model": self.config.model }))
            .send()
            .await
            .map_err(|e| EmbeddingError::HttpError(e.to_string()))?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(EmbeddingError::ApiError {
                status: status.as_u16(),
                message: body,
            });
        }

        let data: serde_json::Value = response
            .json()
            .await
            .map_err(|e| EmbeddingError::ParseError(e.to_string()))?;

        let items = data["data"]
            .as_array()
            .ok_or_else(|| EmbeddingError::ParseError("Missing data array in response".into()))?;

        let mut results = Vec::with_capacity(items.len());
        for item in items {
            let embedding: Vec<f32> = item["embedding"]
                .as_array()
                .ok_or_else(|| EmbeddingError::ParseError("Missing embedding".into()))?
                .iter()
                .map(|v| v.as_f64().unwrap_or(0.0) as f32)
                .collect();
            self.check_dims(embedding.len())?;
            results.push(EmbeddingResult {
                embedding: self.maybe_normalize(embedding),
                model: self.config.model.clone(),
                token_count: None,
            });
        }
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_query_prefix_applied_to_queries_only() {
        let service = EmbeddingService::new(EmbeddingConfig::new(
            "bge-small".to_string(),
            String::new(),
        ));
        assert_eq!(service.prepare("hello", EmbedKind::Document), "hello");
        assert_eq!(
            service.prepare("hello", EmbedKind::Query),
            format!("{}{}", DEFAULT_QUERY_PREFIX, "hello")
        );
    }

    #[test]
    fn test_normalize() {
        let service = EmbeddingService::new(EmbeddingConfig::new(
            "m".to_string(),
            String::new(),
        ));
        let v = service.maybe_normalize(vec![3.0, 4.0]);
        let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_local_base_url_is_configured_without_key() {
        std::env::set_var("BRANEDB_EMBED_BASE_URL", "http://localhost:11434/v1");
        std::env::remove_var("BRANEDB_EMBED_API_KEY");
        std::env::remove_var("OPENAI_API_KEY");
        let cfg = EmbeddingConfig::from_env().expect("local endpoint should be configured");
        assert_eq!(cfg.base_url, "http://localhost:11434/v1");
        assert!(cfg.api_key.is_empty());
        std::env::remove_var("BRANEDB_EMBED_BASE_URL");
    }
}
