//! Simple IP-based rate limiting middleware

use axum::{
    extract::{ConnectInfo, Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use parking_lot::Mutex;
use serde_json::json;
use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::Arc,
    time::{Duration, Instant},
};

/// Configuration for rate limiting
#[derive(Clone)]
pub struct RateLimitConfig {
    /// Maximum requests per window
    pub max_requests: u32,
    /// Time window in seconds
    pub window_secs: u64,
    /// Whether rate limiting is enabled
    pub enabled: bool,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            max_requests: 1000,
            window_secs: 60,
            enabled: true,
        }
    }
}

impl RateLimitConfig {
    pub fn from_env() -> Self {
        let enabled = std::env::var("BRANEDB_RATE_LIMIT")
            .map(|v| v != "false" && v != "0")
            .unwrap_or(true);

        let max_requests = std::env::var("BRANEDB_RATE_LIMIT_MAX")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1000);

        let window_secs = std::env::var("BRANEDB_RATE_LIMIT_WINDOW")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(60);

        Self {
            max_requests,
            window_secs,
            enabled,
        }
    }
}

/// Tracks request counts per IP address
struct IpCounter {
    count: u32,
    window_start: Instant,
}

/// Shared state for rate limiting
#[derive(Clone)]
pub struct RateLimitState {
    config: RateLimitConfig,
    counters: Arc<Mutex<HashMap<IpAddr, IpCounter>>>,
}

impl RateLimitState {
    pub fn new(config: RateLimitConfig) -> Self {
        Self {
            config,
            counters: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Check if a request should be allowed
    fn check_rate_limit(&self, ip: IpAddr) -> bool {
        if !self.config.enabled {
            return true;
        }

        let mut counters = self.counters.lock();
        let now = Instant::now();
        let window = Duration::from_secs(self.config.window_secs);
        let max_requests = self.config.max_requests;

        // Clean up old entries periodically (before accessing entry)
        if counters.len() > 1000 {
            counters.retain(|_, c| now.duration_since(c.window_start) < window);
        }

        let counter = counters.entry(ip).or_insert(IpCounter {
            count: 0,
            window_start: now,
        });

        // Reset if window has passed
        if now.duration_since(counter.window_start) >= window {
            counter.count = 0;
            counter.window_start = now;
        }

        counter.count += 1;

        counter.count <= max_requests
    }
}

/// Rate limiting middleware
pub async fn rate_limit_layer(
    State(state): State<RateLimitState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Response {
    let ip = addr.ip();

    if !state.check_rate_limit(ip) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({
                "error": true,
                "message": "Rate limit exceeded. Please try again later."
            })),
        )
            .into_response();
    }

    next.run(req).await
}
