# Semantic Search Implementation Plan

## Overview

Add vector storage and similarity search to BraneDB core. No embedding generation - that's the developer's/BraneRAG's responsibility.

## Files to Create/Modify

```
crates/core/src/
├── lib.rs              # Add public API + exports
├── storage.rs          # Add _embeddings tables to schema
├── semantic.rs         # NEW: Core semantic search implementation
└── error.rs            # Add semantic-related error variants

crates/server/src/
└── admin/routes.rs     # Add REST endpoints
```

## Implementation Tasks

### Phase 1: Storage Foundation

#### Task 1.1: Add Schema Tables
**File:** `crates/core/src/storage.rs`

Add to `init_schema()`:
```sql
-- Vector embeddings storage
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

#### Task 1.2: Create Semantic Module
**File:** `crates/core/src/semantic.rs` (new)

```rust
use crate::{Document, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::storage::Storage;

/// Options for semantic search
#[derive(Debug, Clone, Default)]
pub struct SemanticSearchOptions {
    pub limit: usize,
    pub filter_by: Option<String>,
    pub min_score: Option<f32>,
    pub include_document: bool,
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

impl Storage {
    /// Store an embedding for an entity
    pub fn store_embedding(
        &self,
        collection: &str,
        entity_id: &str,
        embedding: &[f32],
        model_name: Option<&str>,
    ) -> Result<()> {
        // Convert f32 slice to bytes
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

    /// Semantic similarity search using cosine similarity
    pub fn search_semantic(
        &self,
        collection: &str,
        query_embedding: &[f32],
        options: &SemanticSearchOptions,
    ) -> Result<SemanticSearchResult> {
        let start = std::time::Instant::now();
        let limit = if options.limit == 0 { 10 } else { options.limit };
        let min_score = options.min_score.unwrap_or(0.0);

        // Load all embeddings for collection (brute force for now)
        // TODO: Add HNSW index for scale
        let mut stmt = self.conn().prepare(
            "SELECT entity_id, embedding FROM _embeddings WHERE collection = ?1"
        )?;

        let mut candidates: Vec<(String, f32)> = stmt
            .query_map(params![collection], |row| {
                let id: String = row.get(0)?;
                let bytes: Vec<u8> = row.get(1)?;
                let embedding = bytes_to_embedding(&bytes);
                let score = cosine_similarity(query_embedding, &embedding);
                Ok((id, score))
            })?
            .filter_map(|r| r.ok())
            .filter(|(_, score)| *score >= min_score)
            .collect();

        // Sort by score descending
        candidates.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let found = candidates.len();

        // Apply filter if provided
        let hits: Vec<SemanticHit> = candidates
            .into_iter()
            .take(limit)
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
            found,
            hits,
            search_time_ms: start.elapsed().as_millis() as u64,
        })
    }

    /// Point-in-time semantic search
    pub fn search_semantic_at(
        &self,
        collection: &str,
        query_embedding: &[f32],
        snapshot_id: &str,
        options: &SemanticSearchOptions,
    ) -> Result<SemanticSearchResult> {
        // Similar to search_semantic but resolves embeddings at snapshot
        // Uses _embedding_states with parent chain resolution
        todo!("Implement temporal semantic search")
    }

    /// Store embedding state for temporal tracking
    pub fn store_embedding_state(
        &self,
        collection: &str,
        snapshot_id: &str,
        entity_id: &str,
        embedding: Option<&[f32]>,
        state: &str, // "active" or "deleted"
    ) -> Result<()> {
        let (embedding_bytes, dimensions): (Option<Vec<u8>>, Option<i32>) = match embedding {
            Some(e) => (Some(embedding_to_bytes(e)), Some(e.len() as i32)),
            None => (None, None),
        };

        self.conn().execute(
            r#"
            INSERT INTO _embedding_states (collection, snapshot_id, entity_id, state, embedding, dimensions)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ON CONFLICT(collection, snapshot_id, entity_id) DO UPDATE SET
                state = excluded.state,
                embedding = excluded.embedding,
                dimensions = excluded.dimensions
            "#,
            params![collection, snapshot_id, entity_id, state, embedding_bytes, dimensions],
        )?;

        Ok(())
    }
}

// === Helper Functions ===

/// Convert f32 embedding to bytes (little-endian)
fn embedding_to_bytes(embedding: &[f32]) -> Vec<u8> {
    embedding.iter().flat_map(|f| f.to_le_bytes()).collect()
}

/// Convert bytes back to f32 embedding
fn bytes_to_embedding(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap()))
        .collect()
}

/// Compute cosine similarity between two vectors
fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }

    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }

    dot / (norm_a * norm_b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        assert!((cosine_similarity(&a, &b) - 1.0).abs() < 0.0001);

        let c = vec![0.0, 1.0, 0.0];
        assert!((cosine_similarity(&a, &c) - 0.0).abs() < 0.0001);

        let d = vec![-1.0, 0.0, 0.0];
        assert!((cosine_similarity(&a, &d) - (-1.0)).abs() < 0.0001);
    }

    #[test]
    fn test_embedding_bytes_roundtrip() {
        let original = vec![0.1, 0.2, -0.3, 0.4];
        let bytes = embedding_to_bytes(&original);
        let recovered = bytes_to_embedding(&bytes);
        assert_eq!(original, recovered);
    }
}
```

#### Task 1.3: Add Public API
**File:** `crates/core/src/lib.rs`

Add module declaration:
```rust
pub mod semantic;
```

Add exports:
```rust
pub use semantic::{SemanticHit, SemanticSearchOptions, SemanticSearchResult};
```

Add methods to `impl Brane`:
```rust
// ==========================================
// Semantic Search
// ==========================================

/// Store an embedding for an entity
///
/// The embedding is stored with the current timestamp. If temporal features
/// are enabled for the collection, call `commit_snapshot()` to version it.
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
    self.storage.store_embedding(collection, entity_id, embedding, model_name)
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
    self.storage.delete_embedding(collection, entity_id)
}

/// Search by semantic similarity
///
/// Finds entities with embeddings most similar to the query embedding.
/// Uses cosine similarity scoring (1.0 = identical, 0.0 = orthogonal).
pub fn search_semantic(
    &self,
    collection: &str,
    query_embedding: &[f32],
    options: SemanticSearchOptions,
) -> Result<SemanticSearchResult> {
    self.storage.search_semantic(collection, query_embedding, &options)
}

/// Search by semantic similarity at a specific snapshot
///
/// Returns results as they would have appeared at the given snapshot.
pub fn search_semantic_at(
    &self,
    collection: &str,
    query_embedding: &[f32],
    snapshot_id: &str,
    options: SemanticSearchOptions,
) -> Result<SemanticSearchResult> {
    self.storage.search_semantic_at(collection, query_embedding, snapshot_id, &options)
}
```

#### Task 1.4: Add Error Variants
**File:** `crates/core/src/error.rs`

Add:
```rust
#[derive(Debug)]
pub enum Error {
    // ... existing variants ...

    /// Embedding dimension mismatch
    DimensionMismatch { expected: usize, got: usize },

    /// Collection has no embeddings
    NoEmbeddings(String),
}
```

---

### Phase 2: Temporal Integration

#### Task 2.1: Hook into Snapshot Commit
**File:** `crates/core/src/temporal.rs`

When `commit_snapshot()` is called:
1. Copy changed embeddings to `_embedding_states`
2. Track which embeddings were active at snapshot time

```rust
// In commit_snapshot(), after committing document states:

// Snapshot embedding states for entities that have embeddings
self.snapshot_embedding_states(collection, &new_snapshot_id, &parent_id)?;
```

#### Task 2.2: Implement Temporal Embedding Resolution
**File:** `crates/core/src/semantic.rs`

```rust
impl Storage {
    /// Get embedding at a specific snapshot (with parent chain resolution)
    pub fn get_embedding_at(
        &self,
        collection: &str,
        entity_id: &str,
        snapshot_id: &str,
    ) -> Result<Option<Vec<f32>>> {
        // Walk up snapshot chain to find embedding state
        // Similar pattern to get_document_at()
        todo!()
    }

    /// Resolve all embeddings visible at a snapshot
    fn resolve_embeddings_at_snapshot(
        &self,
        collection: &str,
        snapshot_id: &str,
    ) -> Result<Vec<(String, Vec<f32>)>> {
        // Walk snapshot chain, collect active embeddings
        todo!()
    }
}
```

---

### Phase 3: REST API

#### Task 3.1: Add Embedding Endpoints
**File:** `crates/server/src/admin/routes.rs`

Add routes:
```rust
// In router():
.route("/api/collections/:name/embeddings/:id",
    get(get_embedding)
    .put(store_embedding)
    .delete(delete_embedding))
.route("/api/collections/:name/search/semantic", post(search_semantic))
.route("/api/collections/:name/search/semantic/:snapshot", post(search_semantic_at))
```

Handlers:
```rust
#[derive(Deserialize)]
struct StoreEmbeddingRequest {
    embedding: Vec<f32>,
    model_name: Option<String>,
}

#[derive(Deserialize)]
struct SemanticSearchRequest {
    embedding: Vec<f32>,
    limit: Option<usize>,
    filter_by: Option<String>,
    min_score: Option<f32>,
    include_document: Option<bool>,
}

async fn store_embedding(
    State(state): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
    Json(req): Json<StoreEmbeddingRequest>,
) -> impl IntoResponse {
    let db = state.db.lock().unwrap();
    match db.store_embedding_with_model(&collection, &id, &req.embedding, req.model_name.as_deref()) {
        Ok(()) => Json(json!({"success": true})),
        Err(e) => Json(json!({"error": e.to_string()})),
    }
}

async fn get_embedding(
    State(state): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
) -> impl IntoResponse {
    let db = state.db.lock().unwrap();
    match db.get_embedding(&collection, &id) {
        Ok(Some(emb)) => Json(json!({"embedding": emb})),
        Ok(None) => Json(json!({"error": "not found"})),
        Err(e) => Json(json!({"error": e.to_string()})),
    }
}

async fn delete_embedding(
    State(state): State<AppState>,
    Path((collection, id)): Path<(String, String)>,
) -> impl IntoResponse {
    let db = state.db.lock().unwrap();
    match db.delete_embedding(&collection, &id) {
        Ok(true) => Json(json!({"deleted": true})),
        Ok(false) => Json(json!({"deleted": false, "error": "not found"})),
        Err(e) => Json(json!({"error": e.to_string()})),
    }
}

async fn search_semantic(
    State(state): State<AppState>,
    Path(collection): Path<String>,
    Json(req): Json<SemanticSearchRequest>,
) -> impl IntoResponse {
    let db = state.db.lock().unwrap();
    let options = SemanticSearchOptions {
        limit: req.limit.unwrap_or(10),
        filter_by: req.filter_by,
        min_score: req.min_score,
        include_document: req.include_document.unwrap_or(false),
    };
    match db.search_semantic(&collection, &req.embedding, options) {
        Ok(result) => Json(json!(result)),
        Err(e) => Json(json!({"error": e.to_string()})),
    }
}

async fn search_semantic_at(
    State(state): State<AppState>,
    Path((collection, snapshot)): Path<(String, String)>,
    Json(req): Json<SemanticSearchRequest>,
) -> impl IntoResponse {
    let db = state.db.lock().unwrap();
    let options = SemanticSearchOptions {
        limit: req.limit.unwrap_or(10),
        filter_by: req.filter_by,
        min_score: req.min_score,
        include_document: req.include_document.unwrap_or(false),
    };
    match db.search_semantic_at(&collection, &req.embedding, &snapshot, options) {
        Ok(result) => Json(json!(result)),
        Err(e) => Json(json!({"error": e.to_string()})),
    }
}
```

---

### Phase 4: Testing

#### Task 4.1: Unit Tests
**File:** `crates/core/src/semantic.rs`

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Brane;

    #[test]
    fn test_store_and_retrieve_embedding() {
        let db = Brane::open(":memory:").unwrap();
        db.create_collection("test", None).unwrap();

        let embedding = vec![0.1, 0.2, 0.3, 0.4];
        db.store_embedding("test", "doc1", &embedding).unwrap();

        let retrieved = db.get_embedding("test", "doc1").unwrap().unwrap();
        assert_eq!(embedding, retrieved);
    }

    #[test]
    fn test_semantic_search() {
        let db = Brane::open(":memory:").unwrap();
        db.create_collection("test", None).unwrap();

        // Store some embeddings
        db.store_embedding("test", "doc1", &[1.0, 0.0, 0.0]).unwrap();
        db.store_embedding("test", "doc2", &[0.9, 0.1, 0.0]).unwrap();
        db.store_embedding("test", "doc3", &[0.0, 1.0, 0.0]).unwrap();

        // Search for similar to doc1
        let query = vec![1.0, 0.0, 0.0];
        let results = db.search_semantic("test", &query, SemanticSearchOptions {
            limit: 10,
            ..Default::default()
        }).unwrap();

        assert_eq!(results.hits[0].id, "doc1");
        assert_eq!(results.hits[1].id, "doc2");
        assert_eq!(results.hits[2].id, "doc3");
    }

    #[test]
    fn test_temporal_semantic_search() {
        let db = Brane::open(":memory:").unwrap();
        db.create_collection("test", None).unwrap();
        db.enable_temporal("test").unwrap();

        // Initial state
        db.store_embedding("test", "doc1", &[1.0, 0.0, 0.0]).unwrap();
        let snap1 = db.commit_snapshot("test", None).unwrap();

        // Modify embedding
        db.store_embedding("test", "doc1", &[0.0, 1.0, 0.0]).unwrap();
        let snap2 = db.commit_snapshot("test", None).unwrap();

        // Query at snap1 should return original
        let query = vec![1.0, 0.0, 0.0];
        let results = db.search_semantic_at("test", &query, &snap1.id, SemanticSearchOptions::default()).unwrap();
        assert!(results.hits[0].score > 0.99);

        // Query at snap2 should return modified (lower score)
        let results = db.search_semantic_at("test", &query, &snap2.id, SemanticSearchOptions::default()).unwrap();
        assert!(results.hits[0].score < 0.1);
    }
}
```

#### Task 4.2: Integration Tests
**File:** `tests/semantic_test.rs` (new)

Test REST API endpoints with actual HTTP calls.

---

## Task Summary

| Phase | Task | Effort | Dependencies |
|-------|------|--------|--------------|
| 1 | Schema tables | S | None |
| 1 | Semantic module | M | Schema |
| 1 | Public API | S | Semantic module |
| 1 | Error variants | S | None |
| 2 | Snapshot hook | M | Public API |
| 2 | Temporal resolution | L | Snapshot hook |
| 3 | REST endpoints | M | Public API |
| 4 | Unit tests | M | All Phase 1-2 |
| 4 | Integration tests | M | REST endpoints |

**Effort:** S = Small (< 1 hour), M = Medium (1-3 hours), L = Large (3+ hours)

## Out of Scope (BraneRAG)

- Embedding generation (OpenAI, Qwen, etc.)
- Reranking
- Community detection
- LLM-generated descriptions
- Auto-embedding on insert

## Open Questions

1. **Filter integration:** Should `filter_by` work on semantic search? (Requires loading documents to filter)
2. **Batch operations:** Add `store_embeddings_batch()` for efficiency?
3. **Dimension validation:** Enforce same dimensions per collection?
