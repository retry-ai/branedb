# BraneDB Client Integration Review

**Date:** 2026-01-04
**File:** `server/services/branedb.ts`
**Status:** ❌ **NOT COMPATIBLE** - Multiple critical API mismatches

---

## Executive Summary

The proposed TypeScript client has **fundamental incompatibilities** with the BraneDB REST API. Most endpoints use incorrect paths, HTTP methods, or request/response formats. The client would fail at runtime for the majority of operations.

---

## Critical Issues (Will Fail at Runtime)

### 1. Document Upsert - Wrong HTTP Method

| Client | Actual API |
|--------|------------|
| `PUT /collections/:collection/documents/:id` | `PATCH /collections/:collection/documents/:id` |

**Source:** `main.rs:88-91`
```rust
.route(
    "/collections/:collection/documents/:id",
    get(get_document)
        .delete(delete_document)
        .patch(update_document),  // <-- PATCH, not PUT
)
```

---

### 2. PageRank Endpoints - Wrong Path

| Client | Actual API |
|--------|------------|
| `POST /collections/:collection/pagerank` | `POST /collections/:collection/graph/pagerank` |
| `GET /collections/:collection/pagerank/top` | `GET /collections/:collection/graph/pagerank?limit=N` |
| `GET /collections/:collection/pagerank/:id` | No REST endpoint (Node.js binding only) |

**Source:** `main.rs:99-102`
```rust
.route(
    "/collections/:collection/graph/pagerank",
    post(compute_pagerank).get(get_top_pagerank),
)
```

---

### 3. Search Pagination - Wrong Parameter Names

| Client | Actual API |
|--------|------------|
| `limit`, `offset` | `per_page`, `page` |

**Source:** `main.rs:398-407`
```rust
struct SearchQuery {
    q: String,
    query_by: Option<String>,
    filter_by: Option<String>,
    sort_by: Option<String>,
    #[serde(rename = "per_page")]
    limit: Option<usize>,
    page: Option<usize>,
}
```

---

### 4. Delta Endpoint - Wrong Path Format

| Client | Actual API |
|--------|------------|
| `GET /collections/:collection/snapshots/delta?from=X&to=Y` | `GET /collections/:collection/delta/:from/:to` |

**Source:** `main.rs:150-153`
```rust
.route(
    "/collections/:collection/delta/:from_snapshot/:to_snapshot",
    get(get_delta),
)
```

---

### 5. Timeline Endpoint - Wrong Path

| Client | Actual API |
|--------|------------|
| `GET /collections/:collection/documents/:id/timeline` | `GET /collections/:collection/timeline/:doc_id` |

**Source:** `main.rs:162-165`
```rust
.route(
    "/collections/:collection/timeline/:doc_id",
    get(get_timeline),
)
```

---

### 6. Document at Snapshot - Wrong Path

| Client | Actual API |
|--------|------------|
| `GET /collections/:collection/documents/:id/at/:snapshotId` | `GET /collections/:collection/snapshots/:snapshot_id/documents/:doc_id` |

**Source:** `main.rs:130-133`
```rust
.route(
    "/collections/:collection/snapshots/:snapshot_id/documents/:doc_id",
    get(get_document_at),
)
```

---

### 7. Head Snapshot - No REST Endpoint

| Client | Actual API |
|--------|------------|
| `GET /collections/:collection/snapshots/head` | ❌ Does not exist |

The `getHeadSnapshot` functionality exists only in the Node.js binding (`lib.rs:594-600`), not as a REST endpoint. You must use `listSnapshots` and take the first result, or implement this server-side.

---

## Type Definition Mismatches

### Snapshot Interface

```typescript
// Client expects:
interface Snapshot {
  id: string
  name: string
  description?: string
  created_at: string      // ISO string
  document_count: number
}

// Actual API returns (temporal.rs:22-32):
struct Snapshot {
  id: String,
  parent_id: Option<String>,
  branch: String,
  created_at: i64,        // Unix timestamp (number)
  metadata: Option<Value>,
  is_materialized: bool,
}
```

---

### Delta Interface

```typescript
// Client expects:
interface Delta {
  changes: Array<{
    id: string
    change_type: 'created' | 'modified' | 'deleted'
    old_document?: any
    new_document?: any
  }>
}

// Actual API returns (temporal.rs:64-71, 94-101):
struct DeltaChange {
  doc_id: String,           // Not "id"
  operation: DeltaOperation, // Not "change_type"
  old_data: Option<Value>,  // Not "old_document"
  new_data: Option<Value>,  // Not "new_document"
  field_changes: Option<Value>,
}
```

---

### GraphResult Interface

```typescript
// Client expects:
interface GraphResult {
  nodes: Array<{ id: string; document: any; depth: number }>
  edges: Array<{ source: string; target: string; edge_type: string }>
}

// Actual API returns (graph.rs:15-25):
struct GraphNode {
  id: String,
  #[serde(rename = "type")]
  node_type: Option<String>,
  document: Option<Value>,
  _depth: Option<usize>,    // Underscore prefix, optional
  _is_hit: Option<bool>,
}
```

---

### Timeline Entry Interface

```typescript
// Client expects:
Array<{
  snapshot_id: string
  snapshot_name: string
  change_type: string
  document: any
}>

// Actual API returns (temporal.rs:112-119):
struct TimelineEntry {
  snapshot_id: String,
  timestamp: i64,           // Not snapshot_name
  state: String,            // Not change_type
  data: Option<Value>,      // Not document
  changes: Option<Value>,
}
```

---

## Bulk Import Issues

```typescript
// Client sends:
{
  documents,
  batch_size: 1000,
  continue_on_error: true,  // ❌ Not a valid parameter
  return_errors: true       // ❌ Not a valid parameter
}

// Server accepts (main.rs:338-348):
struct ImportBody {
  documents: Vec<CreateDocumentBody>,
  batch_size: Option<usize>,
  action: Option<String>,  // "insert" | "upsert"
}
```

The server hardcodes `continue_on_error: true` and `return_errors: true` internally.

---

## Logic Issues

### `upsertAudit` Creates New Records Each Time

```typescript
const id = `audit:${audit.domain.replace(/\./g, '-')}-${Date.now()}`
```

The `Date.now()` in the ID means every call creates a new document instead of upserting. For true upsert behavior, use:

```typescript
const id = `audit:${audit.domain.replace(/\./g, '-')}`
```

---

### Fragile Error Detection

```typescript
if (e.message.includes('404')) return null
```

This string matching is brittle. Better approach:

```typescript
if (!response.ok) {
  if (response.status === 404) return null;
  throw new Error(`BraneDB error ${response.status}: ${await response.text()}`);
}
```

---

## Missing API Features

The client doesn't implement these available endpoints:

| Feature | Endpoint |
|---------|----------|
| Search at snapshot | `GET /collections/:collection/snapshots/:id/search` |
| Expand at snapshot | `POST /collections/:collection/snapshots/:id/graph/expand` |
| Ghost nodes | `GET /collections/:collection/ghosts` |
| Expand with history | `POST /collections/:collection/graph/expand-with-history` |
| Snapshot reports | `POST/GET /collections/:collection/snapshots/:id/reports` |
| Delta reports | `POST/GET /collections/:collection/delta/:from/:to/reports` |
| Snapshot at time | `GET /collections/:collection/snapshots/at-time?timestamp=N` |

---

## Corrected Client Implementation

Here are the key fixes needed:

### 1. Upsert Method

```typescript
async upsert(id: string, document: Record<string, any>): Promise<void> {
  await this.request(`/collections/${this.collection}/documents/${encodeURIComponent(id)}`, {
    method: 'PATCH',  // Not PUT
    body: JSON.stringify({ id, ...document })
  })
}
```

### 2. Search Method

```typescript
async search(query: string, options: SearchOptions = {}): Promise<SearchResult> {
  const params = new URLSearchParams({ q: query })
  if (options.query_by) params.set('query_by', options.query_by)
  if (options.filter_by) params.set('filter_by', options.filter_by)
  if (options.sort_by) params.set('sort_by', options.sort_by)
  if (options.per_page) params.set('per_page', String(options.per_page))  // Not limit
  if (options.page) params.set('page', String(options.page))  // Not offset

  return this.request(`/collections/${this.collection}/documents/search?${params}`)
}
```

### 3. PageRank Methods

```typescript
async computePagerank(): Promise<{ ok: boolean }> {
  return this.request(`/collections/${this.collection}/graph/pagerank`, {
    method: 'POST'
  })
}

async topByPagerank(limit: number = 10): Promise<{ results: Array<{ id: string; rank: number }> }> {
  return this.request(`/collections/${this.collection}/graph/pagerank?limit=${limit}`)
}
```

### 4. Delta Method

```typescript
async getDelta(fromSnapshotId: string, toSnapshotId: string): Promise<Delta> {
  return this.request(`/collections/${this.collection}/delta/${fromSnapshotId}/${toSnapshotId}`)
}
```

### 5. Timeline Method

```typescript
async getTimeline(id: string, includeData: boolean = false): Promise<TimelineEntry[]> {
  return this.request(`/collections/${this.collection}/timeline/${encodeURIComponent(id)}?include_data=${includeData}`)
}
```

### 6. Document at Snapshot Method

```typescript
async getDocumentAt(id: string, snapshotId: string): Promise<any | null> {
  try {
    return await this.request(`/collections/${this.collection}/snapshots/${snapshotId}/documents/${encodeURIComponent(id)}`)
  } catch {
    return null
  }
}
```

### 7. Head Snapshot (Workaround)

```typescript
async getHeadSnapshot(): Promise<Snapshot | null> {
  const snapshots = await this.listSnapshots()
  return snapshots.length > 0 ? snapshots[0] : null
}
```

---

## Corrected Type Definitions

```typescript
interface Snapshot {
  id: string
  parent_id: string | null
  branch: string
  created_at: number  // Unix timestamp
  metadata: any | null
  is_materialized: boolean
}

interface Delta {
  from_snapshot: string
  to_snapshot: string
  summary: {
    created: number
    modified: number
    deleted: number
  }
  changes: Array<DeltaChange>
}

interface DeltaChange {
  doc_id: string
  operation: 'created' | 'modified' | 'deleted' | 'renamed'
  old_data?: any
  new_data?: any
  field_changes?: any
}

interface TimelineEntry {
  snapshot_id: string
  timestamp: number
  state: string
  data?: any
  changes?: any
}

interface GraphNode {
  id: string
  type?: string
  document?: any
  _depth?: number
  _is_hit?: boolean
}

interface SearchResult {
  found: number
  hits: Array<{
    id: string
    score: number
    document: any
    pagerank?: number
  }>
  page: number
  search_time_ms: number
}
```

---

## Recommendation

**Do not use this client as-is.** It requires significant rewrites to match the actual BraneDB API. Consider using the official Node.js bindings (`branedb` npm package) for direct integration, or rewrite the REST client to match the endpoints documented above.
