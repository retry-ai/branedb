# Semantic Search Architecture Design

**Status:** Draft
**Created:** 2026-01-09
**Author:** Design Discussion

## Context

BraneDB's roadmap includes semantic search across multiple levels:
- **Level 1: Entities** - Individual document content
- **Level 2: Deltas** - What changed between snapshots
- **Level 3: Snapshots** - Period descriptions
- **Level 4: Communities** - Cluster descriptions

The key architectural question: **Where should embedding generation live?**

## Options Analysis

### Option A: Local Embeddings (Paper 7 Proposal)

Embed `all-MiniLM-L6-v2` via ONNX Runtime directly in BraneDB.

```
┌─────────────────────────────────────────┐
│              BraneDB Core               │
│  ┌─────────────────────────────────┐    │
│  │   ONNX Runtime + Tokenizers     │    │
│  │   all-MiniLM-L6-v2 (22MB)       │    │
│  └─────────────────────────────────┘    │
│  ┌─────────────────────────────────┐    │
│  │   Vector Storage (SQLite)       │    │
│  └─────────────────────────────────┘    │
└─────────────────────────────────────────┘
```

| Pros | Cons |
|------|------|
| Zero external dependencies | +30-50MB binary size |
| Works offline | Model updates require releases |
| Predictable latency (~10ms) | Limited model choice |
| No API costs | CPU-bound inference |
| Full data privacy | More complex builds |

**Best for:** Self-hosted, air-gapped, privacy-sensitive deployments

### Option B: External API Only (OpenAI, Voyage, Cohere)

BraneDB stores vectors but delegates embedding generation to external APIs.

```
┌─────────────────────────────────────────┐
│              BraneDB Core               │
│  ┌─────────────────────────────────┐    │
│  │   Vector Storage (SQLite)       │    │
│  └─────────────────────────────────┘    │
│  ┌─────────────────────────────────┐    │
│  │   Embedding Provider Interface  │    │
│  └───────────────┬─────────────────┘    │
└──────────────────│──────────────────────┘
                   │ HTTP
     ┌─────────────┴─────────────┐
     ▼             ▼             ▼
  OpenAI       Voyage        Cohere
```

| Pros | Cons |
|------|------|
| Lean binary | External dependency |
| Best-in-class models | API costs at scale |
| Easy model upgrades | Network latency |
| Multi-provider choice | Privacy concerns |
| Minimal maintenance | Offline = no embeddings |

**Best for:** Cloud deployments, teams already using embedding APIs

### Option C: Pluggable Architecture (Recommended)

BraneDB defines an `EmbeddingProvider` trait with multiple implementations:

```
┌─────────────────────────────────────────────────────────────┐
│                      BraneDB Core                           │
│  ┌───────────────────────────────────────────────────────┐  │
│  │              trait EmbeddingProvider                  │  │
│  │  fn embed(&self, texts: &[&str]) -> Vec<Vec<f32>>     │  │
│  │  fn dimensions(&self) -> usize                        │  │
│  └───────────────────────────────────────────────────────┘  │
│           │              │              │                   │
│           ▼              ▼              ▼                   │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐           │
│  │   Local     │ │   OpenAI    │ │   Custom    │           │
│  │   (ONNX)    │ │   Provider  │ │   Provider  │           │
│  │  [feature]  │ │  [feature]  │ │   (trait)   │           │
│  └─────────────┘ └─────────────┘ └─────────────┘           │
│                                                             │
│  ┌───────────────────────────────────────────────────────┐  │
│  │              Vector Storage (SQLite)                  │  │
│  └───────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

**Cargo features:**
```toml
[features]
default = []
embeddings-local = ["ort", "tokenizers"]  # +30MB, includes ONNX
embeddings-openai = ["reqwest"]           # Minimal, API-based
embeddings-voyage = ["reqwest"]           # Minimal, API-based
```

| Pros | Cons |
|------|------|
| User choice | More code to maintain |
| Lean default binary | Testing complexity |
| Best of both worlds | Feature flag complexity |
| Future-proof | Documentation burden |

### Option D: Separate BraneRAG Layer

Keep BraneDB as pure storage, build BraneRAG as semantic layer on top.

```
┌─────────────────────────────────────────┐
│              BraneRAG                   │
│  ┌─────────────────────────────────┐    │
│  │   Embedding + RAG Logic         │    │
│  │   Community Detection           │    │
│  │   Semantic Queries              │    │
│  └───────────────┬─────────────────┘    │
└──────────────────│──────────────────────┘
                   │
                   ▼
┌─────────────────────────────────────────┐
│              BraneDB                    │
│  ┌─────────────────────────────────┐    │
│  │   Documents + Temporal          │    │
│  │   FTS + Graph Queries           │    │
│  └─────────────────────────────────┘    │
└─────────────────────────────────────────┘
```

| Pros | Cons |
|------|------|
| Clean separation | Two systems to deploy |
| BraneDB stays simple | Duplication (both need vectors) |
| Independent evolution | Sync complexity |
| Clear boundaries | Higher integration barrier |

**Best for:** When semantic search is truly optional, or building multiple RAG applications

## Recommendation: Option C with Nuance

**Core Recommendation:** Implement **Option C (Pluggable)** with these specifics:

### 1. Vector Storage in Core (Always)

BraneDB should always support vector storage and similarity queries:

```rust
// Core API (no feature flags)
impl BraneDB {
    /// Store a pre-computed embedding
    pub fn store_embedding(
        &self,
        collection: &str,
        entity_id: &str,
        embedding: &[f32],
    ) -> Result<()>;

    /// Semantic similarity search with pre-stored vectors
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
```

This enables:
- External embedding pipelines (BraneRAG, custom)
- Any embedding provider
- Lean core binary

### 2. Optional Auto-Embedding (Feature Flags)

Automatic embedding on insert/update via Cargo features:

```rust
// Only with embeddings-* feature
impl BraneDB {
    /// Configure automatic embedding generation
    pub fn set_embedding_provider(
        &self,
        provider: Box<dyn EmbeddingProvider>,
    ) -> Result<()>;

    /// Enable auto-embedding for a collection
    pub fn enable_auto_embedding(
        &self,
        collection: &str,
        config: AutoEmbeddingConfig,
    ) -> Result<()>;
}

pub struct AutoEmbeddingConfig {
    pub mode: EmbeddingMode,        // Sync, Background, Off
    pub fields: Vec<String>,        // Which fields to embed
    pub levels: EmbeddingLevels,    // entities, deltas, snapshots, communities
}
```

### 3. Provider Implementations

**Built-in providers (feature-gated):**

```rust
// Feature: embeddings-local
pub struct LocalEmbedder {
    session: ort::Session,
    tokenizer: tokenizers::Tokenizer,
}

// Feature: embeddings-openai
pub struct OpenAIEmbedder {
    client: reqwest::Client,
    api_key: String,
    model: String,  // text-embedding-3-small, etc.
}

// Feature: embeddings-voyage
pub struct VoyageEmbedder {
    client: reqwest::Client,
    api_key: String,
    model: String,
}
```

**Custom providers:**
```rust
// User implements this trait
pub trait EmbeddingProvider: Send + Sync {
    fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>>;
    fn embed_query(&self, query: &str) -> Result<Vec<f32>>;
    fn dimensions(&self) -> usize;
    fn model_name(&self) -> &str;
}
```

### 4. TypeSense-Style API Pattern

Follow TypeSense's approach: embedding config at collection level:

```json
// Collection schema (TypeSense-inspired)
{
  "name": "companies",
  "fields": [
    {"name": "name", "type": "string"},
    {"name": "description", "type": "string"},
    {"name": "description_embedding", "type": "float[]", "embed": {
      "from": ["description"],
      "model_config": {
        "provider": "openai",
        "model_name": "text-embedding-3-small"
      }
    }}
  ]
}
```

Or BraneDB-native config:
```rust
db.enable_auto_embedding("companies", AutoEmbeddingConfig {
    mode: EmbeddingMode::Background,
    fields: vec!["name".into(), "description".into()],
    levels: EmbeddingLevels {
        entities: true,
        deltas: true,
        snapshots: false,
        communities: false,
    },
})?;
```

## Multi-Level Strategy

### Level 1: Entity Embeddings (Core)
- **When:** Insert/update documents
- **What:** Concatenate configured fields → embed
- **Storage:** `_entity_embeddings` table with temporal validity

### Level 2: Delta Embeddings (Core)
- **When:** `commit_snapshot()`
- **What:** Serialize changes → embed change summary
- **Storage:** `_delta_embeddings` table

### Level 3: Snapshot Embeddings (Optional)
- **When:** User provides description OR LLM generates
- **What:** Snapshot description → embed
- **Note:** Could be BraneRAG feature (LLM generation)

### Level 4: Community Embeddings (Advanced)
- **When:** Community detection runs
- **What:** Community description/centroid → embed
- **Note:** Community detection itself could live in BraneRAG

## API Surface Design

### REST API

```
# Vector storage (always available)
POST   /collections/:name/embeddings/:id    # Store embedding
GET    /collections/:name/embeddings/:id    # Get embedding
DELETE /collections/:name/embeddings/:id    # Delete embedding

# Semantic search (always available)
POST   /collections/:name/search/semantic   # Search by vector
POST   /collections/:name/search/semantic-at/:snapshot  # Temporal

# Auto-embedding config (with feature)
POST   /collections/:name/embedding-config  # Configure auto-embed
GET    /collections/:name/embedding-config  # Get config
```

### Query Examples

```json
// Semantic search request
{
  "vector": [0.1, 0.2, ...],  // Pre-computed OR...
  "query": "fintech startups", // Auto-embedded if provider configured
  "limit": 10,
  "filter_by": "type:company && status:active",
  "include_metadata": true
}

// Point-in-time semantic search
{
  "query": "similar to Nokia's transformation",
  "snapshot_id": "snap_2020Q4",
  "limit": 20
}

// Similar change search (Level 2)
{
  "entity_id": "company:nokia",
  "from_snapshot": "snap_2010",
  "to_snapshot": "snap_2015",
  "find": "similar_changes",
  "limit": 10
}
```

## Implementation Phases

### Phase 1: Vector Storage Foundation
- [ ] Add `_entity_embeddings` table to schema
- [ ] Implement `store_embedding()`, `get_embedding()`, `delete_embedding()`
- [ ] Implement `search_semantic()` with cosine similarity
- [ ] Add temporal support (`search_semantic_at`)
- [ ] REST API endpoints

**Outcome:** Users can store and search embeddings computed externally

### Phase 2: Provider Abstraction
- [ ] Define `EmbeddingProvider` trait
- [ ] Implement OpenAI provider (`embeddings-openai` feature)
- [ ] Implement `set_embedding_provider()` API
- [ ] Implement `enable_auto_embedding()` API

**Outcome:** Auto-embedding with OpenAI/external APIs

### Phase 3: Local Provider (Optional)
- [ ] Add `embeddings-local` feature
- [ ] Implement ONNX-based `LocalEmbedder`
- [ ] Bundle `all-MiniLM-L6-v2` model
- [ ] Benchmark and optimize

**Outcome:** Fully offline semantic search capability

### Phase 4: Multi-Level Embeddings
- [ ] Add delta embedding on `commit_snapshot()`
- [ ] Add snapshot embedding support
- [ ] Implement drift detection queries
- [ ] Implement similar-change search

**Outcome:** Full temporal semantic search

### Phase 5: Community Detection (BraneRAG?)
- [ ] Implement Louvain algorithm
- [ ] Add semantic weighting
- [ ] Community embedding and search
- [ ] Evolution tracking

**Decision:** May belong in BraneRAG rather than core

## Open Questions

1. **Dimension compatibility**: How to handle different embedding dimensions across providers?
   - Option A: Normalize to fixed dimension (384)
   - Option B: Store dimension per collection
   - Option C: Reject mixed dimensions

2. **Hybrid search**: Combine FTS + semantic scores?
   - TypeSense does this with `text_match_score * 0.3 + semantic_score * 0.7`

3. **Vector index**: When to add HNSW/IVF for scale?
   - SQLite is fine for <100K vectors
   - Consider sqlite-vss extension or separate index

4. **Embedding versioning**: Handle model upgrades?
   - Store model version with embeddings
   - Re-embed on model change

## References

- [TypeSense Vector Search](https://typesense.org/docs/0.25.0/api/vector-search.html)
- [Paper 7: Temporal Semantic Search](../papers/07-arxiv-temporal-semantic-search.md)
- [Voyage AI API](https://docs.voyageai.com/docs/embeddings)
- [OpenAI Embeddings](https://platform.openai.com/docs/guides/embeddings)
