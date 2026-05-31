---
title: Agent Memory
description: Persistent, semantic, cross-session memory for AI agents via MCP
---

# Agent Memory

BraneDB ships an **MCP server** (`mcp/memory-server`) that turns the database
into persistent memory for AI agents. Any MCP-compatible host — Claude Desktop,
the Claude/OpenAI Agent SDKs — gains memory tools that survive across sessions.

It's a thin layer over the engine: the temporal graph *is* the memory model.

- **Snapshots are sessions.** A `checkpoint` commits a snapshot.
- **Deltas are "what changed."** The diff between two checkpoints.
- **Ghost nodes are retracted facts** — soft-deleted but still queryable.
- **Reports are the surface.** Generated summaries you read before drilling into
  the raw memories (the *bulk*) — "query the surface, access the bulk."

## Tools

| Tool | What it does |
|---|---|
| `remember(content, tags?)` | Store a distilled fact / decision / preference (embedded for semantic recall). |
| `recall(query, mode?, limit?, include_summaries?)` | Retrieve relevant memories. Leads with consolidated **topic summaries**, then the specific memories. `mode`: `semantic` (default) / `text` / `hybrid`. |
| `checkpoint(label?)` | Snapshot the session and consolidate: generate a session summary and refresh topic summaries for tags touched since the last checkpoint. |

## How recall works (surface → bulk)

`recall` defaults to **semantic** search (matches by meaning, not shared words),
falling back to full-text if no embedding model is configured. When topic
summaries exist for the matched memories' tags, recall leads with those — so the
agent reads the consolidated gist first and the raw memories second.

## Reports & consolidation

Reports are generated automatically at `checkpoint` (the single consolidation
event):

1. **Session summary** — a delta report between the previous and new snapshot.
2. **Topic summaries** — for every tag touched since the last checkpoint, the
   memories under it are re-consolidated. Tags are marked dirty on `remember`
   (cheap); only dirty topics regenerate, so writes stay instant.

Set `BRANEDB_AUTO_CHECKPOINT_EVERY=N` on the MCP server to auto-checkpoint after
every N `remember`s, so consolidation happens even without explicit checkpoints.

Reports require a [generation provider](/concepts/providers); without one,
`checkpoint` still works but skips the summaries.

## Setup

The MCP server talks to a running `branedb-server` over REST (so there's no
native build to fight). See [`mcp/memory-server`](https://github.com/branedb/branedb/tree/main/mcp/memory-server)
for full setup, including the Claude Desktop config.

```bash
# 1. Run the database server with embedding + generation configured
#    (see Providers — local Ollama recommended)
cargo run -p branedb-server -- ./memory.db 8108

# 2. Install and point the MCP server at it
cd mcp/memory-server && npm install
BRANEDB_URL=http://localhost:8108 node server.mjs
```

Then register it in your MCP host. For Claude Desktop
(`%APPDATA%\Claude\claude_desktop_config.json` on Windows):

```jsonc
{
  "mcpServers": {
    "branedb-memory": {
      "command": "node",
      "args": ["C:\\path\\to\\branedb\\mcp\\memory-server\\server.mjs"],
      "env": { "BRANEDB_URL": "http://localhost:8108" }
    }
  }
}
```

## Observability

The [admin visualizer](/getting-started/admin-ui) (`/admin/visualize/<collection>`)
renders memory as a graph: tag hubs connect related memories, the timeline shows
your checkpoints, the diff panel shows what changed, and the inspector shows the
generated session and topic summaries — so you can *see* what your agent knows
and how it evolved.
