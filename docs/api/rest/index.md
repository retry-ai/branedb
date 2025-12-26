---
title: REST API Reference
description: Complete HTTP endpoint documentation
---

# REST API Reference

Base URL: `http://localhost:8108`

## Health

### GET /health

Check server status.

**Response:**

```json
{
  "ok": true,
  "version": "0.1.0"
}
```

---

## Collections

### POST /collections

Create a new collection.

**Request:**

```json
{
  "name": "entities",
  "fields": []
}
```

**Response:**

```json
{
  "ok": true,
  "name": "entities"
}
```

### GET /collections

List all collections.

**Response:**

```json
[
  {
    "name": "entities",
    "num_documents": 1234,
    "created_at": "2024-01-15T10:30:00Z"
  }
]
```

### GET /collections/:name

Get collection details.

**Response:**

```json
{
  "name": "entities",
  "num_documents": 1234,
  "created_at": "2024-01-15T10:30:00Z"
}
```

### DELETE /collections/:name

Delete a collection.

**Response:**

```json
{
  "ok": true
}
```

---

## Documents

### POST /collections/:collection/documents

Create a document.

**Request:**

```json
{
  "id": "company:1",
  "name": "Acme Oy",
  "type": "company",
  "owns": ["domain:1"]
}
```

**Response:**

```json
{
  "ok": true,
  "id": "company:1"
}
```

### GET /collections/:collection/documents/:id

Get a document by ID.

**Response:**

```json
{
  "id": "company:1",
  "data": {
    "name": "Acme Oy",
    "type": "company",
    "owns": ["domain:1"]
  }
}
```

### PATCH /collections/:collection/documents/:id

Update a document (upsert).

**Request:**

```json
{
  "name": "Acme Oy",
  "type": "company",
  "status": "active"
}
```

**Response:**

```json
{
  "ok": true,
  "id": "company:1"
}
```

### DELETE /collections/:collection/documents/:id

Delete a document.

**Response:**

```json
{
  "ok": true
}
```

### POST /collections/:collection/documents/import

Bulk import documents.

**Request:**

```json
{
  "documents": [
    {"id": "company:1", "name": "Acme Oy", "type": "company"},
    {"id": "company:2", "name": "Globex Corp", "type": "company"},
    {"id": "domain:1", "name": "acme.fi", "type": "domain"}
  ]
}
```

**Response:**

```json
{
  "ok": true,
  "imported": 3,
  "errors": []
}
```

---

## Search

### GET /collections/:collection/documents/search

Search documents.

**Query Parameters:**

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `q` | string | required | Search query |
| `query_by` | string | all fields | Comma-separated fields to search |
| `filter_by` | string | none | Filter expression |
| `sort_by` | string | `_score:desc` | Sort expression |
| `per_page` | number | 20 | Results per page |
| `page` | number | 1 | Page number |

**Example:**

```
GET /collections/entities/documents/search?q=software&filter_by=type:company&sort_by=name:asc&per_page=10&page=1
```

**Response:**

```json
{
  "found": 42,
  "hits": [
    {
      "id": "company:1",
      "score": 2.5,
      "document": {
        "name": "Acme Oy",
        "type": "company"
      },
      "pagerank": 0.0342
    }
  ],
  "page": 1,
  "search_time_ms": 2
}
```

**Sort Options:**

- `field:asc` — Sort by field ascending
- `field:desc` — Sort by field descending
- `_score:desc` — Sort by search relevance
- `_rank:desc` — Sort by PageRank

---

## Graph

### POST /collections/:collection/graph/expand

Expand graph from seed nodes using BFS.

**Request:**

```json
{
  "seeds": ["company:1", "company:2"],
  "depth": 2,
  "edge_types": ["owns", "has_dns"],
  "max_nodes": 100
}
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `seeds` | string[] | required | Starting node IDs |
| `depth` | number | 1 | Max traversal depth |
| `edge_types` | string[] | all | Filter edge types |
| `max_nodes` | number | 1000 | Max nodes to return |

**Response:**

```json
{
  "nodes": [
    {
      "id": "company:1",
      "type": "company",
      "document": {"name": "Acme Oy"},
      "_depth": 0,
      "_is_hit": true
    },
    {
      "id": "domain:1",
      "type": "domain",
      "document": {"name": "acme.fi"},
      "_depth": 1,
      "_is_hit": false
    }
  ],
  "edges": [
    {
      "source": "company:1",
      "target": "domain:1",
      "edge_type": "owns"
    }
  ]
}
```

### POST /collections/:collection/graph/traverse

Execute path pattern traversal.

**Request:**

```json
{
  "seeds": ["company:1"],
  "pattern": "-owns-> domain -has_dns-> dns[record_type:MX]",
  "max_results": 100
}
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `seeds` | string[] | required | Starting node IDs |
| `pattern` | string | required | Path pattern |
| `max_results` | number | 1000 | Max nodes to return |

**Response:**

```json
{
  "nodes": [
    {
      "id": "company:1",
      "document": {"name": "Acme Oy"},
      "depth": 0,
      "path": ["company:1"]
    },
    {
      "id": "dns:mail",
      "document": {"name": "mail.acme.fi", "record_type": "MX"},
      "depth": 2,
      "path": ["company:1", "domain:1", "dns:mail"]
    }
  ],
  "edges": [
    {"source": "company:1", "target": "domain:1", "edge_type": "owns"},
    {"source": "domain:1", "target": "dns:mail", "edge_type": "has_dns"}
  ]
}
```

---

## PageRank

### POST /collections/:collection/graph/pagerank

Compute PageRank for all nodes.

**Request:**

```json
{
  "damping": 0.85,
  "iterations": 20
}
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `damping` | number | 0.85 | Damping factor |
| `iterations` | number | 20 | Power iterations |

**Response:**

```json
{
  "ok": true
}
```

### GET /collections/:collection/graph/pagerank

Get top-ranked nodes.

**Query Parameters:**

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `limit` | number | 10 | Max results |

**Response:**

```json
{
  "results": [
    {"id": "domain:1", "rank": 0.342},
    {"id": "company:1", "rank": 0.156},
    {"id": "dns:1", "rank": 0.089}
  ]
}
```

---

## Facets

### GET /collections/:collection/facets

Get facet counts.

**Query Parameters:**

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `fields` | string | required | Comma-separated fields |
| `filter_by` | string | none | Filter expression |

**Example:**

```
GET /collections/entities/facets?fields=type,status&filter_by=type:company
```

**Response:**

```json
[
  {
    "field": "type",
    "counts": [
      {"value": "company", "count": 150},
      {"value": "domain", "count": 89}
    ],
    "total": 239
  },
  {
    "field": "status",
    "counts": [
      {"value": "active", "count": 200},
      {"value": "inactive", "count": 39}
    ],
    "total": 239
  }
]
```

---

## Errors

All errors return JSON with `error: true`:

```json
{
  "error": true,
  "message": "Document not found: company:999"
}
```

**HTTP Status Codes:**

| Code | Description |
|------|-------------|
| 200 | Success |
| 400 | Bad request (invalid filter, schema, etc.) |
| 404 | Not found (collection, document) |
| 500 | Internal server error |

---

## CORS

The server enables CORS for all origins by default, allowing browser-based clients to access the API directly.
