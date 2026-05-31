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

## Schema Management

### GET /collections/:name/schema

Get the full schema for a collection including type definitions.

**Response:**

```json
{
  "ok": true,
  "schema": {
    "name": "entities",
    "types": {
      "company": {
        "name": "company",
        "fields": [
          {"name": "name", "field_type": "String", "searchable": true, "optional": false},
          {"name": "employees", "field_type": "Number", "searchable": false, "optional": true}
        ],
        "strict": false,
        "allow_extra_fields": true
      }
    },
    "auto_extract_edges": true
  }
}
```

### PUT /collections/:name/schema

Update a collection's schema.

**Request:**

```json
{
  "name": "entities",
  "types": {
    "company": {
      "name": "company",
      "fields": [
        {"name": "name", "field_type": "String", "searchable": true},
        {"name": "status", "field_type": "String", "searchable": true}
      ],
      "strict": true,
      "allow_extra_fields": true
    }
  }
}
```

**Response:**

```json
{
  "ok": true
}
```

### POST /collections/:name/validate

Validate a document against the collection's schema.

**Request:**

```json
{
  "id": "company:test",
  "_type": "company",
  "name": "Test Corp"
}
```

**Response:**

```json
{
  "ok": true,
  "valid": true,
  "doc_type": "company",
  "errors": []
}
```

If validation fails:

```json
{
  "ok": true,
  "valid": false,
  "doc_type": "company",
  "errors": [
    {"field": "name", "message": "Missing required field", "expected": "String", "actual": null}
  ]
}
```

### GET /collections/:name/types

Get document count by type.

**Response:**

```json
{
  "ok": true,
  "types": {
    "company": 150,
    "domain": 89,
    "_untyped": 12
  }
}
```

### POST /collections/:name/analyze-types

Analyze documents to suggest type definitions.

**Query Parameters:**

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `sample_size` | number | 100 | Documents to analyze |

**Response:**

```json
{
  "ok": true,
  "types": [
    {
      "name": "company",
      "fields": [
        {"name": "name", "field_type": "String", "searchable": true, "optional": false},
        {"name": "employees", "field_type": "Number", "searchable": false, "optional": true}
      ],
      "strict": false,
      "allow_extra_fields": true,
      "description": "Auto-generated from document analysis"
    }
  ],
  "sample_size": 100
}
```

### POST /collections/:name/reindex

Rebuild the full-text search index for a collection.

Call this after changing which fields are marked as `searchable` in the schema.

**Response:**

```json
{
  "ok": true,
  "reindexed": 1234,
  "message": "Reindexed 1234 documents"
}
```

**Schema-Aware Indexing:**

By default, BraneDB indexes all text fields. After defining a schema with `searchable` flags, only those fields are indexed:

```bash
# 1. Update schema to mark specific fields as searchable
curl -X PUT http://localhost:8108/collections/entities/schema \
  -H "Content-Type: application/json" \
  -d '{
    "name": "entities",
    "types": {
      "company": {
        "fields": [
          {"name": "name", "field_type": "String", "searchable": true},
          {"name": "internal_id", "field_type": "String", "searchable": false}
        ]
      }
    }
  }'

# 2. Rebuild index to apply changes
curl -X POST http://localhost:8108/collections/entities/reindex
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

Bulk import documents with optimized transaction batching.

**Request:**

```json
{
  "documents": [
    {"id": "company:1", "name": "Acme Oy", "type": "company"},
    {"id": "company:2", "name": "Globex Corp", "type": "company"},
    {"id": "domain:1", "name": "acme.fi", "type": "domain"}
  ],
  "action": "upsert",
  "batch_size": 1000
}
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `documents` | array | required | Array of documents with `id` field |
| `action` | string | `"upsert"` | `"upsert"` (insert or update) or `"insert"` (fail on duplicates) |
| `batch_size` | number | 1000 | Documents per transaction batch |

**Response:**

```json
{
  "ok": true,
  "imported": 3,
  "failed": 0,
  "import_time_ms": 15,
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

## Semantic Search (Vector Embeddings)

BraneDB supports semantic similarity search using vector embeddings. You can either:
1. **Bring Your Own Embeddings (BYOE)** - Generate embeddings externally and store the vectors
2. **Server-side generation** - Send text and let BraneDB embed it using the configured
   embedding provider (local Ollama/llama.cpp or any OpenAI-compatible API — see
   [Providers](/concepts/providers))

### PUT /collections/:collection/embeddings/:id

Store an embedding for an entity. You can provide either a pre-computed embedding vector or text to be embedded.

**Option 1: BYOE (Bring Your Own Embeddings)**

```json
{
  "embedding": [0.123, -0.456, 0.789, ...],
  "model_name": "text-embedding-3-small"
}
```

**Option 2: Server-side Embedding Generation**

Requires an embedding provider configured on the server (`BRANEDB_EMBED_BASE_URL`
/ `BRANEDB_EMBED_MODEL`, optionally `BRANEDB_EMBED_API_KEY`). See
[Providers](/concepts/providers).

```json
{
  "text": "Software company specializing in data analytics"
}
```

| Field | Type | Description |
|-------|------|-------------|
| `embedding` | number[] | Vector of floats (BYOE mode) |
| `text` | string | Text to embed (server-side generation mode) |
| `model_name` | string | Optional: model name for tracking (BYOE mode) |

**Response:**

```json
{
  "ok": true,
  "id": "company:1",
  "dimensions": 1536,
  "model": "text-embedding-3-small"
}
```

### GET /collections/:collection/embeddings/:id

Get the stored embedding for an entity.

**Response:**

```json
{
  "id": "company:1",
  "embedding": [0.123, -0.456, 0.789, ...],
  "dimensions": 1536,
  "model_name": "text-embedding-3-small"
}
```

### DELETE /collections/:collection/embeddings/:id

Delete an embedding for an entity.

**Response:**

```json
{
  "ok": true
}
```

### POST /collections/:collection/search/semantic

Search by vector similarity using cosine distance. Provide **either** a `query`
string (the server embeds it with the configured provider — recommended) **or** a
precomputed `embedding` vector (BYOE).

**Request (query text — server embeds it):**

```json
{
  "query": "fintech startup",
  "k": 10,
  "filter_by": "type:company"
}
```

**Request (BYOE — your own vector):**

```json
{
  "embedding": [0.123, -0.456, 0.789, ...],
  "k": 10
}
```

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `query` | string | — | Query text; embedded server-side (query-kind). Requires an [embedding provider](/concepts/providers). |
| `embedding` | number[] | — | Precomputed query vector (same dimensions as stored embeddings). |
| `k` | number | 10 | Number of results to return |
| `filter_by` | string | none | Filter expression (same syntax as FTS search) |

Exactly one of `query` or `embedding` is required.

**Response:**

```json
{
  "hits": [
    {
      "id": "company:acme",
      "score": 0.923,
      "document": {
        "name": "Acme Oy",
        "type": "company"
      }
    },
    {
      "id": "company:globex",
      "score": 0.847,
      "document": {
        "name": "Globex Corp",
        "type": "company"
      }
    }
  ],
  "search_time_ms": 5
}
```

**Notes:**

- The `score` field is cosine similarity (1.0 = identical, 0.0 = orthogonal)
- BraneDB uses HNSW (Hierarchical Navigable Small World) indexing for fast approximate nearest neighbor search
- All embeddings in a collection should have the same dimensions

### Example: Server-Side Embedding Generation (Recommended)

With an embedding provider configured ([Providers](/concepts/providers) — local
Ollama or a cloud API), you send **text** for both storing and searching; the
server embeds it with the same model, so the query shares the stored vectors'
space:

```bash
# Store embeddings by sending text — BraneDB generates them
curl -X PUT http://localhost:8108/collections/entities/embeddings/company:acme \
  -H "Content-Type: application/json" \
  -d '{"text": "Software company in Finland specializing in data analytics"}'

curl -X PUT http://localhost:8108/collections/entities/embeddings/company:startup \
  -H "Content-Type: application/json" \
  -d '{"text": "Finnish fintech startup building payment solutions"}'

# Search semantically by text — the server embeds the query (query-kind)
curl -X POST http://localhost:8108/collections/entities/search/semantic \
  -H "Content-Type: application/json" \
  -d '{"query": "fintech startup", "k": 5}'
```

### Example: BYOE (Bring Your Own Embeddings)

If you'd rather generate embeddings yourself (any provider — the example uses
OpenAI), store and search with raw vectors. Use the **same model** for stored
vectors and queries so they share a vector space.

```bash
# 1. Generate an embedding with your provider of choice
EMBEDDING=$(curl -s https://api.openai.com/v1/embeddings \
  -H "Authorization: Bearer $OPENAI_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"input": "software company in Finland", "model": "text-embedding-3-small"}' \
  | jq '.data[0].embedding')

# 2. Store the embedding in BraneDB
curl -X PUT http://localhost:8108/collections/entities/embeddings/company:acme \
  -H "Content-Type: application/json" \
  -d "{\"embedding\": $EMBEDDING, \"model_name\": \"text-embedding-3-small\"}"

# 3. Search with a query vector
QUERY_EMBEDDING=$(curl -s https://api.openai.com/v1/embeddings \
  -H "Authorization: Bearer $OPENAI_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"input": "fintech startup", "model": "text-embedding-3-small"}' \
  | jq '.data[0].embedding')

curl -X POST http://localhost:8108/collections/entities/search/semantic \
  -H "Content-Type: application/json" \
  -d "{\"embedding\": $QUERY_EMBEDDING, \"k\": 5}"
```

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

## Temporal (Snapshots & Versioning)

### POST /collections/:collection/temporal

Enable temporal features for a collection. Creates an initial snapshot.

**Response:**

```json
{
  "ok": true,
  "snapshot_id": "snap_abc123"
}
```

### DELETE /collections/:collection/temporal

Disable temporal features for a collection.

**Response:**

```json
{
  "ok": true
}
```

### GET /collections/:collection/temporal/status

Check if temporal features are enabled.

**Response:**

```json
{
  "enabled": true
}
```

### GET /collections/:collection/snapshots

List snapshots for a collection.

**Query Parameters:**

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `branch` | string | `"main"` | Branch name |
| `limit` | number | 100 | Max results |
| `offset` | number | 0 | Skip results |

**Response:**

```json
[
  {
    "id": "snap_xyz789",
    "name": "Q4 Update",
    "description": "End of quarter refresh",
    "parent_id": "snap_abc123",
    "created_at": "2024-12-15T10:30:00Z",
    "branch": "main"
  }
]
```

### POST /collections/:collection/snapshots

Commit a new snapshot of the current state.

**Request:**

```json
{
  "name": "Q4 Update",
  "description": "End of quarter data refresh",
  "metadata": {"source": "batch_job"},
  "effective_at": 1704067200
}
```

| Field | Type | Description |
|-------|------|-------------|
| `name` | string | Optional snapshot name |
| `description` | string | Optional description |
| `metadata` | object | Optional custom metadata |
| `effective_at` | integer | Optional Unix timestamp (seconds) for when the data was effective/valid. Useful for importing historical snapshots where the import time differs from when the data was originally valid. If not provided, only `created_at` (auto-set) is used. |

**Response:**

```json
{
  "ok": true,
  "snapshot_id": "snap_xyz789"
}
```

### GET /collections/:collection/snapshots/:snapshot_id

Get a specific snapshot by ID.

**Response:**

```json
{
  "id": "snap_xyz789",
  "name": "Q4 Update",
  "description": "End of quarter refresh",
  "parent_id": "snap_abc123",
  "created_at": 1702633800,
  "effective_at": 1704067200,
  "branch": "main"
}
```

| Field | Type | Description |
|-------|------|-------------|
| `created_at` | integer | Unix timestamp when the snapshot was saved (auto-set) |
| `effective_at` | integer | Optional Unix timestamp for when the data was valid (user-provided for historical imports) |

### GET /collections/:collection/snapshots/at-time

Get the snapshot that was active at a specific timestamp.

**Query Parameters:**

| Parameter | Type | Description |
|-----------|------|-------------|
| `timestamp` | string | ISO 8601 timestamp |

**Example:**

```
GET /collections/entities/snapshots/at-time?timestamp=2024-06-01T00:00:00Z
```

### GET /collections/:collection/snapshots/:snapshot_id/documents/:doc_id

Get a document at a specific snapshot point in time.

**Response:**

```json
{
  "id": "company:1",
  "data": {
    "name": "Acme Oy",
    "type": "company"
  }
}
```

Returns 404 if the document didn't exist at that snapshot.

### GET /collections/:collection/snapshots/:snapshot_id/documents

List all documents at a specific snapshot.

**Query Parameters:**

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `limit` | number | 100 | Max results |
| `offset` | number | 0 | Skip results |

### GET /collections/:collection/snapshots/:snapshot_id/search

Search documents at a specific snapshot.

**Query Parameters:**

Same as `/documents/search` endpoint.

### POST /collections/:collection/snapshots/:snapshot_id/graph/expand

Expand graph from seeds at a specific snapshot.

**Request:**

Same as `/graph/expand` endpoint.

---

## Timeline & Delta

### GET /collections/:collection/timeline/:doc_id

Get the complete change history for a document.

**Query Parameters:**

| Parameter | Type | Default | Description |
|-----------|------|---------|-------------|
| `include_data` | boolean | false | Include document data at each point |

**Response:**

```json
[
  {
    "snapshot_id": "snap_abc123",
    "operation": "created",
    "timestamp": "2024-01-15T10:30:00Z",
    "data": {"name": "Acme Oy", "type": "company"}
  },
  {
    "snapshot_id": "snap_xyz789",
    "operation": "modified",
    "timestamp": "2024-12-15T10:30:00Z",
    "data": {"name": "Acme Oy", "type": "company", "status": "active"}
  }
]
```

### GET /collections/:collection/delta/:from_snapshot/:to_snapshot

Get all changes between two snapshots.

**Response:**

```json
{
  "from_snapshot": "snap_abc123",
  "to_snapshot": "snap_xyz789",
  "summary": {
    "created": 10,
    "modified": 25,
    "deleted": 3,
    "renamed": 0
  },
  "changes": [
    {
      "id": "company:new",
      "operation": "created",
      "data": {"name": "New Corp"}
    },
    {
      "id": "company:1",
      "operation": "modified",
      "old_data": {"status": null},
      "new_data": {"status": "active"}
    },
    {
      "id": "company:old",
      "operation": "deleted"
    }
  ]
}
```

---

## Reports

Reports allow storing LLM-generated summaries for snapshots and deltas.

### POST /collections/:collection/snapshots/:snapshot_id/reports

Set a report for a snapshot.

**Request:**

```json
{
  "report_type": "summary",
  "content": {"summary": "Added 10 new companies, updated 25 records."}
}
```

### GET /collections/:collection/snapshots/:snapshot_id/reports

List all reports for a snapshot.

### GET /collections/:collection/snapshots/:snapshot_id/reports/:report_type

Get a specific report for a snapshot.

### POST /collections/:collection/delta/:from/:to/reports

Set a report for a delta.

**Request:**

```json
{
  "report_type": "changelog",
  "content": {"changes": "Major update: added active status field to all companies."}
}
```

### GET /collections/:collection/delta/:from/:to/reports/:report_type

Get a specific report for a delta.

### Generated reports

The endpoints above *store* reports you supply. BraneDB can also **generate**
them with the configured [generation provider](/concepts/providers) (local
Ollama/llama.cpp or any OpenAI-compatible API) and store the result. These power
the agent-memory "surface" (session and topic summaries) and require a generation
provider to be configured; otherwise they return an error.

#### POST /collections/:collection/delta/:from_snapshot/:to_snapshot/generate-report

Generate and store a **delta (session) report** — a prose summary of what was
created, modified, or removed between the two snapshots. Stored as the delta's
`summary` report.

**Response:**

```json
{
  "ok": true,
  "kind": "delta",
  "summary": "Two memories were added about project Atlas: a CSV import BOM bug and its utf-8-sig fix.",
  "from": "snap_a39…",
  "to": "snap_4c6…"
}
```

#### POST /collections/:collection/snapshots/:snapshot_id/generate-topic-report

Generate and store a **community (topic) report** — a consolidated summary of all
memories under a tag/topic (gathered via a 1-hop graph expansion from the tag
node). Stored as the snapshot report `topic:<topic>`.

**Request:**

```json
{ "topic": "auth" }
```

**Response:**

```json
{
  "ok": true,
  "kind": "community",
  "topic": "auth",
  "memory_count": 2,
  "summary": "Auth uses JWT tokens with a refresh endpoint at /api/refresh."
}
```

---

## Ghost Nodes

Ghost nodes are entities that were deleted but are still referenced by other nodes.

### GET /collections/:collection/ghosts

Get all ghost (deleted) nodes in a collection.

**Response:**

```json
[
  {
    "id": "company:deleted",
    "deleted_at": "snap_xyz789",
    "referencing_nodes": ["domain:1", "domain:2"]
  }
]
```

### POST /collections/:collection/graph/expand-with-history

Expand graph including deleted (ghost) nodes.

**Request:**

```json
{
  "seeds": ["company:1"],
  "depth": 2,
  "include_ghosts": true,
  "at_snapshot": "snap_abc123"
}
```

**Response:**

Same as `/graph/expand` but includes ghost nodes with `_is_ghost: true`.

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
