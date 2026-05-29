---
name: branedb-retrieval
description: >-
  Use BraneDB instead of raw grep/file-reading when a codebase (or other corpus)
  has been indexed into a BraneDB collection. Reach for it when you need to find
  callers/dependents of a symbol (blast radius), understand how something evolved
  over time, diff two points in history, recover context about a deleted/abandoned
  entity, or pull a prior summary instead of re-deriving it. Triggers: questions
  with "what calls / what depends on / what breaks if", "why does this exist",
  "what changed between", "what was this before", "when did X appear", or any task
  where you would otherwise re-read many files to rebuild understanding you (or a
  prior session) already had.
---

# BraneDB retrieval playbook

BraneDB is an embedded search engine with a native **graph** layer and a
**temporal** layer (snapshots, deltas, ghosts, reports). When a corpus is
indexed into a BraneDB collection, several things you normally approximate with
grep + file reads become single, structured, low-token queries — and a few
things grep **cannot do at all** become possible.

This skill is a decision procedure: it maps your default reflexes to the BraneDB
call you should make instead, and tells you when *not* to bother.

## When this skill applies

Only when there is a BraneDB collection available for the corpus you're working
in. Check for one before assuming:

- Node binding present: `require('branedb')` / a `*.db` BraneDB file in the repo.
- REST server reachable (default `http://localhost:8108`): `GET /health`, then
  `GET /collections` to see what's indexed.

If no collection exists, **stop — use your normal tools.** Do not invent data.

## The reflex → instead table

| Your reflex | Do this instead | Why it's better |
|---|---|---|
| `grep -r "funcName"` to find callers | `expand(collection, ["sym:funcName"], { depth: 1 })` | Real edges catch indirect/dynamic references grep misses; returns the dependency neighborhood, not raw line hits |
| Grep + open 8 files to judge "what breaks if I change this" | `expand_with_history(collection, ["sym:X"], { depth: 2, include_ghosts: true, include_deltas: true })` | One call returns the blast radius **plus** how those nodes changed and any deleted-but-related nodes. Grep cannot do this. |
| `git log -p -- path/file` then skim | `get_timeline(collection, "doc:id", true)` | Structured per-snapshot evolution of one entity; far fewer tokens than a raw patch stream |
| `git diff A B` then read the churn | `get_delta(collection, fromSnapshot, toSnapshot)` | Returns created/modified/deleted with field-level changes and a summary count — already triaged |
| Re-derive "why does this code exist / what was tried" | `get_snapshot_report(...)` / `get_delta_report(...)` | Pinned summaries (incl. prior LLM-written ones). Read the report **before** re-reading source. |
| "Did anything used to be here?" / fear of rebuilding an abandoned path | `get_related_ghosts(collection, ["doc:id"])` | Surfaces deleted entities still linked to your seeds — stops you re-implementing something that was removed on purpose |
| "How did this look back at release X?" | `search_at(collection, q, snapshotId)` / `expand_at(...)` | Point-in-time query of the full index, not a manual `git checkout` |
| Rank "what matters most here" by hand | `top_by_pagerank(collection, N)` | Graph importance ranking over the corpus |
| Keyword grep when you only know intent, not the term | `search_semantic(collection, embedding, N)` | Vector recall for "the thing that does X" when you don't know the identifier |

## Core query reference (Node binding)

```js
const { Brane } = require('branedb');
const db = new Brane('repo.db');          // or ':memory:'

// --- Find / search ---
db.search('code', 'parse config', {
  filter_by: 'type:function && lang:rust',  // Typesense-style filter grammar
  sort_by: '_rank:desc',                    // _score | _rank/_pagerank | <field>:asc|desc
  limit: 20,
});

// --- Blast radius (graph) ---
db.expand('code', ['fn:load_config'], { depth: 2, edge_types: ['calls','imports'], max_nodes: 200 });
db.get_edges('code', 'fn:load_config');

// --- The differentiator: blast radius + history + ghosts in ONE call ---
db.expand_with_history('code', ['fn:load_config'], {
  depth: 2,
  include_ghosts: true,    // deleted-but-related entities
  include_deltas: true,    // what changed across the range
  // snapshot_range: ['snap_v1','snap_v3'],
});

// --- Time ---
db.get_timeline('code', 'fn:load_config', /*include_data*/ true);
db.get_delta('code', 'snap_v2', 'snap_v3');
db.search_at('code', 'auth middleware', 'snap_v2', { limit: 10 });
db.expand_at('code', ['fn:login'], 'snap_v2', { depth: 1 });
db.get_snapshot_at_time('code', 1700000000);   // unix seconds → nearest snapshot

// --- Ghosts (deleted, still queryable for context) ---
db.get_ghost_nodes('code');
db.get_related_ghosts('code', ['fn:load_config']);

// --- Reports (read prior summaries before re-deriving) ---
db.get_snapshot_report('code', 'snap_v3', 'summary');
db.get_delta_report('code', 'snap_v2', 'snap_v3', 'summary');
db.list_snapshots('code');
```

## Core query reference (REST, default :8108)

```
POST /collections/:c/documents/search          { q, filter_by, sort_by, limit }
POST /collections/:c/graph/expand              { seeds, depth, edge_types, max_nodes }
POST /collections/:c/graph/expand-with-history { seeds, depth, include_ghosts, include_deltas }
GET  /collections/:c/timeline/:doc_id
GET  /collections/:c/delta/:from/:to
GET  /collections/:c/snapshots                 (list)  | POST to commit
GET  /collections/:c/snapshots/:id/search?q=...
POST /collections/:c/snapshots/:id/graph/expand
GET  /collections/:c/ghosts
GET  /collections/:c/snapshots/:id/reports/:type
GET  /collections/:c/delta/:from/:to/reports/:type
```

## Filter grammar (for `filter_by`)

Typesense-compatible: `field:value`, `field:!=value`, `field:>n` / `>=` / `<` / `<=`,
`field:[a,b,c]` (in-list), `field:[min..max]` (range), combined with `&&` and `||`.

## Guardrails — read these, they decide whether to trust a result

1. **Freshness first.** BraneDB reflects the last indexed/committed snapshot, not
   your uncommitted working tree. Before trusting a result for editing decisions,
   confirm the index is current (check the head snapshot's timestamp vs. recent
   commits). If the corpus has changed since indexing, treat BraneDB as a *lead*,
   not ground truth.
2. **On contradiction, grep wins.** If a BraneDB result conflicts with what the
   actual file says, the file is authoritative. Note the staleness and fall back —
   don't silently propagate stale graph data into an edit.
3. **Seeds must be real IDs.** Graph/timeline/ghost calls need exact document IDs
   (`type:name`, e.g. `fn:load_config`). If you don't know the ID, `search` first
   to resolve it, then expand.
4. **Don't fabricate.** If a collection, snapshot, or report doesn't exist, say so
   and use normal tools — never invent a timeline or a report.
5. **Prefer one rich call over many.** `expand_with_history` often replaces a
   grep + several `git` invocations + multiple file reads. Reach for the
   consolidated call before fanning out.

## Typical task flows

**"What breaks if I change `load_config`'s signature?"**
→ `search` to confirm the ID → `expand_with_history(['fn:load_config'], {depth:2, include_ghosts:true})`
→ read the returned neighborhood + deltas instead of grepping for callers.

**"Why is this written this weird way?"**
→ `get_snapshot_report` / `get_delta_report` for the touching change first →
`get_timeline` for the entity → only then read source.

**"Reimplement feature X" (and you suspect it existed before)**
→ `get_related_ghosts` on the relevant module → if a ghost matches, recover its
`last_data` and understand *why* it was removed before rebuilding it.

**"How did the auth layer look at release v2?"**
→ `get_snapshot_at_time` or pick the snapshot from `list_snapshots` →
`search_at` / `expand_at` against that snapshot.
