# BraneDB Memory — MCP server (prototype)

Exposes BraneDB as **agent memory** over the Model Context Protocol, so any
MCP-compatible host (Claude Desktop, the Claude Agent SDK, and increasingly
Copilot / Agent 365) gets persistent, cross-session memory tools.

This is the v1 "prove the loop" surface. It's backed by a running
`branedb-server` over REST (so there's no native build to fight on Windows).

## Tools

| Tool | What it does |
|---|---|
| `remember(content, tags?)` | Store a distilled fact / decision / preference (and embed it). |
| `recall(query, limit?, mode?, include_summaries?)` | Retrieve relevant memories. Leads with consolidated **topic summaries** (the "surface") for the matched memories' tags, then the specific memories. `mode`: `semantic` (default), `text`, or `hybrid`. `include_summaries` (default true) toggles the surface. |
| `checkpoint(label?)` | Commit a session snapshot **and** generate a summary of what changed since the previous checkpoint (when a generation model is configured). |

## Reports (the recallable "surface")

Reports are generated automatically at **`checkpoint`**, which is the single
consolidation event:

1. **Session summary** — a delta report between the previous and new snapshot
   (what was learned / revised / removed).
2. **Topic summaries** — for every tag *touched since the last checkpoint*, the
   memories under that tag are re-consolidated into a topic report. Tags are
   marked "dirty" on `remember` (cheap, no generation); only dirty topics
   regenerate at checkpoint, so writing stays instant and a topic touched many
   times is summarized once.

Both are produced by the server's **generation** service — OpenAI-compatible, so
local Ollama/llama.cpp by default or a cloud model, configured on the server
(`BRANEDB_GEN_BASE_URL`, `BRANEDB_GEN_MODEL`, `BRANEDB_GEN_API_KEY`). If no
generation model is configured, `checkpoint` still works; it just skips the
summaries.

### Automatic consolidation without explicit checkpoints

Set `BRANEDB_AUTO_CHECKPOINT_EVERY=N` (in this MCP server's env) to auto-fire a
checkpoint after every N `remember`s. This guarantees sessions and topics
consolidate even if the agent never calls `checkpoint`. Default `0` (disabled).

## Semantic recall

`recall` defaults to **semantic** search — it matches memories by *meaning*, not
just shared words. **Embedding is done by `branedb-server`, not this MCP** — the
server owns a single OpenAI-compatible embedding service, so a memory and a query
are always embedded with the exact same model (no cross-implementation drift),
and both this MCP and the admin UI get identical results.

- `remember` stores the memory and asks the server to embed it (`{text}`).
- `recall` sends the query text; the server embeds it (query-kind) and
  vector-searches. `mode: "text"` forces keyword search, `mode: "hybrid"` merges.
- **Graceful fallback:** if the server has no embedding service configured/
  reachable, memories are still stored and `recall` falls back to full-text.

Configure embeddings **on the server** (see the server's embedding env vars):
free + local by default via Ollama/llama.cpp (`BRANEDB_EMBED_BASE_URL=
http://localhost:11434/v1`, `BRANEDB_EMBED_MODEL=bge-small`), or a cloud provider
by setting an API key. **Caveat:** all memories in a collection must share
embedding dimension — switching to a different-dim model means re-embedding.

## Prerequisites

1. **Node 18+** (uses global `fetch`).
2. **A running `branedb-server`** for the MCP server to talk to:
   ```bash
   # from the repo root
   cargo run -p branedb-server -- ./memory.db 8108
   # (or use the built binary: ./target/debug/branedb ./memory.db 8108)
   ```
3. Install deps:
   ```bash
   cd mcp/memory-server
   npm install
   ```

## Configure Claude Desktop

Edit Claude Desktop's config file and add the server:

- **Windows:** `%APPDATA%\Claude\claude_desktop_config.json`
- **macOS:** `~/Library/Application Support/Claude/claude_desktop_config.json`

```jsonc
{
  "mcpServers": {
    "branedb-memory": {
      "command": "node",
      "args": ["C:\\path\\to\\branedb\\mcp\\memory-server\\server.mjs"],
      "env": {
        "BRANEDB_URL": "http://localhost:8108",
        "BRANEDB_MEMORY_COLLECTION": "memory"
      }
    }
  }
}
```

Restart Claude Desktop. Make sure `branedb-server` is running first. Then in a
chat you can ask it to *"remember that I prefer Rust"* and later *"recall my
language preference"* — it will call the tools.

## Use from the Claude Agent SDK

Register it like any MCP server in your agent config (point `command`/`args` at
`server.mjs`, set `BRANEDB_URL` in `env`). The same three tools become available
to the agent. (MS Agent 365: if your setup supports MCP servers, point it at the
same `node server.mjs` command and env.)

## Smoke test (no MCP host needed)

With `branedb-server` running on `:8108`:

```bash
cd mcp/memory-server
node test-client.mjs
```

It drives `remember` / `recall` / `checkpoint` through an MCP client and prints
the results.

## Configuration

This MCP server has no embedding config of its own — embeddings are configured
on `branedb-server`.

| Env var | Default | Purpose |
|---|---|---|
| `BRANEDB_URL` | `http://localhost:8108` | BraneDB REST base URL |
| `BRANEDB_MEMORY_COLLECTION` | `memory` | Collection used for memories |

Embedding configuration lives on the **server** (`BRANEDB_EMBED_BASE_URL`,
`BRANEDB_EMBED_MODEL`, `BRANEDB_EMBED_API_KEY`, …) — see the server docs.

## Status / next steps

- **Semantic recall is in.** Memories match by meaning; `mode: "text"`/`"hybrid"`
  available. The server does the embedding (OpenAI-compatible: local Ollama/
  llama.cpp by default, or a cloud provider), so this MCP and the admin UI share
  one vector space.
- **No embedding service configured?** Memories still store; recall falls back to
  full-text until embeddings are enabled (then run a re-embed/backfill).
- **Next:** generated **session/topic reports** as the cheap "surface" the agent
  reads before drilling into the raw "bulk" — the consolidation layer (the diffs
  between `checkpoint`s are the input), reusing the same provider abstraction so
  reports can run on a small local model too.
- One logical session per server process; `checkpoint` snapshots it.
