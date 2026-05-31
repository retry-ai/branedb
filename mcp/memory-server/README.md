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
| `recall(query, limit?, mode?)` | Retrieve relevant memories. `mode`: `semantic` (default, by meaning), `text` (keyword), or `hybrid`. |
| `checkpoint(label?)` | Commit a snapshot of the session (session = snapshot). |

## Semantic recall (local, free)

`recall` defaults to **semantic** search — it matches memories by *meaning*, not
just shared words. Embeddings are generated **locally** via
[Transformers.js](https://github.com/huggingface/transformers.js) (ONNX, CPU):
no API key, no separate service. The default model
(`Xenova/bge-small-en-v1.5`, 384-dim) is **downloaded once on first use**
(~130 MB) then cached and run fully offline.

- `remember` embeds each memory and stores the vector in BraneDB (BYOE).
- `recall` embeds the query and vector-searches; `mode: "text"` forces keyword
  search, `mode: "hybrid"` merges both.
- **Graceful fallback:** if the model can't load (e.g. offline on the very first
  run), memories are still stored and `recall` falls back to full-text — semantic
  activates once the model is available.

Swap the model with `BRANEDB_EMBED_MODEL` (bring-your-own). **Caveat:** all
memories in a collection must share embedding dimension, so switching to a
different-dim model (e.g. `EmbeddingGemma`, 768) means re-embedding existing
memories. `bge-small-en-v1.5` and `all-MiniLM-L6-v2` are both 384-dim and
interchangeable.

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

| Env var | Default | Purpose |
|---|---|---|
| `BRANEDB_URL` | `http://localhost:8108` | BraneDB REST base URL |
| `BRANEDB_MEMORY_COLLECTION` | `memory` | Collection used for memories |
| `BRANEDB_EMBED_MODEL` | `Xenova/bge-small-en-v1.5` | Local embedding model (Transformers.js) |
| `BRANEDB_EMBED_QUERY_PREFIX` | bge retrieval instruction | Prepended to queries; set `""` to disable |

## Status / next steps

- **Semantic recall is in** (local embeddings, default `bge-small-en-v1.5`).
  Memories are matched by meaning; `mode: "text"`/`"hybrid"` are available.
- **First-run download:** the embedding model is fetched from the HF hub the
  first time you `remember`/`recall` (~130 MB), then cached and run offline. If
  you're offline on that first run, recall degrades to full-text until the model
  is available.
- **Next:** generated **session/topic reports** as the cheap "surface" the agent
  reads before drilling into the raw "bulk" — the consolidation layer (the diffs
  between `checkpoint`s are the input), with bring-your-own-model so it can run
  on a small local model too.
- One logical session per server process; `checkpoint` snapshots it.
