//! Embeddings service for generating vector embeddings from text.
//!
//! This module provides a unified interface for embedding generation,
//! supporting multiple providers (OpenAI, with extensibility for others).
//!
//! # Configuration
//!
//! The service is configured via environment variables:
//!
//! - `OPENAI_API_KEY` - Required for OpenAI provider
//! - `EMBEDDING_MODEL` - Optional model override (default: text-embedding-3-small)
//! - `EMBEDDING_PROVIDER` - Optional provider selection (default: openai)
//!
//! # Example
//!
//! ```rust,ignore
//! use branedb_server::embeddings::EmbeddingService;
//!
//! let service = EmbeddingService::from_env()?;
//! let embedding = service.embed("Hello, world!").await?;
//! ```

use serde::{Deserialize, Serialize};
use std::env;

/// Supported embedding providers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EmbeddingProvider {
    #[default]
    OpenAI,
    // Future: Cohere, HuggingFace, Local, etc.
}

impl EmbeddingProvider {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "openai" => Some(Self::OpenAI),
            _ => None,
        }
    }
}

/// Configuration for the embedding service
#[derive(Debug, Clone)]
pub struct EmbeddingConfig {
    pub provider: EmbeddingProvider,
    pub model: String,
    pub api_key: String,
    pub dimensions: Option<usize>,
}

impl EmbeddingConfig {
    /// Create configuration from environment variables
    pub fn from_env() -> Result<Self, EmbeddingError> {
        let provider = env::var("EMBEDDING_PROVIDER")
            .ok()
            .and_then(|s| EmbeddingProvider::from_str(&s))
            .unwrap_or_default();

        let api_key = match provider {
            EmbeddingProvider::OpenAI => env::var("OPENAI_API_KEY")
                .map_err(|_| EmbeddingError::MissingApiKey("OPENAI_API_KEY"))?,
        };

        let model = env::var("EMBEDDING_MODEL").unwrap_or_else(|_| match provider {
            EmbeddingProvider::OpenAI => "text-embedding-3-small".to_string(),
        });

        let dimensions = env::var("EMBEDDING_DIMENSIONS")
            .ok()
            .and_then(|s| s.parse().ok());

        Ok(Self {
            provider,
            model,
            api_key,
            dimensions,
        })
    }

    /// Create configuration with explicit values
    pub fn new(provider: EmbeddingProvider, model: String, api_key: String) -> Self {
        Self {
            provider,
            model,
            api_key,
            dimensions: None,
        }
    }

    /// Set expected dimensions (for validation)
    pub fn with_dimensions(mut self, dims: usize) -> Self {
        self.dimensions = Some(dims);
        self
    }
}

/// Errors that can occur during embedding generation
#[derive(Debug)]
pub enum EmbeddingError {
    /// API key not set
    MissingApiKey(&'static str),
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
            Self::MissingApiKey(key) => write!(f, "Missing API key: {}", key),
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

    /// Create an embedding service from environment variables
    pub fn from_env() -> Result<Self, EmbeddingError> {
        let config = EmbeddingConfig::from_env()?;
        Ok(Self::new(config))
    }

    /// Try to create from environment, returning None if not configured
    pub fn try_from_env() -> Option<Self> {
        Self::from_env().ok()
    }

    /// Check if the service is available (API key is set)
    pub fn is_available() -> bool {
        env::var("OPENAI_API_KEY").is_ok()
    }

    /// Get the model being used
    pub fn model(&self) -> &str {
        &self.config.model
    }

    /// Get the expected dimensions for the current model
    pub fn expected_dimensions(&self) -> usize {
        if let Some(dims) = self.config.dimensions {
            return dims;
        }

        // Default dimensions by model
        match self.config.model.as_str() {
            "text-embedding-3-small" => 1536,
            "text-embedding-3-large" => 3072,
            "text-embedding-ada-002" => 1536,
            _ => 1536, // Default assumption
        }
    }

    /// Generate an embedding for the given text
    pub async fn embed(&self, text: &str) -> Result<EmbeddingResult, EmbeddingError> {
        match self.config.provider {
            EmbeddingProvider::OpenAI => self.embed_openai(text).await,
        }
    }

    /// Generate embeddings for multiple texts in a single request
    pub async fn embed_batch(&self, texts: &[&str]) -> Result<Vec<EmbeddingResult>, EmbeddingError> {
        match self.config.provider {
            EmbeddingProvider::OpenAI => self.embed_openai_batch(texts).await,
        }
    }

    /// Generate embedding using OpenAI API
    async fn embed_openai(&self, text: &str) -> Result<EmbeddingResult, EmbeddingError> {
        let response = self
            .client
            .post("https://api.openai.com/v1/embeddings")
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&serde_json::json!({
                "input": text,
                "model": self.config.model
            }))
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

        let embedding = data["data"][0]["embedding"]
            .as_array()
            .ok_or_else(|| EmbeddingError::ParseError("Missing embedding in response".into()))?
            .iter()
            .map(|v| v.as_f64().unwrap_or(0.0) as f32)
            .collect::<Vec<f32>>();

        let token_count = data["usage"]["total_tokens"].as_u64().map(|t| t as usize);

        // Validate dimensions if specified
        if let Some(expected) = self.config.dimensions {
            if embedding.len() != expected {
                return Err(EmbeddingError::DimensionMismatch {
                    expected,
                    actual: embedding.len(),
                });
            }
        }

        Ok(EmbeddingResult {
            embedding,
            model: self.config.model.clone(),
            token_count,
        })
    }

    /// Generate embeddings for multiple texts using OpenAI API (batch)
    async fn embed_openai_batch(
        &self,
        texts: &[&str],
    ) -> Result<Vec<EmbeddingResult>, EmbeddingError> {
        if texts.is_empty() {
            return Ok(vec![]);
        }

        let response = self
            .client
            .post("https://api.openai.com/v1/embeddings")
            .header("Authorization", format!("Bearer {}", self.config.api_key))
            .header("Content-Type", "application/json")
            .json(&serde_json::json!({
                "input": texts,
                "model": self.config.model
            }))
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

        let embeddings_data = data["data"]
            .as_array()
            .ok_or_else(|| EmbeddingError::ParseError("Missing data array in response".into()))?;

        let mut results = Vec::with_capacity(texts.len());
        for item in embeddings_data {
            let embedding = item["embedding"]
                .as_array()
                .ok_or_else(|| EmbeddingError::ParseError("Missing embedding".into()))?
                .iter()
                .map(|v| v.as_f64().unwrap_or(0.0) as f32)
                .collect::<Vec<f32>>();

            // Validate dimensions if specified
            if let Some(expected) = self.config.dimensions {
                if embedding.len() != expected {
                    return Err(EmbeddingError::DimensionMismatch {
                        expected,
                        actual: embedding.len(),
                    });
                }
            }

            results.push(EmbeddingResult {
                embedding,
                model: self.config.model.clone(),
                token_count: None, // Batch doesn't return per-item token counts
            });
        }

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provider_from_str() {
        assert_eq!(
            EmbeddingProvider::from_str("openai"),
            Some(EmbeddingProvider::OpenAI)
        );
        assert_eq!(
            EmbeddingProvider::from_str("OpenAI"),
            Some(EmbeddingProvider::OpenAI)
        );
        assert_eq!(EmbeddingProvider::from_str("unknown"), None);
    }

    #[test]
    fn test_expected_dimensions() {
        let config = EmbeddingConfig {
            provider: EmbeddingProvider::OpenAI,
            model: "text-embedding-3-small".to_string(),
            api_key: "test".to_string(),
            dimensions: None,
        };
        let service = EmbeddingService::new(config);
        assert_eq!(service.expected_dimensions(), 1536);

        let config = EmbeddingConfig {
            provider: EmbeddingProvider::OpenAI,
            model: "text-embedding-3-large".to_string(),
            api_key: "test".to_string(),
            dimensions: None,
        };
        let service = EmbeddingService::new(config);
        assert_eq!(service.expected_dimensions(), 3072);
    }

    #[test]
    fn test_custom_dimensions() {
        let config = EmbeddingConfig {
            provider: EmbeddingProvider::OpenAI,
            model: "custom-model".to_string(),
            api_key: "test".to_string(),
            dimensions: Some(768),
        };
        let service = EmbeddingService::new(config);
        assert_eq!(service.expected_dimensions(), 768);
    }
}
