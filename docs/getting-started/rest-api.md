---
title: REST API Quick Start
description: Run BraneDB as an HTTP server
---

# REST API Quick Start

BraneDB includes a standalone HTTP server for REST API access.

## Installation

### Download Binary

Download from [GitHub Releases](https://github.com/branedb/branedb/releases):

```bash
# macOS / Linux
curl -L https://github.com/branedb/branedb/releases/latest/download/branedb-$(uname -s)-$(uname -m).tar.gz | tar xz
sudo mv branedb /usr/local/bin/

# Or with Homebrew (macOS/Linux)
brew install branedb/tap/branedb
```

### Build from Source

```bash
cargo install branedb-server
```

## Start the Server

```bash
# With file database
branedb ./data.db 8108

# In-memory (for testing)
branedb :memory: 8108
```

Output:
```
Opening database: ./data.db
BraneDB server listening on http://0.0.0.0:8108
```

## API Endpoints

### Health Check

```bash
curl http://localhost:8108/health
```

```json
{"ok": true, "version": "0.1.0"}
```

### Collections

#### Create Collection

```bash
curl -X POST http://localhost:8108/collections \
  -H "Content-Type: application/json" \
  -d '{"name": "entities", "fields": []}'
```

#### List Collections

```bash
curl http://localhost:8108/collections
```

#### Get Collection

```bash
curl http://localhost:8108/collections/entities
```

#### Delete Collection

```bash
curl -X DELETE http://localhost:8108/collections/entities
```

### Documents

#### Create Document

```bash
curl -X POST http://localhost:8108/collections/entities/documents \
  -H "Content-Type: application/json" \
  -d '{
    "id": "company:1",
    "name": "Acme Oy",
    "type": "company",
    "owns": ["domain:1"]
  }'
```

#### Get Document

```bash
curl http://localhost:8108/collections/entities/documents/company:1
```

#### Update Document

```bash
curl -X PATCH http://localhost:8108/collections/entities/documents/company:1 \
  -H "Content-Type: application/json" \
  -d '{"name": "Acme Oy", "status": "active"}'
```

#### Delete Document

```bash
curl -X DELETE http://localhost:8108/collections/entities/documents/company:1
```

#### Bulk Import

```bash
# Default: upsert (insert or update)
curl -X POST http://localhost:8108/collections/entities/documents/import \
  -H "Content-Type: application/json" \
  -d '{
    "documents": [
      {"id": "company:1", "name": "Acme Oy", "type": "company"},
      {"id": "company:2", "name": "Globex Corp", "type": "company"},
      {"id": "domain:1", "name": "acme.fi", "type": "domain"}
    ]
  }'

# Use action: "insert" to fail on duplicates
curl -X POST http://localhost:8108/collections/entities/documents/import \
  -H "Content-Type: application/json" \
  -d '{
    "documents": [...],
    "action": "insert",
    "batch_size": 1000
  }'
```

Response:
```json
{
  "ok": true,
  "imported": 3,
  "failed": 0,
  "import_time_ms": 15,
  "errors": []
}
```

### Search

#### Basic Search

```bash
curl "http://localhost:8108/collections/entities/documents/search?q=acme"
```

#### With Options

```bash
curl "http://localhost:8108/collections/entities/documents/search?\
q=company&\
filter_by=type:company%20%26%26%20status:active&\
sort_by=name:asc&\
per_page=10&\
page=1"
```

Response:
```json
{
  "found": 2,
  "hits": [
    {
      "id": "company:1",
      "score": 1.5,
      "document": {"name": "Acme Oy", "type": "company"}
    }
  ],
  "page": 1,
  "search_time_ms": 1
}
```

### Semantic Search

BraneDB supports vector similarity search. You generate embeddings externally (OpenAI, Voyage, etc.) and BraneDB handles storage and search.

#### Store Embedding

```bash
# First, generate an embedding using your preferred API
EMBEDDING=$(curl -s https://api.openai.com/v1/embeddings \
  -H "Authorization: Bearer $OPENAI_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"input": "Software development company", "model": "text-embedding-3-small"}' \
  | jq '.data[0].embedding')

# Store in BraneDB
curl -X PUT http://localhost:8108/collections/entities/embeddings/company:1 \
  -H "Content-Type: application/json" \
  -d "{\"embedding\": $EMBEDDING, \"model_name\": \"text-embedding-3-small\"}"
```

#### Semantic Search

```bash
# Generate query embedding
QUERY=$(curl -s https://api.openai.com/v1/embeddings \
  -H "Authorization: Bearer $OPENAI_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"input": "fintech startup", "model": "text-embedding-3-small"}' \
  | jq '.data[0].embedding')

# Search semantically
curl -X POST http://localhost:8108/collections/entities/search/semantic \
  -H "Content-Type: application/json" \
  -d "{\"embedding\": $QUERY, \"k\": 5, \"filter_by\": \"type:company\"}"
```

Response:
```json
{
  "hits": [
    {"id": "company:1", "score": 0.89, "document": {"name": "Acme Oy"}},
    {"id": "company:2", "score": 0.76, "document": {"name": "Globex Corp"}}
  ],
  "search_time_ms": 3
}
```

The `score` is cosine similarity (1.0 = identical, 0.0 = orthogonal). See [REST API Reference](/api/rest#semantic-search-vector-embeddings) for complete documentation.

### Graph

#### Expand

```bash
curl -X POST http://localhost:8108/collections/entities/graph/expand \
  -H "Content-Type: application/json" \
  -d '{
    "seeds": ["company:1"],
    "depth": 2,
    "edge_types": ["owns"],
    "max_nodes": 100
  }'
```

#### Traverse (Path Patterns)

```bash
curl -X POST http://localhost:8108/collections/entities/graph/traverse \
  -H "Content-Type: application/json" \
  -d '{
    "seeds": ["company:1"],
    "pattern": "-owns-> domain -has_dns-> dns[record_type:MX]",
    "max_results": 100
  }'
```

### PageRank

#### Compute

```bash
curl -X POST http://localhost:8108/collections/entities/graph/pagerank \
  -H "Content-Type: application/json" \
  -d '{"damping": 0.85, "iterations": 20}'
```

#### Get Top Ranked

```bash
curl "http://localhost:8108/collections/entities/graph/pagerank?limit=10"
```

### Facets

```bash
curl "http://localhost:8108/collections/entities/facets?\
fields=type,status&\
filter_by=type:company"
```

## Complete Example

```bash
# Start server
branedb :memory: 8108 &

# Create collection
curl -X POST http://localhost:8108/collections \
  -H "Content-Type: application/json" \
  -d '{"name": "entities", "fields": []}'

# Import data
curl -X POST http://localhost:8108/collections/entities/documents/import \
  -H "Content-Type: application/json" \
  -d '{
    "documents": [
      {"id": "company:acme", "name": "Acme Oy", "type": "company", "owns": ["domain:acme.fi"]},
      {"id": "domain:acme.fi", "name": "acme.fi", "type": "domain", "has_dns": ["dns:mail"]},
      {"id": "dns:mail", "name": "mail.acme.fi", "type": "dns", "record_type": "MX"}
    ]
  }'

# Search
curl "http://localhost:8108/collections/entities/documents/search?q=acme"

# Graph traversal
curl -X POST http://localhost:8108/collections/entities/graph/traverse \
  -H "Content-Type: application/json" \
  -d '{"seeds": ["company:acme"], "pattern": "-owns-> domain -has_dns-> dns"}'

# Compute PageRank
curl -X POST http://localhost:8108/collections/entities/graph/pagerank \
  -H "Content-Type: application/json" \
  -d '{}'

# Get rankings
curl "http://localhost:8108/collections/entities/graph/pagerank?limit=5"
```

## Temporal Features (Versioning)

BraneDB supports tracking changes over time:

```bash
# Enable temporal features for a collection
curl -X POST http://localhost:8108/collections/entities/temporal

# Commit a snapshot of the current state
curl -X POST http://localhost:8108/collections/entities/snapshots \
  -H "Content-Type: application/json" \
  -d '{"name": "Q4 Update", "description": "End of quarter refresh"}'

# List all snapshots
curl "http://localhost:8108/collections/entities/snapshots"

# Get document at a specific snapshot
curl "http://localhost:8108/collections/entities/snapshots/SNAPSHOT_ID/documents/company:1"

# Get changes between two snapshots
curl "http://localhost:8108/collections/entities/delta/SNAPSHOT_A/SNAPSHOT_B"

# Get change timeline for an entity
curl "http://localhost:8108/collections/entities/timeline/company:1?include_data=true"
```

## Docker (Coming Soon)

```bash
docker run -p 8108:8108 -v ./data:/data branedb/branedb /data/db.db
```

## Next Steps

- [REST API Reference](/api/rest) — Complete endpoint documentation
- [Filter Syntax](/reference/filter-syntax) — Filter grammar
- [Path Patterns](/concepts/path-patterns) — Traversal syntax
