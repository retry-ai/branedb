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

// One logical session per server process. checkpoint() snapshots this session.
const SESSION = "s-" + new Date().toISOString().replace(/[:.]/g, "-");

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
      return ok(`Remembered (${id})${note}.`);
    } catch (e) {
      return fail(`Could not store memory: ${e.message}`);
    }
  }
);

server.tool(
  "recall",
  "Retrieve memories relevant to a query. Defaults to semantic search (matches by " +
    "meaning, not just shared words). Use this to surface what you've previously " +
    "learned before answering or acting.",
  {
    query: z.string().describe("What to recall, e.g. 'what language does the user like'."),
    limit: z.number().int().min(1).max(50).optional().describe("Max memories to return (default 8)."),
    mode: z
      .enum(["semantic", "text", "hybrid"])
      .optional()
      .describe("semantic (default, by meaning), text (full-text/keyword), or hybrid (both)."),
  },
  async ({ query, limit, mode }) => {
    try {
      const n = limit || 8;
      const how = mode || "semantic";

      if (how === "text") {
        return ok(formatHits(query, await withReady(() => textSearch(query, n))));
      }

      if (how === "hybrid") {
        let semantic = [];
        try {
          semantic = await withReady(() => semanticSearch(query, n));
        } catch (e) {
          log(`hybrid: semantic leg failed, using text only: ${e.message}`);
        }
        const text = await withReady(() => textSearch(query, n));
        const seen = new Set(semantic.map((h) => h.id));
        const merged = [...semantic, ...text.filter((h) => !seen.has(h.id))].slice(0, n);
        return ok(formatHits(query, merged));
      }

      // semantic (default), with graceful fallback to full-text if the local
      // embedding model is unavailable.
      try {
        return ok(formatHits(query, await withReady(() => semanticSearch(query, n))));
      } catch (e) {
        log(`semantic recall unavailable, falling back to full-text: ${e.message}`);
        const hits = await withReady(() => textSearch(query, n));
        const text = formatHits(query, hits);
        return ok(`(semantic model unavailable — used full-text)\n${text}`);
      }
    } catch (e) {
      return fail(`Could not recall memories: ${e.message}`);
    }
  }
);

server.tool(
  "checkpoint",
  "Commit a snapshot of memory for the current session. Use at the end of a session " +
    "(or a meaningful milestone). This also generates a short summary of what changed " +
    "since the previous checkpoint (when a generation model is configured), which " +
    "becomes part of the recallable 'surface'.",
  {
    label: z.string().optional().describe("Optional human label for the checkpoint."),
  },
  async ({ label }) => {
    try {
      const name = label || `${SESSION}`;

      // Find the current HEAD (becomes the "from" of the session delta) before
      // committing the new snapshot.
      let prevId = null;
      try {
        const snaps = await withReady(() => api(`/collections/${COLLECTION}/snapshots`));
        if (Array.isArray(snaps) && snaps.length) {
          // Snapshots are returned newest-first or oldest-first depending on store;
          // pick the most recent by created_at.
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

      // Auto-generate the session (delta) report from prev -> new. Best-effort:
      // if no generation model is configured, the checkpoint still succeeds.
      let summaryNote = "";
      if (prevId && newId) {
        try {
          const rep = await api(
            `/collections/${COLLECTION}/delta/${prevId}/${newId}/generate-report`,
            { method: "POST" }
          );
          if (rep && rep.summary) summaryNote = `\nSession summary: ${rep.summary}`;
        } catch (e) {
          log(`session report generation skipped: ${e.message}`);
        }
      }

      return ok(`Checkpoint committed: ${newId || "(ok)"} ("${name}").${summaryNote}`);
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
