# Semantic Search That Understands Time

**TL;DR**: Vector databases treat knowledge as static. But companies pivot, technologies emerge, relationships change. We built temporal semantic search—embeddings that know *when*, not just *what*. Query "similar to Nokia in 2020" and get 2020 Nokia, not today's AI-focused Nokia.

---

## The Query Your Vector DB Can't Answer

```
User: "What companies were similar to Nokia in 2020?"

Pinecone/Weaviate/Milvus: Returns companies similar to 2025 Nokia
                          (AI infrastructure, network automation)

What you wanted: Companies similar to 2020 Nokia
                 (telecommunications equipment, 5G infrastructure)
```

Nokia in 2020 and Nokia in 2025 are semantically *different companies*. Their embeddings should reflect that.

---

## The Problem: Embeddings Are Snapshots

Standard vector databases embed the *current state*:

```
Nokia → [0.23, -0.45, 0.12, ...]  // Today's embedding
```

When Nokia's description changes from "telecommunications manufacturer" to "AI-powered network automation platform", the old embedding is gone. You can't search for what Nokia *used to mean*.

**Time as metadata doesn't fix this:**
```sql
-- This filters by time, but still uses current embeddings
SELECT * FROM embeddings
WHERE timestamp > '2020-01-01'
ORDER BY similarity(query_embedding, embedding)
```

You're searching *when*, but the semantic meaning is still *now*.

---

## Temporal Semantic Search

We store embeddings **at change points**—when entity content actually changes:

```
Nokia embeddings:
├── 2018: "telecommunications equipment" → [0.23, -0.45, ...]
├── 2021: "5G infrastructure provider"   → [0.31, -0.38, ...]
├── 2023: "AI network automation"        → [0.52, -0.21, ...]
└── current                              → [0.52, -0.21, ...]
```

Now you can query:
```javascript
// Semantic search at a specific point in time
const results = await db.semanticSearchAt('companies', 'mobile phones', {
  snapshot: '2020-Q1'
});
// Returns: Nokia (telecom era), Ericsson, Huawei...

const results2 = await db.semanticSearchAt('companies', 'mobile phones', {
  snapshot: '2024-Q1'
});
// Returns: Apple, Samsung, Xiaomi... (Nokia less relevant now)
```

---

## Why Not Store Every Snapshot?

Naive approach: embed every entity at every snapshot.

**Problem**: 500K entities × 200 snapshots = 100M embeddings = 150GB

**Our approach**: Store embeddings only when content changes.

| Dataset | Entities | Snapshots | Avg Changes | Storage Reduction |
|---------|----------|-----------|-------------|-------------------|
| Companies | 500K | 200 | 3.2 | **62x** |
| Domains | 1.2M | 200 | 1.8 | **111x** |

Most entities don't change between snapshots. We only embed when they do.

```rust
// Only create new embedding if content changed
fn index_entity(entity: &Entity, snapshot: &str) {
    let content_hash = hash(&entity.content);

    if current_hash != content_hash {
        // Content changed, create new embedding version
        let embedding = embed(&entity.content);
        store_embedding(entity.id, embedding, snapshot);
    }
    // Otherwise: previous embedding still valid
}
```

---

## Four Levels of Temporal Embeddings

Different questions need different semantic units:

### Level 1: Entity Embeddings
"Companies similar to Nokia"
```
embed(entity.content) → similarity search
```

### Level 2: Delta Embeddings
"Changes similar to 'pivoted to AI'"
```
embed(what_changed) → find similar transformations
```

This is novel. You can search for *how things changed*, not just what they are:

```javascript
// Find companies that underwent similar changes to Nokia's AI pivot
const similar = await db.searchSimilarChanges('companies', {
  entity: 'nokia',
  fromSnapshot: '2022-Q1',
  toSnapshot: '2024-Q1'
});
// Returns: Ericsson (network AI), Siemens (industrial AI), ...
```

### Level 3: Snapshot Embeddings
"Time periods like 'market consolidation'"
```javascript
const periods = await db.searchSnapshots('fintech regulatory changes');
// Returns: 2023-Q2 (PSD3 preparation), 2021-Q4 (crypto regulations), ...
```

### Level 4: Community Embeddings
"Clusters similar to 'Nordic tech ecosystem'"
```javascript
const communities = await db.searchCommunities('sustainable energy startups');
// Returns: Nordic Cleantech cluster, German Energiewende group, ...
```

---

## Semantic Drift Detection

Track how an entity's meaning changes over time:

```javascript
const drift = await db.semanticDrift('companies', 'nokia');

// Output:
// 2020→2021: 0.08 (minor - added 5G focus)
// 2021→2022: 0.12 (moderate - cloud partnerships)
// 2022→2023: 0.31 (major - AI platform pivot)  ← Big semantic shift!
// 2023→2024: 0.15 (moderate - continued AI expansion)
```

**Use cases**:
- Detect companies that pivoted
- Monitor brand evolution
- Track technology adoption signals

---

## Semantic-Aware Communities

Traditional community detection groups by graph connections. But connected entities aren't always semantically similar (a company and its law firm).

We combine structure + semantics:

```
similarity = 0.7 × graph_connectivity + 0.3 × embedding_similarity
```

Result: Communities that are both connected *and* make semantic sense.

```javascript
const community = await db.getCommunity('nordic-ai-cluster', '2024-Q1');

// {
//   members: ['nokia', 'ericsson', 'f-secure', 'supercell', ...],
//   description: 'Nordic technology companies focusing on AI and digital services',
//   semanticCoherence: 0.73,
//   embedding: [0.41, -0.22, ...]
// }
```

Track how communities evolve:
```javascript
const evolution = await db.communityEvolution('nordic-ai-cluster');

// 2022: 12 members, "Nordic telecom and gaming"
// 2023: 18 members, "Nordic tech with emerging AI focus"
// 2024: 24 members, "Nordic AI and digital services"  ← Semantic shift
```

---

## Implementation: Lightweight and Rust-Native

We use **all-MiniLM-L6-v2** with ONNX quantization:

| Property | Value |
|----------|-------|
| Model size | ~25MB (quantized) |
| Dimensions | 384 |
| Inference | ~10ms per embedding (CPU) |
| No GPU required | ✓ |

```rust
// Rust-native embedding with ort (ONNX Runtime)
use ort::Session;

let embedder = Embedder::new("models/minilm-l6-v2-quantized")?;
let embedding = embedder.encode("Nokia AI network platform")?;
// → Vec<f32> with 384 dimensions
```

Three embedding modes:
```rust
EmbeddingMode::Sync       // Block until embedded (real-time needs)
EmbeddingMode::Background // Queue for async (large imports)
EmbeddingMode::Off        // Manual control
```

For large imports, watch progress:
```javascript
const status = await db.embeddingStatus();
console.log(`Semantic index: ${status.percent}% ready`);
// Semantic index: 45% ready
// (FTS search works immediately, semantic "warms up")
```

---

## What Makes This Different

| Capability | Standard Vector DBs | BraneDB |
|------------|--------------------| --------|
| Semantic search | ✓ | ✓ |
| Point-in-time similarity | ✗ (metadata filter only) | ✓ |
| Semantic drift detection | ✗ | ✓ |
| Change-level search | ✗ | ✓ |
| Temporal communities | ✗ | ✓ |
| Storage efficiency | N/A | 62x reduction vs naive |

---

## Results

On our temporal benchmark:

| Query Type | Standard | Temporal Semantic |
|------------|----------|-------------------|
| Point-in-time similarity | 41% | **76%** (+85%) |
| Similar change detection | 34% | **67%** (+97%) |
| Community search | N/A | 71% |

Semantic drift detection correlates **0.78** with human judgment (vs 0.31 for text diff length).

---

## When to Use This

**High value:**
- Knowledge bases that evolve (companies, technologies, people)
- Historical analysis ("what was similar to X back then")
- Change pattern detection ("find similar pivots")
- Community evolution tracking

**Standard search is fine for:**
- Static knowledge bases
- Current-state-only queries
- No temporal dimension to your data

---

## Try It

```bash
npm install branedb
```

```javascript
import { BraneDB } from 'branedb';

const db = new BraneDB('./knowledge.db', {
  embeddings: {
    mode: 'background',
    model: 'minilm-l6-v2'
  }
});

// Standard semantic search
const now = await db.semanticSearch('companies', 'AI infrastructure');

// Point-in-time semantic search
const then = await db.semanticSearchAt('companies', 'AI infrastructure', {
  snapshot: '2020-Q1'
});

// Semantic drift
const drift = await db.semanticDrift('companies', 'nokia');

// Similar changes
const pivots = await db.searchSimilarChanges('companies', {
  entity: 'nokia',
  from: '2022-Q1',
  to: '2024-Q1'
});
```

---

## The Bigger Picture

Vector databases revolutionized search by understanding *meaning*. But they forgot about *time*.

Knowledge isn't static. Companies pivot. Technologies emerge. Relationships evolve. The semantic meaning of "Nokia" in 2020 is different from "Nokia" in 2025.

**Temporal semantic search remembers what things meant, not just what they mean now.**

---

## Resources

- **arXiv Paper**: [link] (full technical details)
- **Code**: [GitHub link]
- **Model**: all-MiniLM-L6-v2 via ONNX Runtime
- **Dataset**: FBTG+ Temporal Semantic Benchmark

---

*Building search that understands when. Follow for more on temporal knowledge graphs.*
