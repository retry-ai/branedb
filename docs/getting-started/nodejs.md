---
title: Node.js Quick Start
description: Install and use BraneDB in your Node.js project
---

# Node.js Quick Start

## Installation

```bash
npm install branedb
```

BraneDB ships with prebuilt binaries for:
- Windows (x64)
- macOS (x64, ARM64)
- Linux (x64, ARM64)

No Rust toolchain required.

## Basic Usage

### Open a Database

```javascript
const { Brane } = require('branedb');

// File-based database
const db = new Brane('./data.db');

// In-memory database (for testing)
const memDb = new Brane(':memory:');
```

### Open with Configuration

For advanced use cases, use `Brane.withOptions()` to configure caching and performance:

```javascript
const { Brane } = require('branedb');

// Use a preset for common configurations
const db = Brane.withOptions('./data.db', {
  preset: 'performance_optimized'  // or 'memory_optimized'
});

// Or configure individual settings
const customDb = Brane.withOptions('./data.db', {
  cache_size: 50000,                  // Document cache size (default: 10000)
  snapshot_chain_cache_size: 5000,    // Snapshot chain cache (default: 1000)
  caching_enabled: true,              // Enable/disable caching (default: true)
  wal_mode: true                      // WAL mode for better concurrency (default: true)
});

// Presets:
// - 'memory_optimized': 5K doc cache, 500 snapshot cache (lower memory)
// - 'performance_optimized': 50K doc cache, 5K snapshot cache (faster queries)
```

### Create a Collection

```javascript
db.createCollection({
  name: 'entities',
  fields: []  // Schema-free by default
});
```

### Insert Documents

```javascript
// Simple document
db.insert('entities', 'company:1', {
  name: 'Acme Oy',
  type: 'company',
  status: 'active'
});

// Document with edges (auto-extracted from arrays)
db.insert('entities', 'company:2', {
  name: 'Globex Corp',
  type: 'company',
  owns: ['domain:1', 'domain:2'],      // Creates "owns" edges
  classified_as: ['tol:62010']          // Creates "classified_as" edges
});

db.insert('entities', 'domain:1', {
  name: 'globex.com',
  type: 'domain'
});
```

### Bulk Import

For importing many documents efficiently, use `bulkInsert` or `bulkUpsert`:

```javascript
const documents = [
  { id: 'company:1', name: 'Acme Oy', type: 'company' },
  { id: 'company:2', name: 'Globex Corp', type: 'company' },
  { id: 'domain:1', name: 'acme.fi', type: 'domain' }
];

// Bulk insert (fails on duplicates)
const result = db.bulkInsert('entities', documents, {
  batch_size: 1000,       // Documents per transaction batch (default: 1000)
  continue_on_error: true, // Continue on individual failures (default: true)
  return_errors: true      // Include error details in result (default: true)
});

console.log(`Imported ${result.imported} documents in ${result.import_time_ms}ms`);
if (result.failed > 0) {
  console.log(`Failed: ${result.failed}`, result.errors);
}

// Bulk upsert (inserts or updates)
const upsertResult = db.bulkUpsert('entities', documents);
```

### Search

```javascript
// Basic search
const results = db.search('entities', 'globex');
console.log(`Found ${results.found} in ${results.search_time_ms}ms`);

results.hits.forEach(hit => {
  console.log(`${hit.id}: ${hit.document.name} (score: ${hit.score})`);
});
```

### Search with Options

```javascript
const results = db.search('entities', 'company', {
  filter_by: 'type:company && status:active',
  sort_by: 'name:asc',
  limit: 10,
  offset: 0
});
```

### Semantic Search

Store and search by vector embeddings for semantic similarity. The embedded
(in-process) library uses **bring-your-own-embeddings**: generate vectors with
any provider and store them. (If you run the [REST server](/getting-started/rest-api),
it can also embed text for you — local or cloud, see [Providers](/concepts/providers).)

```javascript
// Generate embeddings using your preferred provider (OpenAI, a local model, etc.)
const { Configuration, OpenAIApi } = require('openai');
const openai = new OpenAIApi(new Configuration({ apiKey: process.env.OPENAI_API_KEY }));

async function getEmbedding(text) {
  const response = await openai.createEmbedding({
    model: 'text-embedding-3-small',
    input: text
  });
  return response.data.data[0].embedding;
}

// Store embedding for a document
const embedding = await getEmbedding('Software development company specializing in AI');
db.storeEmbedding('entities', 'company:acme', embedding);

// Search semantically
const queryEmbedding = await getEmbedding('fintech startup');
const results = db.searchSemantic('entities', queryEmbedding, {
  k: 10,                            // Number of results
  filter_by: 'type:company'         // Optional filter
});

results.forEach(hit => {
  console.log(`${hit.id}: ${hit.score.toFixed(3)}`);  // Cosine similarity
});
```

BraneDB uses HNSW (Hierarchical Navigable Small World) indexing for fast approximate nearest neighbor search. See [Semantic Search Concepts](/concepts#semantic-search) for more details.

### Graph Expansion

```javascript
// Expand from a seed node
const graph = db.expand('entities', ['company:2'], {
  depth: 2,
  edge_types: ['owns'],  // Optional: filter edge types
  max_nodes: 100
});

console.log(`${graph.nodes.length} nodes, ${graph.edges.length} edges`);
```

### Path Patterns

```javascript
// Find all DNS records owned by a company
const result = db.traverse(
  'entities',
  ['company:2'],
  '-owns-> domain -has_dns-> dns'
);

// With filters
const mxRecords = db.traverse(
  'entities',
  ['company:2'],
  '-owns-> domain -has_dns-> dns[record_type:MX]'
);

// Recursive traversal
const allParents = db.traverse(
  'entities',
  ['tol:62010'],
  '-child_of->* tol'
);
```

### PageRank

```javascript
// Compute PageRank for all nodes
db.computePagerank('entities');

// Get top-ranked nodes
const top = db.topByPagerank('entities', 10);
top.forEach(([id, rank]) => {
  console.log(`${id}: ${rank.toFixed(6)}`);
});

// Get rank for specific node
const rank = db.getPagerank('entities', 'domain:1');
```

### Facets

```javascript
// Get facet counts
const facets = db.facets('entities', ['type', 'status']);

facets.forEach(f => {
  console.log(`${f.field}:`);
  f.counts.forEach(c => console.log(`  ${c.value}: ${c.count}`));
});

// Facets with filter
const filtered = db.facets('entities', ['status'], 'type:company');
```

## Complete Example

```javascript
const { Brane } = require('branedb');

const db = new Brane('./companies.db');

// Setup
db.createCollection({ name: 'entities', fields: [] });

// Insert company data
db.insert('entities', 'company:acme', {
  name: 'Acme Oy',
  type: 'company',
  status: 'active',
  employees: 50,
  owns: ['domain:acme.fi'],
  classified_as: ['tol:62010']
});

db.insert('entities', 'domain:acme.fi', {
  name: 'acme.fi',
  type: 'domain',
  has_dns: ['dns:mail.acme.fi']
});

db.insert('entities', 'dns:mail.acme.fi', {
  name: 'mail.acme.fi',
  type: 'dns',
  record_type: 'MX'
});

db.insert('entities', 'tol:62010', {
  code: '62010',
  name: 'Software development',
  type: 'tol'
});

// Search for active companies
const companies = db.search('entities', 'software', {
  filter_by: 'type:company && status:active'
});

console.log('Active software companies:');
companies.hits.forEach(h => console.log(`  - ${h.document.name}`));

// Find their domains and DNS
const infra = db.traverse(
  'entities',
  companies.hits.map(h => h.id),
  '-owns-> domain -has_dns-> dns'
);

console.log('\nInfrastructure:');
infra.nodes
  .filter(n => n.document?.type === 'dns')
  .forEach(n => console.log(`  - ${n.document.name}`));

// Compute and show PageRank
db.computePagerank('entities');
const top = db.topByPagerank('entities', 5);

console.log('\nTop by PageRank:');
top.forEach(([id, rank]) => console.log(`  ${id}: ${rank.toFixed(4)}`));
```

## Schema Management

Manage document types and optimize indexing:

```javascript
// Get collection schema
const schema = db.getCollectionSchema('entities');

// Analyze documents to detect types
const types = db.analyzeTypes('entities', 100);
console.log(`Found ${types.length} types`);

// Update schema with type definitions
db.updateCollectionSchema('entities', {
  name: 'entities',
  types: {
    company: {
      name: 'company',
      fields: [
        { name: 'name', field_type: 'String', searchable: true },
        { name: 'status', field_type: 'String', searchable: true },
        { name: 'employees', field_type: 'Number', searchable: false }
      ],
      strict: false,
      allow_extra_fields: true
    }
  }
});

// Rebuild FTS index after changing searchable fields
const count = db.reindexCollection('entities');
console.log(`Reindexed ${count} documents`);

// Validate a document before inserting
const result = db.validateDocument('entities', 'company:test', {
  _type: 'company',
  name: 'Test Corp'
});
console.log(`Valid: ${result.valid}`);

// Get type statistics
const stats = db.getTypeStats('entities');
console.log(stats); // { company: 50, domain: 120, _untyped: 5 }
```

### Schema-Aware Indexing

For large datasets, mark only important fields as `searchable` to reduce index size:

```javascript
// Only index 'name' and 'description', not 'metadata' or 'internal_id'
db.updateCollectionSchema('entities', {
  name: 'entities',
  types: {
    company: {
      fields: [
        { name: 'name', field_type: 'String', searchable: true },
        { name: 'description', field_type: 'String', searchable: true },
        { name: 'metadata', field_type: 'Object', searchable: false },
        { name: 'internal_id', field_type: 'String', searchable: false }
      ]
    }
  }
});

// Rebuild index to apply changes
db.reindexCollection('entities');
```

## Temporal Features (Versioning)

BraneDB supports tracking changes over time with snapshots:

```javascript
// Enable temporal features for a collection
db.enableTemporal('entities');

// Make changes to documents...
db.upsert('entities', 'company:acme', { name: 'Acme Oy', status: 'active' });

// Commit a snapshot to capture the current state
const snapshotId = db.commitSnapshot('entities', {
  name: 'Q4 2024 Update',
  description: 'End of quarter company data refresh'
});

// Query historical data
const oldDoc = db.getDocumentAt('entities', 'company:acme', snapshotId);
const timeline = db.getTimeline('entities', 'company:acme', true);

// Compare changes between snapshots
const prevSnapshot = db.getHeadSnapshot('entities');
const delta = db.getDelta('entities', prevSnapshot.id, snapshotId);
console.log(`Changes: ${delta.summary.created} created, ${delta.summary.modified} modified`);

// List all snapshots
const snapshots = db.listSnapshots('entities');
```

## Cache Management

Monitor and control caching for debugging or memory management:

```javascript
// Get cache statistics
const stats = db.cacheStats();
console.log(`Document cache: ${stats.document_cache_size} entries`);
console.log(`Snapshot cache: ${stats.snapshot_chain_cache_size} entries`);

// Clear all caches (forces reload from disk)
db.clearCache();

// Invalidate specific entries
db.invalidateDocumentCache('entities', 'company:acme');
db.invalidateSnapshotChains('entities');
```

## Next Steps

- [Core Concepts](/concepts) — Documents, search, graph, and more
- [Filter Syntax](/reference/filter-syntax) — Complete filter grammar
- [Path Patterns](/concepts/path-patterns) — Graph traversal syntax
- [REST API Reference](/api/rest) — HTTP endpoint documentation
