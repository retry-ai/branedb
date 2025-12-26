---
title: BraneDB Documentation
description: Embedded search engine with native graph support
navigation: false
---

# BraneDB

> Query the surface. Access the bulk.

BraneDB is an embedded search engine with native graph support. It combines full-text search, graph traversal, and PageRank in a single embeddable package.

## Why BraneDB?

- **🔍 Full-text search** — FTS5-powered search with BM25 ranking
- **🕸️ Native graph** — Edges auto-extracted from documents, BFS expansion
- **📊 PageRank** — Built-in importance scoring
- **🎯 Filtering** — Typesense-compatible filter syntax
- **📦 Embedded** — No server required, runs in-process
- **⚡ Fast** — SQLite-backed, single-file database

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
::

## Core Concepts

- [Collections & Documents](/concepts/collections) — Schema and data model
- [Search](/concepts/search) — Full-text search with FTS5
- [Filtering](/concepts/filtering) — Filter syntax reference
- [Graph](/concepts/graph) — Edges, expansion, traversal
- [Path Patterns](/concepts/path-patterns) — Graph query language
- [PageRank](/concepts/pagerank) — Node importance scoring

## Links

- [GitHub Repository](https://github.com/branedb/branedb)
- [npm Package](https://www.npmjs.com/package/branedb)
- [crates.io](https://crates.io/crates/branedb)
