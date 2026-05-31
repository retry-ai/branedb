---
title: Embeddings & Generation Providers
description: Configure local or cloud models for semantic search and reports
---

# Embeddings & Generation Providers

Two BraneDB server features use AI models:

- **Embeddings** — turn text into vectors for semantic search.
- **Generation** — write the summaries used by memory reports (session and topic
  summaries).

Both speak the **OpenAI-compatible** wire format, so a single configuration
covers everything from a fully local model to a cloud provider. Both are
**optional**: if unconfigured, BraneDB still works — semantic search and reports
simply aren't available until you point it at a model.

## Local by default (free, private)

The recommended setup uses a local OpenAI-compatible server such as
[Ollama](https://ollama.com) or `llama.cpp`. Nothing leaves your machine and no
API key is required.

```bash
# 1. Run Ollama and pull the models you want
ollama pull bge-m3          # an embedding model
ollama pull llama3.2        # a small generation model

# 2. Point BraneDB at Ollama's OpenAI-compatible endpoint
export BRANEDB_EMBED_BASE_URL=http://localhost:11434/v1
export BRANEDB_EMBED_MODEL=bge-m3
export BRANEDB_GEN_BASE_URL=http://localhost:11434/v1
export BRANEDB_GEN_MODEL=llama3.2

cargo run -p branedb-server -- ./data.db 8108
```

On startup the server logs whether each service is enabled:

```
Embedding service enabled (model: bge-m3, endpoint: http://localhost:11434/v1)
Generation service enabled (model: llama3.2, endpoint: http://localhost:11434/v1)
```

## Cloud providers

Point the same variables at any OpenAI-compatible endpoint and supply a key:

```bash
export BRANEDB_EMBED_BASE_URL=https://api.openai.com/v1
export BRANEDB_EMBED_MODEL=text-embedding-3-small
export BRANEDB_EMBED_API_KEY=sk-...

export BRANEDB_GEN_BASE_URL=https://api.openai.com/v1
export BRANEDB_GEN_MODEL=gpt-4o-mini
export BRANEDB_GEN_API_KEY=sk-...
```

The default base URL is `https://api.openai.com/v1`, so for OpenAI you can omit
`*_BASE_URL` and just set the model and key. `OPENAI_API_KEY` is honored as a
fallback for both `*_API_KEY` variables.

## Configuration reference

### Embeddings

| Variable | Default | Purpose |
|---|---|---|
| `BRANEDB_EMBED_BASE_URL` | `https://api.openai.com/v1` | OpenAI-compatible base URL |
| `BRANEDB_EMBED_MODEL` | `text-embedding-3-small` | Embedding model name |
| `BRANEDB_EMBED_API_KEY` | (falls back to `OPENAI_API_KEY`) | API key; omit for local servers |
| `BRANEDB_EMBED_DIMENSIONS` | — | Optional expected dimension (validation) |
| `BRANEDB_EMBED_QUERY_PREFIX` | bge retrieval instruction | Prepended to *queries* only; set `""` to disable |
| `BRANEDB_EMBED_NORMALIZE` | `true` | L2-normalize vectors (cosine == dot product) |

### Generation

| Variable | Default | Purpose |
|---|---|---|
| `BRANEDB_GEN_BASE_URL` | `https://api.openai.com/v1` | OpenAI-compatible base URL |
| `BRANEDB_GEN_MODEL` | `gpt-4o-mini` | Generation (chat) model name |
| `BRANEDB_GEN_API_KEY` | (falls back to `OPENAI_API_KEY`) | API key; omit for local servers |

## Important: one model per vector space

All vectors in a collection must come from the **same embedding model** — they
share a vector space and a fixed dimension. A query is always embedded with the
configured model, so if you switch to a *different-dimension* model (e.g.
`bge-small` at 384 → `EmbeddingGemma` at 768), existing memories must be
**re-embedded** or semantic search will mismatch. Same-dimension models (e.g.
`bge-small` ↔ `all-MiniLM-L6-v2`, both 384) are interchangeable.

The query/document distinction (the bge instruction prefix) is handled by the
server, so callers never need to apply it themselves.

## Notes on local model quality and cost

- **Embeddings** are tiny and fast on CPU — a great local default.
- **Generation** is heavier (seconds per summary on a small CPU model), which is
  why reports are generated infrequently (at checkpoint), never on the hot path.
  A small local model produces serviceable summaries; use a frontier model when
  quality matters.
