# Memo: Ideas to adopt from `codebase-memory-mcp` — near-term roadmap

**Date:** 2026-06-24
**Subject:** Evaluation of [`DeusData/codebase-memory-mcp`](https://github.com/DeusData/codebase-memory-mcp) and a grounded roadmap of what to steal.
**Method:** Deep extraction of the external project's mechanisms, matched line-by-line against the current BraneDB tree. Risk-rated; high-risk items explicitly rejected.

---

## 1. Strategic read

`codebase-memory-mcp` is a single-purpose **code-structure intelligence engine** (C, single static binary). It is *not* a competitor to BraneDB's agent-memory layer — that overlap is just the word "memory." The real head-to-head is **their tool vs. our `branedb-retrieval` use case**, and there they are ahead today for one structural reason: **they actually parse code into a graph, and we do not.**

Two foundational gaps in our tree set the agenda — everything else is downstream of these:

1. **No code indexer exists.** Our "auto-extracted edges" are purely JSON-array-field → edge (`crates/core/src/document.rs:275-300`); no tree-sitter, no AST, no call graph. The retrieval skill assumes a populated code graph that nothing in-repo produces.
2. **Our best queries aren't on MCP.** `expand_with_history`, `timeline`, `delta`, `ghosts`, `search_at` exist as REST endpoints (`crates/server/src/main.rs`) but the only MCP server we ship is the 3-tool memory one (`mcp/memory-server/server.mjs`). Agents can't reach our differentiators.

Our defensible edge remains the **temporal layer** (snapshots/deltas/ghosts/reports) — which they have *nothing* comparable to. The plan below closes the two gaps while leaning into that edge, and copies their packaging/adoption playbook where it's cheap.

---

## 1a. Architecture decisions (2026-06-24)

Agreed after review:

- **Phase 0 → BraneDB core.** It exposes/fixes what already exists.
- **Phase 2 → BraneDB core**, *except* the two code-index-specific items, which move to the external tool: the **PreToolUse Grep/Glob hook (2.3)** and **`detect_changes` (1.4)** are meaningless without a code index, and the **`mcp install`** agent-config (2.2) ships the *code* server from the tool while the *memory* MCP half stays in core.
- **Phase 1 → external tool that depends on BraneDB**, never the reverse. It is built **purely as a consumer of the public API** (bulk upsert documents + edges, commit snapshots) — which doubles as a forcing function proving the API is sufficient.
- **Boundary form:** a **new non-core workspace crate** (e.g. `crates/index/` or a sibling) with a **path dependency** on `branedb-core`, decoupled by discipline (no access to core internals), extractable to its own repo later. No `cargo publish` prerequisite to start.

| Lives in **`branedb` core** | Lives in the **external indexer tool** (path-dep on core) |
|---|---|
| 0.1 fix release · 0.2 `branedb` CLI · 0.3 temporal+graph MCP server | tree-sitter parsing (1.1–1.3) |
| 0.4 publish memory MCP · 0.5 checksums+SLSA | `detect_changes` MCP tool (1.4) |
| 2.1 `*.db.zst` export/import + `merge=ours` | PreToolUse Grep/Glob hook (2.3) |
| 2.4 one-line installer · 2.5 Homebrew + crates.io | `mcp install` for the *code* server (memory-MCP half stays core) |

---

## 1b. Implementation status

**Phase 0 — implemented (2026-06-24).**

- **0.1 / 0.2 — `crates/cli/` (`branedb-cli`).** A scriptable query CLI over `branedb-core` (in-process), mirroring the temporal/graph queries: `collections`, `search`, `get`, `expand`, `history` (expand-with-history), `timeline`, `delta`, `snapshots`, `ghosts`, `pagerank`. Emits JSON on stdout. Creating the crate also unblocks the release job that built the previously-nonexistent `branedb-cli`. Bin is named `branedb-cli` (not `branedb`) to avoid a workspace collision with the server bin; `release.yml` rename steps updated to match. Verified end-to-end against a seeded temporal DB.
- **0.3 — `mcp/retrieval-server/` (`branedb-retrieval-mcp`).** New MCP server exposing the temporal/graph queries over REST as agent tools: `find`, `get`, `expand`, `blast_radius`, `timeline`, `delta`, `snapshots`, `ghosts`, `pagerank`. Verified over stdio with an MCP client.
- **0.4 — memory MCP publishable.** Dropped `private:true`, added `license`, `files`, `publishConfig.access=public`.
- **0.5 — release hardening.** `release.yml` now adds SLSA build-provenance attestations for the server + CLI binaries, npm `--provenance` on publishes, and a `checksums` job that attaches `checksums.txt` to the release.

> **Known pre-existing CI drift (not introduced here):** under the current Rust 1.94 toolchain, `cargo fmt --all --check` and `cargo clippy --workspace -- -D warnings` fail on **`branedb-core`** (e.g. `unnecessary_to_owned` in `hnsw.rs`, formatting in `collection.rs`). The new crate is fmt-/clippy-clean; the core drift should be fixed in a separate, focused change so it doesn't muddy this diff.

Phases 1–2 remain as below.

---

## 2. ADOPT NOW — near-term roadmap

Ordered by leverage-to-effort. Each item maps to a concrete file/area and a confirmed gap.

### Phase 0 — Unblock & expose (days, no new subsystems)

| # | Idea (theirs) | Our action | Maps to | Risk |
|---|---|---|---|---|
| 0.1 | — | **Fix the broken release.** `release.yml` builds `-p branedb-cli`, but no such crate exists — the release job fails. Either create `crates/cli/` or delete the job. | `.github/workflows/release.yml:84-135` | low |
| 0.2 | CLI mirrors every MCP tool (one dispatch table, two front-ends) | **Build `crates/cli/`** as the real query CLI (`branedb query/expand/timeline/delta …`). Doubles as the missing crate from 0.1 and the host for a future `install` subcommand. | new crate; today only `branedb <db> <port>` server exists | low |
| 0.3 | 14 MCP tools incl. graph/trace | **Expose our temporal+graph queries over MCP.** New `mcp/retrieval-server` (or extend memory-server) wrapping `expand`, `expand_with_history`, `timeline`, `delta`, `ghosts`, `search_at`, `top_by_pagerank`. These REST endpoints already exist — this is glue, and it's the single biggest "make the differentiator reachable" win. | `crates/server/src/main.rs` (REST done) → new `.mjs` | low |
| 0.4 | Publish to every channel | **Publish what's already built.** Un-private `mcp/memory-server` and publish to npm as `branedb-memory-mcp` so adoption is `npx branedb-memory-mcp`, not `git clone`. Node binding already publishes fine. | `mcp/memory-server/package.json` (`private:true`) | low |
| 0.5 | SHA-256 verify-before-extract; SLSA L3 | **Add checksums + SLSA provenance to releases** (GitHub-native, free). `checksums.txt` + `actions/attest-build-provenance`. Skip cosign/VirusTotal/CodeQL-gating for now (heavier, lower ROI). | `.github/workflows/release.yml` (no checksums/signing today) | low |

### Phase 1 — Code indexer MVP (the core gap)

| # | Idea (theirs) | Our action | Risk |
|---|---|---|---|
| 1.1 | Multi-pass index: structure → definitions → calls | **Build a structural indexer** as a new crate/tool that parses a repo and emits BraneDB documents+edges into a collection. Start with passes 1–2 (file/folder/module tree + defs) then imports; defer call-graph resolution. | med |
| 1.2 | tree-sitter, 158 grammars vendored | **Use the Rust `tree-sitter` crates for ~5 languages** (Rust, TS/JS, Python, Go) — not 158. Grammar-per-language is additive later. | low–med |
| 1.3 | Node/edge taxonomy (Project/Package/File/Class/Function; DEFINES/IMPORTS/CALLS/IMPLEMENTS) | **Adopt their taxonomy as our code-collection schema** — it's a proven reference design; reuse it verbatim as our `type:`/edge_type conventions. | low |
| 1.4 | `detect_changes`: git diff → affected symbols + blast radius | This is **native to us once 1.1 lands** — it's `get_delta` + `expand_with_history` over indexed snapshots. Wire it as an MCP tool. Plays directly to the temporal edge. | low |

> **The payoff:** with 1.1–1.3 plus Phase 0.3, BraneDB offers *everything their tool does on current state* **plus** point-in-time, blast-radius-with-history, and ghosts. That's the superset position.

### Phase 2 — Collaboration & adoption polish

| # | Idea (theirs) | Our action | Maps to | Risk |
|---|---|---|---|---|
| 2.1 | Team-shared `graph.db.zst` artifact; import-then-incremental bootstrap; `merge=ours` gitattributes | **Export a collection to a compressed file teammates commit.** Maps cleanly onto our snapshots: `branedb export --zst`, and on open, import-then-incrementally-index the local diff. Add the `.gitattributes merge=ours` trick so the binary never conflicts. High collaboration value, low risk. | new CLI verb; SQLite + temporal already there | low–med |
| 2.2 | `install` subcommand auto-configures agents (idempotent upsert, not clobber) | **`branedb mcp install`** that upserts MCP entries for a *small* set — Claude Code/Desktop, Codex, VS Code/Cursor. Reject the full 11-agent matrix (maintenance burden across JSON/TOML/JSONC dialects). | new CLI verb | med |
| 2.3 | Non-blocking PreToolUse hook augments Grep/Glob with indexed symbols | **Ship a PreToolUse hook** that queries the code collection and injects `additionalContext`. Copy their discipline exactly: **Grep/Glob only (never Read), exit-0 on every failure path, hard ~300 ms deadline.** Depends on Phase 1 existing. | low (pattern) / depends on 1.x |
| 2.4 | One-line installer (bootstrap script fetches+verifies binary) | **`install.sh`** that downloads the right platform binary from Releases, verifies the checksum (from 0.5) **before** extract, drops into `~/.local/bin`. | low |
| 2.5 | Homebrew / crates.io presence | **Homebrew tap + `cargo publish` for `branedb-core`.** Both are low-risk boilerplate once 0.5 produces signed artifacts. Skip Scoop/Winget/AUR/PyPI for now. | low |

### Phase 3 — Downstream analysis (after call-graph lands)

- **Dead-code detection** (functions with zero in-edges, minus entry points) — low risk, falls out of having `CALLS` edges.
- **Benchmark harness** — adopt their evaluation *methodology* (standardized question-set per language, PASS/PARTIAL/FAIL grading, retry budget) to validate our retrieval and produce honest token-savings numbers. Low risk, good for credibility.
- **Louvain community clustering** / **IaC-as-nodes** (Dockerfiles, k8s, Kustomize) — nice-to-have, defer.
- **`degraded` status on index flush** (persisted-node-count < ratio × committed) — cheap safety gate worth copying into our import/snapshot path.

---

## 3. REJECTED — too risky / poor ROI

| Idea | Why rejected |
|---|---|
| **"Hybrid LSP" per-language type resolver** (hand-written type inference for generics/inheritance/stdlib) | Their own highest-risk component; reimplementing type systems is a permanent maintenance sink. Structural defs+imports+heuristic calls get us most of the value. Textual/heuristic call resolution only. |
| **Hand-rolled Cypher engine** (lexer→parser→planner→executor) | High effort for capability we largely already cover via `expand`/`traverse`/path-patterns + the Typesense-style `filter_by` grammar. Don't build a query language. |
| **Bundled static token-embedding blob** (`.incbin`'d int8 40K×768 table + "simulated attention") | Note: their "Nomic embeddings" are a precomputed token lookup, *not* model inference — quality is bounded and the 11-signal blend does the real work. Our OpenAI-compatible HTTP embeddings (`crates/server/src/embeddings`) already cover local-and-free via Ollama. A bundled offline fallback is a *maybe-later*, not now. |
| **Full 11-agent auto-config matrix** | Maintenance burden across config dialects. Adopt the pattern for 3–4 agents only (2.2). |
| **VirusTotal / CodeQL release-gating / cosign keyless** | Heavier supply-chain layers; checksums + SLSA provenance (0.5) deliver most of the trust at a fraction of the upkeep. |
| **3D graph viz binary variant** | We have a Vue admin UI already; a graph view can live there later. Not near-term. |
| **158 vendored grammars / single-static-binary zero-dep C ethos** | We're Rust+SQLite+napi by design; chase ~5 grammars, not 158, and lean on our existing multi-artifact distribution. |

---

## 4. Honesty notes on their claims (so we don't over-anchor)

- "Bundled Nomic embeddings" = a one-time precomputed token table, not live inference.
- "Hybrid LSP" = a C reimplementation "inspired by" language servers, not real LSP.
- "120× fewer tokens" compares against deliberately naive file-by-file grep — a best-case marketing number (same value prop as our retrieval skill, just quantified).
- arXiv ID / dates are future-dated; benchmarks are self-reported, single-machine.

The packaging, install UX, team-artifact, and CLI/MCP-symmetry ideas are real and worth copying. The headline ML claims are softer than they read — our temporal layer is a more durable differentiator than chasing their embedding trick.

---

## 5. The one-sentence version

Ship a **structural code indexer (tree-sitter, ~5 langs)** feeding our graph, **expose the temporal/graph queries over MCP and a CLI**, and **copy their adoption playbook** (npx/one-line install, checksums+SLSA, team-committable `*.db.zst`, a 3-agent `mcp install`, a non-blocking Grep/Glob hook) — while **skipping** the type-resolver, the Cypher engine, and the embedding blob.
