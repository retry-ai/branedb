//! BraneDB - Embedded search engine with native graph support
//!
//! "Query the surface. Access the bulk."

pub mod error;
pub mod storage;

pub use error::{Error, Result};

/// BraneDB database instance
pub struct Brane {
    storage: storage::Storage,
}

impl Brane {
    /// Open a database at the given path
    pub fn open(path: &str) -> Result<Self> {
        let storage = if path == ":memory:" {
            storage::Storage::memory()?
        } else {
            storage::Storage::open(path)?
        };
        Ok(Self { storage })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_open_memory() {
        let db = Brane::open(":memory:").unwrap();
        assert!(true);
    }
}