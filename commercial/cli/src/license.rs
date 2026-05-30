//! License management for BraneDB
//!
//! Handles license validation, caching, and enforcement.

// This is the license *client* library shared by the CLI (and, in future, the
// commercial server). The CLI binary only exercises a subset of its API.
#![allow(dead_code)]

use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// License server URL (configurable via environment variable)
pub fn license_server_url() -> String {
    std::env::var("BRANEDB_LICENSE_SERVER")
        .unwrap_or_else(|_| "http://localhost:3000".to_string())
}

/// Tier limits
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Limits {
    pub max_documents: i64,
    pub max_edges: i64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_documents: 100,
            max_edges: 500,
        }
    }
}

/// Feature flags
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Features {
    #[serde(default)]
    pub temporal: bool,
    #[serde(default)]
    pub semantic_search: bool,
}

/// Current usage
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Usage {
    pub documents: u64,
    pub edges: u64,
}

/// License validation response from server
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseResponse {
    pub valid: bool,
    pub tier: String,
    pub limits: Limits,
    pub features: Features,
    pub valid_until: String,
    #[serde(default)]
    pub email_verified: bool,
    pub days_until_block: Option<i32>,
    #[serde(default)]
    pub usage: Usage,
}

/// Cached license data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedLicense {
    pub api_key: String,
    pub response: LicenseResponse,
    pub cached_at: u64, // Unix timestamp
}

/// License manager
#[derive(Debug)]
pub struct LicenseManager {
    api_key: Option<String>,
    cached_license: Option<CachedLicense>,
    config_dir: PathBuf,
}

impl LicenseManager {
    /// Create a new license manager
    pub fn new() -> Result<Self> {
        let config_dir = Self::get_config_dir()?;

        let mut manager = Self {
            api_key: None,
            cached_license: None,
            config_dir,
        };

        // Try to load credentials
        manager.load_credentials()?;

        Ok(manager)
    }

    /// Get the config directory path
    fn get_config_dir() -> Result<PathBuf> {
        let config_dir = if cfg!(windows) {
            dirs::config_dir()
                .map(|p| p.join("branedb"))
                .unwrap_or_else(|| PathBuf::from(".branedb"))
        } else {
            dirs::home_dir()
                .map(|p| p.join(".config").join("branedb"))
                .unwrap_or_else(|| PathBuf::from(".branedb"))
        };

        if !config_dir.exists() {
            fs::create_dir_all(&config_dir)?;
        }

        Ok(config_dir)
    }

    /// Load credentials from config file or environment
    pub fn load_credentials(&mut self) -> Result<()> {
        // First check environment variable
        if let Ok(key) = std::env::var("BRANEDB_API_KEY") {
            self.api_key = Some(key);
            self.load_cached_license()?;
            return Ok(());
        }

        // Then check config file
        let creds_path = self.config_dir.join("credentials");
        if creds_path.exists() {
            let content = fs::read_to_string(&creds_path)?;
            // Simple format: just the API key
            let key = content.trim().to_string();
            if !key.is_empty() {
                self.api_key = Some(key);
                self.load_cached_license()?;
            }
        }

        Ok(())
    }

    /// Save credentials to config file
    pub fn save_credentials(&self, api_key: &str) -> Result<()> {
        let creds_path = self.config_dir.join("credentials");
        fs::write(&creds_path, api_key)?;

        // Set file permissions to 600 on Unix
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&creds_path)?.permissions();
            perms.set_mode(0o600);
            fs::set_permissions(&creds_path, perms)?;
        }

        Ok(())
    }

    /// Load cached license from file
    fn load_cached_license(&mut self) -> Result<()> {
        let cache_path = self.config_dir.join("license_cache.json");
        if cache_path.exists() {
            let content = fs::read_to_string(&cache_path)?;
            if let Ok(cached) = serde_json::from_str::<CachedLicense>(&content) {
                // Check if cache is for current API key
                if Some(&cached.api_key) == self.api_key.as_ref() {
                    self.cached_license = Some(cached);
                }
            }
        }
        Ok(())
    }

    /// Save cached license to file
    fn save_cached_license(&self, cached: &CachedLicense) -> Result<()> {
        let cache_path = self.config_dir.join("license_cache.json");
        let content = serde_json::to_string_pretty(cached)?;
        fs::write(&cache_path, content)?;
        Ok(())
    }

    /// Check if we have valid credentials
    pub fn has_credentials(&self) -> bool {
        self.api_key.is_some()
    }

    /// Get the current API key
    pub fn api_key(&self) -> Option<&str> {
        self.api_key.as_deref()
    }

    /// Validate license against server (blocking)
    pub fn validate(&mut self) -> Result<LicenseResponse> {
        let api_key = self.api_key.clone().ok_or_else(|| {
            Error::RegistrationRequired(
                "No API key found. Register at https://branedb.com or set BRANEDB_API_KEY".into(),
            )
        })?;

        // Check if we have a valid cached license
        if let Some(cached) = &self.cached_license {
            let now = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_secs();

            // Parse valid_until
            if let Ok(valid_until) = chrono::DateTime::parse_from_rfc3339(&cached.response.valid_until) {
                let valid_until_ts = valid_until.timestamp() as u64;
                if now < valid_until_ts {
                    // Cache is still valid
                    return Ok(cached.response.clone());
                }
            }
        }

        // Cache expired or doesn't exist, validate online
        self.validate_online(&api_key)
    }

    /// Validate license online
    fn validate_online(&mut self, api_key: &str) -> Result<LicenseResponse> {
        let url = format!("{}/api/license/validate", license_server_url());

        // Use blocking reqwest (we're in sync context)
        let client = reqwest::blocking::Client::new();
        let response = client
            .get(&url)
            .header("Authorization", format!("Bearer {}", api_key))
            .timeout(Duration::from_secs(10))
            .send()
            .map_err(|e| Error::Network(format!("Failed to connect to license server: {}", e)))?;

        if response.status() == 401 {
            return Err(Error::LicenseValidation("Invalid API key".into()));
        }

        if response.status() == 403 {
            // Check if it's email verification issue
            let body: serde_json::Value = response
                .json()
                .map_err(|e| Error::Network(format!("Failed to parse response: {}", e)))?;

            if body.get("statusMessage").and_then(|s| s.as_str()) == Some("email_verification_required") {
                return Err(Error::EmailVerificationRequired(
                    body.get("message")
                        .and_then(|s| s.as_str())
                        .unwrap_or("Email verification required")
                        .to_string(),
                ));
            }

            return Err(Error::LicenseValidation(
                body.get("message")
                    .and_then(|s| s.as_str())
                    .unwrap_or("License validation failed")
                    .to_string(),
            ));
        }

        if !response.status().is_success() {
            return Err(Error::LicenseValidation(format!(
                "License server returned error: {}",
                response.status()
            )));
        }

        let license_response: LicenseResponse = response
            .json()
            .map_err(|e| Error::Network(format!("Failed to parse license response: {}", e)))?;

        // Cache the response
        let cached = CachedLicense {
            api_key: api_key.to_string(),
            response: license_response.clone(),
            cached_at: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };

        self.cached_license = Some(cached.clone());
        let _ = self.save_cached_license(&cached);

        Ok(license_response)
    }

    /// Check document limit
    pub fn check_document_limit(&self, current_count: u64) -> Result<()> {
        if let Some(cached) = &self.cached_license {
            let max = cached.response.limits.max_documents;
            if max > 0 && current_count >= max as u64 {
                return Err(Error::DocumentLimitExceeded {
                    current: current_count,
                    max: max as u64,
                });
            }
        }
        Ok(())
    }

    /// Check edge limit
    pub fn check_edge_limit(&self, current_count: u64) -> Result<()> {
        if let Some(cached) = &self.cached_license {
            let max = cached.response.limits.max_edges;
            if max > 0 && current_count >= max as u64 {
                return Err(Error::EdgeLimitExceeded {
                    current: current_count,
                    max: max as u64,
                });
            }
        }
        Ok(())
    }

    /// Get current limits
    pub fn limits(&self) -> Limits {
        self.cached_license
            .as_ref()
            .map(|c| c.response.limits.clone())
            .unwrap_or_default()
    }

    /// Get current tier
    pub fn tier(&self) -> String {
        self.cached_license
            .as_ref()
            .map(|c| c.response.tier.clone())
            .unwrap_or_else(|| "unknown".to_string())
    }

    /// Report current usage to the license server
    /// This syncs local document/edge counts to the backend for billing/monitoring
    pub fn report_usage(&mut self, documents: u64, edges: u64) -> Result<()> {
        let api_key = self.api_key.clone().ok_or_else(|| {
            Error::RegistrationRequired(
                "No API key found. Cannot report usage.".into(),
            )
        })?;

        let url = format!("{}/api/usage/report", license_server_url());

        let client = reqwest::blocking::Client::new();
        let response = client
            .post(&url)
            .header("Authorization", format!("Bearer {}", api_key))
            .json(&serde_json::json!({
                "documents": documents,
                "edges": edges,
            }))
            .timeout(Duration::from_secs(10))
            .send();

        // Usage reporting is best-effort, don't fail on network errors
        if let Ok(resp) = response {
            if resp.status().is_success() {
                // Update cached usage if we have a cached license
                if let Some(ref mut cached) = self.cached_license {
                    cached.response.usage.documents = documents;
                    cached.response.usage.edges = edges;
                }
                // Save cache after releasing mutable borrow
                if let Some(cached) = &self.cached_license {
                    let _ = self.save_cached_license(cached);
                }
            }
        }

        Ok(())
    }

    /// Register a new account (blocking)
    pub fn register(&mut self, email: &str, password: &str, plan: &str) -> Result<LicenseResponse> {
        let url = format!("{}/api/auth/register", license_server_url());

        let client = reqwest::blocking::Client::new();
        let response = client
            .post(&url)
            .json(&serde_json::json!({
                "email": email,
                "password": password,
                "plan": plan
            }))
            .timeout(Duration::from_secs(10))
            .send()
            .map_err(|e| Error::Network(format!("Failed to connect to license server: {}", e)))?;

        if response.status() == 409 {
            return Err(Error::LicenseValidation(
                "An account with this email already exists".into(),
            ));
        }

        if !response.status().is_success() {
            let body: serde_json::Value = response.json().unwrap_or_default();
            return Err(Error::LicenseValidation(
                body.get("message")
                    .and_then(|s| s.as_str())
                    .unwrap_or("Registration failed")
                    .to_string(),
            ));
        }

        #[derive(Deserialize)]
        struct RegisterResponse {
            user: serde_json::Value,
            license: LicenseResponse,
            token: String,
        }

        let reg_response: RegisterResponse = response
            .json()
            .map_err(|e| Error::Network(format!("Failed to parse response: {}", e)))?;

        // Extract API key from user object
        let api_key = reg_response.user
            .get("api_key")
            .and_then(|s| s.as_str())
            .ok_or_else(|| Error::LicenseValidation("No API key in response".into()))?;

        // Save credentials
        self.api_key = Some(api_key.to_string());
        self.save_credentials(api_key)?;

        // Cache the license
        let cached = CachedLicense {
            api_key: api_key.to_string(),
            response: reg_response.license.clone(),
            cached_at: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };
        self.cached_license = Some(cached.clone());
        let _ = self.save_cached_license(&cached);

        Ok(reg_response.license)
    }

    /// Login to existing account (blocking)
    pub fn login(&mut self, email: &str, password: &str) -> Result<LicenseResponse> {
        let url = format!("{}/api/auth/login", license_server_url());

        let client = reqwest::blocking::Client::new();
        let response = client
            .post(&url)
            .json(&serde_json::json!({
                "email": email,
                "password": password
            }))
            .timeout(Duration::from_secs(10))
            .send()
            .map_err(|e| Error::Network(format!("Failed to connect to license server: {}", e)))?;

        if response.status() == 401 {
            return Err(Error::LicenseValidation("Invalid email or password".into()));
        }

        if !response.status().is_success() {
            let body: serde_json::Value = response.json().unwrap_or_default();
            return Err(Error::LicenseValidation(
                body.get("message")
                    .and_then(|s| s.as_str())
                    .unwrap_or("Login failed")
                    .to_string(),
            ));
        }

        #[derive(Deserialize)]
        struct LoginResponse {
            user: serde_json::Value,
            license: LicenseResponse,
            token: String,
        }

        let login_response: LoginResponse = response
            .json()
            .map_err(|e| Error::Network(format!("Failed to parse response: {}", e)))?;

        // Extract API key from user object
        let api_key = login_response.user
            .get("api_key")
            .and_then(|s| s.as_str())
            .ok_or_else(|| Error::LicenseValidation("No API key in response".into()))?;

        // Save credentials
        self.api_key = Some(api_key.to_string());
        self.save_credentials(api_key)?;

        // Cache the license
        let cached = CachedLicense {
            api_key: api_key.to_string(),
            response: login_response.license.clone(),
            cached_at: SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };
        self.cached_license = Some(cached.clone());
        let _ = self.save_cached_license(&cached);

        Ok(login_response.license)
    }

    /// Clear stored credentials and cached license
    pub fn clear_credentials(&self) -> Result<()> {
        let creds_path = self.config_dir.join("credentials");
        if creds_path.exists() {
            fs::remove_file(&creds_path)?;
        }

        let cache_path = self.config_dir.join("license_cache.json");
        if cache_path.exists() {
            fs::remove_file(&cache_path)?;
        }

        Ok(())
    }
}

impl Default for LicenseManager {
    fn default() -> Self {
        Self::new().unwrap_or_else(|_| Self {
            api_key: None,
            cached_license: None,
            config_dir: PathBuf::from(".branedb"),
        })
    }
}
