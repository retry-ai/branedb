# Demo: import a code repo and query it from Claude Desktop

This walks you, from a **fresh clone**, through:

1. building BraneDB (server + CLI),
2. importing a third-party TypeScript/JavaScript repo into a BraneDB collection
   (code graph + a snapshot per git commit),
3. wiring the **retrieval MCP server** into Claude Desktop so you can ask Claude
   about the codebase using BraneDB's graph + temporal tools.

Everything here runs **free and local** — no API keys required (semantic search
via a local model is an optional add-on at the end).

> Every command was validated against the steps below. Where a default is a
> common footgun (e.g. the git branch name), it's called out.

---

## 0. Prerequisites

- **Rust** (stable) — <https://rustup.rs>
- **Node.js 18+** (the importer and MCP servers use global `fetch`)
- **git**
- **Claude Desktop** — <https://claude.ai/download>

---

## 1. Clone and build

```bash
git clone https://github.com/retry-ai/branedb.git
cd branedb

# Build the server (daemon) and the CLI (query tool). First build is a few minutes.
cargo build --release -p branedb-server -p branedb-cli
```

This produces two binaries:

- `target/release/branedb` — the REST server
- `target/release/branedb-cli` — the command-line query tool

Install the importer's one dependency (the TypeScript compiler, used to parse
TS/JS into a graph):

```bash
npm install            # from the repo root; installs `typescript` (devDependency)
```

---

## 2. Start the server

The server owns a single-file database. Pick a path and a port:

```bash
./target/release/branedb ./demo.db 8108
```

Leave this running in its own terminal. It now serves:

- the REST API at `http://localhost:8108`
- the admin UI at `http://localhost:8108/admin` (only if you built the UI; optional)

By default it binds to `127.0.0.1` (localhost only, no token required) — fine for
a local demo.

---

## 3. Import a third-party repo

In a **second terminal**, point the importer at any public TS/JS repo. The
importer clones the repo, walks each commit, extracts a code graph
(files / functions / classes / imports / exports), and commits **one BraneDB
snapshot per git commit** so you get a temporal history.

```bash
cd branedb
BRANEDB_URL=http://localhost:8108 \
  node scripts/import-repo-code.cjs \
  --repo https://github.com/lukeed/clsx \
  --collection clsx \
  --branch master \
  --skip-embeddings --skip-llm
```

Notes / footguns:

- **`--branch`** defaults to `master`. Most modern repos use `main` — pass
  `--branch main` if the clone fails with "Remote branch master not found".
- **`--skip-embeddings --skip-llm`** keeps it free and offline (no
  `OPENAI_API_KEY` needed). Without these flags the importer expects
  `OPENAI_API_KEY` for semantic vectors + LLM commit summaries (see §6).
- **`--limit N`** processes only the most recent N commits (faster first run).
- **`--collection <name>`** is the name you'll point the MCP server at in §5.
- You can also import a **local** checkout instead of cloning:
  `--path /path/to/repo` (it must be a git repo; its `git log` becomes the
  snapshot history).

When it finishes you'll see a summary like `Commits processed: N`,
`Functions extracted: …`, and a `BraneDB collection: clsx` line.

---

## 4. Verify the import (optional)

While the server is running, query the file directly with the CLI (SQLite WAL
allows concurrent reads, so you don't need to stop the server):

```bash
DB=./demo.db
CLI=./target/release/branedb-cli

# what collections exist
$CLI --db $DB collections

# full-text search
$CLI --db $DB search clsx clsx --limit 5

# the snapshot timeline (one per commit, newest first)
$CLI --db $DB snapshots clsx

# graph neighborhood of a file (depth 1): its functions, imports, etc.
$CLI --db $DB expand clsx file:src/index.ts --depth 1 --pretty

# the CALL GRAPH around a function (what it calls + what calls it)
$CLI --db $DB expand clsx function:src/index.ts:<fn> --depth 2 --edge-type calls

# what changed between two commits (use ids from `snapshots`)
$CLI --db $DB delta clsx <older-snap-id> <newer-snap-id>
```

The importer extracts **`calls` edges** between functions (resolved within each
file, across the repo by unique name, and `this.method()` within a class). That
makes "what calls this / what breaks if I change it" a real graph query — the
`blast_radius` MCP tool below builds on it. Cross-file calls are resolved against
every file seen up to that commit; a call into a file that has not been indexed
yet (e.g. an unusual partial import) is simply omitted rather than guessed.

(Node ids follow `type:path:name`, e.g. `file:src/index.ts`,
`function:src/index.ts:compute`. Use `search` or `expand` output to discover the
exact ids in your repo.)

Equivalently over REST:

```bash
curl "http://localhost:8108/collections/clsx/documents/search?q=function&filter_by=type:function"
```

---

## 5. Wire it into Claude Desktop

The **retrieval MCP server** (`mcp/retrieval-server`) exposes BraneDB's queries
to Claude as tools: `find`, `get`, `expand`, `blast_radius`, `timeline`,
`delta`, `snapshots`, `ghosts`, `pagerank`.

First install its dependencies:

```bash
cd mcp/retrieval-server
npm install
cd ../..
```

Then edit Claude Desktop's config file:

- **macOS:** `~/Library/Application Support/Claude/claude_desktop_config.json`
- **Windows:** `%APPDATA%\Claude\claude_desktop_config.json`

Add the server (use **absolute paths**, and set `BRANEDB_COLLECTION` to the
collection you imported):

```jsonc
{
  "mcpServers": {
    "branedb-retrieval": {
      "command": "node",
      "args": ["/ABSOLUTE/PATH/TO/branedb/mcp/retrieval-server/server.mjs"],
      "env": {
        "BRANEDB_URL": "http://localhost:8108",
        "BRANEDB_COLLECTION": "clsx"
      }
    }
  }
}
```

**Make sure `branedb ./demo.db 8108` from §2 is still running** (the MCP server
talks to it over REST), then fully **quit and reopen Claude Desktop**. You should
see the `branedb-retrieval` tools available (hammer/tools icon).

### Try it

Ask Claude things like:

- *"Use branedb to find functions related to clsx and show me the graph
  neighborhood of the main entry file."*
- *"What calls `function:src/index.ts:clsx`? Use the call graph."*
- *"What's the blast radius if I change the main export?"* (uses `blast_radius`
  over the `calls` edges + temporal history)
- *"What changed between the last two snapshots, and what's the risk of those
  changes?"* (uses `detect_changes` — affected symbols + dependents + risk level)
- *"Show me the timeline of `function:src/index.ts:clsx`."*

Each tool accepts an optional `collection` argument, so if you import several
repos you can ask Claude to query a specific one without restarting anything.

---

## 6. Optional: enable semantic search (still local & free)

To match code by *meaning* (the `find` tool's relevance, and the `semantic_query`
path), configure an embedding model **on the server** before importing. The
easiest local option is [Ollama](https://ollama.com):

```bash
ollama pull nomic-embed-text

# restart the server with embedding env vars pointing at Ollama
BRANEDB_EMBED_BASE_URL=http://localhost:11434/v1 \
BRANEDB_EMBED_MODEL=nomic-embed-text \
  ./target/release/branedb ./demo.db 8108
```

Then re-run the importer **without** `--skip-embeddings` (it will embed each
entity via the server). All embeddings in a collection must share one model/
dimension — if you switch models, re-import into a fresh collection.

LLM commit/topic summaries work the same way via `BRANEDB_GEN_BASE_URL` /
`BRANEDB_GEN_MODEL` (e.g. an Ollama chat model) — drop `--skip-llm` to generate
them.

---

## Troubleshooting

| Symptom | Fix |
|---|---|
| `Remote branch master not found` | Pass `--branch main` (or the repo's actual default). |
| `OPENAI_API_KEY environment variable required` | Add `--skip-embeddings --skip-llm`, or set the key / Ollama env (see §6). |
| Claude shows no branedb tools | Use **absolute** paths in the config, ensure `npm install` ran in `mcp/retrieval-server`, and fully restart Claude Desktop. |
| Tools error with connection refused | The `branedb` server from §2 isn't running, or `BRANEDB_URL` / port don't match. |
| `find` returns nothing | Check `BRANEDB_COLLECTION` matches your `--collection` name; confirm with `branedb-cli --db ./demo.db collections`. |
| `cannot find module 'typescript'` | Run `npm install` in the repo root before importing. |

---

## What's happening under the hood

- **Importer** (`scripts/import-repo-code.cjs`) parses TS/JS with the TypeScript
  compiler API and writes documents + edges (`contains`, `imports`, `exports`,
  `defined_in`, and resolved `calls`) to BraneDB over REST; each git commit is
  committed as a temporal **snapshot**.
- **Server** (`branedb`) is the engine: full-text + graph + temporal, over a
  single SQLite file.
- **Retrieval MCP** (`mcp/retrieval-server`) is a thin MCP front-end that turns
  BraneDB's REST queries into agent tools — including the temporal ones
  (`blast_radius`, `timeline`, `delta`, `ghosts`) that plain code search can't do.
