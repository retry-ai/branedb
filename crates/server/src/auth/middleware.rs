//! Authentication middleware for Axum

use axum::{
    extract::{ConnectInfo, Request, State},
    http::{header, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::net::SocketAddr;
use subtle::ConstantTimeEq;

use super::tokens::{Operation, ScopedToken, TokenManager};

/// Compares two secrets in constant time. Both sides are hashed to a
/// fixed-length digest first, so this neither leaks the secret's length nor
/// short-circuits on the first differing byte (avoiding a timing oracle).
fn secrets_match(a: &str, b: &str) -> bool {
    let ha = Sha256::digest(a.as_bytes());
    let hb = Sha256::digest(b.as_bytes());
    ha.ct_eq(&hb).into()
}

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
#[allow(clippy::large_enum_variant)] // Scoped is the common, hot path; boxing would pessimize it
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

    /// Combine the caller's `filter_by` with any filter baked into a scoped
    /// token. Used to enforce multi-tenant / row-level scoping on read queries.
    pub fn apply_filter(&self, user_filter: Option<String>) -> Option<String> {
        match self.get_filter() {
            Some(scoped) => match user_filter {
                Some(u) if !u.trim().is_empty() => Some(format!("({}) && ({})", scoped, u)),
                _ => Some(scoped.to_string()),
            },
            None => user_filter,
        }
    }
}

/// Map an API request to the scoped-token [`Operation`] and collection it
/// represents. Returns `None` for mutations and unrecognized routes, which
/// read-only scoped tokens are never permitted to perform.
fn scoped_operation(method: &Method, path: &str) -> Option<(Operation, String)> {
    // Only `/collections/{collection}/...` routes are reachable by scoped tokens.
    let rest = path.strip_prefix("/collections/")?;
    let mut segs = rest.splitn(2, '/');
    let collection = segs.next()?.to_string();
    let tail = segs.next().unwrap_or("");

    let op = match (method, tail) {
        (&Method::POST, "documents/search") => Operation::Search,
        (&Method::POST, "search/semantic") => Operation::Search,
        (&Method::POST, "graph/expand") => Operation::GraphExpand,
        (&Method::POST, "graph/expand-with-history") => Operation::GraphExpand,
        (&Method::POST, "graph/traverse") => Operation::GraphTraverse,
        (&Method::GET, "facets") => Operation::GetFacets,
        (&Method::GET, "documents") => Operation::ListDocuments,
        (&Method::GET, "") => Operation::Read,
        // Single-document and read-only temporal endpoints.
        (&Method::GET, t) if t.starts_with("documents/") => Operation::Read,
        (&Method::GET, t)
            if t.starts_with("snapshots")
                || t.starts_with("timeline")
                || t.starts_with("delta")
                || t.starts_with("temporal")
                || t == "ghosts" =>
        {
            // Point-in-time search is still a Search; other temporal reads are Read.
            if t.contains("/search") {
                Operation::Search
            } else {
                Operation::Read
            }
        }
        // Point-in-time graph expansion.
        (&Method::POST, t) if t.contains("/graph/expand") => Operation::GraphExpand,
        // Anything else (writes, admin, unknown) is not a read-only operation.
        _ => return None,
    };

    Some((op, collection))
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

            // Enforce scoped-token permissions: a read-only scoped token may only
            // reach recognized read operations on collections it is allowed to access.
            if matches!(auth_level, AdminAuth::Scoped(_)) {
                let permitted = scoped_operation(req.method(), path)
                    .is_some_and(|(op, collection)| auth_level.can_perform(op, &collection));
                if !permitted {
                    return (
                        StatusCode::FORBIDDEN,
                        Json(json!({
                            "error": true,
                            "message": "Scoped token is not permitted for this operation or collection"
                        })),
                    )
                        .into_response();
                }
            }

            // Store auth level in request extensions
            req.extensions_mut().insert(auth_level);
            next.run(req).await
        }
        Err(response) => response,
    }
}

/// Determine the authentication level for a request
#[allow(clippy::result_large_err)] // Err is an axum Response by design (returned straight to the client)
fn determine_auth(
    auth_state: &AuthState,
    addr: &SocketAddr,
    req: &Request,
) -> Result<AdminAuth, Response> {
    // Localhost bypass (if server is in localhost-only mode or no admin token set)
    if AuthState::is_localhost(addr)
        && (auth_state.admin_token.is_none() || auth_state.localhost_only)
    {
        return Ok(AdminAuth::Localhost);
    }

    // Extract token from request
    let token = AuthState::extract_token(req);

    match token {
        Some(t) => {
            // Check if it's the admin token
            if let Some(ref admin_token) = auth_state.admin_token {
                if secrets_match(&t, admin_token) {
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

#[cfg(test)]
mod tests {
    use super::super::tokens::{Operation, ScopedToken, TokenScope};
    use super::{scoped_operation, AdminAuth};
    use axum::http::Method;
    use chrono::Utc;

    fn scoped(scope: TokenScope) -> AdminAuth {
        AdminAuth::Scoped(ScopedToken {
            id: "t".into(),
            prefix: "brn_t".into(),
            token_hash: "h".into(),
            description: "test".into(),
            scope,
            expires_at: None,
            created_at: Utc::now(),
            last_used_at: None,
        })
    }

    #[test]
    fn maps_read_operations() {
        assert_eq!(
            scoped_operation(&Method::POST, "/collections/products/documents/search"),
            Some((Operation::Search, "products".to_string()))
        );
        assert_eq!(
            scoped_operation(&Method::POST, "/collections/products/graph/expand"),
            Some((Operation::GraphExpand, "products".to_string()))
        );
        assert_eq!(
            scoped_operation(&Method::GET, "/collections/products/documents"),
            Some((Operation::ListDocuments, "products".to_string()))
        );
        assert_eq!(
            scoped_operation(&Method::GET, "/collections/products/documents/abc"),
            Some((Operation::Read, "products".to_string()))
        );
        assert_eq!(
            scoped_operation(&Method::GET, "/collections/products/timeline/abc"),
            Some((Operation::Read, "products".to_string()))
        );
    }

    #[test]
    fn rejects_writes_and_unknown_routes() {
        // Mutations are not read-only operations.
        assert_eq!(
            scoped_operation(&Method::POST, "/collections/products/documents"),
            None
        );
        assert_eq!(
            scoped_operation(&Method::DELETE, "/collections/products/documents/abc"),
            None
        );
        assert_eq!(
            scoped_operation(&Method::POST, "/collections/products/snapshots"),
            None
        );
        // Non-collection routes are never reachable by scoped tokens.
        assert_eq!(scoped_operation(&Method::GET, "/admin"), None);
        assert_eq!(scoped_operation(&Method::GET, "/collections"), None);
    }

    #[test]
    fn apply_filter_combines_scoped_and_user_filters() {
        let auth = scoped(TokenScope {
            filter_by: Some("tenant:acme".into()),
            ..TokenScope::default()
        });
        // Scoped filter alone when caller supplies none.
        assert_eq!(auth.apply_filter(None).as_deref(), Some("tenant:acme"));
        // AND-combined when caller supplies their own.
        assert_eq!(
            auth.apply_filter(Some("status:active".into())).as_deref(),
            Some("(tenant:acme) && (status:active)")
        );
    }

    #[test]
    fn apply_filter_is_passthrough_without_scope() {
        // Admin / localhost impose no filter.
        assert_eq!(AdminAuth::Admin.apply_filter(None), None);
        assert_eq!(
            AdminAuth::Admin
                .apply_filter(Some("status:active".into()))
                .as_deref(),
            Some("status:active")
        );
    }
}
