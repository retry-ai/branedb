#!/usr/bin/env node
/**
 * BraneDB Memory — MCP server (prototype)
 *
 * Exposes BraneDB as agent memory over the Model Context Protocol, backed by a
 * running branedb-server (REST). This is the v1 "prove the loop" surface:
 *
 *   - remember(content, tags?)  -> store a memory
 *   - recall(query, limit?)     -> retrieve relevant memories (FTS over content)
 *   - checkpoint(label?)        -> commit a session snapshot (session = snapshot)
 *
 * The surface/bulk model (generated session + community reports as the cheap
 * "surface", raw memories as the "bulk") layers on top of this later — checkpoint
 * already plants the session-snapshot seed those reports are generated against.
 *
 * Transport: stdio. IMPORTANT: never write to stdout except MCP protocol frames;
 * all logging goes to stderr.
 *
 * Env:
 *   BRANEDB_URL                 BraneDB REST base URL (default http://localhost:8108)
 *   BRANEDB_MEMORY_COLLECTION   Collection name (default "memory")
 */

import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { z } from "zod";

const BRANEDB_URL = (process.env.BRANEDB_URL || "http://localhost:8108").replace(/\/$/, "");
const COLLECTION = process.env.BRANEDB_MEMORY_COLLECTION || "memory";

// Auto-checkpoint after this many remembers (0 disables). Ensures topics/sessions
// consolidate even if the agent never explicitly checkpoints.
const AUTO_CHECKPOINT_EVERY = parseInt(process.env.BRANEDB_AUTO_CHECKPOINT_EVERY || "0", 10) || 0;

// One logical session per server process. checkpoint() snapshots this session.
const SESSION = "s-" + new Date().toISOString().replace(/[:.]/g, "-");

// Consolidation state: topics (tags) touched since the last checkpoint, and the
// count of remembers since the last checkpoint (for auto-checkpoint).
const dirtyTopics = new Set();
let remembersSinceCheckpoint = 0;

function log(...args) {
  console.error("[branedb-memory]", ...args);
}

async function api(path, init) {
  const res = await fetch(`${BRANEDB_URL}${path}`, init);
  const text = await res.text();
  let body;
  try {
    body = text ? JSON.parse(text) : {};
  } catch {
    body = { raw: text };
  }
  if (!res.ok) {
    const msg = body?.message || body?.raw || res.statusText;
    const err = new Error(`BraneDB ${res.status}: ${msg}`);
    err.status = res.status;
    throw err;
  }
  return body;
}

// Create the memory collection (with a searchable `content` field) and enable
// temporal. Memoized, but can be forced to re-check (e.g. if the collection was
// deleted out from under a running server).
let readyPromise = null;
function ensureReady(force = false) {
  if (force) readyPromise = null;
  if (!readyPromise) {
    readyPromise = (async () => {
      try {
        await api(`/collections/${COLLECTION}`);
        log(`using existing collection "${COLLECTION}"`);
        return;
      } catch (e) {
        if (e.status !== 404) throw e;
      }
      log(`creating collection "${COLLECTION}"`);
      await api(`/collections`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          name: COLLECTION,
          types: {
            _default: {
              name: "_default",
              fields: [
                { name: "content", type: "string", searchable: true },
                { name: "tags", type: "array", facet: true },
                { name: "session", type: "string", sortable: true },
                { name: "created_at", type: "number", sortable: true },
              ],
            },
          },
          default_type: "_default",
        }),
      });
      // Enable temporal so checkpoints (session snapshots) work.
      await api(`/collections/${COLLECTION}/temporal`, { method: "POST" });
      log(`collection "${COLLECTION}" ready (temporal enabled)`);
    })().catch((e) => {
      readyPromise = null; // allow retry on next call
      throw e;
    });
  }
  return readyPromise;
}

// Run an operation against the collection. If it 404s because the collection
// was deleted/wiped while this server was running, recreate it and retry once —
// so the agent never needs to restart the MCP server after a wipe.
async function withReady(op) {
  await ensureReady();
  try {
    return await op();
  } catch (e) {
    if (e.status === 404) {
      log("collection not found — recreating and retrying");
      await ensureReady(true);
      return await op();
    }
    throw e;
  }
}

function ok(text) {
  return { content: [{ type: "text", text }] };
}
function fail(text) {
  return { content: [{ type: "text", text }], isError: true };
}

// --- recall backends -------------------------------------------------------

// Lexical full-text recall (shared tokens, BM25-ranked).
async function textSearch(query, n) {
  const res = await api(
    `/collections/${COLLECTION}/documents/search?q=${encodeURIComponent(query)}&per_page=${n}`
  );
  return res.hits || [];
}

// Semantic recall: the server embeds the query (query-kind) with the same model
// used to store memories, then vector-searches. Throws if no embedding service
// is configured, which the caller turns into a graceful full-text fallback.
async function semanticSearch(query, n) {
  const res = await api(`/collections/${COLLECTION}/search/semantic`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ query, k: n }),
  });
  return res.hits || [];
}

function formatHits(query, hits) {
  if (!hits.length) return `No memories found for "${query}".`;
  const lines = hits.map((h) => {
    const d = h.document || {};
    const tags = Array.isArray(d.tags) && d.tags.length ? ` [${d.tags.join(", ")}]` : "";
    return `- ${d.content ?? "(no content)"}${tags}`;
  });
  return `Recalled ${hits.length} memor${hits.length === 1 ? "y" : "ies"} for "${query}":\n${lines.join("\n")}`;
}

// --- surface (reports) ---------------------------------------------------

// Most recent snapshot id (where the freshest reports live), or null.
async function latestSnapshotId() {
  try {
    const snaps = await api(`/collections/${COLLECTION}/snapshots`);
    if (Array.isArray(snaps) && snaps.length) {
      return snaps.reduce((a, b) => ((b.created_at ?? 0) > (a.created_at ?? 0) ? b : a)).id;
    }
  } catch {
    /* none */
  }
  return null;
}

// Given the recall hits, fetch the topic reports for the tags they carry — the
// cheap "surface" the agent should read before drilling into raw memories.
// Returns an array of { topic, summary }.
async function surfaceForHits(hits) {
  const snap = await latestSnapshotId();
  if (!snap) return [];

  // Collect distinct tags across the hits, in order of first appearance.
  const tags = [];
  const seen = new Set();
  for (const h of hits) {
    for (const t of (h.document && h.document.tags) || []) {
      if (!seen.has(t)) {
        seen.add(t);
        tags.push(t);
      }
    }
  }
  if (tags.length === 0) return [];

  const reports = [];
  for (const topic of tags.slice(0, 4)) {
    // cap to avoid spamming
    try {
      const r = await api(
        `/collections/${COLLECTION}/snapshots/${snap}/reports/${encodeURIComponent("topic:" + topic)}`
      );
      const summary = r && r.content && r.content.summary;
      if (summary) reports.push({ topic, summary });
    } catch {
      /* no report for this topic yet */
    }
  }
  return reports;
}

// Compose the recall response: surface (topic summaries) first, then bulk
// (the ranked raw memories).
function formatRecall(query, hits, surface) {
  const bulk = formatHits(query, hits);
  if (!surface || surface.length === 0) return bulk;
  const surfaceText = surface.map((s) => `• ${s.topic}: ${s.summary}`).join("\n");
  return `Relevant topic summaries:\n${surfaceText}\n\n${bulk}`;
}

const server = new McpServer({ name: "branedb-memory", version: "0.1.0" });

server.tool(
  "remember",
  "Store a memory for later recall across sessions. Pass a single distilled fact, " +
    "decision, preference, or outcome as `content` (not raw transcript). Optional " +
    "`tags` help organize memories.",
  {
    content: z.string().describe("The memory to store: a concise fact, decision, or preference."),
    tags: z.array(z.string()).optional().describe("Optional tags, e.g. ['preference','auth']."),
  },
  async ({ content, tags }) => {
    try {
      const id = `mem:${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
      await withReady(() =>
        api(`/collections/${COLLECTION}/documents`, {
          method: "POST",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({
            id,
            content,
            tags: tags || [],
            session: SESSION,
            created_at: Math.floor(Date.now() / 1000),
          }),
        })
      );
      // Embed for semantic recall via the server's embedding service (same model
      // that recall uses, so vectors share one space). Best-effort: if no
      // embedding service is configured/reachable, the memory is still stored and
      // remains recallable via full-text until embeddings are backfilled.
      let note = "";
      try {
        await api(`/collections/${COLLECTION}/embeddings/${encodeURIComponent(id)}`, {
          method: "PUT",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({ text: content }),
        });
      } catch (e) {
        note = " (stored; embedding unavailable, semantic recall limited until embeddings are configured)";
        log(`embedding failed for ${id}: ${e.message}`);
      }

      // Mark touched topics dirty so the next checkpoint regenerates just those
      // topic reports (cheap: no generation here, only bookkeeping).
      for (const tag of tags || []) dirtyTopics.add(tag);
      remembersSinceCheckpoint++;

      // Optional auto-checkpoint so consolidation happens without the agent
      // having to call checkpoint explicitly.
      let autoNote = "";
      if (AUTO_CHECKPOINT_EVERY > 0 && remembersSinceCheckpoint >= AUTO_CHECKPOINT_EVERY) {
        try {
          const r = await doCheckpoint(`${SESSION}-auto`);
          autoNote = `\n(auto-checkpoint: ${r.snapshot || "ok"})`;
        } catch (e) {
          log(`auto-checkpoint failed: ${e.message}`);
        }
      }

      return ok(`Remembered (${id})${note}.${autoNote}`);
    } catch (e) {
      return fail(`Could not store memory: ${e.message}`);
    }
  }
);

server.tool(
  "recall",
  "Retrieve memories relevant to a query. Defaults to semantic search (matches by " +
    "meaning, not just shared words). Leads with consolidated topic summaries (the " +
    "'surface') when available, followed by the specific memories. Use this to surface " +
    "what you've previously learned before answering or acting.",
  {
    query: z.string().describe("What to recall, e.g. 'what language does the user like'."),
    limit: z.number().int().min(1).max(50).optional().describe("Max memories to return (default 8)."),
    mode: z
      .enum(["semantic", "text", "hybrid"])
      .optional()
      .describe("semantic (default, by meaning), text (full-text/keyword), or hybrid (both)."),
    include_summaries: z
      .boolean()
      .optional()
      .describe("Lead with consolidated topic summaries when available (default true)."),
  },
  async ({ query, limit, mode, include_summaries }) => {
    try {
      const n = limit || 8;
      const how = mode || "semantic";
      const wantSurface = include_summaries !== false;

      // Resolve the ranked memories (bulk) per the chosen mode.
      let hits;
      let prefix = "";
      if (how === "text") {
        hits = await withReady(() => textSearch(query, n));
      } else if (how === "hybrid") {
        let semantic = [];
        try {
          semantic = await withReady(() => semanticSearch(query, n));
        } catch (e) {
          log(`hybrid: semantic leg failed, using text only: ${e.message}`);
        }
        const text = await withReady(() => textSearch(query, n));
        const seen = new Set(semantic.map((h) => h.id));
        hits = [...semantic, ...text.filter((h) => !seen.has(h.id))].slice(0, n);
      } else {
        // semantic (default), graceful fallback to full-text.
        try {
          hits = await withReady(() => semanticSearch(query, n));
        } catch (e) {
          log(`semantic recall unavailable, falling back to full-text: ${e.message}`);
          hits = await withReady(() => textSearch(query, n));
          prefix = "(semantic model unavailable — used full-text)\n";
        }
      }

      // Lead with the surface (topic summaries) when available, then the bulk.
      const surface = wantSurface ? await surfaceForHits(hits).catch(() => []) : [];
      return ok(prefix + formatRecall(query, hits, surface));
    } catch (e) {
      return fail(`Could not recall memories: ${e.message}`);
    }
  }
);

// Consolidation event: snapshot the session, generate the session (delta)
// report since the previous snapshot, and regenerate the topic reports for any
// tags touched since the last checkpoint. Returns { snapshot, summary, topics }.
// Report generation is best-effort (skipped silently if no gen model).
async function doCheckpoint(name) {
  // Current HEAD = "from" of the session delta, captured before committing.
  let prevId = null;
  try {
    const snaps = await withReady(() => api(`/collections/${COLLECTION}/snapshots`));
    if (Array.isArray(snaps) && snaps.length) {
      prevId = snaps.reduce((a, b) => ((b.created_at ?? 0) > (a.created_at ?? 0) ? b : a)).id;
    }
  } catch {
    /* no prior snapshot */
  }

  const res = await withReady(() =>
    api(`/collections/${COLLECTION}/snapshots`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ name }),
    })
  );
  const newId = res.snapshot_id;

  // Session (delta) report: prev -> new.
  let summary = null;
  if (prevId && newId) {
    try {
      const rep = await api(
        `/collections/${COLLECTION}/delta/${prevId}/${newId}/generate-report`,
        { method: "POST" }
      );
      if (rep && rep.summary) summary = rep.summary;
    } catch (e) {
      log(`session report generation skipped: ${e.message}`);
    }
  }

  // Topic (community) reports: only for tags touched since the last checkpoint.
  const topics = [...dirtyTopics];
  if (newId) {
    for (const topic of topics) {
      try {
        await api(`/collections/${COLLECTION}/snapshots/${newId}/generate-topic-report`, {
          method: "POST",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({ topic }),
        });
      } catch (e) {
        log(`topic report '${topic}' skipped: ${e.message}`);
      }
    }
  }

  // Reset consolidation state.
  dirtyTopics.clear();
  remembersSinceCheckpoint = 0;

  return { snapshot: newId, summary, topics };
}

server.tool(
  "checkpoint",
  "Commit a snapshot of memory for the current session. Use at the end of a session " +
    "(or a meaningful milestone). When a generation model is configured this also " +
    "consolidates the recallable 'surface': a summary of what changed since the previous " +
    "checkpoint, plus refreshed topic summaries for any tags touched since then.",
  {
    label: z.string().optional().describe("Optional human label for the checkpoint."),
  },
  async ({ label }) => {
    try {
      const name = label || `${SESSION}`;
      const r = await doCheckpoint(name);
      let extra = "";
      if (r.summary) extra += `\nSession summary: ${r.summary}`;
      if (r.topics.length) extra += `\nConsolidated topics: ${r.topics.join(", ")}`;
      return ok(`Checkpoint committed: ${r.snapshot || "(ok)"} ("${name}").${extra}`);
    } catch (e) {
      return fail(`Could not checkpoint: ${e.message}`);
    }
  }
);

async function main() {
  log(`BraneDB=${BRANEDB_URL} collection=${COLLECTION} session=${SESSION}`);
  const transport = new StdioServerTransport();
  await server.connect(transport);
  log("MCP server ready on stdio");
}

main().catch((e) => {
  log("fatal:", e.message);
  process.exit(1);
});
