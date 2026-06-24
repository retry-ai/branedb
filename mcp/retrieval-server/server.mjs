#!/usr/bin/env node
/**
 * BraneDB Retrieval — MCP server
 *
 * Exposes BraneDB's temporal + graph queries over the Model Context Protocol so
 * an agent can reach them as tools instead of re-deriving understanding with
 * grep + file reads. Backed by a running branedb-server (REST), it surfaces the
 * queries that are otherwise REST-only:
 *
 *   - find(query, …)                 -> full-text search within a collection
 *   - get(id)                        -> fetch one document
 *   - expand(seeds, …)               -> graph neighborhood (current state)
 *   - blast_radius(seeds, …)         -> expand WITH history: neighborhood +
 *                                       how nodes changed + ghosts, in one call
 *   - timeline(doc_id, …)            -> per-snapshot evolution of one entity
 *   - delta(from, to)                -> diff between two snapshots
 *   - snapshots(…)                   -> list snapshots
 *   - ghosts(related?)               -> deleted-but-queryable nodes
 *   - pagerank(limit?)               -> top entities by graph importance
 *
 * These map onto the `branedb-retrieval` skill's "reflex -> instead" table.
 * The differentiator vs. plain code-intelligence tools is `blast_radius` /
 * `timeline` / `delta` / `ghosts`: the time axis grep and git cannot give you.
 *
 * Transport: stdio. IMPORTANT: never write to stdout except MCP protocol frames;
 * all logging goes to stderr.
 *
 * Env:
 *   BRANEDB_URL          BraneDB REST base URL (default http://localhost:8108)
 *   BRANEDB_COLLECTION   Default collection to query (default "code"). Every
 *                        tool also accepts an optional `collection` override.
 */

import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { z } from "zod";

const BRANEDB_URL = (process.env.BRANEDB_URL || "http://localhost:8108").replace(/\/$/, "");
const DEFAULT_COLLECTION = process.env.BRANEDB_COLLECTION || "code";

function log(...args) {
  console.error("[branedb-retrieval]", ...args);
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

function ok(value) {
  const text = typeof value === "string" ? value : JSON.stringify(value, null, 2);
  return { content: [{ type: "text", text }] };
}
function fail(text) {
  return { content: [{ type: "text", text }], isError: true };
}

/** Resolve the collection for a call: explicit arg wins, else the env default. */
function coll(collection) {
  return encodeURIComponent(collection || DEFAULT_COLLECTION);
}

/** Empty/absent array -> undefined, so "no edge types" means "all edge types". */
function optArr(a) {
  return a && a.length ? a : undefined;
}

const server = new McpServer({ name: "branedb-retrieval", version: "0.1.0" });

const collectionArg = z
  .string()
  .optional()
  .describe("Collection to query (defaults to BRANEDB_COLLECTION).");

server.tool(
  "find",
  "Full-text search within a collection (BM25). Use when you know roughly what " +
    "to look for by keyword. Returns ranked hits with their documents.",
  {
    query: z.string().describe("Search text, e.g. 'parse config'."),
    collection: collectionArg,
    filter_by: z
      .string()
      .optional()
      .describe("Typesense-style filter, e.g. 'type:function && lang:rust'."),
    sort_by: z.string().optional().describe("Sort spec, e.g. 'name:asc', '_score:desc', '_rank:desc'."),
    limit: z.number().int().min(1).max(100).optional().describe("Max hits (default 20)."),
  },
  async ({ query, collection, filter_by, sort_by, limit }) => {
    try {
      const params = new URLSearchParams({ q: query, per_page: String(limit || 20) });
      if (filter_by) params.set("filter_by", filter_by);
      if (sort_by) params.set("sort_by", sort_by);
      const res = await api(`/collections/${coll(collection)}/documents/search?${params}`);
      return ok(res);
    } catch (e) {
      return fail(`find failed: ${e.message}`);
    }
  }
);

server.tool(
  "get",
  "Fetch a single document by its id.",
  { id: z.string().describe("Document id, e.g. 'fn:load_config'."), collection: collectionArg },
  async ({ id, collection }) => {
    try {
      const res = await api(`/collections/${coll(collection)}/documents/${encodeURIComponent(id)}`);
      return ok(res);
    } catch (e) {
      return fail(`get failed: ${e.message}`);
    }
  }
);

server.tool(
  "expand",
  "Expand the graph neighborhood from one or more seed ids (current state). Use " +
    "instead of grepping for callers/dependents — real edges catch references " +
    "grep misses and return the dependency neighborhood, not raw line hits.",
  {
    seeds: z.array(z.string()).min(1).describe("Seed ids, e.g. ['fn:load_config']."),
    collection: collectionArg,
    depth: z.number().int().min(1).max(6).optional().describe("BFS depth (default 1)."),
    edge_types: z.array(z.string()).optional().describe("Restrict to these edge types."),
    max_nodes: z.number().int().min(1).optional().describe("Cap on nodes returned."),
  },
  async ({ seeds, collection, depth, edge_types, max_nodes }) => {
    try {
      const res = await api(`/collections/${coll(collection)}/graph/expand`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ seeds, depth: depth || 1, edge_types: optArr(edge_types), max_nodes }),
      });
      return ok(res);
    } catch (e) {
      return fail(`expand failed: ${e.message}`);
    }
  }
);

server.tool(
  "blast_radius",
  "Expand WITH temporal history: the dependency neighborhood PLUS how those " +
    "nodes changed across snapshots PLUS deleted-but-related (ghost) nodes — in " +
    "ONE call. This is the 'what breaks if I change this' query that grep and " +
    "git cannot answer.",
  {
    seeds: z.array(z.string()).min(1).describe("Seed ids to start from."),
    collection: collectionArg,
    depth: z.number().int().min(1).max(6).optional().describe("BFS depth (default 2)."),
    edge_types: z.array(z.string()).optional().describe("Restrict to these edge types."),
    max_nodes: z.number().int().min(1).optional().describe("Cap on nodes returned."),
    include_ghosts: z.boolean().optional().describe("Include deleted-but-related nodes (default true)."),
    include_deltas: z.boolean().optional().describe("Include per-snapshot change details (default true)."),
  },
  async ({ seeds, collection, depth, edge_types, max_nodes, include_ghosts, include_deltas }) => {
    try {
      const res = await api(`/collections/${coll(collection)}/graph/expand-with-history`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          seeds,
          depth: depth || 2,
          edge_types: optArr(edge_types),
          max_nodes,
          include_ghosts: include_ghosts ?? true,
          include_deltas: include_deltas ?? true,
        }),
      });
      return ok(res);
    } catch (e) {
      return fail(`blast_radius failed: ${e.message}`);
    }
  }
);

server.tool(
  "timeline",
  "Show the per-snapshot evolution of a single entity (created / modified / " +
    "deleted across snapshots). Use instead of skimming `git log -p` for one file.",
  {
    doc_id: z.string().describe("Document id whose history you want."),
    collection: collectionArg,
    include_data: z.boolean().optional().describe("Include full document data at each step (default false)."),
  },
  async ({ doc_id, collection, include_data }) => {
    try {
      const params = new URLSearchParams();
      if (include_data) params.set("include_data", "true");
      const qs = params.toString() ? `?${params}` : "";
      const res = await api(`/collections/${coll(collection)}/timeline/${encodeURIComponent(doc_id)}${qs}`);
      return ok(res);
    } catch (e) {
      return fail(`timeline failed: ${e.message}`);
    }
  }
);

server.tool(
  "delta",
  "Diff two snapshots: created / modified / deleted entities with a summary " +
    "count. Already triaged — cheaper than reading a raw `git diff`.",
  {
    from: z.string().describe("From-snapshot id."),
    to: z.string().describe("To-snapshot id."),
    collection: collectionArg,
  },
  async ({ from, to, collection }) => {
    try {
      const res = await api(
        `/collections/${coll(collection)}/delta/${encodeURIComponent(from)}/${encodeURIComponent(to)}`
      );
      return ok(res);
    } catch (e) {
      return fail(`delta failed: ${e.message}`);
    }
  }
);

server.tool(
  "snapshots",
  "List snapshots for a collection (newest first). Use to discover the snapshot " +
    "ids that `delta` / `timeline` reference.",
  {
    collection: collectionArg,
    limit: z.number().int().min(1).max(200).optional().describe("Max snapshots (default 20)."),
    offset: z.number().int().min(0).optional().describe("Pagination offset (default 0)."),
  },
  async ({ collection, limit, offset }) => {
    try {
      const params = new URLSearchParams({ limit: String(limit || 20), offset: String(offset || 0) });
      const res = await api(`/collections/${coll(collection)}/snapshots?${params}`);
      return ok(res);
    } catch (e) {
      return fail(`snapshots failed: ${e.message}`);
    }
  }
);

server.tool(
  "ghosts",
  "List ghost (deleted-but-queryable) nodes. Pass `related` seed ids to get only " +
    "ghosts that were linked to them — stops you re-implementing something that " +
    "was removed on purpose.",
  {
    collection: collectionArg,
    related: z.array(z.string()).optional().describe("Only ghosts linked to these seed ids."),
  },
  async ({ collection, related }) => {
    try {
      const params = new URLSearchParams();
      if (related && related.length) params.set("seeds", related.join(","));
      const qs = params.toString() ? `?${params}` : "";
      const res = await api(`/collections/${coll(collection)}/ghosts${qs}`);
      return ok(res);
    } catch (e) {
      return fail(`ghosts failed: ${e.message}`);
    }
  }
);

server.tool(
  "pagerank",
  "Top entities by PageRank (graph importance) — rank 'what matters most here' " +
    "without judging by hand. Requires PageRank to have been computed for the " +
    "collection.",
  {
    collection: collectionArg,
    limit: z.number().int().min(1).max(200).optional().describe("How many top entities (default 10)."),
  },
  async ({ collection, limit }) => {
    try {
      const params = new URLSearchParams({ limit: String(limit || 10) });
      const res = await api(`/collections/${coll(collection)}/graph/pagerank?${params}`);
      return ok(res);
    } catch (e) {
      return fail(`pagerank failed: ${e.message}`);
    }
  }
);

// Edge types along which a *source depends on its target*, so a dependent of a
// changed node is reachable by walking these edges backwards. Used by
// detect_changes to compute blast radius (who breaks if the target changes).
const DEPENDENCY_EDGE_TYPES = ["calls", "imports", "extends", "implements", "has_method"];

// Compute the transitive set of dependents of `changedIds` within an expand
// subgraph's edge list (edges point source -> target, "source depends on
// target"). Returns { dependents:Set, immediate:Map<id, count> }.
function computeDependents(changedIds, edges) {
  const dependentsOf = new Map(); // target -> [source, ...]
  for (const e of edges) {
    if (!dependentsOf.has(e.target)) dependentsOf.set(e.target, []);
    dependentsOf.get(e.target).push(e.source);
  }
  const changed = new Set(changedIds);
  const seen = new Set(changedIds);
  const dependents = new Set();
  const queue = [...changedIds];
  while (queue.length) {
    const t = queue.shift();
    for (const s of dependentsOf.get(t) || []) {
      if (!seen.has(s)) {
        seen.add(s);
        dependents.add(s);
        queue.push(s);
      }
    }
  }
  const immediate = new Map();
  for (const id of changedIds) {
    const direct = new Set((dependentsOf.get(id) || []).filter((s) => !changed.has(s)));
    immediate.set(id, direct.size);
  }
  return { dependents, immediate };
}

function riskLevel(dependentCount, hasDeletions) {
  let level = dependentCount === 0 ? "low" : dependentCount <= 4 ? "low" : dependentCount <= 15 ? "medium" : "high";
  // A deletion breaks its dependents outright, so nudge risk up one notch.
  if (hasDeletions && dependentCount > 0 && level !== "high") {
    level = level === "low" ? "medium" : "high";
  }
  return level;
}

server.tool(
  "detect_changes",
  "Given a set of changed code entities, report the affected symbols, their " +
    "blast radius (transitive dependents over calls/imports/inheritance edges), " +
    "and a risk level. Source of the change set, in priority order: explicit " +
    "`symbols`, else `files` (their contained symbols), else the delta between " +
    "two snapshots (`from`/`to`, defaulting to the two most recent). Use this to " +
    "answer 'what breaks if I change/ship this?'.",
  {
    collection: collectionArg,
    symbols: z.array(z.string()).optional().describe("Explicit changed entity ids (e.g. function ids)."),
    files: z.array(z.string()).optional().describe("Changed file ids; their contained symbols are the change set."),
    from: z.string().optional().describe("From-snapshot id (delta mode)."),
    to: z.string().optional().describe("To-snapshot id (delta mode)."),
    depth: z.number().int().min(1).max(6).optional().describe("Blast-radius traversal depth (default 3)."),
  },
  async ({ collection, symbols, files, from, to, depth }) => {
    try {
      const c = coll(collection);
      const d = depth || 3;
      let changed = []; // [{id, operation}]
      let source;

      if (symbols && symbols.length) {
        changed = symbols.map((id) => ({ id, operation: "changed" }));
        source = { mode: "symbols" };
      } else if (files && files.length) {
        // Contained symbols = `contains` targets of each file (depth 1).
        const sub = await api(`/collections/${c}/graph/expand`, {
          method: "POST",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({ seeds: files, depth: 1, edge_types: ["contains"] }),
        });
        const ids = new Set(files);
        for (const e of sub.edges || []) if (e.type === "contains") ids.add(e.target);
        changed = [...ids].map((id) => ({ id, operation: "changed" }));
        source = { mode: "files", files };
      } else {
        // Delta mode: default to the two most recent snapshots.
        let f = from;
        let t = to;
        if (!f || !t) {
          const snaps = await api(`/collections/${c}/snapshots?limit=2&offset=0`);
          if (!Array.isArray(snaps) || snaps.length < 2) {
            return fail("detect_changes: need two snapshots for delta mode (or pass `symbols`/`files`).");
          }
          t = t || snaps[0].id;
          f = f || snaps[1].id;
        }
        const delta = await api(`/collections/${c}/delta/${encodeURIComponent(f)}/${encodeURIComponent(t)}`);
        changed = (delta.changes || []).map((ch) => ({ id: ch.doc_id, operation: ch.operation }));
        source = { mode: "delta", from: f, to: t };
      }

      if (!changed.length) {
        return ok({ source, changed: [], blast_radius: { dependents: [], count: 0 }, risk: { level: "low" } });
      }

      // Blast radius: expand the changed set over dependency edges, then walk
      // backwards to the transitive dependents.
      const seeds = changed.map((x) => x.id);
      const sub = await api(`/collections/${c}/graph/expand`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ seeds, depth: d, edge_types: DEPENDENCY_EDGE_TYPES, max_nodes: 1000 }),
      });
      const { dependents, immediate } = computeDependents(seeds, sub.edges || []);

      const hasDeletions = changed.some((x) => x.operation === "deleted");
      const result = {
        source,
        changed,
        blast_radius: {
          dependents: [...dependents],
          count: dependents.size,
          // Most-depended-on changed symbols first (highest immediate fan-in).
          by_symbol: changed
            .map((x) => ({ id: x.id, operation: x.operation, direct_dependents: immediate.get(x.id) || 0 }))
            .sort((a, b) => b.direct_dependents - a.direct_dependents),
        },
        risk: {
          level: riskLevel(dependents.size, hasDeletions),
          dependent_count: dependents.size,
          deletions: changed.filter((x) => x.operation === "deleted").length,
        },
      };
      return ok(result);
    } catch (e) {
      return fail(`detect_changes failed: ${e.message}`);
    }
  }
);

async function main() {
  log(`BraneDB=${BRANEDB_URL} default-collection=${DEFAULT_COLLECTION}`);
  const transport = new StdioServerTransport();
  await server.connect(transport);
  log("MCP server ready on stdio");
}

main().catch((e) => {
  log("fatal:", e.message);
  process.exit(1);
});
