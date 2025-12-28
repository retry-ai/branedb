//! In-Memory Caching Layer for BraneDB
//!
//! OPTIMIZATION: Provides LRU caching to reduce database round-trips
//! - Document cache: O(1) access for frequently accessed documents
//! - Snapshot chain cache: Avoids repeated recursive CTE queries
//!
//! Thread-safe using std::sync primitives (no async runtime required)

use crate::Document;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, RwLock};

/// Configuration for the cache layer
#[derive(Debug, Clone)]
pub struct CacheConfig {
    /// Maximum number of documents to cache (default: 10,000)
    pub document_cache_size: usize,
    /// Maximum number of snapshot chains to cache (default: 1,000)
    pub snapshot_chain_cache_size: usize,
    /// Whether caching is enabled (default: true)
    pub enabled: bool,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            document_cache_size: 10_000,
            snapshot_chain_cache_size: 1_000,
            enabled: true,
        }
    }
}

/// A thread-safe LRU cache implementation
///
/// Uses a combination of HashMap for O(1) lookups and a simple
/// access-order tracking mechanism for LRU eviction.
pub struct LruCache<K, V>
where
    K: Hash + Eq + Clone,
    V: Clone,
{
    /// The cache data
    data: RwLock<HashMap<K, CacheEntry<V>>>,
    /// Maximum capacity
    capacity: usize,
    /// Access counter for LRU ordering
    access_counter: RwLock<u64>,
}

struct CacheEntry<V> {
    value: V,
    last_access: u64,
}

impl<K, V> LruCache<K, V>
where
    K: Hash + Eq + Clone,
    V: Clone,
{
    /// Create a new LRU cache with the given capacity
    pub fn new(capacity: usize) -> Self {
        Self {
            data: RwLock::new(HashMap::with_capacity(capacity)),
            capacity,
            access_counter: RwLock::new(0),
        }
    }

    /// Get a value from the cache
    pub fn get(&self, key: &K) -> Option<V> {
        // First try read-only access
        let data = self.data.read().unwrap();
        if let Some(entry) = data.get(key) {
            let value = entry.value.clone();
            drop(data);

            // Update access time (requires write lock, but don't block on it)
            if let Ok(mut data) = self.data.try_write() {
                if let Some(entry) = data.get_mut(key) {
                    if let Ok(mut counter) = self.access_counter.try_write() {
                        *counter += 1;
                        entry.last_access = *counter;
                    }
                }
            }

            Some(value)
        } else {
            None
        }
    }

    /// Insert a value into the cache
    pub fn insert(&self, key: K, value: V) {
        let mut data = self.data.write().unwrap();
        let mut counter = self.access_counter.write().unwrap();

        // Evict if at capacity
        if data.len() >= self.capacity && !data.contains_key(&key) {
            self.evict_lru(&mut data);
        }

        *counter += 1;
        data.insert(
            key,
            CacheEntry {
                value,
                last_access: *counter,
            },
        );
    }

    /// Evict the least recently used entry
    fn evict_lru(&self, data: &mut HashMap<K, CacheEntry<V>>) {
        if let Some(lru_key) = data
            .iter()
            .min_by_key(|(_, entry)| entry.last_access)
            .map(|(k, _)| k.clone())
        {
            data.remove(&lru_key);
        }
    }

    /// Remove a specific key from the cache
    pub fn remove(&self, key: &K) {
        let mut data = self.data.write().unwrap();
        data.remove(key);
    }

    /// Clear the cache
    pub fn clear(&self) {
        let mut data = self.data.write().unwrap();
        data.clear();
    }

    /// Get the current size of the cache
    pub fn len(&self) -> usize {
        let data = self.data.read().unwrap();
        data.len()
    }

    /// Check if cache is empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Cache key for document lookups (collection + doc_id)
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct DocumentCacheKey {
    pub collection: String,
    pub doc_id: String,
}

impl DocumentCacheKey {
    pub fn new(collection: &str, doc_id: &str) -> Self {
        Self {
            collection: collection.to_string(),
            doc_id: doc_id.to_string(),
        }
    }
}

/// Cache key for snapshot chain lookups (collection + snapshot_id)
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct SnapshotChainKey {
    pub collection: String,
    pub snapshot_id: String,
}

impl SnapshotChainKey {
    pub fn new(collection: &str, snapshot_id: &str) -> Self {
        Self {
            collection: collection.to_string(),
            snapshot_id: snapshot_id.to_string(),
        }
    }
}

/// Centralized cache manager for BraneDB
///
/// Provides document and snapshot chain caching with LRU eviction.
/// Thread-safe and can be shared across threads.
pub struct CacheManager {
    /// Document cache (collection:doc_id -> Document)
    document_cache: LruCache<DocumentCacheKey, Document>,
    /// Snapshot chain cache (collection:snapshot_id -> Vec<snapshot_ids>)
    snapshot_chain_cache: LruCache<SnapshotChainKey, Vec<String>>,
    /// Whether caching is enabled
    enabled: bool,
}

impl CacheManager {
    /// Create a new cache manager with the given configuration
    pub fn new(config: &CacheConfig) -> Self {
        Self {
            document_cache: LruCache::new(config.document_cache_size),
            snapshot_chain_cache: LruCache::new(config.snapshot_chain_cache_size),
            enabled: config.enabled,
        }
    }

    /// Create a new cache manager with default configuration
    pub fn with_defaults() -> Self {
        Self::new(&CacheConfig::default())
    }

    /// Create a disabled cache manager (no-op caching)
    pub fn disabled() -> Self {
        Self::new(&CacheConfig {
            enabled: false,
            ..Default::default()
        })
    }

    // ==========================================
    // Document Cache Operations
    // ==========================================

    /// Get a document from cache
    pub fn get_document(&self, collection: &str, doc_id: &str) -> Option<Document> {
        if !self.enabled {
            return None;
        }
        let key = DocumentCacheKey::new(collection, doc_id);
        self.document_cache.get(&key)
    }

    /// Cache a document
    pub fn cache_document(&self, collection: &str, doc: &Document) {
        if !self.enabled {
            return;
        }
        let key = DocumentCacheKey::new(collection, &doc.id);
        self.document_cache.insert(key, doc.clone());
    }

    /// Invalidate a document in cache
    pub fn invalidate_document(&self, collection: &str, doc_id: &str) {
        if !self.enabled {
            return;
        }
        let key = DocumentCacheKey::new(collection, doc_id);
        self.document_cache.remove(&key);
    }

    /// Cache multiple documents at once
    pub fn cache_documents(&self, collection: &str, docs: &[Document]) {
        if !self.enabled {
            return;
        }
        for doc in docs {
            self.cache_document(collection, doc);
        }
    }

    // ==========================================
    // Snapshot Chain Cache Operations
    // ==========================================

    /// Get a snapshot chain from cache
    pub fn get_snapshot_chain(&self, collection: &str, snapshot_id: &str) -> Option<Vec<String>> {
        if !self.enabled {
            return None;
        }
        let key = SnapshotChainKey::new(collection, snapshot_id);
        self.snapshot_chain_cache.get(&key)
    }

    /// Cache a snapshot chain
    pub fn cache_snapshot_chain(&self, collection: &str, snapshot_id: &str, chain: Vec<String>) {
        if !self.enabled {
            return;
        }
        let key = SnapshotChainKey::new(collection, snapshot_id);
        self.snapshot_chain_cache.insert(key, chain);
    }

    /// Invalidate all snapshot chains for a collection
    /// (called when new snapshot is committed)
    pub fn invalidate_collection_chains(&self, _collection: &str) {
        if !self.enabled {
            return;
        }
        // For simplicity, clear the entire snapshot chain cache
        // A more sophisticated implementation could track by collection
        self.snapshot_chain_cache.clear();
    }

    // ==========================================
    // Cache Statistics
    // ==========================================

    /// Get cache statistics
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            document_cache_size: self.document_cache.len(),
            snapshot_chain_cache_size: self.snapshot_chain_cache.len(),
            enabled: self.enabled,
        }
    }

    /// Clear all caches
    pub fn clear_all(&self) {
        self.document_cache.clear();
        self.snapshot_chain_cache.clear();
    }
}

/// Statistics about cache usage
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub document_cache_size: usize,
    pub snapshot_chain_cache_size: usize,
    pub enabled: bool,
}

/// Thread-safe shared cache manager
pub type SharedCacheManager = Arc<CacheManager>;

/// Create a new shared cache manager
pub fn create_shared_cache(config: &CacheConfig) -> SharedCacheManager {
    Arc::new(CacheManager::new(config))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_lru_cache_basic() {
        let cache: LruCache<String, i32> = LruCache::new(3);

        cache.insert("a".to_string(), 1);
        cache.insert("b".to_string(), 2);
        cache.insert("c".to_string(), 3);

        assert_eq!(cache.get(&"a".to_string()), Some(1));
        assert_eq!(cache.get(&"b".to_string()), Some(2));
        assert_eq!(cache.get(&"c".to_string()), Some(3));
        assert_eq!(cache.len(), 3);
    }

    #[test]
    fn test_lru_cache_eviction() {
        let cache: LruCache<String, i32> = LruCache::new(2);

        cache.insert("a".to_string(), 1);
        cache.insert("b".to_string(), 2);

        // Access "a" to make it more recently used
        cache.get(&"a".to_string());

        // Insert "c" - should evict "b" (least recently used)
        cache.insert("c".to_string(), 3);

        assert_eq!(cache.len(), 2);
        assert!(cache.get(&"a".to_string()).is_some());
        assert!(cache.get(&"c".to_string()).is_some());
        // "b" should be evicted
        assert!(cache.get(&"b".to_string()).is_none());
    }

    #[test]
    fn test_document_cache() {
        let config = CacheConfig::default();
        let cache = CacheManager::new(&config);

        let doc = Document {
            id: "doc:1".to_string(),
            data: json!({"name": "Test"}),
        };

        cache.cache_document("entities", &doc);

        let cached = cache.get_document("entities", "doc:1");
        assert!(cached.is_some());
        assert_eq!(cached.unwrap().id, "doc:1");

        // Different collection should not find it
        assert!(cache.get_document("other", "doc:1").is_none());
    }

    #[test]
    fn test_snapshot_chain_cache() {
        let config = CacheConfig::default();
        let cache = CacheManager::new(&config);

        let chain = vec![
            "snap_3".to_string(),
            "snap_2".to_string(),
            "snap_1".to_string(),
        ];
        cache.cache_snapshot_chain("entities", "snap_3", chain.clone());

        let cached = cache.get_snapshot_chain("entities", "snap_3");
        assert!(cached.is_some());
        assert_eq!(cached.unwrap(), chain);
    }

    #[test]
    fn test_disabled_cache() {
        let cache = CacheManager::disabled();

        let doc = Document {
            id: "doc:1".to_string(),
            data: json!({"name": "Test"}),
        };

        cache.cache_document("entities", &doc);

        // Should not find anything when disabled
        assert!(cache.get_document("entities", "doc:1").is_none());
    }

    #[test]
    fn test_cache_invalidation() {
        let config = CacheConfig::default();
        let cache = CacheManager::new(&config);

        let doc = Document {
            id: "doc:1".to_string(),
            data: json!({"name": "Test"}),
        };

        cache.cache_document("entities", &doc);
        assert!(cache.get_document("entities", "doc:1").is_some());

        cache.invalidate_document("entities", "doc:1");
        assert!(cache.get_document("entities", "doc:1").is_none());
    }
}
