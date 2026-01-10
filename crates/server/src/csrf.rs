//! CSRF protection middleware
//!
//! Provides protection against Cross-Site Request Forgery attacks by requiring
//! a custom header on state-changing requests. Since browsers don't allow
//! JavaScript to set custom headers on cross-origin requests (without CORS),
//! this ensures requests come from our own frontend.

use axum::{
    extract::Request,
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// CSRF protection middleware
///
/// Requires the X-Requested-With header on POST, PUT, PATCH, and DELETE requests.
/// GET and HEAD requests are safe (read-only) and don't need protection.
/// OPTIONS requests are preflight and don't need protection.
pub async fn csrf_protection_layer(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();

    // Skip for safe methods
    if matches!(method, Method::GET | Method::HEAD | Method::OPTIONS) {
        return next.run(req).await;
    }

    // Skip for health endpoint
    if path == "/health" {
        return next.run(req).await;
    }

    // Skip for non-admin API endpoints (they use token auth which provides CSRF protection)
    // Only enforce on /admin/* endpoints which might be accessed via browser
    if !path.starts_with("/admin") {
        return next.run(req).await;
    }

    // Check for X-Requested-With header (set by our frontend JavaScript)
    let has_csrf_header = req
        .headers()
        .get("X-Requested-With")
        .map(|v| v.to_str().ok())
        .flatten()
        .is_some();

    // Also accept Content-Type: application/json as a weak CSRF indicator
    // (browsers typically don't send JSON in form submissions)
    let has_json_content_type = req
        .headers()
        .get("Content-Type")
        .map(|v| v.to_str().ok())
        .flatten()
        .map(|v| v.contains("application/json"))
        .unwrap_or(false);

    if has_csrf_header || has_json_content_type {
        return next.run(req).await;
    }

    (
        StatusCode::FORBIDDEN,
        Json(json!({
            "error": true,
            "message": "CSRF validation failed. Include X-Requested-With header or use Content-Type: application/json."
        })),
    )
        .into_response()
}
