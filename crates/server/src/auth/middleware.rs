//! Authentication middleware for Axum

use axum::{
    extract::{ConnectInfo, Request, State},
    http::{header, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use std::net::SocketAddr;

use super::tokens::{Operation, ScopedToken, TokenManager};

/// Authentication state shared across the application
#[derive(Clone)]
pub struct AuthState {
    /// Admin token (if set, required for write operations and admin UI)
    pub admin_token: Option<String>,

    /// Token manager for scoped tokens
    pub token_manager: TokenManager,

    /// Whether the server is bound to localhost only
    pub localhost_only: bool,
}

impl AuthState {
    pub fn new(admin_token: Option<String>, localhost_only: bool) -> Self {
        Self {
            admin_token,
            token_manager: TokenManager::new(),
            localhost_only,
        }
    }

    /// Check if a request is from localhost
    fn is_localhost(addr: &SocketAddr) -> bool {
        match addr.ip() {
            std::net::IpAddr::V4(ip) => ip.is_loopback(),
            std::net::IpAddr::V6(ip) => ip.is_loopback(),
        }
    }

    /// Extract token from request headers
    fn extract_token(req: &Request) -> Option<String> {
        // Try Authorization: Bearer <token>
        if let Some(auth) = req.headers().get(header::AUTHORIZATION) {
            if let Ok(auth_str) = auth.to_str() {
                if let Some(token) = auth_str.strip_prefix("Bearer ") {
                    return Some(token.to_string());
                }
            }
        }

        // Try X-BRANEDB-API-KEY header (Typesense-style)
        if let Some(key) = req.headers().get("X-BRANEDB-API-KEY") {
            if let Ok(key_str) = key.to_str() {
                return Some(key_str.to_string());
            }
        }

        None
    }
}

/// Result of authentication check
#[derive(Clone)]
pub enum AdminAuth {
    /// Full admin access
    Admin,

    /// Access via scoped token
    Scoped(ScopedToken),

    /// Localhost bypass (no token needed)
    Localhost,
}

impl AdminAuth {
    /// Check if this auth level allows admin operations
    pub fn is_admin(&self) -> bool {
        matches!(self, AdminAuth::Admin | AdminAuth::Localhost)
    }

    /// Check if this auth level can perform the operation on the collection
    pub fn can_perform(&self, operation: Operation, collection: &str) -> bool {
        match self {
            AdminAuth::Admin | AdminAuth::Localhost => true,
            AdminAuth::Scoped(token) => token.can_perform(operation, collection),
        }
    }

    /// Get any filter that should be applied for this auth
    pub fn get_filter(&self) -> Option<&str> {
        match self {
            AdminAuth::Admin | AdminAuth::Localhost => None,
            AdminAuth::Scoped(token) => token.get_filter(),
        }
    }
}

/// Middleware layer for authentication
pub async fn auth_layer(
    State(auth_state): State<AuthState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    mut req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path();

    // Health endpoint is always public
    if path == "/health" {
        return next.run(req).await;
    }

    // Check if this is an admin route
    let is_admin_route = path.starts_with("/admin");
    let is_token_route = path.starts_with("/admin/tokens");

    // Determine auth level
    let auth = determine_auth(&auth_state, &addr, &req);

    match auth {
        Ok(auth_level) => {
            // Admin routes require admin access
            if is_admin_route && !auth_level.is_admin() {
                return (
                    StatusCode::FORBIDDEN,
                    Json(json!({
                        "error": true,
                        "message": "Admin access required"
                    })),
                )
                    .into_response();
            }

            // Token management requires admin access
            if is_token_route && !auth_level.is_admin() {
                return (
                    StatusCode::FORBIDDEN,
                    Json(json!({
                        "error": true,
                        "message": "Admin access required for token management"
                    })),
                )
                    .into_response();
            }

            // Store auth level in request extensions
            req.extensions_mut().insert(auth_level);
            next.run(req).await
        }
        Err(response) => response,
    }
}

/// Determine the authentication level for a request
fn determine_auth(
    auth_state: &AuthState,
    addr: &SocketAddr,
    req: &Request,
) -> Result<AdminAuth, Response> {
    // Localhost bypass (if server is in localhost-only mode or no admin token set)
    if AuthState::is_localhost(addr) {
        if auth_state.admin_token.is_none() || auth_state.localhost_only {
            return Ok(AdminAuth::Localhost);
        }
    }

    // Extract token from request
    let token = AuthState::extract_token(req);

    match token {
        Some(t) => {
            // Check if it's the admin token
            if let Some(ref admin_token) = auth_state.admin_token {
                if t == *admin_token {
                    return Ok(AdminAuth::Admin);
                }
            }

            // Check if it's a valid scoped token
            if let Some(scoped) = auth_state.token_manager.validate(&t) {
                return Ok(AdminAuth::Scoped(scoped));
            }

            // Invalid token
            Err((
                StatusCode::UNAUTHORIZED,
                Json(json!({
                    "error": true,
                    "message": "Invalid API token"
                })),
            )
                .into_response())
        }
        None => {
            // No token provided
            if auth_state.admin_token.is_some() && !auth_state.localhost_only {
                Err((
                    StatusCode::UNAUTHORIZED,
                    Json(json!({
                        "error": true,
                        "message": "API token required. Set Authorization: Bearer <token> or X-BRANEDB-API-KEY header"
                    })),
                )
                    .into_response())
            } else {
                // No admin token configured = open access
                Ok(AdminAuth::Localhost)
            }
        }
    }
}

/// Extension trait for extracting auth from request
pub trait AuthExt {
    fn auth(&self) -> Option<&AdminAuth>;
}

impl AuthExt for axum::extract::Request {
    fn auth(&self) -> Option<&AdminAuth> {
        self.extensions().get::<AdminAuth>()
    }
}
