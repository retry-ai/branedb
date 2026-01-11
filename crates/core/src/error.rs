use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Invalid schema: {0}")]
    InvalidSchema(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid operation: {0}")]
    InvalidOperation(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("No embeddings found for collection: {0}")]
    NoEmbeddings(String),

    #[error("Embedding dimension mismatch: expected {expected}, got {got}")]
    DimensionMismatch { expected: usize, got: usize },

    #[error("HNSW index error: {0}")]
    Hnsw(String),

    // License errors
    #[error("Registration required: {0}")]
    RegistrationRequired(String),

    #[error("License validation failed: {0}")]
    LicenseValidation(String),

    #[error("Document limit exceeded: {current}/{max} documents")]
    DocumentLimitExceeded { current: u64, max: u64 },

    #[error("Edge limit exceeded: {current}/{max} edges")]
    EdgeLimitExceeded { current: u64, max: u64 },

    #[error("Email verification required: {0}")]
    EmailVerificationRequired(String),

    #[error("License expired: {0}")]
    LicenseExpired(String),

    #[error("Network error: {0}")]
    Network(String),
}

pub type Result<T> = std::result::Result<T, Error>;
