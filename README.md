# BraneDB

> Embedded search engine with native graph support.
> "Query the surface. Access the bulk."

## Features

- 🔍 **Full-text search** with FTS5
- 🕸️ **Graph expansion** with BFS traversal
- 📊 **PageRank** computation
- 🎯 **Filtering** with Typesense-compatible syntax
- 📈 **Sorting** by field, score, or PageRank
- 📦 **Faceting** for aggregations
- ⚡ **Embedded** — no server required

## Installation

### Node.js
```bash
cd crates/node
npm install
npm run build
```

### Rust
```rust
use branedb_core::{Brane, Document, CollectionSchema};
```

## Quick Start
```javascript
const { Brane } = require('branedb');

const db = new Brane(':memory:');

// Create collection
db.createCollection({ name: 'entities', fields: [] });

// Insert with automatic edge extraction
db.insert('entities', 'company:1', {
  name: 'Acme Oy',
  type: 'company',
  owns: ['domain:1', 'domain:2']  // edges auto-extracted
});

// Search
const results = db.search('entities', 'acme', {
  filter_by: 'type:company',
  sort_by: 'name:asc'
});

// Graph expansion
const graph = db.expand('entities', ['company:1'], { depth: 2 });

// PageRank
db.computePagerank('entities');
const top = db.topByPagerank('entities', 10);

// Facets
const facets = db.facets('entities', ['type', 'status']);
```

## API

### Collections
- `createCollection(schema)` — Create a new collection
- `getCollection(name)` — Get collection info
- `listCollections()` — List all collections
- `deleteCollection(name)` — Delete a collection

### Documents
- `insert(collection, id, data)` — Insert document
- `upsert(collection, id, data)` — Insert or update
- `get(collection, id)` — Get document by ID
- `delete(collection, id)` — Delete document
- `listDocuments(collection, limit?, offset?)` — List documents

### Search
- `search(collection, query, options?)` — Full-text search
  - `filter_by`: `'type:company && status:active'`
  - `sort_by`: `'name:asc'`, `'_score:desc'`, `'_rank:desc'`
  - `limit`, `offset`: Pagination

### Facets
- `facets(collection, fields, filter_by?)` — Get facet counts
- `searchWithFacets(collection, query, fields, filter_by?)` — Search + facets

### Graph
- `expand(collection, seedIds, options?)` — BFS graph expansion
  - `depth`: How many hops
  - `edge_types`: Filter edge types
  - `max_nodes`: Limit result size

### PageRank
- `computePagerank(collection, damping?, iterations?)` — Compute ranks
- `getPagerank(collection, docId)` — Get node rank
- `topByPagerank(collection, limit)` — Top ranked nodes

## License

MIT