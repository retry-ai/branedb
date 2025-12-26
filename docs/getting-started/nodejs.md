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

## Next Steps

- [Search Reference](/api/nodejs/search) — All search options
- [Filter Syntax](/reference/filter-syntax) — Complete filter grammar
- [Path Patterns](/concepts/path-patterns) — Graph traversal syntax
- [Examples](/examples) — More complete examples
