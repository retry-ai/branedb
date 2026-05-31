---
title: Admin UI
description: The web admin UI and graph visualizer
---

# Admin UI

BraneDB ships a web **admin UI** — a Vue 3 single-page app served by the
`branedb-server` at `/admin`. It covers collections, documents, scoped API
tokens, and the **temporal graph visualizer** (search, snapshots, diffs, and
generated reports).

The UI is a static SPA that talks to the same REST API documented in the
[REST API reference](/api/rest); it ships in the `ui/` package and is served
from `ui/dist`.

## Build & run

The SPA is built once into static assets, then served by the server:

```bash
# 1. Build the admin UI (Vue + Vite) — produces ui/dist
cd ui
npm install
npm run build
cd ..

# 2. Run the server (serves the REST API + the admin UI)
cargo run -p branedb-server -- ./data.db 8108
```

Open **http://localhost:8108/admin**.

If the SPA hasn't been built, the server still runs and the `/admin/api/*` data
endpoints work — only the UI files are unavailable. The server prints which
state it's in on startup.

### Configuration

| Variable | Default | Purpose |
|---|---|---|
| `BRANEDB_ADMIN_UI` | `true` | Set `false`/`0` to disable the admin UI entirely |
| `BRANEDB_UI_DIR` | `ui/dist` | Path to the built SPA assets |
| `BRANEDB_ADMIN_TOKEN` | — | If set, the admin UI/API require this bearer token |

## Pages

- **Dashboard** — instance overview: collection, document, and temporal counts.
- **Collections** — create/delete collections (with an optional schema-field
  editor); open a collection to browse/search documents, add/edit/delete
  documents, and **bulk import** JSON.
- **Graph Visualizer** — `/admin/visualizer.html` (or `/admin/visualize/<collection>`).
  See below.
- **API Tokens** — create and revoke scoped, read-only API tokens.

## Graph visualizer

The visualizer renders a collection's temporal graph and is the main way to
*see* what's stored — especially for [agent memory](/concepts/agent-memory):

- **Snapshots** are shown as a timeline you can step through; the diff panel
  shows what changed between them, with the generated **session summary** on top.
- **Search** is semantic by default (when [embeddings](/concepts/providers) are
  configured), falling back to full-text — results are ranked and scored, and a
  min-similarity slider trims the low-relevance tail.
- **Tag/topic nodes** cluster related documents; selecting one shows its
  consolidated **topic report**.
- **Show All Snapshots** renders all documents without relationship expansion (a
  performance guardrail); search to expand relationships into clusters.

## Development

For UI development with hot reload, run the Vite dev server against a running
`branedb-server` (it proxies API calls to `:8108`):

```bash
cd ui
npm run dev
```
