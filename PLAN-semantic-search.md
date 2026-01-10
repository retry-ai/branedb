# Semantic Search Implementation Plan

## Implementation Status

| Phase | Status | Notes |
|-------|--------|-------|
| Phase 1: Storage Foundation | **COMPLETE** | `hnsw_rs` deps, schema tables, semantic.rs, hnsw.rs |
| Phase 2: Public API | **COMPLETE** | Brane methods for store/get/search embeddings |
| Phase 3: Temporal Integration | PLANNED | Snapshot commit hooks pending |
| Phase 4: REST API | **COMPLETE** | Admin visualizer semantic search endpoint |
| Phase 5: Testing | **COMPLETE** | Unit tests for HNSW, byte conversion |
| Visualizer UI | **COMPLETE** | Toggle for FTS/Semantic search modes |

## Overview

Add vector storage and HNSW-indexed similarity search to BraneDB core. No embedding generation - that's the developer's/BraneRAG's responsibility.

**Key Decisions:**
- Use `hnsw_rs` (pure Rust, no C++ deps, cross-platform)
- Materialization-aligned indexes (build at materialization points only)
- SQLite for embedding storage, HNSW rebuilt on demand for simplicity

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        BraneDB Core                             │
│                                                                 │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │  SQLite: _embeddings table                                │  │
│  │  • entity_id, embedding (BLOB), dimensions, model_name    │  │
│  │  • Source of truth for all embeddings                     │  │
│  └───────────────────────────────────────────────────────────┘  │
│                              │                                  │
│                              ▼                                  │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │  HNSW Indexes (hnsw_rs)                                   │  │
│  │  • current.hnsw - live index for current state            │  │
│  │  • snap_{id}.hnsw - indexes at materialization points     │  │
│  └───────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘

File Layout:
  database.db                    # SQLite
  database.embeddings/           # HNSW indexes
  ├── companies/
  │   ├── current.hnsw
  │   ├── snap_001.hnsw         # Materialized
  │   └── snap_010.hnsw         # Materialized
  └── products/
      └── current.hnsw
```

## Temporal Strategy: Materialization-Aligned Indexes

```
Snapshots:  [1]  [2]  [3]  [4]  [5]  [6]  [7]  [8]  [9]  [10] ...
             │              │              │              │
Materialized ●──────────────●──────────────●──────────────●
             │              │              │              │
HNSW Index   ■              ■              ■              ■

Query at snapshot 7:
  1. Find nearest materialized snapshot (5)
  2. Query index at snapshot 5, over-fetch 3x
  3. Post-filter by temporal validity
  4. Return top K results
```

## Files to Create/Modify

```
crates/core/src/
├── lib.rs              # Add public API + exports
├── storage.rs          # Add _embeddings tables to schema
├── semantic.rs         # NEW: Embedding storage + search
├── hnsw.rs             # NEW: HNSW index management
└── error.rs            # Add semantic-related error variants

crates/core/Cargo.toml  # Add hnsw_rs dependency

crates/server/src/
└── admin/routes.rs     # Add REST endpoints
```

---

## Phase 1: Storage Foundation

### Task 1.1: Add Dependencies
**File:** `crates/core/Cargo.toml`

```toml
[dependencies]
hnsw_rs = "0.3"
```

### Task 1.2: Add Schema Tables
**File:** `crates/core/src/storage.rs`

```sql
-- Vector embeddings storage (source of truth)
CREATE TABLE IF NOT EXISTS _embeddings (
    collection TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    embedding BLOB NOT NULL,
    dimensions INTEGER NOT NULL,
    model_name TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (collection, entity_id)
);

CREATE INDEX IF NOT EXISTS _embeddings_collection
    ON _embeddings(collection);

-- Temporal embedding states (follows _document_states pattern)
CREATE TABLE IF NOT EXISTS _embedding_states (
    collection TEXT NOT NULL,
    snapshot_id TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    state TEXT NOT NULL,              -- 'active' or 'deleted'
    embedding BLOB,                   -- NULL = inherit from parent
    dimensions INTEGER,
    PRIMARY KEY (collection, snapshot_id, entity_id)
);

CREATE INDEX IF NOT EXISTS _embedding_states_entity
    ON _embedding_states(collection, entity_id);
```

### Task 1.3: Create Semantic Module
**File:** `crates/core/src/semantic.rs`

```rust
use crate::{Document, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::storage::Storage;

/// Options for semantic search
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SemanticSearchOptions {
    pub limit: usize,
    pub min_score: Option<f32>,
    pub include_document: bool,
    pub ef_search: Option<usize>,  // HNSW search parameter
}

/// A hit from semantic search
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticHit {
    pub id: String,
    pub score: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
}

/// Result of semantic search
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticSearchResult {
    pub found: usize,
    pub hits: Vec<SemanticHit>,
    pub search_time_ms: u64,
}

// === Byte Conversion Helpers ===

/// Convert f32 embedding to bytes (little-endian)
pub fn embedding_to_bytes(embedding: &[f32]) -> Vec<u8> {
    embedding.iter().flat_map(|f| f.to_le_bytes()).collect()
}

/// Convert bytes back to f32 embedding
pub fn bytes_to_embedding(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap()))
        .collect()
}

impl Storage {
    /// Store an embedding for an entity
    pub fn store_embedding(
        &self,
        collection: &str,
        entity_id: &str,
        embedding: &[f32],
        model_name: Option<&str>,
    ) -> Result<()> {
        let embedding_bytes = embedding_to_bytes(embedding);
        let dimensions = embedding.len() as i32;
        let now = chrono::Utc::now().timestamp();

        self.conn().execute(
            r#"
            INSERT INTO _embeddings (collection, entity_id, embedding, dimensions, model_name, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
            ON CONFLICT(collection, entity_id) DO UPDATE SET
                embedding = excluded.embedding,
                dimensions = excluded.dimensions,
                model_name = excluded.model_name,
                updated_at = excluded.updated_at
            "#,
            params![collection, entity_id, embedding_bytes, dimensions, model_name, now],
        )?;

        Ok(())
    }

    /// Store multiple embeddings in a batch
    pub fn store_embeddings_batch(
        &self,
        collection: &str,
        embeddings: &[(&str, &[f32])],  // (entity_id, embedding)
        model_name: Option<&str>,
    ) -> Result<usize> {
        let now = chrono::Utc::now().timestamp();
        let mut count = 0;

        for (entity_id, embedding) in embeddings {
            let embedding_bytes = embedding_to_bytes(embedding);
            let dimensions = embedding.len() as i32;

            self.conn().execute(
                r#"
                INSERT INTO _embeddings (collection, entity_id, embedding, dimensions, model_name, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)
                ON CONFLICT(collection, entity_id) DO UPDATE SET
                    embedding = excluded.embedding,
                    dimensions = excluded.dimensions,
                    model_name = excluded.model_name,
                    updated_at = excluded.updated_at
                "#,
                params![collection, entity_id, embedding_bytes, dimensions, model_name, now],
            )?;
            count += 1;
        }

        Ok(count)
    }

    /// Get embedding for an entity
    pub fn get_embedding(
        &self,
        collection: &str,
        entity_id: &str,
    ) -> Result<Option<Vec<f32>>> {
        let result = self.conn().query_row(
            "SELECT embedding FROM _embeddings WHERE collection = ?1 AND entity_id = ?2",
            params![collection, entity_id],
            |row| {
                let bytes: Vec<u8> = row.get(0)?;
                Ok(bytes_to_embedding(&bytes))
            },
        );

        match result {
            Ok(embedding) => Ok(Some(embedding)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Delete embedding for an entity
    pub fn delete_embedding(
        &self,
        collection: &str,
        entity_id: &str,
    ) -> Result<bool> {
        let rows = self.conn().execute(
            "DELETE FROM _embeddings WHERE collection = ?1 AND entity_id = ?2",
            params![collection, entity_id],
        )?;
        Ok(rows > 0)
    }

    /// Get all embeddings for a collection
    pub fn get_all_embeddings(
        &self,
        collection: &str,
    ) -> Result<Vec<(String, Vec<f32>)>> {
        let mut stmt = self.conn().prepare(
            "SELECT entity_id, embedding FROM _embeddings WHERE collection = ?1"
        )?;

        let results: Vec<(String, Vec<f32>)> = stmt
            .query_map(params![collection], |row| {
                let id: String = row.get(0)?;
                let bytes: Vec<u8> = row.get(1)?;
                Ok((id, bytes_to_embedding(&bytes)))
            })?
            .filter_map(|r| r.ok())
            .collect();

        Ok(results)
    }

    /// Count embeddings in a collection
    pub fn count_embeddings(&self, collection: &str) -> Result<usize> {
        let count: i64 = self.conn().query_row(
            "SELECT COUNT(*) FROM _embeddings WHERE collection = ?1",
            params![collection],
            |row| row.get(0),
        )?;
        Ok(count as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedding_bytes_roundtrip() {
        let original = vec![0.1, 0.2, -0.3, 0.4];
        let bytes = embedding_to_bytes(&original);
        let recovered = bytes_to_embedding(&bytes);
        assert_eq!(original, recovered);
    }
}
```

### Task 1.4: Create HNSW Index Module
**File:** `crates/core/src/hnsw.rs`

```rust
use crate::{Error, Result};
use hnsw_rs::prelude::*;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// HNSW index configuration
#[derive(Debug, Clone)]
pub struct HnswConfig {
    /// Max connections per node (M parameter), default 16
    pub max_connections: usize,
    /// Connections for layer 0 (M0 parameter), default 32
    pub max_connections_0: usize,
    /// Search width during construction, default 200
    pub ef_construction: usize,
    /// Search width during query (can be overridden per query), default 100
    pub ef_search: usize,
}

impl Default for HnswConfig {
    fn default() -> Self {
        Self {
            max_connections: 16,
            max_connections_0: 32,
            ef_construction: 200,
            ef_search: 100,
        }
    }
}

/// Manages HNSW indexes for a collection
pub struct EmbeddingIndex {
    /// The HNSW graph
    hnsw: Hnsw<f32, DistCosine>,
    /// Mapping from internal index to entity_id
    id_map: Vec<String>,
    /// Reverse mapping from entity_id to internal index
    id_to_idx: HashMap<String, usize>,
    /// Collection name
    collection: String,
    /// Snapshot ID (None = current)
    snapshot_id: Option<String>,
    /// Configuration
    config: HnswConfig,
}

impl EmbeddingIndex {
    /// Create a new empty index
    pub fn new(collection: &str, dimensions: usize, config: HnswConfig) -> Self {
        let hnsw = Hnsw::new(
            config.max_connections,
            dimensions,
            16,  // number of layers
            config.ef_construction,
            DistCosine {},
        );

        Self {
            hnsw,
            id_map: Vec::new(),
            id_to_idx: HashMap::new(),
            collection: collection.to_string(),
            snapshot_id: None,
            config,
        }
    }

    /// Build index from embeddings
    pub fn build_from_embeddings(
        collection: &str,
        embeddings: &[(String, Vec<f32>)],
        config: HnswConfig,
    ) -> Result<Self> {
        if embeddings.is_empty() {
            return Err(Error::NoEmbeddings(collection.to_string()));
        }

        let dimensions = embeddings[0].1.len();
        let mut index = Self::new(collection, dimensions, config);

        for (entity_id, embedding) in embeddings {
            index.insert(entity_id, embedding)?;
        }

        Ok(index)
    }

    /// Insert a vector into the index
    pub fn insert(&mut self, entity_id: &str, embedding: &[f32]) -> Result<()> {
        if self.snapshot_id.is_some() {
            return Err(Error::InvalidOperation(
                "Cannot modify a snapshot index".to_string(),
            ));
        }

        let idx = self.id_map.len();
        self.id_map.push(entity_id.to_string());
        self.id_to_idx.insert(entity_id.to_string(), idx);

        // hnsw_rs uses (&[f32], usize) for insertion
        self.hnsw.insert((&embedding.to_vec(), idx));

        Ok(())
    }

    /// Search for nearest neighbors
    pub fn search(&self, query: &[f32], k: usize, ef: Option<usize>) -> Vec<(String, f32)> {
        let ef_search = ef.unwrap_or(self.config.ef_search);

        let neighbors = self.hnsw.search(query, k, ef_search);

        neighbors
            .into_iter()
            .map(|n| {
                let entity_id = self.id_map[n.d_id].clone();
                // Convert distance to similarity (cosine distance to cosine similarity)
                let similarity = 1.0 - n.distance;
                (entity_id, similarity)
            })
            .collect()
    }

    /// Get index file path
    fn index_path(base_dir: &Path, collection: &str, snapshot_id: Option<&str>) -> PathBuf {
        let mut path = base_dir.join(collection);
        match snapshot_id {
            Some(snap) => path.join(format!("snap_{}.hnsw", snap)),
            None => path.join("current.hnsw"),
        }
    }

    /// Save index to disk
    pub fn save(&self, base_dir: &Path) -> Result<()> {
        let path = Self::index_path(base_dir, &self.collection, self.snapshot_id.as_deref());

        // Ensure directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        // Save HNSW graph
        self.hnsw.file_dump(&path)?;

        // Save id_map alongside
        let map_path = path.with_extension("idmap");
        let map_data = serde_json::to_vec(&self.id_map)?;
        fs::write(&map_path, map_data)?;

        Ok(())
    }

    /// Load index from disk
    pub fn load(
        base_dir: &Path,
        collection: &str,
        snapshot_id: Option<&str>,
        config: HnswConfig,
    ) -> Result<Option<Self>> {
        let path = Self::index_path(base_dir, collection, snapshot_id);

        if !path.exists() {
            return Ok(None);
        }

        // Load id_map
        let map_path = path.with_extension("idmap");
        let map_data = fs::read(&map_path)?;
        let id_map: Vec<String> = serde_json::from_slice(&map_data)?;

        // Build reverse mapping
        let id_to_idx: HashMap<String, usize> = id_map
            .iter()
            .enumerate()
            .map(|(idx, id)| (id.clone(), idx))
            .collect();

        // Load HNSW graph
        let hnsw: Hnsw<f32, DistCosine> = Hnsw::load(&path)?;

        Ok(Some(Self {
            hnsw,
            id_map,
            id_to_idx,
            collection: collection.to_string(),
            snapshot_id: snapshot_id.map(String::from),
            config,
        }))
    }

    /// Check if index exists on disk
    pub fn exists(base_dir: &Path, collection: &str, snapshot_id: Option<&str>) -> bool {
        Self::index_path(base_dir, collection, snapshot_id).exists()
    }

    /// Delete index from disk
    pub fn delete(base_dir: &Path, collection: &str, snapshot_id: Option<&str>) -> Result<()> {
        let path = Self::index_path(base_dir, collection, snapshot_id);
        let map_path = path.with_extension("idmap");

        if path.exists() {
            fs::remove_file(&path)?;
        }
        if map_path.exists() {
            fs::remove_file(&map_path)?;
        }

        Ok(())
    }

    /// Get number of vectors in index
    pub fn len(&self) -> usize {
        self.id_map.len()
    }

    /// Check if index is empty
    pub fn is_empty(&self) -> bool {
        self.id_map.is_empty()
    }

    /// Mark this as a snapshot index
    pub fn set_snapshot(&mut self, snapshot_id: &str) {
        self.snapshot_id = Some(snapshot_id.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_index_build_and_search() {
        let embeddings = vec![
            ("doc1".to_string(), vec![1.0, 0.0, 0.0]),
            ("doc2".to_string(), vec![0.9, 0.1, 0.0]),
            ("doc3".to_string(), vec![0.0, 1.0, 0.0]),
        ];

        let index = EmbeddingIndex::build_from_embeddings(
            "test",
            &embeddings,
            HnswConfig::default(),
        ).unwrap();

        let results = index.search(&[1.0, 0.0, 0.0], 3, None);

        assert_eq!(results[0].0, "doc1");
        assert!(results[0].1 > 0.99);
        assert_eq!(results[1].0, "doc2");
    }

    #[test]
    fn test_index_save_load() {
        let tmp = TempDir::new().unwrap();
        let embeddings = vec![
            ("doc1".to_string(), vec![1.0, 0.0, 0.0]),
            ("doc2".to_string(), vec![0.0, 1.0, 0.0]),
        ];

        let index = EmbeddingIndex::build_from_embeddings(
            "test",
            &embeddings,
            HnswConfig::default(),
        ).unwrap();

        index.save(tmp.path()).unwrap();

        let loaded = EmbeddingIndex::load(
            tmp.path(),
            "test",
            None,
            HnswConfig::default(),
        ).unwrap().unwrap();

        assert_eq!(loaded.len(), 2);

        let results = loaded.search(&[1.0, 0.0, 0.0], 2, None);
        assert_eq!(results[0].0, "doc1");
    }
}
```

---

## Phase 2: Public API Integration

### Task 2.1: Add Module Declarations and Exports
**File:** `crates/core/src/lib.rs`

```rust
pub mod hnsw;
pub mod semantic;

pub use hnsw::{EmbeddingIndex, HnswConfig};
pub use semantic::{SemanticHit, SemanticSearchOptions, SemanticSearchResult};
```

### Task 2.2: Add Brane Methods
**File:** `crates/core/src/lib.rs`

```rust
use std::sync::RwLock;
use std::collections::HashMap;

pub struct Brane {
    storage: storage::Storage,
    /// Path to database file (for embedding index directory)
    db_path: Option<PathBuf>,
    /// HNSW indexes cache (collection -> index)
    indexes: RwLock<HashMap<String, EmbeddingIndex>>,
    /// HNSW configuration
    hnsw_config: HnswConfig,
}

impl Brane {
    // ==========================================
    // Semantic Search
    // ==========================================

    /// Store an embedding for an entity
    ///
    /// Also updates the in-memory HNSW index for the collection.
    pub fn store_embedding(
        &self,
        collection: &str,
        entity_id: &str,
        embedding: &[f32],
    ) -> Result<()> {
        self.store_embedding_with_model(collection, entity_id, embedding, None)
    }

    /// Store an embedding with model metadata
    pub fn store_embedding_with_model(
        &self,
        collection: &str,
        entity_id: &str,
        embedding: &[f32],
        model_name: Option<&str>,
    ) -> Result<()> {
        // Store in SQLite
        self.storage.store_embedding(collection, entity_id, embedding, model_name)?;

        // Update HNSW index
        self.ensure_index(collection)?;
        let mut indexes = self.indexes.write().unwrap();
        if let Some(index) = indexes.get_mut(collection) {
            index.insert(entity_id, embedding)?;
        }

        Ok(())
    }

    /// Store multiple embeddings in a batch (more efficient for bulk imports)
    pub fn store_embeddings_batch(
        &self,
        collection: &str,
        embeddings: &[(&str, &[f32])],
        model_name: Option<&str>,
    ) -> Result<usize> {
        let count = self.storage.store_embeddings_batch(collection, embeddings, model_name)?;

        // Rebuild index after batch insert
        self.rebuild_index(collection)?;

        Ok(count)
    }

    /// Get the embedding for an entity
    pub fn get_embedding(
        &self,
        collection: &str,
        entity_id: &str,
    ) -> Result<Option<Vec<f32>>> {
        self.storage.get_embedding(collection, entity_id)
    }

    /// Delete the embedding for an entity
    pub fn delete_embedding(
        &self,
        collection: &str,
        entity_id: &str,
    ) -> Result<bool> {
        let deleted = self.storage.delete_embedding(collection, entity_id)?;

        if deleted {
            // Rebuild index (HNSW doesn't support deletion well)
            self.rebuild_index(collection)?;
        }

        Ok(deleted)
    }

    /// Search by semantic similarity
    pub fn search_semantic(
        &self,
        collection: &str,
        query_embedding: &[f32],
        options: SemanticSearchOptions,
    ) -> Result<SemanticSearchResult> {
        let start = std::time::Instant::now();

        self.ensure_index(collection)?;

        let indexes = self.indexes.read().unwrap();
        let index = indexes.get(collection)
            .ok_or_else(|| Error::NoEmbeddings(collection.to_string()))?;

        let limit = if options.limit == 0 { 10 } else { options.limit };
        let results = index.search(query_embedding, limit, options.ef_search);

        let min_score = options.min_score.unwrap_or(0.0);
        let hits: Vec<SemanticHit> = results
            .into_iter()
            .filter(|(_, score)| *score >= min_score)
            .map(|(id, score)| {
                let document = if options.include_document {
                    self.get_document(collection, &id).ok().flatten()
                } else {
                    None
                };
                SemanticHit { id, score, document }
            })
            .collect();

        Ok(SemanticSearchResult {
            found: hits.len(),
            hits,
            search_time_ms: start.elapsed().as_millis() as u64,
        })
    }

    /// Search by semantic similarity at a specific snapshot
    pub fn search_semantic_at(
        &self,
        collection: &str,
        query_embedding: &[f32],
        snapshot_id: &str,
        options: SemanticSearchOptions,
    ) -> Result<SemanticSearchResult> {
        let start = std::time::Instant::now();

        // Find nearest materialized snapshot
        let materialized = self.find_nearest_materialized_snapshot(collection, snapshot_id)?;

        // Load or get cached index for that snapshot
        let index = self.get_or_build_snapshot_index(collection, &materialized)?;

        // Over-fetch to account for temporal filtering
        let limit = if options.limit == 0 { 10 } else { options.limit };
        let overfetch = limit * 3;
        let results = index.search(query_embedding, overfetch, options.ef_search);

        // Filter by temporal validity
        let min_score = options.min_score.unwrap_or(0.0);
        let hits: Vec<SemanticHit> = results
            .into_iter()
            .filter(|(id, score)| {
                *score >= min_score && self.is_embedding_valid_at(collection, id, snapshot_id)
            })
            .take(limit)
            .map(|(id, score)| {
                let document = if options.include_document {
                    self.get_document_at(collection, &id, snapshot_id).ok().flatten()
                } else {
                    None
                };
                SemanticHit { id, score, document }
            })
            .collect();

        Ok(SemanticSearchResult {
            found: hits.len(),
            hits,
            search_time_ms: start.elapsed().as_millis() as u64,
        })
    }

    /// Rebuild the HNSW index for a collection from SQLite
    pub fn rebuild_index(&self, collection: &str) -> Result<()> {
        let embeddings = self.storage.get_all_embeddings(collection)?;

        if embeddings.is_empty() {
            let mut indexes = self.indexes.write().unwrap();
            indexes.remove(collection);
            return Ok(());
        }

        let index = EmbeddingIndex::build_from_embeddings(
            collection,
            &embeddings,
            self.hnsw_config.clone(),
        )?;

        // Save to disk if we have a db path
        if let Some(base) = &self.db_path {
            let embeddings_dir = base.with_extension("embeddings");
            index.save(&embeddings_dir)?;
        }

        let mut indexes = self.indexes.write().unwrap();
        indexes.insert(collection.to_string(), index);

        Ok(())
    }

    /// Ensure index exists for collection
    fn ensure_index(&self, collection: &str) -> Result<()> {
        {
            let indexes = self.indexes.read().unwrap();
            if indexes.contains_key(collection) {
                return Ok(());
            }
        }

        // Try to load from disk
        if let Some(base) = &self.db_path {
            let embeddings_dir = base.with_extension("embeddings");
            if let Some(index) = EmbeddingIndex::load(
                &embeddings_dir,
                collection,
                None,
                self.hnsw_config.clone(),
            )? {
                let mut indexes = self.indexes.write().unwrap();
                indexes.insert(collection.to_string(), index);
                return Ok(());
            }
        }

        // Build from SQLite
        self.rebuild_index(collection)
    }

    /// Find nearest materialized snapshot <= target
    fn find_nearest_materialized_snapshot(
        &self,
        collection: &str,
        snapshot_id: &str,
    ) -> Result<String> {
        // Query for nearest materialized snapshot
        // This uses existing temporal infrastructure
        todo!("Implement using existing snapshot chain resolution")
    }

    /// Get or build index for a snapshot
    fn get_or_build_snapshot_index(
        &self,
        collection: &str,
        snapshot_id: &str,
    ) -> Result<EmbeddingIndex> {
        // Try to load from disk
        if let Some(base) = &self.db_path {
            let embeddings_dir = base.with_extension("embeddings");
            if let Some(index) = EmbeddingIndex::load(
                &embeddings_dir,
                collection,
                Some(snapshot_id),
                self.hnsw_config.clone(),
            )? {
                return Ok(index);
            }
        }

        // Build from snapshot state
        let embeddings = self.get_all_embeddings_at(collection, snapshot_id)?;
        let mut index = EmbeddingIndex::build_from_embeddings(
            collection,
            &embeddings,
            self.hnsw_config.clone(),
        )?;
        index.set_snapshot(snapshot_id);

        // Save to disk
        if let Some(base) = &self.db_path {
            let embeddings_dir = base.with_extension("embeddings");
            index.save(&embeddings_dir)?;
        }

        Ok(index)
    }

    /// Check if embedding was valid at a snapshot
    fn is_embedding_valid_at(
        &self,
        collection: &str,
        entity_id: &str,
        snapshot_id: &str,
    ) -> bool {
        // Check _embedding_states for validity
        todo!("Implement temporal validity check")
    }

    /// Get all embeddings at a snapshot
    fn get_all_embeddings_at(
        &self,
        collection: &str,
        snapshot_id: &str,
    ) -> Result<Vec<(String, Vec<f32>)>> {
        // Resolve embeddings at snapshot using state chain
        todo!("Implement temporal resolution")
    }
}
```

---

## Phase 3: Temporal Integration

### Task 3.1: Hook into Snapshot Commit
**File:** `crates/core/src/temporal.rs`

```rust
// In commit_snapshot(), after document states are committed:

// If this is a materialization point, snapshot the embedding index
if snapshot.is_materialized {
    self.snapshot_embedding_index(collection, &snapshot.id)?;
}

fn snapshot_embedding_index(&self, collection: &str, snapshot_id: &str) -> Result<()> {
    // 1. Copy current embedding states to _embedding_states for this snapshot
    // 2. Build and save HNSW index for this snapshot

    // Copy active embeddings to snapshot state
    self.storage.conn().execute(
        r#"
        INSERT INTO _embedding_states (collection, snapshot_id, entity_id, state, embedding, dimensions)
        SELECT collection, ?2, entity_id, 'active', embedding, dimensions
        FROM _embeddings
        WHERE collection = ?1
        "#,
        params![collection, snapshot_id],
    )?;

    // Build snapshot index
    let embeddings = self.storage.get_all_embeddings(collection)?;
    if !embeddings.is_empty() {
        let mut index = EmbeddingIndex::build_from_embeddings(
            collection,
            &embeddings,
            self.hnsw_config.clone(),
        )?;
        index.set_snapshot(snapshot_id);

        if let Some(base) = &self.db_path {
            let embeddings_dir = base.with_extension("embeddings");
            index.save(&embeddings_dir)?;
        }
    }

    Ok(())
}
```

### Task 3.2: Implement Temporal Resolution
**File:** `crates/core/src/semantic.rs` (additions)

```rust
impl Storage {
    /// Get all embeddings at a specific snapshot
    pub fn get_all_embeddings_at(
        &self,
        collection: &str,
        snapshot_id: &str,
    ) -> Result<Vec<(String, Vec<f32>)>> {
        // Walk snapshot chain to resolve embedding states
        // Similar to document state resolution

        let chain = self.get_snapshot_chain(collection, snapshot_id)?;

        let mut embeddings: HashMap<String, Vec<f32>> = HashMap::new();
        let mut deleted: HashSet<String> = HashSet::new();

        // Walk from oldest to newest
        for snap_id in chain.iter().rev() {
            let mut stmt = self.conn().prepare(
                r#"
                SELECT entity_id, state, embedding
                FROM _embedding_states
                WHERE collection = ?1 AND snapshot_id = ?2
                "#
            )?;

            let rows = stmt.query_map(params![collection, snap_id], |row| {
                let entity_id: String = row.get(0)?;
                let state: String = row.get(1)?;
                let embedding: Option<Vec<u8>> = row.get(2)?;
                Ok((entity_id, state, embedding))
            })?;

            for row in rows {
                let (entity_id, state, embedding_bytes) = row?;

                if state == "deleted" {
                    deleted.insert(entity_id.clone());
                    embeddings.remove(&entity_id);
                } else if state == "active" {
                    deleted.remove(&entity_id);
                    if let Some(bytes) = embedding_bytes {
                        embeddings.insert(entity_id, bytes_to_embedding(&bytes));
                    }
                }
            }
        }

        Ok(embeddings.into_iter().collect())
    }

    /// Check if embedding was valid at a snapshot
    pub fn is_embedding_valid_at(
        &self,
        collection: &str,
        entity_id: &str,
        snapshot_id: &str,
    ) -> Result<bool> {
        let chain = self.get_snapshot_chain(collection, snapshot_id)?;

        // Walk from newest to oldest, find first state entry
        for snap_id in &chain {
            let result = self.conn().query_row(
                r#"
                SELECT state FROM _embedding_states
                WHERE collection = ?1 AND snapshot_id = ?2 AND entity_id = ?3
                "#,
                params![collection, snap_id, entity_id],
                |row| row.get::<_, String>(0),
            );

            match result {
                Ok(state) => return Ok(state == "active"),
                Err(rusqlite::Error::QueryReturnedNoRows) => continue,
                Err(e) => return Err(e.into()),
            }
        }

        // Not found in any snapshot state - check base embeddings
        Ok(self.get_embedding(collection, entity_id)?.is_some())
    }
}
```

---

## Phase 4: REST API

### Task 4.1: Add Endpoints
**File:** `crates/server/src/admin/routes.rs`

```rust
// In router():
.route("/api/collections/:name/embeddings/:id",
    get(get_embedding)
    .put(store_embedding)
    .delete(delete_embedding))
.route("/api/collections/:name/embeddings",
    post(store_embeddings_batch))
.route("/api/collections/:name/search/semantic",
    post(search_semantic))
.route("/api/collections/:name/search/semantic/:snapshot",
    post(search_semantic_at))
.route("/api/collections/:name/embeddings/rebuild",
    post(rebuild_index))
```

See original plan for handler implementations.

---

## Phase 5: Testing

### Task 5.1: Unit Tests
- Byte conversion roundtrip
- Cosine similarity
- HNSW build/search
- HNSW save/load

### Task 5.2: Integration Tests
- Store and retrieve embeddings
- Semantic search ordering
- Temporal semantic search
- Batch import
- REST API endpoints

---

## Task Summary

| Phase | Task | Effort | Dependencies |
|-------|------|--------|--------------|
| 1 | Add hnsw_rs dependency | S | None |
| 1 | Schema tables | S | None |
| 1 | Semantic module (storage) | M | Schema |
| 1 | HNSW module | L | hnsw_rs |
| 2 | Public API | M | Semantic + HNSW |
| 3 | Snapshot commit hook | M | Public API |
| 3 | Temporal resolution | L | Snapshot hook |
| 4 | REST endpoints | M | Public API |
| 5 | Tests | M | All |

## Out of Scope (BraneRAG)

- Embedding generation (OpenAI, Qwen, etc.)
- Reranking
- Community detection
- LLM-generated descriptions
- Auto-embedding on insert
