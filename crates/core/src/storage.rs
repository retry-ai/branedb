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

    // ============================================
    // EMBEDDING STORAGE METHODS
    // ============================================

    /// Store an embedding for a document at a specific snapshot
    #[cfg(feature = "embeddings")]
    pub fn store_embedding(
        &self,
        collection: &str,
        doc_id: &str,
        snapshot_id: &str,
        content_hash: &str,
        embedding: &[u8],
    ) -> Result<()> {
        let now = chrono::Utc::now().timestamp();

        self.conn().execute(
            "INSERT OR REPLACE INTO _embeddings
             (collection, doc_id, snapshot_id, content_hash, embedding, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![collection, doc_id, snapshot_id, content_hash, embedding, now],
        )?;

        Ok(())
    }

    /// Get the latest embedding for a document at or before a specific snapshot
    #[cfg(feature = "embeddings")]
    pub fn get_embedding_at_snapshot(
        &self,
        collection: &str,
        doc_id: &str,
        snapshot_id: &str,
    ) -> Result<Option<(String, Vec<u8>)>> {
        // Get the snapshot's created_at time first
        let snapshot_time: i64 = self.conn().query_row(
            "SELECT created_at FROM _snapshots WHERE collection = ?1 AND snapshot_id = ?2",
            rusqlite::params![collection, snapshot_id],
            |row| row.get(0),
        )?;

        // Find the latest embedding at or before this snapshot
        let mut stmt = self.conn().prepare(
            "SELECT e.content_hash, e.embedding
             FROM _embeddings e
             JOIN _snapshots s ON e.collection = s.collection AND e.snapshot_id = s.snapshot_id
             WHERE e.collection = ?1 AND e.doc_id = ?2 AND s.created_at <= ?3
             ORDER BY s.created_at DESC
             LIMIT 1",
        )?;

        let result = stmt.query_row(
            rusqlite::params![collection, doc_id, snapshot_time],
            |row| {
                let hash: String = row.get(0)?;
                let embedding: Vec<u8> = row.get(1)?;
                Ok((hash, embedding))
            },
        );

        match result {
            Ok(data) => Ok(Some(data)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Get all embeddings for documents in a collection at a specific snapshot
    #[cfg(feature = "embeddings")]
    pub fn get_embeddings_at_snapshot(
        &self,
        collection: &str,
        snapshot_id: &str,
    ) -> Result<Vec<(String, Vec<u8>)>> {
        // Get the snapshot's created_at time
        let snapshot_time: i64 = self.conn().query_row(
            "SELECT created_at FROM _snapshots WHERE collection = ?1 AND snapshot_id = ?2",
            rusqlite::params![collection, snapshot_id],
            |row| row.get(0),
        )?;

        // For each document in the snapshot, get the latest embedding
        // This is a more complex query that finds the most recent embedding for each doc
        let mut stmt = self.conn().prepare(
            "WITH latest_embeddings AS (
                SELECT e.doc_id, e.embedding, s.created_at,
                       ROW_NUMBER() OVER (PARTITION BY e.doc_id ORDER BY s.created_at DESC) as rn
                FROM _embeddings e
                JOIN _snapshots s ON e.collection = s.collection AND e.snapshot_id = s.snapshot_id
                WHERE e.collection = ?1 AND s.created_at <= ?2
            )
            SELECT doc_id, embedding
            FROM latest_embeddings
            WHERE rn = 1",
        )?;

        let mut results = Vec::new();
        let mut rows = stmt.query(rusqlite::params![collection, snapshot_time])?;

        while let Some(row) = rows.next()? {
            let doc_id: String = row.get(0)?;
            let embedding: Vec<u8> = row.get(1)?;
            results.push((doc_id, embedding));
        }

        Ok(results)
    }

    /// Check if content hash has changed since last embedding
    #[cfg(feature = "embeddings")]
    pub fn needs_reembedding(
        &self,
        collection: &str,
        doc_id: &str,
        new_content_hash: &str,
    ) -> Result<bool> {
        let mut stmt = self.conn().prepare(
            "SELECT content_hash FROM _embeddings
             WHERE collection = ?1 AND doc_id = ?2
             ORDER BY created_at DESC LIMIT 1",
        )?;

        let result = stmt.query_row(
            rusqlite::params![collection, doc_id],
            |row| row.get::<_, String>(0),
        );

        match result {
            Ok(old_hash) => Ok(old_hash != new_content_hash),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(true), // Never embedded
            Err(e) => Err(e.into()),
        }
    }

    /// Add document to embedding queue for background processing
    #[cfg(feature = "embeddings")]
    pub fn queue_for_embedding(
        &self,
        collection: &str,
        doc_id: &str,
        snapshot_id: &str,
        priority: i32,
    ) -> Result<()> {
        let now = chrono::Utc::now().timestamp();

        self.conn().execute(
            "INSERT OR REPLACE INTO _embedding_queue
             (collection, doc_id, snapshot_id, priority, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![collection, doc_id, snapshot_id, priority, now],
        )?;

        Ok(())
    }

    /// Get next batch of documents to embed from queue
    #[cfg(feature = "embeddings")]
    pub fn get_embedding_queue_batch(
        &self,
        collection: &str,
        batch_size: usize,
    ) -> Result<Vec<(String, String)>> {
        let mut stmt = self.conn().prepare(
            "SELECT doc_id, snapshot_id FROM _embedding_queue
             WHERE collection = ?1
             ORDER BY priority DESC, created_at ASC
             LIMIT ?2",
        )?;

        let mut results = Vec::new();
        let mut rows = stmt.query(rusqlite::params![collection, batch_size as i64])?;

        while let Some(row) = rows.next()? {
            results.push((row.get(0)?, row.get(1)?));
        }

        Ok(results)
    }

    /// Remove document from embedding queue
    #[cfg(feature = "embeddings")]
    pub fn remove_from_embedding_queue(
        &self,
        collection: &str,
        doc_id: &str,
        snapshot_id: &str,
    ) -> Result<()> {
        self.conn().execute(
            "DELETE FROM _embedding_queue
             WHERE collection = ?1 AND doc_id = ?2 AND snapshot_id = ?3",
            rusqlite::params![collection, doc_id, snapshot_id],
        )?;

        Ok(())
    }
}
