//! Error type for the BraneDB license CLI / client.

use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Registration required: {0}")]
    RegistrationRequired(String),

    #[error("License validation failed: {0}")]
    LicenseValidation(String),

    #[error("Email verification required: {0}")]
    EmailVerificationRequired(String),

    #[error("Network error: {0}")]
    Network(String),

    #[error("Document limit exceeded: {current}/{max} documents")]
    DocumentLimitExceeded { current: u64, max: u64 },

    #[error("Edge limit exceeded: {current}/{max} edges")]
    EdgeLimitExceeded { current: u64, max: u64 },
}

pub type Result<T> = std::result::Result<T, Error>;
