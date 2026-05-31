---
title: BraneDB Documentation
description: Embedded temporal graph + search engine
navigation: false
---

# BraneDB

> Query the surface. Access the bulk.

BraneDB is an embedded temporal graph + search engine. It combines full-text
search, semantic (vector) search, a native graph, PageRank, and a temporal layer
(snapshots, deltas, ghost nodes) in a single embeddable, single-file package — no
server required. On top of it sits an **agent-memory layer** (an MCP server) for
persistent, semantic, cross-session AI agent memory.

## Why BraneDB?

- **🔍 Full-text search** — FTS5-powered search with BM25 ranking
- **🧠 Semantic search** — HNSW vector index; bring your own embeddings, or
  generate them from text via any OpenAI-compatible endpoint (local or cloud)
- **🕸️ Native graph** — edges auto-extracted from documents, BFS expansion, PageRank
- **🎯 Filtering** — Typesense-compatible filter syntax
- **⏱️ Temporal** — snapshots, deltas (diffs), and ghost (soft-deleted) nodes
- **🤖 Agent memory** — an MCP server for persistent, semantic agent memory with
  auto-generated summaries
- **📦 Embedded** — No server required, runs in-process
- **⚡ Fast** — SQLite-backed, single-file database with LRU caching

## Quick Example

```javascript
const { Brane } = require('branedb');

const db = new Brane('./data.db');

// Create collection
db.createCollection({ name: 'entities', fields: [] });

// Insert with automatic edge extraction
db.insert('entities', 'company:1', {
  name: 'Acme Oy',
  type: 'company',
  owns: ['domain:1', 'domain:2']  // edges created automatically
});

// Search with filters
const results = db.search('entities', 'acme', {
  filter_by: 'type:company',
  sort_by: 'name:asc'
});

// Graph traversal
const graph = db.traverse('entities', ['company:1'], '-owns-> domain -has_dns-> dns');

// PageRank
db.computePagerank('entities');
const top = db.topByPagerank('entities', 10);
```

## Get Started

::card-group
  ::card{title="Node.js" icon="i-logos-nodejs-icon" to="/getting-started/nodejs"}
  Install via npm and start building in minutes.
  ::
  ::card{title="Rust" icon="i-logos-rust" to="/getting-started/rust"}
  Add to your Cargo.toml for native Rust usage.
  ::
  ::card{title="REST API" icon="i-heroicons-globe-alt" to="/getting-started/rest-api"}
  Run the server for HTTP access.
  ::
  ::card{title="Admin UI" icon="i-heroicons-window" to="/getting-started/admin-ui"}
  Web admin and temporal graph visualizer.
  ::
::

## Core Concepts

- [Core Concepts](/concepts) — Schema, documents, search, and graph
- [Path Patterns](/concepts/path-patterns) — Graph query language
- [Embeddings & Generation Providers](/concepts/providers) — Local (Ollama) or cloud, one config
- [Agent Memory](/concepts/agent-memory) — Persistent semantic memory via MCP
- [Filter Syntax](/reference/filter-syntax) — Complete filter grammar
- [REST API Reference](/api/rest) — Complete endpoint documentation

## Links

- [GitHub Repository](https://github.com/branedb/branedb)
- [npm Package](https://www.npmjs.com/package/branedb)
- [crates.io](https://crates.io/crates/branedb)
