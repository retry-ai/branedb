# Temporal Semantic Search Implementation Plan

## Overview

Add semantic embedding capabilities to BraneDB using all-MiniLM-L6-v2 with ONNX Runtime. Core scope includes entity embeddings, change-point storage, background processing mode, and point-in-time semantic search.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│ API Layer                                                   │
│ semantic_search(), semantic_search_at()                     │
├─────────────────────────────────────────────────────────────┤
│ Brane (lib.rs)                                              │
│ EmbeddingConfig, EmbeddingMode                              │
├─────────────────────────────────────────────────────────────┤
│ Storage (storage.rs)                                        │
│ _embeddings table, index_embedding(), semantic_search()     │
├─────────────────────────────────────────────────────────────┤
│ Embeddings Module (embeddings.rs) [NEW]                     │
│ Embedder, cosine_similarity, model download                 │
├─────────────────────────────────────────────────────────────┤
│ ONNX Runtime (ort) + Tokenizers                             │
│ all-MiniLM-L6-v2 quantized (~25MB)                          │
└─────────────────────────────────────────────────────────────┘
```

---

## Phase 1: Dependencies & Module Structure

### 1.1 Add Cargo dependencies

**File**: `Cargo.toml` (workspace root)

```toml
[workspace.dependencies]
# Existing deps...
ort = { version = "2.0", optional = true }
tokenizers = { version = "0.15", optional = true }
ndarray = { version = "0.16", optional = true }
sha2 = "0.10"  # For content hashing (already in server, move to workspace)
```

**File**: `crates/core/Cargo.toml`

```toml
[features]
default = []
embeddings = ["ort", "tokenizers", "ndarray"]

[dependencies]
ort = { workspace = true, optional = true }
tokenizers = { workspace = true, optional = true }
ndarray = { workspace = true, optional = true }
sha2.workspace = true
```

### 1.2 Create embeddings module

**File**: `crates/core/src/embeddings.rs` (NEW)

```rust
//! Semantic embeddings using ONNX Runtime
//!
//! This module provides embedding generation and similarity search
//! using the all-MiniLM-L6-v2 model.

#[cfg(feature = "embeddings")]
mod inner {
    use ort::{Session, GraphOptimizationLevel};
    use tokenizers::Tokenizer;
    use ndarray::{Array1, Array2, Axis};
    use sha2::{Sha256, Digest};
    use std::path::PathBuf;

    pub struct Embedder { /* ... */ }
    pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 { /* ... */ }
    pub fn content_hash(text: &str) -> String { /* ... */ }
    // etc.
}

#[cfg(feature = "embeddings")]
pub use inner::*;
```

### 1.3 Update lib.rs exports

```rust
#[cfg(feature = "embeddings")]
pub mod embeddings;

#[cfg(feature = "embeddings")]
pub use embeddings::{Embedder, EmbeddingConfig, EmbeddingMode, SemanticSearchOptions};
```

---

## Phase 2: Embedder Implementation

### 2.1 Model download and initialization

**File**: `crates/core/src/embeddings.rs`

```rust
const MODEL_REPO: &str = "sentence-transformers/all-MiniLM-L6-v2";
const MODEL_REVISION: &str = "main";
const VECTOR_DIM: usize = 384;

pub struct Embedder {
    session: Session,
    tokenizer: Tokenizer,
}

impl Embedder {
    /// Create embedder, downloading model if needed
    pub fn new(model_path: Option<&str>) -> Result<Self> {
        let path = match model_path {
            Some(p) => PathBuf::from(p),
            None => Self::default_model_path()?,
        };

        if !path.exists() {
            Self::download_model(&path)?;
        }

        Self::load_from_path(&path)
    }

    fn default_model_path() -> Result<PathBuf> {
        let cache_dir = dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("branedb")
            .join("models")
            .join("minilm-l6-v2");
        Ok(cache_dir)
    }

    fn download_model(path: &PathBuf) -> Result<()> {
        // Download from HuggingFace Hub:
        // - model.onnx (quantized)
        // - tokenizer.json
        // Use reqwest or hf-hub crate
    }

    pub fn encode(&self, text: &str) -> Result<Vec<f32>> {
        // 1. Tokenize
        // 2. Run ONNX inference
        // 3. Mean pooling
        // 4. L2 normalize
    }

    pub fn encode_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        // Batch encoding for efficiency
    }
}
```

### 2.2 Similarity functions

```rust
pub fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    dot / (norm_a * norm_b)
}

pub fn content_hash(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    hex::encode(hasher.finalize())
}
```

---

## Phase 3: Storage Schema

### 3.1 Add _embeddings table

**File**: `crates/core/src/storage.rs` - in `init_schema()`

```sql
CREATE TABLE IF NOT EXISTS _embeddings (
    collection TEXT NOT NULL,
    doc_id TEXT NOT NULL,
    version INTEGER NOT NULL DEFAULT 1,
    embedding BLOB NOT NULL,
    content_hash TEXT NOT NULL,
    valid_from TEXT,          -- snapshot_id when this version started
    valid_to TEXT,            -- snapshot_id when superseded (NULL = current)
    created_at INTEGER NOT NULL,
    PRIMARY KEY (collection, doc_id, version)
);

CREATE INDEX IF NOT EXISTS idx_embeddings_temporal
    ON _embeddings(collection, valid_from, valid_to);

CREATE INDEX IF NOT EXISTS idx_embeddings_current
    ON _embeddings(collection, doc_id) WHERE valid_to IS NULL;
```

### 3.2 Embedding serialization

```rust
pub fn serialize_embedding(embedding: &[f32]) -> Vec<u8> {
    // Store as raw f32 bytes (384 * 4 = 1536 bytes)
    embedding.iter()
        .flat_map(|f| f.to_le_bytes())
        .collect()
}

pub fn deserialize_embedding(bytes: &[u8]) -> Vec<f32> {
    bytes.chunks_exact(4)
        .map(|chunk| f32::from_le_bytes(chunk.try_into().unwrap()))
        .collect()
}
```

---

## Phase 4: Configuration & Modes

### 4.1 EmbeddingConfig struct

**File**: `crates/core/src/embeddings.rs`

```rust
#[derive(Debug, Clone)]
pub enum EmbeddingMode {
    /// Block until embedding is computed (real-time)
    Sync,
    /// Queue for background processing (large imports)
    Background,
    /// Disable automatic embedding
    Off,
}

#[derive(Debug, Clone)]
pub struct EmbeddingConfig {
    pub mode: EmbeddingMode,
    pub model_path: Option<String>,
    pub batch_size: usize,        // For background processing
}

impl Default for EmbeddingConfig {
    fn default() -> Self {
        Self {
            mode: EmbeddingMode::Sync,
            model_path: None,
            batch_size: 32,
        }
    }
}
```

### 4.2 Extend StorageConfig

**File**: `crates/core/src/storage.rs`

```rust
pub struct StorageConfig {
    pub cache: CacheConfig,
    pub wal_mode: bool,
    #[cfg(feature = "embeddings")]
    pub embedding: Option<EmbeddingConfig>,
}
```

### 4.3 Extend BraneBuilder

**File**: `crates/core/src/lib.rs`

```rust
impl BraneBuilder {
    #[cfg(feature = "embeddings")]
    pub fn with_embeddings(mut self, config: EmbeddingConfig) -> Self {
        self.config.embedding = Some(config);
        self
    }
}
```

---

## Phase 5: Document Indexing Hook

### 5.1 Add index_embedding to Storage

**File**: `crates/core/src/storage.rs`

```rust
#[cfg(feature = "embeddings")]
impl Storage {
    pub fn index_embedding(&self, collection: &str, doc: &Document) -> Result<()> {
        let embedder = self.embedder()?;  // Lazy init

        // Extract text content from document
        let content = extract_text_for_embedding(&doc.data);
        let new_hash = content_hash(&content);

        // Check if content changed (change-point storage)
        let existing = self.get_current_embedding_hash(collection, &doc.id)?;

        if existing.as_ref() != Some(&new_hash) {
            // Close previous version if exists
            if existing.is_some() {
                self.close_embedding_version(collection, &doc.id)?;
            }

            // Compute and store new embedding
            let embedding = embedder.encode(&content)?;
            let version = self.next_embedding_version(collection, &doc.id)?;

            self.conn().execute(
                "INSERT INTO _embeddings
                 (collection, doc_id, version, embedding, content_hash, valid_from, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6)",
                params![
                    collection,
                    doc.id,
                    version,
                    serialize_embedding(&embedding),
                    new_hash,
                    chrono::Utc::now().timestamp()
                ],
            )?;
        }

        Ok(())
    }

    fn close_embedding_version(&self, collection: &str, doc_id: &str) -> Result<()> {
        // Set valid_to on current version
        self.conn().execute(
            "UPDATE _embeddings SET valid_to = ?1
             WHERE collection = ?2 AND doc_id = ?3 AND valid_to IS NULL",
            params!["current", collection, doc_id],
        )?;
        Ok(())
    }
}

fn extract_text_for_embedding(data: &Value) -> String {
    // Concatenate relevant text fields
    // Similar to FTS indexing but may want different field selection
    let mut parts = Vec::new();

    if let Some(obj) = data.as_object() {
        for (key, value) in obj {
            match value {
                Value::String(s) => parts.push(s.clone()),
                Value::Number(n) => parts.push(n.to_string()),
                // Skip arrays, nested objects for now
                _ => {}
            }
        }
    }

    parts.join(" ")
}
```

### 5.2 Hook into document operations

**File**: `crates/core/src/document.rs`

```rust
pub fn insert_document(&self, collection: &str, doc: Document) -> Result<Document> {
    // ... existing code ...

    self.index_document(collection, &doc)?;
    self.extract_edges(collection, &doc.id, &doc.data)?;

    #[cfg(feature = "embeddings")]
    if self.embedding_enabled() {
        match self.embedding_mode() {
            EmbeddingMode::Sync => self.index_embedding(collection, &doc)?,
            EmbeddingMode::Background => self.queue_embedding(collection, &doc.id)?,
            EmbeddingMode::Off => {}
        }
    }

    self.cache().cache_document(collection, doc.clone());
    Ok(doc)
}
```

---

## Phase 6: Semantic Search

### 6.1 SemanticSearchOptions

**File**: `crates/core/src/embeddings.rs`

```rust
#[derive(Debug, Clone, Default)]
pub struct SemanticSearchOptions {
    pub limit: Option<usize>,
    pub offset: Option<usize>,
    pub filter_by: Option<String>,
    pub min_score: Option<f32>,
    pub snapshot_id: Option<String>,  // For point-in-time search
}
```

### 6.2 semantic_search implementation

**File**: `crates/core/src/search.rs`

```rust
#[cfg(feature = "embeddings")]
impl Storage {
    pub fn semantic_search(
        &self,
        collection: &str,
        query: &str,
        options: &SemanticSearchOptions,
    ) -> Result<SearchResult> {
        let start = std::time::Instant::now();
        let embedder = self.embedder()?;

        // Embed the query
        let query_embedding = embedder.encode(query)?;

        // Get candidate embeddings
        let sql = if options.snapshot_id.is_some() {
            // Point-in-time: find embeddings valid at snapshot
            "SELECT e.doc_id, e.embedding, d.data, COALESCE(p.rank, 0.0) as pagerank
             FROM _embeddings e
             JOIN _documents d ON e.collection = d.collection AND e.doc_id = d.id
             LEFT JOIN _pagerank p ON p.collection = d.collection AND p.doc_id = d.id
             WHERE e.collection = ?1
               AND (e.valid_from IS NULL OR e.valid_from <= ?2)
               AND (e.valid_to IS NULL OR e.valid_to > ?2)"
        } else {
            // Current state: valid_to IS NULL
            "SELECT e.doc_id, e.embedding, d.data, COALESCE(p.rank, 0.0) as pagerank
             FROM _embeddings e
             JOIN _documents d ON e.collection = d.collection AND e.doc_id = d.id
             LEFT JOIN _pagerank p ON p.collection = d.collection AND p.doc_id = d.id
             WHERE e.collection = ?1 AND e.valid_to IS NULL"
        };

        let mut stmt = self.conn().prepare(sql)?;
        let params: Vec<&dyn rusqlite::ToSql> = if let Some(ref snap) = options.snapshot_id {
            vec![&collection, snap]
        } else {
            vec![&collection]
        };

        let mut hits: Vec<SearchHit> = Vec::new();
        let mut rows = stmt.query(params.as_slice())?;

        while let Some(row) = rows.next()? {
            let doc_id: String = row.get(0)?;
            let embedding_bytes: Vec<u8> = row.get(1)?;
            let data: String = row.get(2)?;
            let pagerank: f64 = row.get(3)?;

            let embedding = deserialize_embedding(&embedding_bytes);
            let score = cosine_similarity(&query_embedding, &embedding);

            // Apply min_score filter
            if let Some(min) = options.min_score {
                if score < min {
                    continue;
                }
            }

            hits.push(SearchHit {
                id: doc_id,
                score: score as f64,
                document: serde_json::from_str(&data)?,
                pagerank: Some(pagerank),
            });
        }

        // Sort by score descending
        hits.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));

        // Apply filter_by if present
        if let Some(ref filter) = options.filter_by {
            hits = self.apply_filter(hits, filter)?;
        }

        let found = hits.len();
        let limit = options.limit.unwrap_or(20);
        let offset = options.offset.unwrap_or(0);

        Ok(SearchResult {
            found,
            hits: hits.into_iter().skip(offset).take(limit).collect(),
            search_time_ms: start.elapsed().as_millis() as u64,
        })
    }
}
```

### 6.3 Public API in Brane

**File**: `crates/core/src/lib.rs`

```rust
impl Brane {
    #[cfg(feature = "embeddings")]
    pub fn semantic_search(
        &self,
        collection: &str,
        query: &str,
        options: SemanticSearchOptions,
    ) -> Result<SearchResult> {
        self.storage.semantic_search(collection, query, &options)
    }

    #[cfg(feature = "embeddings")]
    pub fn semantic_search_at(
        &self,
        collection: &str,
        query: &str,
        snapshot_id: &str,
        options: SemanticSearchOptions,
    ) -> Result<SearchResult> {
        let mut opts = options;
        opts.snapshot_id = Some(snapshot_id.to_string());
        self.storage.semantic_search(collection, query, &opts)
    }
}
```

---

## Phase 7: Background Processing

### 7.1 Embedding queue

**File**: `crates/core/src/embeddings.rs`

```rust
use std::sync::mpsc;
use std::sync::{Arc, RwLock};

pub struct EmbeddingQueue {
    sender: mpsc::Sender<EmbeddingJob>,
    status: Arc<RwLock<EmbeddingStatus>>,
}

struct EmbeddingJob {
    collection: String,
    doc_id: String,
}

#[derive(Debug, Clone, Default)]
pub struct EmbeddingStatus {
    pub queued: usize,
    pub completed: usize,
    pub failed: usize,
}

impl EmbeddingStatus {
    pub fn percent_complete(&self) -> f32 {
        if self.queued == 0 {
            100.0
        } else {
            (self.completed as f32 / self.queued as f32) * 100.0
        }
    }
}

impl EmbeddingQueue {
    pub fn new(storage: Arc<Storage>, config: &EmbeddingConfig) -> Self {
        let (sender, receiver) = mpsc::channel();
        let status = Arc::new(RwLock::new(EmbeddingStatus::default()));

        // Spawn background worker
        let worker_status = status.clone();
        let batch_size = config.batch_size;

        std::thread::spawn(move || {
            Self::worker_loop(receiver, storage, worker_status, batch_size);
        });

        Self { sender, status }
    }

    pub fn enqueue(&self, collection: &str, doc_id: &str) {
        self.status.write().unwrap().queued += 1;
        let _ = self.sender.send(EmbeddingJob {
            collection: collection.to_string(),
            doc_id: doc_id.to_string(),
        });
    }

    pub fn status(&self) -> EmbeddingStatus {
        self.status.read().unwrap().clone()
    }

    fn worker_loop(
        receiver: mpsc::Receiver<EmbeddingJob>,
        storage: Arc<Storage>,
        status: Arc<RwLock<EmbeddingStatus>>,
        batch_size: usize,
    ) {
        let mut batch = Vec::with_capacity(batch_size);

        loop {
            // Collect batch
            match receiver.recv_timeout(std::time::Duration::from_millis(100)) {
                Ok(job) => batch.push(job),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }

            // Process batch when full or timeout
            if batch.len() >= batch_size || (!batch.is_empty() && receiver.is_empty()) {
                for job in batch.drain(..) {
                    match storage.process_embedding_job(&job.collection, &job.doc_id) {
                        Ok(_) => status.write().unwrap().completed += 1,
                        Err(_) => status.write().unwrap().failed += 1,
                    }
                }
            }
        }
    }
}
```

### 7.2 Status API

**File**: `crates/core/src/lib.rs`

```rust
impl Brane {
    #[cfg(feature = "embeddings")]
    pub fn embedding_status(&self) -> Option<EmbeddingStatus> {
        self.storage.embedding_queue().map(|q| q.status())
    }
}
```

---

## Phase 8: Testing

### 8.1 Unit tests

**File**: `crates/core/src/embeddings.rs`

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity_identical() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        assert!((cosine_similarity(&a, &b) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_cosine_similarity_orthogonal() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![0.0, 1.0, 0.0];
        assert!(cosine_similarity(&a, &b).abs() < 1e-6);
    }

    #[test]
    fn test_embedding_serialization() {
        let original = vec![0.1, 0.2, 0.3, 0.4];
        let bytes = serialize_embedding(&original);
        let recovered = deserialize_embedding(&bytes);
        assert_eq!(original.len(), recovered.len());
        for (a, b) in original.iter().zip(recovered.iter()) {
            assert!((a - b).abs() < 1e-6);
        }
    }

    #[test]
    fn test_content_hash_deterministic() {
        let text = "hello world";
        assert_eq!(content_hash(text), content_hash(text));
    }
}
```

### 8.2 Integration tests

**File**: `crates/core/tests/semantic_search.rs`

```rust
#[cfg(feature = "embeddings")]
mod semantic_tests {
    use branedb::{Brane, BraneBuilder, EmbeddingConfig, EmbeddingMode};

    #[test]
    fn test_semantic_search_basic() {
        let db = BraneBuilder::new()
            .in_memory()
            .with_embeddings(EmbeddingConfig {
                mode: EmbeddingMode::Sync,
                ..Default::default()
            })
            .build()
            .unwrap();

        db.create_collection("docs", json!({})).unwrap();

        db.insert("docs", json!({
            "id": "1",
            "content": "The quick brown fox jumps over the lazy dog"
        })).unwrap();

        db.insert("docs", json!({
            "id": "2",
            "content": "A fast auburn fox leaps across a sleeping canine"
        })).unwrap();

        db.insert("docs", json!({
            "id": "3",
            "content": "Python is a programming language"
        })).unwrap();

        let results = db.semantic_search("docs", "swift fox jumping", Default::default()).unwrap();

        // Semantically similar docs should rank higher
        assert!(results.hits[0].id == "1" || results.hits[0].id == "2");
        assert!(results.hits[0].score > results.hits[2].score);
    }
}
```

---

## Implementation Order

1. **Phase 1**: Dependencies & module structure (scaffolding)
2. **Phase 2**: Embedder implementation (model loading, encoding)
3. **Phase 3**: Storage schema (_embeddings table)
4. **Phase 4**: Configuration structs
5. **Phase 5**: Document indexing hook (sync mode first)
6. **Phase 6**: Semantic search (current state)
7. **Phase 6b**: Point-in-time search (temporal)
8. **Phase 7**: Background processing mode
9. **Phase 8**: Testing

## Open Questions

1. **Model download**: Use `hf-hub` crate or manual download with `reqwest`?
2. **Tokenizer config**: Include in download or hardcode settings?
3. **Max sequence length**: Truncate to 256 or 512 tokens?
4. **Filter integration**: Reuse existing filter parser or new one?

---

*Created: January 2026*
