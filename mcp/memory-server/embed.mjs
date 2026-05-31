// Local, free embedding via Transformers.js (ONNX runtime, CPU). No API, no
// separate service. The model is downloaded from the HF hub on first use
// (~once), then cached and run fully offline.
//
// Configurable via env (bring-your-own-model):
//   BRANEDB_EMBED_MODEL          default "Xenova/bge-small-en-v1.5" (384-dim)
//   BRANEDB_EMBED_QUERY_PREFIX   instruction prepended to queries (bge wants one)
//
// NOTE: all memories in a collection must share embedding dimension (BraneDB's
// HNSW index enforces it). bge-small and all-MiniLM-L6-v2 are both 384-dim;
// switching to a different-dim model (e.g. EmbeddingGemma, 768) requires
// re-embedding existing memories.

import { pipeline } from "@huggingface/transformers";

export const EMBED_MODEL = process.env.BRANEDB_EMBED_MODEL || "Xenova/bge-small-en-v1.5";

// bge-* retrieval models recommend prefixing the *query* (not stored passages).
// Set BRANEDB_EMBED_QUERY_PREFIX="" to disable for models that don't want it.
const QUERY_PREFIX =
  process.env.BRANEDB_EMBED_QUERY_PREFIX ??
  "Represent this sentence for searching relevant passages: ";

let extractorPromise = null;
function getExtractor() {
  if (!extractorPromise) {
    extractorPromise = pipeline("feature-extraction", EMBED_MODEL).catch((e) => {
      extractorPromise = null; // allow retry on next call
      throw e;
    });
  }
  return extractorPromise;
}

async function embed(text) {
  const extractor = await getExtractor();
  const out = await extractor(text, { pooling: "mean", normalize: true });
  return Array.from(out.data);
}

/** Embed a stored memory (no query prefix). */
export function embedDocument(text) {
  return embed(text);
}

/** Embed a recall query (with the configured query prefix). */
export function embedQuery(text) {
  return embed(QUERY_PREFIX + text);
}
