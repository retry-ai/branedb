//! Authentication module for BraneDB server
//!
//! Provides:
//! - Admin token authentication
//! - Localhost bypass (no auth required on 127.0.0.1)
//! - Scoped search tokens (Typesense-style read-only tokens)

mod middleware;
mod tokens;

pub use middleware::{auth_layer, AdminAuth, AuthState};
pub use tokens::{Operation, ScopedToken, TokenManager, TokenScope};
