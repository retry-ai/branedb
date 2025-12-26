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

[Learn more about Documents →](/concepts/documents)

## Automatic Edge Extraction

Arrays of strings that look like IDs become graph edges:

```javascript
db.insert('entities', 'company:acme', {
  owns: ['domain:acme.fi'],        // → edge: company:acme --owns--> domain:acme.fi
  classified_as: ['tol:62010']     // → edge: company:acme --classified_as--> tol:62010
});
```

No manual edge creation needed. The graph emerges from your data.

[Learn more about Graph →](/concepts/graph)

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

[Learn more about Collections →](/concepts/collections)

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

[Learn more about Search →](/concepts/search)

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

[Learn more about Filtering →](/concepts/filtering)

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

[Learn more about PageRank →](/concepts/pagerank)

## Faceting

Aggregate counts by field values:

```javascript
const facets = db.facets('entities', ['type', 'status']);
// → type: company(50), domain(120), dns(300)
// → status: active(400), inactive(70)
```

[Learn more about Faceting →](/concepts/faceting)
