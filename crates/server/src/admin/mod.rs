//! Admin UI module for BraneDB
//!
//! Provides a web-based admin interface for:
//! - Browsing collections and documents
//! - Graph visualization with temporal navigation
//! - Search and exploration
//! - Token management

mod routes;
mod templates;

pub use routes::router;
