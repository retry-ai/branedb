# BraneDB

> Embedded temporal graph + search engine.
> "Query the surface. Access the bulk."

<p align="center">
  <img src="docs/assets/demo.svg" alt="BraneDB demo" width="700">
</p>

BraneDB is a single-file, embeddable database that combines **full-text search**,
a **native graph**, **semantic (vector) search**, and a **temporal layer**
(snapshots, diffs, and soft-deleted "ghost" nodes). No server required — it runs
in-process on SQLite.

On top of that engine, BraneDB ships an **agent-memory layer**: an MCP server that
gives AI agents persistent, cross-session memory with semantic recall and
auto-generated summaries. See [Agent memory](#agent-memory).

## Features

- 🔍 **Full-text search** with FTS5 + BM25 ranking
- 🧠 **Semantic search** with HNSW vector index (bring-your-own embeddings, or
  generate them from text via any OpenAI-compatible endpoint — local or cloud)
- 🕸️ **Native graph** — edges auto-extracted from documents, BFS expansion, PageRank
- ⏱️ **Temporal** — snapshots, deltas (diffs between snapshots), and ghost nodes
  (soft-deleted but still queryable)
- 🎯 **Filtering** with Typesense-compatible syntax; sorting; faceting
- 🔐 **Scoped tokens** — read-only API tokens with per-collection/operation scope
- 📦 **Embedded** — single-file SQLite, no server; optional REST server + admin UI
- 🤖 **Agent memory** — an MCP server for persistent, semantic, cross-session
  agent memory with generated summaries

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

### Server (REST + admin UI)
```bash
# Build the admin UI (Vue SPA), once:
cd ui && npm install && npm run build && cd ..

# Run the server (serves the REST API + admin UI):
cargo run -p branedb-server -- ./data.db 8108
# admin UI at http://localhost:8108/admin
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

## Agent memory

BraneDB's temporal graph maps cleanly onto agent memory: snapshots are sessions,
deltas are "what changed," ghosts are retracted facts, and generated reports are
the recallable *surface* over the raw *bulk*. The `mcp/memory-server` exposes this
to any MCP-compatible host (Claude Desktop, the Claude/OpenAI Agent SDKs):

- `remember(content, tags?)` — store a distilled fact / decision / preference
- `recall(query, …)` — semantic recall, leading with consolidated topic summaries
- `checkpoint(label?)` — snapshot the session and auto-generate session + topic summaries

Embeddings and report generation use a single **OpenAI-compatible** provider, so
they run **free and local** by default (Ollama / llama.cpp) or against a cloud
model — your choice, via config. See [`mcp/memory-server`](mcp/memory-server/).

For **codebase retrieval** (temporal + graph queries as agent tools — `find`,
`expand`, `blast_radius`, `timeline`, `delta`, `ghosts`), see the companion
[`mcp/retrieval-server`](mcp/retrieval-server/). The same queries are available
from the shell via the `branedb-cli` query tool ([`crates/cli`](crates/cli/)).

## Documentation

- Getting started: [Node.js](docs/getting-started/nodejs.md) ·
  [Rust](docs/getting-started/rust.md) · [REST API](docs/getting-started/rest-api.md) ·
  [Admin UI](docs/getting-started/admin-ui.md)
- **[Demo: import a code repo & query it from Claude Desktop](docs/getting-started/codebase-demo.md)**
- [Core concepts](docs/concepts/index.md) · [Path patterns](docs/concepts/path-patterns.md)
- [Filter syntax](docs/reference/filter-syntax.md) · [REST API reference](docs/api/rest/index.md)
- [Embeddings & generation providers](docs/concepts/providers.md) ·
  [Agent memory](docs/concepts/agent-memory.md)

## API (Node.js)

### Collections
- `createCollection(schema)` / `getCollection(name)` / `listCollections()` / `deleteCollection(name)`

### Documents
- `insert(collection, id, data)` / `upsert(...)` / `get(collection, id)` /
  `delete(collection, id)` / `listDocuments(collection, limit?, offset?)`

### Search
- `search(collection, query, options?)` — full-text
  - `filter_by`: `'type:company && status:active'`
  - `sort_by`: `'name:asc'`, `'_score:desc'`, `'_rank:desc'`
  - `limit`, `offset`
- `searchSemantic(collection, embedding, k)` — vector search (HNSW)

### Facets
- `facets(collection, fields, filter_by?)` / `searchWithFacets(...)`

### Graph
- `expand(collection, seedIds, options?)` — BFS expansion (`depth`, `edge_types`, `max_nodes`)
- `traverse(...)`, `getEdges(...)`

### PageRank
- `computePagerank(...)` / `getPagerank(...)` / `topByPagerank(...)`

### Temporal
- `commitSnapshot(...)`, `getDelta(from, to)`, `getTimeline(id)`,
  `searchAt(...)`, `expandAt(...)`, `getGhostNodes(...)`

## License

MIT
