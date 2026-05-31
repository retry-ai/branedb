# BraneDB Memory — MCP server (prototype)

Exposes BraneDB as **agent memory** over the Model Context Protocol, so any
MCP-compatible host (Claude Desktop, the Claude Agent SDK, and increasingly
Copilot / Agent 365) gets persistent, cross-session memory tools.

This is the v1 "prove the loop" surface. It's backed by a running
`branedb-server` over REST (so there's no native build to fight on Windows).

## Tools

| Tool | What it does |
|---|---|
| `remember(content, tags?)` | Store a distilled fact / decision / preference. |
| `recall(query, limit?)` | Retrieve relevant memories (full-text over content). |
| `checkpoint(label?)` | Commit a snapshot of the session (session = snapshot). |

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

## Known limitations (v1)

- **Recall is lexical, not semantic.** BraneDB's FTS treats the query as a
  literal phrase, so `recall` matches phrases/substrings present in the stored
  content — not concepts. ("flaky test" matches; "language preference" won't
  match a memory that says "prefers… lang".) The next iteration adds **semantic
  recall via embeddings** (BraneDB already supports bring-your-own-embeddings),
  plus generated **session/topic reports** as the cheap "surface" the agent
  reads before drilling into the raw "bulk" — the BraneDB memory model proper.
- One logical session per server process; `checkpoint` snapshots it. Automatic
  per-session consolidation reports are the next step.
