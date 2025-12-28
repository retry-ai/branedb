//! Scoped token management for read-only API access

use chrono::{DateTime, Utc};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Operations that can be allowed for a scoped token
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Search,
    Read,
    GraphExpand,
    GraphTraverse,
    ListDocuments,
    GetFacets,
}

impl Operation {
    /// Check if this is a read-only operation
    pub fn is_read_only(&self) -> bool {
        // All operations in this enum are read-only
        true
    }
}

/// Scope restrictions for a token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenScope {
    /// Collections this token can access (None = all)
    pub collections: Option<Vec<String>>,

    /// Operations allowed (empty = all read operations)
    pub operations: Vec<Operation>,

    /// Filter that is always applied to queries
    /// e.g., {"tenant_id": "abc"} - baked in for multi-tenant
    pub filter_by: Option<String>,

    /// Maximum results per query (rate limiting)
    pub max_results: Option<usize>,
}

impl Default for TokenScope {
    fn default() -> Self {
        Self {
            collections: None,
            operations: vec![
                Operation::Search,
                Operation::Read,
                Operation::GraphExpand,
                Operation::GraphTraverse,
                Operation::ListDocuments,
                Operation::GetFacets,
            ],
            filter_by: None,
            max_results: None,
        }
    }
}

/// A scoped API token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScopedToken {
    /// Unique token ID (not the secret)
    pub id: String,

    /// Token prefix for identification (first 8 chars shown)
    pub prefix: String,

    /// Hashed token value (actual secret is only returned on creation)
    #[serde(skip_serializing)]
    pub token_hash: String,

    /// Human-readable description
    pub description: String,

    /// Scope restrictions
    pub scope: TokenScope,

    /// When the token expires (None = never)
    pub expires_at: Option<DateTime<Utc>>,

    /// When the token was created
    pub created_at: DateTime<Utc>,

    /// Last used timestamp
    pub last_used_at: Option<DateTime<Utc>>,
}

impl ScopedToken {
    /// Check if this token can perform the given operation on the collection
    pub fn can_perform(&self, operation: Operation, collection: &str) -> bool {
        // Check expiry
        if let Some(expires) = self.expires_at {
            if Utc::now() > expires {
                return false;
            }
        }

        // Check collection access
        if let Some(ref collections) = self.scope.collections {
            if !collections.iter().any(|c| c == collection) {
                return false;
            }
        }

        // Check operation is allowed
        if !self.scope.operations.is_empty() && !self.scope.operations.contains(&operation) {
            return false;
        }

        true
    }

    /// Get the filter that should be applied for this token
    pub fn get_filter(&self) -> Option<&str> {
        self.scope.filter_by.as_deref()
    }
}

/// Result of creating a new token
#[derive(Debug, Serialize)]
pub struct CreateTokenResult {
    /// The token metadata
    pub token: ScopedToken,

    /// The actual secret token value (only returned once!)
    pub secret: String,
}

/// Token manager - stores and validates tokens
#[derive(Clone)]
pub struct TokenManager {
    tokens: Arc<RwLock<HashMap<String, ScopedToken>>>,
}

impl TokenManager {
    pub fn new() -> Self {
        Self {
            tokens: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Generate a secure random token
    fn generate_token() -> String {
        let mut rng = rand::thread_rng();
        let bytes: [u8; 32] = rng.gen();
        format!("brn_{}", base64::Engine::encode(
            &base64::engine::general_purpose::URL_SAFE_NO_PAD,
            bytes
        ))
    }

    /// Hash a token for storage
    fn hash_token(token: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(token.as_bytes());
        hex::encode(hasher.finalize())
    }

    /// Create a new scoped token
    pub fn create_token(
        &self,
        description: String,
        scope: TokenScope,
        expires_at: Option<DateTime<Utc>>,
    ) -> CreateTokenResult {
        let secret = Self::generate_token();
        let token_hash = Self::hash_token(&secret);
        let id = format!("tok_{}", &token_hash[..16]);
        let prefix = secret.chars().take(12).collect();

        let token = ScopedToken {
            id: id.clone(),
            prefix,
            token_hash,
            description,
            scope,
            expires_at,
            created_at: Utc::now(),
            last_used_at: None,
        };

        self.tokens.write().unwrap().insert(id, token.clone());

        CreateTokenResult { token, secret }
    }

    /// Validate a token and return it if valid
    pub fn validate(&self, secret: &str) -> Option<ScopedToken> {
        let token_hash = Self::hash_token(secret);

        let mut tokens = self.tokens.write().unwrap();

        // Find token by hash
        let token = tokens.values_mut().find(|t| t.token_hash == token_hash)?;

        // Check expiry
        if let Some(expires) = token.expires_at {
            if Utc::now() > expires {
                return None;
            }
        }

        // Update last used
        token.last_used_at = Some(Utc::now());

        Some(token.clone())
    }

    /// List all tokens (without secrets)
    pub fn list(&self) -> Vec<ScopedToken> {
        self.tokens.read().unwrap().values().cloned().collect()
    }

    /// Get a token by ID
    pub fn get(&self, id: &str) -> Option<ScopedToken> {
        self.tokens.read().unwrap().get(id).cloned()
    }

    /// Revoke (delete) a token
    pub fn revoke(&self, id: &str) -> bool {
        self.tokens.write().unwrap().remove(id).is_some()
    }
}

impl Default for TokenManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_creation_and_validation() {
        let manager = TokenManager::new();

        let result = manager.create_token(
            "Test token".to_string(),
            TokenScope::default(),
            None,
        );

        assert!(result.secret.starts_with("brn_"));

        let validated = manager.validate(&result.secret);
        assert!(validated.is_some());

        let token = validated.unwrap();
        assert_eq!(token.id, result.token.id);
    }

    #[test]
    fn test_token_scope_check() {
        let token = ScopedToken {
            id: "test".to_string(),
            prefix: "brn_test".to_string(),
            token_hash: "hash".to_string(),
            description: "Test".to_string(),
            scope: TokenScope {
                collections: Some(vec!["products".to_string()]),
                operations: vec![Operation::Search, Operation::Read],
                filter_by: None,
                max_results: None,
            },
            expires_at: None,
            created_at: Utc::now(),
            last_used_at: None,
        };

        assert!(token.can_perform(Operation::Search, "products"));
        assert!(!token.can_perform(Operation::Search, "orders"));
        assert!(!token.can_perform(Operation::GraphExpand, "products"));
    }

    #[test]
    fn test_token_revocation() {
        let manager = TokenManager::new();

        let result = manager.create_token(
            "To revoke".to_string(),
            TokenScope::default(),
            None,
        );

        assert!(manager.revoke(&result.token.id));
        assert!(manager.validate(&result.secret).is_none());
    }
}
