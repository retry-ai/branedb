---
title: Core Concepts
description: Understanding BraneDB's data model and features
---

# Core Concepts

BraneDB combines three powerful paradigms:

1. **Document Store** — Flexible JSON documents
2. **Full-Text Search** — FTS5-powered search with BM25 ranking
3. **Graph Database** — Automatic edge extraction and traversal

## The Brane Model

A "brane" (from membrane/brain) is a surface through which you query, accessing the bulk of interconnected data beneath.

```
     Query Layer (Search, Filter, Sort)
    ═══════════════════════════════════
     │         │         │
     ▼         ▼         ▼
   ┌───┐     ┌───┐     ┌───┐
   │ A │────▶│ B │────▶│ C │
   └───┘     └───┘     └───┘
     │                   │
     └─────────┬─────────┘
               ▼
             ┌───┐
             │ D │
             └───┘
    
     Graph Layer (Edges, PageRank)
```

## Documents

Documents are JSON objects with an ID:

```json
{
  "id": "company:acme",
  "name": "Acme Oy",
  "type": "company",
  "employees": 50,
  "owns": ["domain:acme.fi", "domain:acme.com"]
}
```

- **id** — Unique identifier (recommend `type:value` format)
- **fields** — Any JSON structure

## Automatic Edge Extraction

Arrays of strings that look like IDs become graph edges:

```javascript
db.insert('entities', 'company:acme', {
  owns: ['domain:acme.fi'],        // → edge: company:acme --owns--> domain:acme.fi
  classified_as: ['tol:62010']     // → edge: company:acme --classified_as--> tol:62010
});
```

No manual edge creation needed. The graph emerges from your data.

## Collections

Collections group related documents:

```javascript
db.createCollection({ name: 'companies', fields: [] });
db.createCollection({ name: 'domains', fields: [] });
```

Or use a single collection for all entity types (recommended for graph queries):

```javascript
db.createCollection({ name: 'entities', fields: [] });
```

## Types & Schema

BraneDB supports optional type-based schemas for document validation and optimized indexing.

### Document Types

Documents can have a `_type` field to identify their type:

```javascript
db.insert('entities', 'company:acme', {
  _type: 'company',
  name: 'Acme Oy',
  employees: 50
});

db.insert('entities', 'domain:acme.fi', {
  _type: 'domain',
  name: 'acme.fi',
  registrar: 'Ficora'
});
```

### Schema-Aware Indexing

By default, BraneDB indexes all text fields for full-text search. For large datasets, you can optimize by marking only specific fields as `searchable`:

```javascript
// Analyze existing documents to detect types
const types = db.analyzeTypes('entities');

// Update schema with searchable fields
db.updateCollectionSchema('entities', {
  name: 'entities',
  types: {
    company: {
      fields: [
        { name: 'name', field_type: 'String', searchable: true },
        { name: 'employees', field_type: 'Number', searchable: false }
      ],
      strict: false
    }
  }
});

// Rebuild index after schema changes
db.reindexCollection('entities');
```

Only fields marked `searchable: true` are indexed for full-text search. This significantly reduces index size and improves performance for large datasets.

### Strict Validation

Enable strict mode per type to validate documents on insert/upsert:

```javascript
db.updateCollectionSchema('entities', {
  name: 'entities',
  types: {
    company: {
      fields: [
        { name: 'name', field_type: 'String', optional: false },
        { name: 'status', field_type: 'String', optional: true }
      ],
      strict: true,           // Validate documents of this type
      allow_extra_fields: true // Allow fields not in schema
    }
  }
});

// This will fail validation (missing required 'name' field)
db.insert('entities', 'company:bad', { _type: 'company', status: 'active' });
// Error: Validation error: name: Missing required field
```

### Field Types

| Type | Description |
|------|-------------|
| `String` | Text values |
| `Number` | Numeric values (integers, floats) |
| `Boolean` | true/false |
| `Array` | JSON arrays |
| `Object` | Nested JSON objects |
| `Reference` | Document ID reference |
| `Any` | Any JSON value |

### Type Analysis

Auto-detect types from existing documents:

```javascript
// Analyze 100 documents to infer types
const types = db.analyzeTypes('entities', 100);

// Returns array of TypeDef suggestions:
// [
//   { name: 'company', fields: [...], strict: false },
//   { name: 'domain', fields: [...], strict: false }
// ]
```

## Search

Full-text search with BM25 ranking:

```javascript
db.search('entities', 'software development');
```

With filters and sorting:

```javascript
db.search('entities', 'software', {
  filter_by: 'type:company && employees:>10',
  sort_by: 'name:asc',
  limit: 20
});
```

## Semantic Search

BraneDB supports semantic similarity search using vector embeddings. Unlike full-text search which matches keywords, semantic search finds documents with similar *meaning*.

```
Full-text search: "fintech startup" → matches documents containing those words
Semantic search:  "fintech startup" → finds conceptually similar companies
                                       (even if they use different words)
```

### How It Works

1. **You generate embeddings** using any embedding API (OpenAI, Voyage, Cohere, etc.)
2. **BraneDB stores and indexes** the vectors using HNSW for fast similarity search
3. **You search by vector** to find semantically similar documents

```javascript
// Store embeddings (you generate these externally)
db.storeEmbedding('entities', 'company:acme', embedding);

// Search semantically
const results = db.searchSemantic('entities', queryEmbedding, { k: 10 });
```

### Why BYOE (Bring Your Own Embeddings)?

BraneDB deliberately doesn't include built-in embedding generation:

- **No model lock-in** — Use any embedding provider or local model
- **Consistent dimensions** — You control which model is used
- **Async by nature** — Embedding APIs are async; your app handles that
- **Smaller binary** — No bundled ML models or ONNX runtime

### FTS vs Semantic: When to Use Each

| Use Case | Best Choice |
|----------|-------------|
| Exact keyword search | Full-text search |
| Finding similar concepts | Semantic search |
| Filtering by known values | Full-text + filters |
| "Find companies like X" | Semantic search |
| Autocomplete | Full-text search |
| Research/exploration | Semantic search |

Both search types support the same filter syntax, so you can combine semantic similarity with structured filters:

```javascript
// Find companies semantically similar to a query, filtered by type
db.searchSemantic('entities', queryEmbedding, {
  k: 10,
  filter_by: 'type:company'
});
```

See [REST API Reference](/api/rest#semantic-search-vector-embeddings) for complete semantic search documentation.

## Filtering

Typesense-compatible filter syntax:

| Operator | Example | Description |
|----------|---------|-------------|
| `:` | `type:company` | Equals |
| `:!=` | `status:!=inactive` | Not equals |
| `:>` | `employees:>100` | Greater than |
| `:>=` | `employees:>=100` | Greater or equal |
| `:<` | `price:<1000` | Less than |
| `:<=` | `price:<=1000` | Less or equal |
| `:[a,b]` | `type:[company,domain]` | In list |
| `:[min..max]` | `price:[100..500]` | Range |
| `&&` | `type:company && status:active` | AND |
| `\|\|` | `type:company \|\| type:domain` | OR |

See [Filter Syntax Reference](/reference/filter-syntax) for complete documentation.

## Graph Traversal

### Expansion (BFS)

Expand outward from seed nodes:

```javascript
db.expand('entities', ['company:acme'], { depth: 2 });
```

### Path Patterns

Query specific paths through the graph:

```javascript
db.traverse('entities', ['company:acme'], 
  '-owns-> domain -has_dns-> dns[record_type:MX]'
);
```

Pattern syntax:
- `-edge->` — Outbound edge
- `<-edge-` — Inbound edge
- `->*` — Recursive (0+ hops)
- `->+` — Recursive (1+ hops)
- `[filter]` — Node filter

[Learn more about Path Patterns →](/concepts/path-patterns)

## PageRank

Compute node importance based on graph structure:

```javascript
db.computePagerank('entities');
const top = db.topByPagerank('entities', 10);
```

Use for:
- Finding influential nodes
- Ranking search results
- Detecting central entities

## Faceting

Aggregate counts by field values:

```javascript
const facets = db.facets('entities', ['type', 'status']);
// → type: company(50), domain(120), dns(300)
// → status: active(400), inactive(70)
```

## Temporal Features (Versioning)

Track changes over time with snapshots and deltas:

```javascript
// Enable temporal features
db.enableTemporal('entities');

// Make changes and commit snapshots
db.upsert('entities', 'company:1', { status: 'active' });
const snapshotId = db.commitSnapshot('entities', { name: 'Q4 Update' });

// Query historical data
const oldDoc = db.getDocumentAt('entities', 'company:1', snapshotId);

// Compare changes between snapshots
const delta = db.getDelta('entities', oldSnapshotId, newSnapshotId);
console.log(`${delta.summary.created} created, ${delta.summary.modified} modified`);

// Get complete timeline for an entity
const timeline = db.getTimeline('entities', 'company:1', true);
```

### Importing Historical Data

When importing historical data, use `effective_at` to specify when the data was originally valid (rather than when it's being imported):

```javascript
// Import historical snapshots with their original effective dates
db.commitSnapshot('entities', {
  name: 'Historical import: 2023 Q2 data',
  effective_at: 1688169600  // Unix timestamp for July 1, 2023
});
```

The `effective_at` timestamp:
- Is used for timeline queries (`get_snapshot_at_time`)
- Is displayed in the visualizer (with "(effective)" label)
- Helps LLMs understand when data was valid vs when it was imported

Key features:
- **Snapshots**: Capture the full state at a point in time
- **Deltas**: See exactly what changed between snapshots
- **Timeline**: Track all changes to a specific entity
- **Ghost Nodes**: Track deleted entities still referenced by others
- **Reports**: Attach LLM-generated summaries to snapshots/deltas
- **Historical Imports**: Use `effective_at` to specify when data was valid

See [REST API Reference](/api/rest#temporal-snapshots--versioning) for complete temporal API documentation.

## Caching & Performance

BraneDB uses LRU caching for documents and snapshot chains:

```javascript
// Configure cache sizes at startup
const db = Brane.withOptions('./data.db', {
  cache_size: 50000,               // Document cache (default: 10,000)
  snapshot_chain_cache_size: 5000, // Snapshot chain cache (default: 1,000)
  preset: 'performance_optimized'  // Or 'memory_optimized'
});

// Monitor cache usage
const stats = db.cacheStats();
console.log(`${stats.document_cache_size} documents cached`);

// Manual cache control
db.clearCache();
db.invalidateDocumentCache('entities', 'company:1');
```

Presets:
- **memory_optimized**: 5K doc cache, 500 snapshot cache (lower memory)
- **performance_optimized**: 50K doc cache, 5K snapshot cache (faster queries)
