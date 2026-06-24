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
