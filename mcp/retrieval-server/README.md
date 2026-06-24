# BraneDB Retrieval — MCP server

Exposes BraneDB's **temporal + graph** queries over the Model Context Protocol,
so an agent can reach them as tools instead of rebuilding understanding with
grep + file reads. It is the code-retrieval counterpart to the
[`memory-server`](../memory-server/) (which exposes cross-session *memory*).

Backed by a running `branedb-server` over REST — it surfaces the queries that
are otherwise REST-only.

## Tools

| Tool | What it does | Replaces |
|---|---|---|
| `find(query, …)` | Full-text (BM25) search in a collection | `grep` for a known keyword |
| `get(id)` | Fetch one document | opening a file to read one symbol |
| `expand(seeds, …)` | Graph neighborhood, current state | `grep -r "funcName"` for callers |
| `blast_radius(seeds, …)` | Neighborhood **+ how nodes changed + ghosts**, one call | grep + open N files + `git log` to judge "what breaks if I change this" |
| `timeline(doc_id, …)` | Per-snapshot evolution of one entity | `git log -p -- path` then skim |
| `delta(from, to)` | Diff two snapshots (created/modified/deleted) | `git diff A B` then read churn |
| `snapshots(…)` | List snapshots (newest first) | — |
| `ghosts(related?)` | Deleted-but-queryable nodes | "did anything used to be here?" |
| `pagerank(limit?)` | Top entities by graph importance | ranking "what matters" by hand |
| `detect_changes(…)` | Changed symbols + blast radius + risk | "what breaks if I ship this?" |

`detect_changes` takes its change set from (in priority order) explicit
`symbols`, else `files` (their contained symbols), else the `delta` between two
snapshots (`from`/`to`, default: the two most recent). It returns the transitive
**dependents** over `calls`/`imports`/`extends`/`implements`/`has_method` edges
and a `risk` level scaled by how many entities are affected (deletions bump it).

The differentiator vs. plain code-intelligence tools is `blast_radius` /
`timeline` / `delta` / `ghosts` — the time axis grep and git cannot give you.

## Prerequisites

1. **Node 18+** (uses global `fetch`).
2. **A running `branedb-server`** with a collection indexed (and temporal enabled
   for the history tools):
   ```bash
   cargo run -p branedb-server -- ./repo.db 8108
   ```
3. Install deps:
   ```bash
   cd mcp/retrieval-server
   npm install
   ```

## Configure (Claude Desktop / Agent SDK)

```jsonc
{
  "mcpServers": {
    "branedb-retrieval": {
      "command": "node",
      "args": ["/path/to/branedb/mcp/retrieval-server/server.mjs"],
      "env": {
        "BRANEDB_URL": "http://localhost:8108",
        "BRANEDB_COLLECTION": "code"
      }
    }
  }
}
```

Every tool also accepts an optional `collection` argument to override the
`BRANEDB_COLLECTION` default per call (handy when several repos are indexed).

## Configuration

| Env var | Default | Purpose |
|---|---|---|
| `BRANEDB_URL` | `http://localhost:8108` | BraneDB REST base URL |
| `BRANEDB_COLLECTION` | `code` | Default collection to query |

## Note on freshness

BraneDB reflects the last indexed/committed snapshot, not your uncommitted
working tree. Treat results as a strong *lead*; if the corpus changed since
indexing, re-index before trusting a result for an editing decision. (Same
guardrail as the `branedb-retrieval` skill.)
