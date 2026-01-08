use crate::cache::{CacheConfig, CacheManager};
use crate::Result;
use rusqlite::Connection;
use std::path::Path;

#[cfg(feature = "embeddings")]
use crate::embeddings::EmbeddingConfig;

/// Storage configuration options
#[derive(Debug, Clone)]
pub struct StorageConfig {
    /// Cache configuration
    pub cache: CacheConfig,
    /// Enable WAL mode for better concurrent read performance (default: true)
    pub wal_mode: bool,
    /// Embedding configuration (requires 'embeddings' feature)
    #[cfg(feature = "embeddings")]
    pub embeddings: EmbeddingConfig,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            cache: CacheConfig::default(),
            wal_mode: true,
            #[cfg(feature = "embeddings")]
            embeddings: EmbeddingConfig::default(),
        }
    }
}

impl StorageConfig {
    /// Create a configuration optimized for memory efficiency
    pub fn memory_optimized() -> Self {
        Self {
            cache: CacheConfig {
                document_cache_size: 5_000,
                snapshot_chain_cache_size: 500,
                enabled: true,
            },
            wal_mode: true,
            #[cfg(feature = "embeddings")]
            embeddings: EmbeddingConfig::default(),
        }
    }

    /// Create a configuration optimized for maximum performance
    pub fn performance_optimized() -> Self {
        Self {
            cache: CacheConfig {
                document_cache_size: 50_000,
                snapshot_chain_cache_size: 5_000,
                enabled: true,
            },
            wal_mode: true,
            #[cfg(feature = "embeddings")]
            embeddings: EmbeddingConfig::default(),
        }
    }
}

pub struct Storage {
    conn: Connection,
    cache: CacheManager,
}

impl Storage {
    /// Open a database at the given path with default configuration
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        Self::open_with_config(path, &StorageConfig::default())
    }

    /// Open a database at the given path with custom configuration
    pub fn open_with_config<P: AsRef<Path>>(path: P, config: &StorageConfig) -> Result<Self> {
        let conn = Connection::open(path)?;
        let cache = CacheManager::new(&config.cache);
        let storage = Self { conn, cache };
        storage.init_schema()?;

        // Enable WAL mode for better concurrent read performance
        if config.wal_mode {
            storage.enable_wal_mode()?;
        }

        Ok(storage)
    }

    /// Create an in-memory database with default configuration
    pub fn memory() -> Result<Self> {
        Self::memory_with_config(&StorageConfig::default())
    }

    /// Create an in-memory database with custom configuration
    pub fn memory_with_config(config: &StorageConfig) -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let cache = CacheManager::new(&config.cache);
        let storage = Self { conn, cache };
        storage.init_schema()?;
        Ok(storage)
    }

    /// Enable WAL mode for better concurrent read performance
    fn enable_wal_mode(&self) -> Result<()> {
        self.conn.pragma_update(None, "journal_mode", "WAL")?;
        // Set synchronous to NORMAL for better performance with WAL
        self.conn.pragma_update(None, "synchronous", "NORMAL")?;
        Ok(())
    }

    /// Get a reference to the cache manager
    pub fn cache(&self) -> &CacheManager {
        &self.cache
    }

    fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            r#"
            -- Collection metadata
            CREATE TABLE IF NOT EXISTS _collections (
                name TEXT PRIMARY KEY,
                schema JSON NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            -- Documents
            CREATE TABLE IF NOT EXISTS _documents (
                collection TEXT NOT NULL,
                id TEXT NOT NULL,
                data JSON NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                PRIMARY KEY (collection, id)
            );

            -- Full-text search
            CREATE VIRTUAL TABLE IF NOT EXISTS _fts USING fts5(
                collection,
                doc_id,
                content,
                tokenize='unicode61'
            );

            -- Edges
            CREATE TABLE IF NOT EXISTS _edges (
                collection TEXT NOT NULL,
                source TEXT NOT NULL,
                target TEXT NOT NULL,
                edge_type TEXT NOT NULL,
                PRIMARY KEY (collection, source, edge_type, target)
            );

            CREATE INDEX IF NOT EXISTS _edges_target
                ON _edges(collection, target, edge_type);

            -- PageRank cache
            CREATE TABLE IF NOT EXISTS _pagerank (
                collection TEXT NOT NULL,
                doc_id TEXT NOT NULL,
                rank REAL NOT NULL,
                computed_at INTEGER NOT NULL,
                PRIMARY KEY (collection, doc_id)
            );

            -- ============================================
            -- TEMPORAL FEATURES (Snapshots & Deltas)
            -- ============================================

            -- Snapshots (point-in-time versions of the graph)
            CREATE TABLE IF NOT EXISTS _snapshots (
                collection TEXT NOT NULL,
                snapshot_id TEXT NOT NULL,
                parent_id TEXT,
                branch TEXT NOT NULL DEFAULT 'main',
                created_at INTEGER NOT NULL,
                effective_at INTEGER,  -- User-specified timestamp for historical imports
                metadata JSON,
                is_materialized INTEGER NOT NULL DEFAULT 0,  -- 1 = full snapshot, 0 = delta only
                PRIMARY KEY (collection, snapshot_id)
            );

            CREATE INDEX IF NOT EXISTS _snapshots_time
                ON _snapshots(collection, created_at);

            CREATE INDEX IF NOT EXISTS _snapshots_effective
                ON _snapshots(collection, effective_at);

            CREATE INDEX IF NOT EXISTS _snapshots_branch
                ON _snapshots(collection, branch, created_at);

            CREATE INDEX IF NOT EXISTS _snapshots_materialized
                ON _snapshots(collection, is_materialized, created_at);

            -- Document state per snapshot (copy-on-write)
            -- Only stores documents that changed from parent snapshot
            CREATE TABLE IF NOT EXISTS _document_states (
                collection TEXT NOT NULL,
                snapshot_id TEXT NOT NULL,
                doc_id TEXT NOT NULL,
                state TEXT NOT NULL,  -- 'active' or 'deleted'
                data JSON,            -- NULL means inherit from parent
                PRIMARY KEY (collection, snapshot_id, doc_id)
            );

            CREATE INDEX IF NOT EXISTS _document_states_doc
                ON _document_states(collection, doc_id);

            -- Edge state per snapshot
            CREATE TABLE IF NOT EXISTS _edge_states (
                collection TEXT NOT NULL,
                snapshot_id TEXT NOT NULL,
                source TEXT NOT NULL,
                target TEXT NOT NULL,
                edge_type TEXT NOT NULL,
                state TEXT NOT NULL,  -- 'active' or 'deleted'
                PRIMARY KEY (collection, snapshot_id, source, target, edge_type)
            );

            -- Deltas (diffs auto-computed between snapshots)
            CREATE TABLE IF NOT EXISTS _deltas (
                collection TEXT NOT NULL,
                from_snapshot TEXT NOT NULL,
                to_snapshot TEXT NOT NULL,
                doc_id TEXT NOT NULL,
                operation TEXT NOT NULL,  -- 'created', 'modified', 'deleted', 'renamed'
                old_data JSON,
                new_data JSON,
                field_changes JSON,
                PRIMARY KEY (collection, from_snapshot, to_snapshot, doc_id)
            );

            CREATE INDEX IF NOT EXISTS _deltas_doc
                ON _deltas(collection, doc_id);

            -- Snapshot reports (user or LLM-provided summaries)
            CREATE TABLE IF NOT EXISTS _snapshot_reports (
                collection TEXT NOT NULL,
                snapshot_id TEXT NOT NULL,
                report_type TEXT NOT NULL,
                content JSON NOT NULL,
                created_at INTEGER NOT NULL,
                PRIMARY KEY (collection, snapshot_id, report_type)
            );

            -- Delta reports (user or LLM-provided change summaries)
            CREATE TABLE IF NOT EXISTS _delta_reports (
                collection TEXT NOT NULL,
                from_snapshot TEXT NOT NULL,
                to_snapshot TEXT NOT NULL,
                report_type TEXT NOT NULL,
                content JSON NOT NULL,
                created_at INTEGER NOT NULL,
                PRIMARY KEY (collection, from_snapshot, to_snapshot, report_type)
            );

            -- ============================================
            -- SEMANTIC EMBEDDINGS (optional, enable with 'embeddings' feature)
            -- ============================================

            -- Embeddings stored at change points (temporal semantic search)
            -- Only re-embeds when content actually changes (content_hash)
            CREATE TABLE IF NOT EXISTS _embeddings (
                collection TEXT NOT NULL,
                doc_id TEXT NOT NULL,
                snapshot_id TEXT NOT NULL,  -- Snapshot when this embedding was computed
                content_hash TEXT NOT NULL, -- SHA-256 of embedded content for change detection
                embedding BLOB NOT NULL,    -- Serialized f32 vector (384 dims for MiniLM)
                created_at INTEGER NOT NULL,
                PRIMARY KEY (collection, doc_id, snapshot_id)
            );

            -- Index for efficient temporal queries (find latest embedding at or before snapshot)
            CREATE INDEX IF NOT EXISTS _embeddings_doc_time
                ON _embeddings(collection, doc_id, snapshot_id);

            -- Index for batch retrieval by snapshot
            CREATE INDEX IF NOT EXISTS _embeddings_snapshot
                ON _embeddings(collection, snapshot_id);

            -- Embedding queue for background processing
            CREATE TABLE IF NOT EXISTS _embedding_queue (
                collection TEXT NOT NULL,
                doc_id TEXT NOT NULL,
                snapshot_id TEXT NOT NULL,
                priority INTEGER NOT NULL DEFAULT 0, -- Higher = more urgent
                created_at INTEGER NOT NULL,
                PRIMARY KEY (collection, doc_id, snapshot_id)
            );

            -- Collection-level setting for temporal features
            -- Stored as metadata in _collections.schema JSON
            "#,
        )?;
        Ok(())
    }

    pub(crate) fn conn(&self) -> &Connection {
        &self.conn
    }
}
