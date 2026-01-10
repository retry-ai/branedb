# Semantic Search Architecture Design

**Status:** Implemented
**Created:** 2026-01-09
**Updated:** 2026-01-10

## Implementation Summary

The core semantic search functionality has been implemented:

- **Vector Storage**: `_embeddings` and `_embedding_states` tables in SQLite
- **HNSW Indexing**: Using `hnsw_rs` (pure Rust) for ~100K+ vector scale
- **Core API**: `store_embedding()`, `get_embedding()`, `get_all_embeddings()`, `count_embeddings()`, `delete_embedding()`
- **Similarity Search**: `EmbeddingIndex` with cosine similarity via HNSW
- **REST API**: Visualizer semantic search endpoint (`/admin/api/visualizer/:collection/semantic-search`)
- **Visualizer UI**: Toggle switch to switch between FTS and semantic search modes

**Pending**: Temporal semantic search (search at snapshot), snapshot commit hooks for index materialization.

## Decision

**BraneDB = Vector Storage + Similarity Search. Embedding generation is the developer's responsibility.**

No local ONNX (fragile cross-platform, especially Windows). Optional thin wrappers for common APIs.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      BraneDB Core                           │
│                                                             │
│  ┌───────────────────────────────────────────────────────┐  │
│  │         Vector Storage (SQLite, always available)     │  │
│  │  • store_embedding(collection, id, vector)            │  │
│  │  • search_semantic(collection, query_vector, opts)    │  │
│  │  • search_semantic_at(collection, vector, snapshot)   │  │
│  └───────────────────────────────────────────────────────┘  │
│                                                             │
│  ┌───────────────────────────────────────────────────────┐  │
│  │      Optional: API Helpers (feature-gated, thin)      │  │
│  │  • OpenAI embed() wrapper                             │  │
│  │  • Voyage embed() wrapper                             │  │
│  │  • Just HTTP calls, no heavy deps                     │  │
│  └───────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
                            │
                            │ Embeddings computed externally
                            │
        ┌───────────────────┼───────────────────┐
        ▼                   ▼                   ▼
   Your App            BraneRAG           Any Pipeline
   (OpenAI)         (LangChain)          (custom model)
```

## Why No Local Embeddings

| Issue | Reality |
|-------|---------|
| ONNX on Windows | Version mismatches, DLL hell, build failures |
| ONNX on macOS | ARM vs x86 model format issues |
| Binary size | +30-50MB for marginal benefit |
| Model updates | Requires new releases |
| Maintenance | Cross-platform CI complexity |

**Conclusion:** Not worth it. Developers who need offline embeddings can run a local model server (Ollama, llama.cpp) and call it like any other API.

## What BraneDB Provides

### 1. Vector Storage (Core, Always Available)

```rust
impl BraneDB {
    /// Store embedding for an entity
    pub fn store_embedding(
        &self,
        collection: &str,
        entity_id: &str,
        embedding: &[f32],
    ) -> Result<()>;

    /// Get embedding for an entity
    pub fn get_embedding(
        &self,
        collection: &str,
        entity_id: &str,
    ) -> Result<Option<Vec<f32>>>;

    /// Semantic similarity search
    pub fn search_semantic(
        &self,
        collection: &str,
        query_embedding: &[f32],
        options: SemanticSearchOptions,
    ) -> Result<Vec<SemanticHit>>;

    /// Point-in-time semantic search
    pub fn search_semantic_at(
        &self,
        collection: &str,
        query_embedding: &[f32],
        snapshot_id: &str,
        options: SemanticSearchOptions,
    ) -> Result<Vec<SemanticHit>>;
}

pub struct SemanticSearchOptions {
    pub limit: usize,
    pub filter_by: Option<String>,      // Reuse existing filter syntax
    pub min_score: Option<f32>,         // Threshold (0.0 - 1.0)
}

pub struct SemanticHit {
    pub id: String,
    pub score: f32,                     // Cosine similarity
    pub document: Option<Document>,     // If include_document=true
}
```

### 2. Optional API Helpers (Feature-Gated)

Thin wrappers for common providers - just HTTP, no heavy deps:

```toml
# Cargo.toml
[features]
default = []
embeddings-openai = []   # Uses existing reqwest dependency
embeddings-voyage = []   # Uses existing reqwest dependency
```

```rust
// Feature: embeddings-openai
pub mod openai {
    pub async fn embed(
        api_key: &str,
        texts: &[&str],
        model: &str,  // "text-embedding-3-small", "text-embedding-3-large"
    ) -> Result<Vec<Vec<f32>>>;
}

// Feature: embeddings-voyage
pub mod voyage {
    pub async fn embed(
        api_key: &str,
        texts: &[&str],
        model: &str,  // "voyage-3", "voyage-3-lite"
    ) -> Result<Vec<Vec<f32>>>;
}
```

**Usage pattern:**
```rust
use branedb::openai;

// Compute embedding externally
let embedding = openai::embed(&api_key, &["company description"], "text-embedding-3-small")
    .await?[0].clone();

// Store in BraneDB
db.store_embedding("companies", "acme-corp", &embedding)?;

// Search (you provide the query embedding)
let query_emb = openai::embed(&api_key, &["fintech startup"], "text-embedding-3-small")
    .await?[0].clone();
let results = db.search_semantic("companies", &query_emb, options)?;
```

### 3. No Auto-Embedding in Core

BraneDB does **not** auto-embed on insert. Reasons:
- Embedding generation is async (API calls)
- Different fields may need different treatment
- Batch embedding is more efficient
- Developer knows their data best

If you want auto-embedding, build it in your application layer or use BraneRAG.

## Multi-Level Embedding Strategy

| Level | What | Stored By | Notes |
|-------|------|-----------|-------|
| **Entities** | Document content | Developer | Core use case |
| **Deltas** | Change summaries | Developer/BraneRAG | "What changed" embeddings |
| **Snapshots** | Period descriptions | Developer/BraneRAG | Optional, requires descriptions |
| **Communities** | Cluster descriptions | BraneRAG | Requires community detection first |

BraneDB provides **storage for all levels** but doesn't generate embeddings for any.

### Entity Embeddings

```rust
// Store with temporal tracking
db.store_embedding("companies", "acme-corp", &embedding)?;

// After snapshot commit, embedding is versioned
db.commit_snapshot("companies", None)?;

// Query at point in time
db.search_semantic_at("companies", &query_emb, "snap_2020", options)?;
```

### Delta Embeddings

Serialize your changes however you want, embed them, store separately:

```rust
// Get the delta
let delta = db.get_delta("companies", "snap_v1", "snap_v2")?;

// Your code: serialize to text
let change_text = format!(
    "Created {} companies. Modified {} records. Deleted {} entities.",
    delta.summary.created, delta.summary.modified, delta.summary.deleted
);

// Your code: embed it
let delta_emb = openai::embed(&key, &[&change_text], model).await?;

// Store as a special entity (convention: delta:{from}:{to})
db.store_embedding("companies", &format!("delta:{}:{}", from, to), &delta_emb)?;
```

## REST API

```
# Vector storage
PUT    /collections/:name/embeddings/:id      # Store embedding
GET    /collections/:name/embeddings/:id      # Get embedding
DELETE /collections/:name/embeddings/:id      # Delete embedding

# Semantic search
POST   /collections/:name/search/semantic     # Search by vector
POST   /collections/:name/search/semantic/:snapshot  # Point-in-time
```

### Request/Response Examples

```json
// PUT /collections/companies/embeddings/acme-corp
{
  "embedding": [0.1, 0.2, -0.3, ...]
}

// POST /collections/companies/search/semantic
{
  "embedding": [0.1, 0.2, ...],
  "limit": 10,
  "filter_by": "type:company && status:active",
  "min_score": 0.7
}

// Response
{
  "hits": [
    {"id": "acme-corp", "score": 0.92, "document": {...}},
    {"id": "beta-inc", "score": 0.87, "document": {...}}
  ]
}
```

## Implementation Phases

### Phase 1: Vector Storage Foundation ✅ COMPLETE
- [x] Add `_embeddings` table to schema
- [x] Implement `store_embedding()`, `get_embedding()`, `delete_embedding()`
- [x] Implement semantic search with HNSW (using `hnsw_rs`)
- [x] Add `_embedding_states` table for temporal versioning
- [ ] Implement `search_semantic_at()` for point-in-time queries (pending)
- [x] REST API endpoint for visualizer semantic search

**Outcome:** Developers can store and search embeddings from any source

### Phase 2: Visualizer Integration ✅ COMPLETE
- [x] Add semantic search toggle to graph visualizer
- [x] Frontend embedding generation (placeholder for demo)
- [x] Support type filtering in semantic search

**Outcome:** Users can toggle between FTS and semantic search in the visualizer

### Phase 3: API Helpers (Optional) - PLANNED
- [ ] Add `embeddings-openai` feature flag
- [ ] Implement thin OpenAI embeddings wrapper
- [ ] Add `embeddings-voyage` feature flag
- [ ] Implement thin Voyage embeddings wrapper

**Outcome:** Convenience for common providers, zero impact on core binary

### Phase 4: Advanced Queries - PLANNED
- [ ] Hybrid search (combine FTS score + semantic score)
- [ ] Batch similarity (find similar to multiple entities)
- [ ] Drift detection helper (compare embeddings across snapshots)
- [ ] Snapshot commit hooks for index materialization

**Outcome:** Richer query capabilities

## Open Questions

1. **Dimension handling**: What if a collection has mixed embedding dimensions?
   - **Recommended:** Store dimension per collection, reject mismatches
   - Alternative: Store dimension per entity (more flexible, more complex)

2. **Vector indexing at scale**: When does brute-force cosine similarity become too slow?
   - SQLite brute-force is fine for <100K vectors
   - Options for scale: sqlite-vss, external vector DB, HNSW in Rust
   - **Recommendation:** Start simple, add indexing when needed

3. **Hybrid search**: How to combine FTS + semantic scores?
   - TypeSense approach: `text_match_score * 0.3 + semantic_score * 0.7`
   - Could be Phase 3 feature

4. **Model versioning**: Track which model generated embeddings?
   - Could store `model_name` metadata with embeddings
   - Helps with re-embedding when models change

## Storage Schema

```sql
-- New table for embeddings
CREATE TABLE _embeddings (
    collection TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    embedding BLOB NOT NULL,          -- f32 array as bytes
    dimensions INTEGER NOT NULL,
    model_name TEXT,                  -- Optional: "text-embedding-3-small"
    created_at INTEGER NOT NULL,
    PRIMARY KEY (collection, entity_id)
);

-- For temporal: embeddings versioned via existing snapshot system
-- When snapshot commits, current embeddings become historical
CREATE TABLE _embedding_states (
    collection TEXT NOT NULL,
    snapshot_id TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    state TEXT NOT NULL,              -- 'active' or 'deleted'
    embedding BLOB,                   -- NULL = inherit from parent
    PRIMARY KEY (collection, snapshot_id, entity_id)
);
```

## References

- [TypeSense Vector Search](https://typesense.org/docs/0.25.0/api/vector-search.html)
- [OpenAI Embeddings API](https://platform.openai.com/docs/guides/embeddings)
- [Voyage AI Embeddings](https://docs.voyageai.com/docs/embeddings)
- [sqlite-vss](https://github.com/asg017/sqlite-vss) - Vector search extension for SQLite
