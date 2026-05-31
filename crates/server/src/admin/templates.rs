//! Shared serializable types for the admin API.
//!
//! The server-rendered admin pages (askama templates) were replaced by the Vue
//! SPA at `/ui`; only the JSON API remains here. `TokenDisplay` is the response
//! shape for the token endpoints.

use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct TokenDisplay {
    pub id: String,
    pub prefix: String,
    pub description: String,
    pub collections: String,
    pub operations: String,
    pub expires_at: Option<String>,
    pub created_at: String,
    pub last_used_at: Option<String>,
}
