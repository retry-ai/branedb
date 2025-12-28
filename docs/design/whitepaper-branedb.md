# BraneDB: Temporal Knowledge Graphs for AI-Native Applications

**White Paper v0.1 (Draft)**

**Date:** December 2024
**Status:** Draft
**Authors:** [Your Name]

---

## Executive Summary

Knowledge graphs have become essential infrastructure for AI applications, enabling retrieval-augmented generation (RAG), semantic search, and complex reasoning over structured data. However, existing solutions treat knowledge as static snapshots—they capture the world at a single point in time and offer no principled way to track how knowledge evolves.

**BraneDB** addresses this fundamental limitation by treating **time as a first-class dimension**. Built on SQLite for embedded deployment, BraneDB introduces two core primitives:

- **Branes**: Point-in-time snapshots of the knowledge graph, preserving entities, relationships, and semantic reports
- **Strings**: Rich transformations between branes, capturing not just *what* changed, but enabling semantic understanding of *why*

**Key differentiators:**

1. **Temporal-first design**: Time-travel queries, entity timelines, and evolution tracking are built into the core, not bolted on
2. **Semantic evolution tracking**: Automatic delta computation with field-level change detection and report attachment API
3. **Embedded deployment**: Single-file SQLite database with no infrastructure requirements
4. **Metadata-only philosophy**: Store structure and references, not content—enabling security-by-design for sensitive codebases

**Target applications** include software architecture understanding, competitive intelligence, legal document tracking, and any domain where understanding *how* knowledge evolved is as valuable as knowing its current state.

**BraneRAG**, the commercial companion, extends BraneDB with GitHub/GitLab integration, LLM-powered semantic reports, and native AI assistant integration via MCP (Model Context Protocol).

---

## Table of Contents

1. [Introduction](#1-introduction)
2. [Background & Problem Analysis](#2-background--problem-analysis)
3. [The BraneDB Model](#3-the-branedb-model)
4. [System Architecture](#4-system-architecture)
5. [Semantic Evolution Tracking](#5-semantic-evolution-tracking)
6. [BraneRAG: Integrated AI Pipeline](#6-branerag-integrated-ai-pipeline)
7. [Evaluation](#7-evaluation)
8. [Related Work](#8-related-work)
9. [Applications & Future Directions](#9-applications--future-directions)
10. [Conclusion](#10-conclusion)
11. [References](#11-references)

---

## 1. Introduction

### 1.1 The Knowledge Evolution Problem

Knowledge graphs have emerged as a critical component of modern AI systems. By representing information as entities and relationships, they enable richer reasoning than flat document retrieval alone. Systems like Microsoft's GraphRAG [1] demonstrate significant improvements in question-answering quality when leveraging graph structure.

However, current knowledge graph solutions share a fundamental limitation: they treat knowledge as **static**. When you build a knowledge graph today, you capture the state of the world at this moment. Tomorrow, when things change, you face an unsatisfying choice:

1. **Rebuild everything**: Discard history, lose context, pay computational costs
2. **Incrementally update**: Lose track of what changed, when, and why

Neither approach preserves the **evolution narrative**—the story of how knowledge transformed over time.

This matters because understanding *trajectory* is often as valuable as understanding *state*:

- **Software development**: Why was this module structured this way? What was removed and why?
- **Competitive intelligence**: When did competitor X start ranking for keyword Y? What changed?
- **Legal compliance**: How has Section 10(b) been amended over time?
- **Scientific literature**: How has understanding of topic X evolved across publications?

### 1.2 Requirements for AI-Native Knowledge Infrastructure

Modern AI applications, particularly those involving large language models (LLMs), place specific demands on knowledge infrastructure:

**Temporal queries as primitives**: Applications need to ask "What did the auth module look like last month?" as easily as "What does it look like now?"

**Semantic understanding of change**: Raw diffs are insufficient. LLMs need context about *why* changes occurred to reason effectively.

**Lightweight deployment**: Development teams need embedded solutions that don't require infrastructure management.

**Security by design**: For sensitive domains like codebases, storing structure and references—not content—addresses security concerns at the architectural level.

### 1.3 Contributions

This paper presents BraneDB, a temporal knowledge graph database that addresses these requirements. Our contributions are:

1. **The Brane model**: A principled approach to temporal knowledge graphs with snapshots (Branes), transformations (Strings), and preserved deletions (Ghosts)

2. **Semantic evolution tracking**: Automatic delta computation with field-level change detection and a report attachment API for semantic narratives

3. **Copy-on-write storage**: Efficient temporal storage using materialization points, balancing query performance with storage efficiency

4. **Embedded architecture**: SQLite-based implementation requiring no external infrastructure, with full-text search (FTS5), graph traversal, and PageRank computation

5. **BraneRAG integration**: A commercial extension demonstrating practical application to software codebase understanding with LLM-powered semantic reports

The remainder of this paper is organized as follows: Section 2 analyzes the problem space and existing solutions. Section 3 presents the BraneDB data model. Section 4 describes the system architecture. Section 5 details semantic evolution tracking. Section 6 presents the BraneRAG integration. Section 7 provides evaluation. Section 8 discusses related work. Section 9 explores applications and future directions. Section 10 concludes.

---

## 2. Background & Problem Analysis

### 2.1 Knowledge Graphs in the AI Era

The integration of knowledge graphs with large language models represents a significant advancement in AI systems. Retrieval-augmented generation (RAG) [2] demonstrated that grounding LLM responses in retrieved documents improves factual accuracy. GraphRAG [1] extended this insight, showing that graph structure—communities, relationships, hierarchies—provides richer context than flat document retrieval.

A knowledge graph provides several advantages for AI applications:

- **Structured relationships**: Explicit connections between entities enable multi-hop reasoning
- **Community structure**: Clustering related entities provides hierarchical context
- **Semantic search**: Vector embeddings over graph elements enable meaning-based retrieval
- **Explainability**: Graph paths provide interpretable reasoning chains

### 2.2 The Limitations of Current Approaches

Despite these advantages, existing knowledge graph solutions fail to address temporal requirements. We analyze representative systems across three categories:

**Graph Databases** (Neo4j, Dgraph, Amazon Neptune)

Traditional graph databases excel at storing and querying relationships but offer no native temporal versioning. Users must manually model time—adding timestamp properties, maintaining version nodes, or implementing custom snapshotting. This approach is error-prone, query-inefficient, and loses semantic context about changes.

**Knowledge Graphs for AI** (Microsoft GraphRAG, LightRAG)

These systems focus on LLM integration and community detection but treat knowledge as frozen snapshots. GraphRAG builds impressive community hierarchies and generates semantic reports, but offers no mechanism to track how communities evolve, when entities are added or removed, or why structural changes occurred.

**Temporal/Immutable Databases** (Fluree, Datomic, XTDB)

These systems provide time-travel queries and immutable history but lack semantic understanding of changes. Fluree offers excellent audit trails and point-in-time queries, but cannot summarize *what* a change means—only that it occurred. None integrate with LLMs for semantic analysis.

### 2.3 Comparative Analysis

| Feature | Neo4j | GraphRAG | Fluree | Dgraph | **BraneDB** |
|---------|-------|----------|--------|--------|-------------|
| Graph storage | ✓ | ✓ | ✓ | ✓ | ✓ |
| Full-text search | Plugin | ✗ | ✗ | ✓ | ✓ Native |
| Community detection | Plugin | ✓ | ✗ | ✗ | ✓ Pluggable |
| **Temporal snapshots** | ✗ | ✗ | ✓ | ✗ | **✓ Branes** |
| **Semantic diffs** | ✗ | ✗ | ✗ | ✗ | **✓ Strings** |
| **Time-travel queries** | ✗ | ✗ | ✓ | ✗ | **✓** |
| **Entity timeline** | ✗ | ✗ | ✗ | ✗ | **✓** |
| **Ghost nodes** | ✗ | ✗ | ✗ | ✗ | **✓** |
| Embedded (no server) | ✗ | ✗ | ✗ | ✗ | **✓ SQLite** |
| LLM report integration | ✗ | ✓ | ✗ | ✗ | **✓** |

### 2.4 Case Study: The Cost of Static Knowledge

Consider a software codebase analyzed by GraphRAG. The system builds a knowledge graph with modules, classes, and relationships, generating community reports like "The auth module handles authentication via OAuth2 and manages user sessions."

One month later, the codebase has evolved: OAuth2 was replaced with OIDC, session management was extracted to a separate service, and a deprecated TokenValidator class was removed.

**With static GraphRAG:**
- Rebuild the entire graph (losing history)
- Lose track of when/why the architecture changed
- LLM assistant cannot explain evolutionary decisions
- Removed classes disappear entirely (no ghost context)

**With temporal BraneDB:**
- Query any historical state: `db.at('last-month').search('auth')`
- See exact delta: "OAuth2Provider replaced by OIDCProvider, SessionManager extracted"
- Ghost nodes preserve TokenValidator context
- String reports explain: "Migrated to OIDC per security audit recommendation"

The temporal dimension transforms knowledge graphs from snapshots into living histories.

---

## 3. The BraneDB Model

### 3.1 Design Philosophy

BraneDB's design draws loose inspiration from string theory's notion of branes (higher-dimensional membranes) and strings (connections between them). We make no claims of formal correspondence; we adopt these terms because they provide an intuitive mental model:

- **Branes** as surfaces (query interface) with bulk beneath (relationships)
- **Strings** as transformations connecting temporal states

The tagline "Query the surface. Access the bulk" captures this duality: users query documents on the surface (search, filter) while accessing the interconnected relationships (the bulk) through graph traversal.

### 3.2 Core Primitives

BraneDB is built on six core primitives:

**Document**: A JSON object with a unique identifier. Documents are the nodes of the knowledge graph.

```json
{
  "id": "company:acme",
  "name": "Acme Oy",
  "type": "company",
  "employees": 50,
  "owns": ["domain:acme.fi", "domain:acme.com"]
}
```

**Edge**: A typed relationship between documents. Edges are automatically extracted from array fields—no manual edge creation required.

```
company:acme --owns--> domain:acme.fi
company:acme --owns--> domain:acme.com
```

**Collection**: A namespace grouping related documents with optional schema. Collections can be configured for temporal features.

**Brane**: A point-in-time snapshot of the collection state. Each brane captures all documents, edges, and metadata at a specific moment.

```typescript
interface Brane {
  id: string;
  parentId: string | null;  // Chain structure
  branch: string;           // For future branching
  createdAt: number;
  metadata: {
    name?: string;
    description?: string;
    gitCommit?: string;     // External references
    [key: string]: any;
  };
}
```

**String**: A transformation between two branes, capturing structural changes with field-level granularity.

```typescript
interface String {
  fromBrane: string;
  toBrane: string;
  changes: StringChange[];
  summary: {
    created: number;
    modified: number;
    deleted: number;
  };
}

interface StringChange {
  docId: string;
  operation: 'created' | 'modified' | 'deleted' | 'renamed';
  oldData: Record<string, any> | null;
  newData: Record<string, any> | null;
  fieldChanges: Record<string, { old: any; new: any }>;
}
```

**Ghost**: A soft-deleted entity that remains queryable. Ghosts preserve context—knowing what *used to exist* is valuable information.

```typescript
interface Ghost {
  docId: string;
  deletedAtSnapshot: string;
  deletedAtTimestamp: number;
  lastData: Record<string, any>;
  nodeType: string;
}
```

### 3.3 The Surface/Bulk Architecture

BraneDB implements a dual-interface architecture:

**Query Layer (Surface)**: Full-text search, filtering, sorting, faceting. Users interact with documents as if querying a traditional search engine.

```javascript
// Surface queries
db.search('entities', 'authentication', {
  filter_by: 'type:class && status:active',
  sort_by: '_score:desc',
  limit: 20
});
```

**Graph Layer (Bulk)**: BFS expansion, path traversal, PageRank. Users access the relationship structure beneath the surface.

```javascript
// Bulk traversal
db.expand('entities', ['AuthService'], {
  depth: 2,
  edge_types: ['imports', 'extends']
});

// Path patterns
db.traverse('entities', ['AuthService'],
  '-imports-> * -implements-> interface'
);
```

This separation mirrors how users actually think about knowledge: sometimes you want to find things (search), sometimes you want to explore connections (traverse).

### 3.4 Temporal Data Model

BraneDB's temporal model uses a chain structure with copy-on-write storage:

```
Brane 1: [Full] A, B, C              ← Always materialized (first)
    │
    └── String 1→2
    │
Brane 2: [Delta] +D, B*              ← Delta only (D added, B modified)
    │
    └── String 2→3
    │
Brane 3: [Delta] +E, -C              ← Delta only (E added, C deleted)
    │
    └── String 3→4
    │
Brane 4: [Full] A, B*, D, E          ← Materialization point
    │
    └── String 4→5
    │
Brane 5: [Delta] A*, +F              ← Delta only
    │
Brane 6: [Full] A*, B*, D, E, F      ← HEAD (always fully materialized)
```

**Key properties:**

1. **HEAD is always materialized**: Current-state queries execute directly, no reconstruction needed
2. **First brane is always materialized**: Provides anchor for historical reconstruction
3. **Intermediate branes store deltas**: Space-efficient storage for large histories
4. **Materialization points**: Configurable full snapshots (every N branes) bound reconstruction cost

**Query resolution** walks the chain from the requested brane to the nearest full materialization, reconstructing state efficiently.

### 3.5 Entity Lifecycle

Entities progress through a lifecycle tracked across branes:

```
Brane 1    Brane 2    Brane 3    Brane 4    Brane 5
   ●          ●          ●          ●          ◌      (entity lifecycle)
created    active    modified   modified   deleted
                                            (ghost)
```

When an entity is deleted, it becomes a **ghost**—soft-deleted but queryable. This preserves several important capabilities:

- **Contextual queries**: "What did this entity used to reference?"
- **Relationship integrity**: Ghost nodes explain dangling references
- **Evolution understanding**: "What was removed and when?"

---

## 4. System Architecture

### 4.1 Design Principles

BraneDB's architecture follows four guiding principles:

**Embedded-first**: No external infrastructure required. The database is a single SQLite file that applications link directly.

**Metadata-only philosophy**: Store structure and references, not content. For code repositories, store entity metadata (class names, signatures, line numbers) and link to GitHub for actual content.

**Copy-on-write temporal storage**: Efficient historical storage through delta encoding with strategic materialization points.

**Query interface preservation**: Standard operations work on HEAD; temporal modifiers (`.at(braneId)`) enable historical queries without API complexity.

### 4.2 System Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                         APPLICATION LAYER                        │
├─────────────────────────────────────────────────────────────────┤
│  Rust Library    │    Node.js Binding    │    REST API Server   │
│  (branedb-core)  │    (branedb-node)     │    (branedb-server)  │
└───────┬──────────┴─────────┬─────────────┴──────────┬───────────┘
        │                    │                        │
        ▼                    ▼                        ▼
┌─────────────────────────────────────────────────────────────────┐
│                         BRANEDB API                              │
├─────────────────────────────────────────────────────────────────┤
│  Collections  │  Documents  │  Branes  │  Strings  │  Reports   │
│  (CRUD)       │  (CRUD)     │  (CRUD)  │  (Query)  │  (CRUD)    │
├─────────────────────────────────────────────────────────────────┤
│                      QUERY ENGINE                                │
├─────────────────────────────────────────────────────────────────┤
│  Full-Text    │  Graph      │  Path      │  Temporal  │  Page   │
│  Search       │  Expansion  │  Traversal │  Queries   │  Rank   │
│  (FTS5/BM25)  │  (BFS)      │  (Patterns)│  (at/delta)│         │
└───────┬───────┴──────┬──────┴──────┬─────┴──────┬─────┴────┬────┘
        │              │             │            │          │
        ▼              ▼             ▼            ▼          ▼
┌─────────────────────────────────────────────────────────────────┐
│                      STORAGE ENGINE                              │
├─────────────────────────────────────────────────────────────────┤
│  _collections  │  _branes  │  _document_states  │  _strings     │
│  _documents    │  _edges   │  _brane_reports    │  _ghosts      │
├─────────────────────────────────────────────────────────────────┤
│                      LRU CACHE LAYER                             │
│  Document Cache (10K default)  │  Snapshot Chain Cache (1K)     │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
                    ┌─────────────────┐
                    │     SQLite      │
                    │   (Embedded)    │
                    └─────────────────┘
```

### 4.3 Storage Layer

BraneDB uses SQLite as its storage backend, leveraging several key features:

**WAL Mode**: Write-ahead logging enables concurrent reads during writes.

**FTS5**: Full-text search with BM25 ranking, phrase matching, and boolean operators.

**PRAGMA optimizations**: Tuned for knowledge graph workloads.

**Core schema** (simplified):

```sql
-- Documents (HEAD state)
CREATE TABLE _documents (
  collection TEXT NOT NULL,
  id TEXT NOT NULL,
  data TEXT NOT NULL,  -- JSON
  created_at INTEGER,
  updated_at INTEGER,
  PRIMARY KEY (collection, id)
);

-- Full-text search (FTS5)
CREATE VIRTUAL TABLE _fts USING fts5(
  collection, doc_id, content
);

-- Graph edges (auto-extracted)
CREATE TABLE _edges (
  collection TEXT NOT NULL,
  source TEXT NOT NULL,
  target TEXT NOT NULL,
  edge_type TEXT NOT NULL
);

-- Temporal snapshots
CREATE TABLE _branes (
  collection TEXT NOT NULL,
  brane_id TEXT NOT NULL,
  parent_id TEXT,
  branch TEXT DEFAULT 'main',
  created_at INTEGER NOT NULL,
  metadata TEXT,  -- JSON
  is_materialized INTEGER DEFAULT 0,
  PRIMARY KEY (collection, brane_id)
);

-- Document state per brane (copy-on-write)
CREATE TABLE _document_states (
  collection TEXT NOT NULL,
  brane_id TEXT NOT NULL,
  doc_id TEXT NOT NULL,
  state TEXT NOT NULL,  -- 'active' | 'deleted'
  data TEXT,  -- JSON (NULL = inherit from parent)
  PRIMARY KEY (collection, brane_id, doc_id)
);

-- String diffs
CREATE TABLE _strings (
  collection TEXT NOT NULL,
  from_brane TEXT NOT NULL,
  to_brane TEXT NOT NULL,
  doc_id TEXT NOT NULL,
  operation TEXT NOT NULL,
  old_data TEXT,
  new_data TEXT,
  field_changes TEXT,  -- JSON
  PRIMARY KEY (collection, from_brane, to_brane, doc_id)
);

-- Ghost nodes
CREATE TABLE _ghosts (
  collection TEXT NOT NULL,
  doc_id TEXT NOT NULL,
  deleted_at_snapshot TEXT NOT NULL,
  deleted_at_timestamp INTEGER,
  last_data TEXT,  -- JSON
  node_type TEXT,
  PRIMARY KEY (collection, doc_id)
);
```

### 4.4 Query Engine

**Full-Text Search**: Powered by SQLite FTS5 with BM25 ranking. Supports phrase matching, prefix search, and boolean operators.

```javascript
db.search('entities', 'authentication service', {
  filter_by: 'type:class && status:active',
  sort_by: '_score:desc',
  limit: 20
});
```

**Graph Expansion**: Batched BFS traversal with configurable depth and edge type filtering.

```javascript
db.expand('entities', ['AuthService'], {
  depth: 2,
  edge_types: ['imports', 'extends'],
  max_nodes: 500
});
```

The implementation uses batched edge queries (O(depth+1) queries vs O(N) naive) for efficiency.

**Path Pattern Traversal**: Domain-specific query language for structured graph traversal.

```javascript
// Pattern: Company → domains → DNS records (MX only)
db.traverse('entities', ['company:acme'],
  '-owns-> domain -has_dns-> dns[record_type:MX]'
);

// Recursive traversal
db.traverse('entities', ['class:AuthService'],
  '-imports->* <-extends-'
);
```

**PageRank**: Power iteration algorithm with configurable damping factor.

```javascript
db.computePagerank('entities', 0.85, 20);
const top = db.topByPagerank('entities', 10);
```

### 4.5 Caching Strategy

BraneDB implements two-level LRU caching:

**Document Cache**: Caches frequently accessed documents. Default size: 10,000 entries.

**Snapshot Chain Cache**: Caches resolved historical states. Default size: 1,000 entries.

```javascript
const db = Brane.withOptions('./data.db', {
  preset: 'performance_optimized',  // 50K doc, 5K snapshot
  cache_size: 50000,
  snapshot_chain_cache_size: 5000
});
```

Presets:
- `memory_optimized`: 5K doc cache, 500 snapshot cache
- `performance_optimized`: 50K doc cache, 5K snapshot cache

### 4.6 API Layers

BraneDB provides three API layers:

**Rust Library** (`branedb-core`): Native Rust API for maximum performance.

```rust
let db = Brane::open("./data.db")?;
db.create_collection(&schema)?;
db.insert_document("entities", &doc)?;
let results = db.search("entities", "query", &options)?;
```

**Node.js Binding** (`branedb-node`): NAPI-based native binding for JavaScript/TypeScript.

```javascript
const db = new Brane('./data.db');
db.createCollection({ name: 'entities', fields: [] });
db.insert('entities', 'doc:1', { name: 'Example' });
const results = db.search('entities', 'example');
```

**REST API Server** (`branedb-server`): Axum-based HTTP server with Typesense-compatible endpoints.

```bash
# Create collection
curl -X POST http://localhost:8108/api/v1/collections \
  -d '{"name":"entities","fields":[]}'

# Search
curl "http://localhost:8108/api/v1/collections/entities/documents/search?q=auth"
```

---

## 5. Semantic Evolution Tracking

### 5.1 Beyond Structural Diffs

Traditional diffs capture *what* changed: "Field X was modified from A to B." This is necessary but insufficient for AI applications that need to reason about *why* changes occurred.

Consider a structural diff:
```
- OAuth2Provider (class)
+ OIDCProvider (class)
- AuthService.oauth2: OAuth2Provider
+ AuthService.oidc: OIDCProvider
```

This tells us classes were renamed/replaced, but not *why*. A semantic understanding might be: "Migrated from OAuth2 to OpenID Connect for improved security and standards compliance per security audit recommendation."

BraneDB addresses this gap through the String mechanism.

### 5.2 The String Mechanism

Strings are automatically computed when branes are created. They provide three levels of information:

**Level 1: Structural Changes** (automatic)
- Documents created, modified, deleted, renamed
- Full old/new data for each change

**Level 2: Field-Level Changes** (automatic)
- Granular tracking of which fields changed
- Old and new values for each field

**Level 3: Semantic Reports** (API-provided)
- User or LLM-generated narratives
- Attached to strings via report API

```javascript
// Create brane (auto-computes string from parent)
const braneId = db.commitSnapshot('entities', {
  name: 'OIDC Migration',
  metadata: { pr: 47 }
});

// Get automatic structural diff
const delta = db.getDelta('entities', prevBrane, braneId);
// → { created: 2, modified: 5, deleted: 1, changes: [...] }

// Attach semantic report (user or LLM-provided)
db.setStringReport('entities', prevBrane, braneId, 'summary', {
  title: 'OIDC Migration',
  highlights: [
    'Replaced OAuth2Provider with OIDCProvider',
    'Updated AuthService to use OIDC token validation',
    'Removed deprecated TokenValidator class'
  ],
  breakingChanges: true,
  rationale: 'Security audit recommended OIDC for improved token validation'
});
```

### 5.3 Entity Timelines

Timelines aggregate all changes to a specific entity across branes:

```javascript
const timeline = db.getTimeline('entities', 'AuthService');
```

Returns:
```javascript
[
  {
    braneId: 'brane_001',
    timestamp: 1703654321,
    state: 'created',
    data: { /* initial state */ }
  },
  {
    braneId: 'brane_003',
    timestamp: 1703740721,
    state: 'modified',
    data: { /* current state */ },
    changes: {
      'imports': {
        old: ['OAuth2Provider'],
        new: ['OIDCProvider', 'TokenValidator']
      }
    }
  }
  // ...
]
```

### 5.4 Ghost Node Preservation

When entities are deleted, they become ghosts—soft-deleted but queryable:

```javascript
// Query ghosts
const ghosts = db.getGhosts('entities', {
  deletedAfter: 'brane_005'
});

// Include ghosts in graph expansion
const graph = db.expandWithHistory('entities', ['AuthService'], {
  depth: 2,
  includeGhosts: true
});
```

This preserves critical context:
- What did the deleted entity look like?
- When was it deleted?
- What still references it?

### 5.5 Temporal Graph Expansion

For visualization and AI context, BraneDB supports temporal graph expansion:

```javascript
const temporalGraph = db.expandWithHistory('entities', ['AuthService'], {
  depth: 2,
  snapshotRange: ['brane_001', 'brane_010'],
  includeGhosts: true,
  includeDeltas: true
});
```

Returns:
```typescript
interface TemporalSubgraph {
  // Current state
  nodes: Node[];
  edges: Edge[];

  // Historical overlay
  branes: {
    id: string;
    timestamp: number;
    nodeStates: Record<string, 'created' | 'active' | 'modified' | 'deleted'>;
  }[];

  // Strings between branes
  strings: {
    from: string;
    to: string;
    changes: StringChange[];
    report?: StringReport;
  }[];

  // Deleted entities
  ghosts: Ghost[];
}
```

---

## 6. BraneRAG: Integrated AI Pipeline

### 6.1 From Infrastructure to Application

BraneDB provides temporal knowledge graph infrastructure. **BraneRAG** is the commercial companion that demonstrates practical application to software codebase understanding.

BraneRAG adds:
- GitHub/GitLab OAuth integration
- Automatic code parsing (multi-language AST)
- LLM-powered semantic report generation
- REST API for custom integrations
- MCP Server for AI assistant integration
- Web-based visualizer

### 6.2 The Semantic Report Pipeline

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│   GitHub    │────▶│   Parse     │────▶│   Build     │────▶│   LLM       │
│   Webhook   │     │   AST       │     │   Delta     │     │   Report    │
└─────────────┘     └─────────────┘     └─────────────┘     └─────────────┘
                           │                                       │
                           ▼                                       ▼
                    ┌─────────────┐                         ┌─────────────┐
                    │  Entities   │                         │   String    │
                    │  + Edges    │                         │   Report    │
                    └─────────────┘                         └─────────────┘
```

When a PR merges:
1. Webhook triggers processing
2. AST parser extracts entities (classes, functions, modules)
3. Edges extracted from imports/references
4. Delta computed from previous brane
5. LLM generates semantic report explaining the change

### 6.3 Metadata-Only Security Model

BraneRAG stores **structure and references**, not source code:

```
STORED (Metadata)                    LINKED (Source of Truth)
─────────────────                    ─────────────────────────

Entity: {                            → github.com/org/repo/
  id: "AuthService",                   blob/abc123/src/auth.ts#L42
  type: "class",
  file_path: "src/auth.ts",
  line_start: 42,
  line_end: 156,
  signature: "class AuthService",
  commit_sha: "abc123"
}
```

**Benefits:**
- **Security**: No code stored = no code to leak
- **Compliance**: "We index structure, not content"
- **Storage**: Orders of magnitude smaller footprint
- **Freshness**: Links always point to source of truth

For embeddings, BraneRAG uses a "fetch-embed-discard" approach: temporarily fetch code, generate embedding, discard code. Only the embedding vector is retained.

### 6.4 MCP Server Integration

BraneRAG includes an MCP (Model Context Protocol) server for native AI assistant integration:

```typescript
// MCP Tool Definitions
{
  tools: [
    {
      name: "branerag_search",
      description: "Search codebase for entities matching query",
      inputSchema: {
        query: { type: "string" },
        includeHistory: { type: "boolean" }
      }
    },
    {
      name: "branerag_expand",
      description: "Get entity with relationships and history",
      inputSchema: {
        entityId: { type: "string" },
        depth: { type: "number" },
        includeTimeline: { type: "boolean" }
      }
    },
    {
      name: "branerag_recent_changes",
      description: "Get recent changes to the codebase",
      inputSchema: {
        days: { type: "number" }
      }
    }
  ]
}
```

**Example interaction with Claude Code:**

```
User: "Help me understand the auth module"

Claude: [calls branerag_search({ query: "auth" })]
        [calls branerag_expand({ entityId: "AuthService", depth: 2, includeTimeline: true })]

Claude: "The auth module centers around AuthService (src/auth/AuthService.ts:42).

It has evolved significantly:
- PR #41: Initial OAuth2 implementation
- PR #42: Added OIDC support, deprecated OAuth2Provider
- PR #47: Removed deprecated TokenValidator

Current structure:
- AuthService (main entry point)
  ├── OIDCProvider (external auth)
  ├── TokenValidator (JWT validation)
  └── SessionManager (session handling)

[View AuthService on GitHub](https://github.com/...)"
```

---

## 7. Evaluation

<!-- TODO: This section requires benchmarks to be run -->

### 7.1 Performance Benchmarks

**Experimental Setup**

- Hardware: [TODO: Specify test machine]
- Dataset: [TODO: Specify dataset size and characteristics]
- Comparison systems: [TODO: Specify baseline]

**Insert Throughput**

| Operation | Documents/sec | Notes |
|-----------|---------------|-------|
| Single insert | [TODO] | With edge extraction |
| Bulk import (10K) | [TODO] | With snapshot creation |
| Bulk import (100K) | [TODO] | |

**Search Latency**

| Query Type | p50 | p95 | p99 |
|------------|-----|-----|-----|
| Simple text search | [TODO] | [TODO] | [TODO] |
| Search + filter | [TODO] | [TODO] | [TODO] |
| Search + sort | [TODO] | [TODO] | [TODO] |

**Graph Expansion**

| Depth | Max Nodes | Latency (ms) |
|-------|-----------|--------------|
| 1 | 100 | [TODO] |
| 2 | 500 | [TODO] |
| 3 | 1000 | [TODO] |

**Temporal Query Overhead**

| Query Type | HEAD | Historical | Overhead |
|------------|------|------------|----------|
| Get document | [TODO] | [TODO] | [TODO] |
| Search | [TODO] | [TODO] | [TODO] |
| Expand | [TODO] | [TODO] | [TODO] |

### 7.2 Storage Efficiency

**Temporal Overhead**

| Configuration | Base Size | With 10 Branes | With 100 Branes |
|---------------|-----------|----------------|-----------------|
| Full materialization | [TODO] | [TODO] | [TODO] |
| Delta-only | [TODO] | [TODO] | [TODO] |
| Hybrid (every 10) | [TODO] | [TODO] | [TODO] |

### 7.3 Utility Evaluation

**Case Study: Software Codebase Analysis**

[TODO: Describe a real codebase analyzed with BraneDB, demonstrating:
- Time to index
- Query examples and results
- Timeline/evolution insights discovered
- Comparison with static analysis]

**Case Study: Competitive Intelligence**

[TODO: If applicable, describe SEO/competitive use case]

### 7.4 Comparison with Alternatives

**vs. Neo4j with Manual Versioning**

[TODO: Qualitative and quantitative comparison]

**vs. GraphRAG**

[TODO: Feature comparison for same use case]

### 7.5 Limitations

**Current Scale Limits**
- Tested up to [TODO] documents
- [TODO] branes in history
- Single-machine only (no distributed mode)

**Not Yet Implemented**
- Branching (git-like parallel histories)
- Cross-collection temporal queries
- Real-time streaming updates

---

## 8. Related Work

### 8.1 Graph Databases

**Neo4j** [3] is the market-leading graph database, with mature tooling and enterprise adoption. However, it offers no native temporal versioning—users must manually model time through properties or version nodes. BraneDB differs by making time a first-class dimension with automatic snapshot management.

**Dgraph** [4] provides a distributed graph database with native GraphQL support. Like Neo4j, it lacks temporal features. BraneDB's embedded architecture also contrasts with Dgraph's distributed-first design.

**Amazon Neptune** offers managed graph infrastructure but similarly lacks temporal primitives.

### 8.2 Knowledge Graphs for AI

**Microsoft GraphRAG** [1] demonstrates the power of combining knowledge graphs with LLMs for improved question-answering. GraphRAG builds community hierarchies and generates semantic reports, achieving significant improvements over naive RAG. However, it treats knowledge as static—there's no mechanism to track evolution.

BraneDB can be seen as providing the temporal infrastructure that GraphRAG lacks: the ability to create branes, compute strings, and query historical states.

**LightRAG** [5] offers a lighter-weight alternative to GraphRAG with focus on efficiency. Like GraphRAG, it operates on static snapshots.

### 8.3 Temporal & Immutable Databases

**Fluree** [6] provides time-travel queries and an immutable ledger, targeting enterprise knowledge graphs with audit requirements. Fluree excels at "what was the state at time T?" queries but lacks semantic diff understanding—it can tell you *that* something changed, not *what it means*.

**Datomic** [7] pioneered immutable database design with its "database as a value" philosophy. Datomic provides excellent temporal queries but is focused on transactional data, not knowledge graphs.

**XTDB** (formerly Crux) [8] offers bitemporal queries for compliance use cases. Like Fluree, it provides structural time-travel but not semantic analysis.

**TerminusDB** [9] provides git-like version control for data with branching and merging. It focuses on data collaboration but lacks AI/LLM integration.

### 8.4 LLM Memory Systems

**Zep/Graphiti** [10] builds temporal knowledge graphs specifically for LLM agent memory. It's the closest system to BraneDB in combining temporal + LLM capabilities. However, Graphiti focuses on conversation memory (facts extracted from chat), while BraneDB targets knowledge base evolution (structured domain knowledge).

### 8.5 Positioning

```
                     Temporal Versioning
                            ▲
                            │
              Fluree ───────┼─────── BraneDB
              (time-travel  │        (Branes + Strings +
               no semantic) │         semantic diffs)
                            │
    ────────────────────────┼────────────────────────
    No LLM                  │                Rich LLM
    Integration             │                Integration
                            │
              TerminusDB ───┼─────── Zep/Graphiti
              XTDB          │        (temporal but
              (versioning,  │         chat-focused)
               no AI)       │
                            │
                            ▼
                     Static/No Versioning
                     (Neo4j, GraphRAG)
```

BraneDB occupies a unique position: full temporal versioning with semantic understanding of changes and LLM integration for knowledge base (not just chat) evolution.

---

## 9. Applications & Future Directions

### 9.1 Target Domains

**Software Development**

Understanding codebases through temporal knowledge graphs enables:
- Architecture evolution tracking
- Decision archaeology ("why is it structured this way?")
- Impact analysis ("what depends on this, historically?")
- Onboarding ("how did this module evolve?")

**Competitive Intelligence**

Tracking market changes over time:
- SEO ranking evolution
- Competitor feature additions
- Market positioning shifts
- Content strategy changes

**Legal & Regulatory**

Tracking document evolution:
- Statute amendments over time
- Contract revision tracking
- Regulatory compliance history
- Audit trail maintenance

**Scientific Knowledge**

Tracking research evolution:
- How has understanding of topic X evolved?
- When did consensus shift?
- What were the key papers in each phase?

### 9.2 Roadmap

**Branching** (Future)

Git-like branching for knowledge graphs would enable:
- What-if analysis (fork history, explore alternatives)
- Collaborative editing (team branches that merge)
- A/B testing (parallel knowledge states)

**Distributed Architecture** (Future)

For large-scale deployments:
- Sharded brane storage
- Distributed query execution
- Multi-region replication

**Real-Time Streaming** (Future)

For live applications:
- Subscribe to string events
- Real-time visualization updates
- Streaming RAG context

### 9.3 Open Questions

Several research questions remain:

1. **Optimal materialization strategy**: How to dynamically choose materialization points based on query patterns?

2. **Merge semantics**: What are principled approaches to merging divergent knowledge graph branches?

3. **Semantic diff quality**: How to evaluate the quality of LLM-generated string reports?

4. **Scale limits**: At what scale does embedded SQLite become insufficient, and what's the migration path?

---

## 10. Conclusion

Knowledge graphs are essential infrastructure for AI applications, but current solutions treat knowledge as static. This paper presented BraneDB, a temporal knowledge graph database that addresses this limitation through three key innovations:

1. **The Brane model**: Principled temporal primitives (Branes, Strings, Ghosts) that make time a first-class dimension

2. **Semantic evolution tracking**: Automatic delta computation with field-level changes and report attachment API for semantic narratives

3. **Embedded architecture**: SQLite-based implementation with no infrastructure requirements, suitable for development teams that need temporal knowledge graphs without operational complexity

BraneDB enables a new class of queries: "How has this evolved?", "What was removed and why?", "When did this change?" These questions are increasingly important as AI systems need to reason about knowledge evolution, not just current state.

BraneRAG demonstrates practical application through GitHub integration and LLM-powered semantic reports, showing how temporal knowledge graphs enhance AI-assisted code understanding.

BraneDB is available as open source at [TODO: GitHub URL]. BraneRAG is available at [TODO: URL].

---

## 11. References

[1] Microsoft GraphRAG. "GraphRAG: Unlocking LLM discovery on narrative private data." Microsoft Research, 2024. https://github.com/microsoft/graphrag

[2] Lewis, P., et al. "Retrieval-Augmented Generation for Knowledge-Intensive NLP Tasks." NeurIPS 2020.

[3] Neo4j. "Neo4j Graph Database." https://neo4j.com

[4] Dgraph Labs. "Dgraph: Distributed Graph Database." https://dgraph.io

[5] LightRAG. "LightRAG: Simple and Fast Retrieval-Augmented Generation." https://github.com/HKUDS/LightRAG

[6] Fluree. "Fluree: Secure Knowledge Graph for Trusted AI." https://flur.ee

[7] Datomic. "Datomic: The fully transactional, cloud-ready, immutable database." https://www.datomic.com

[8] XTDB. "XTDB: An unbundled, bitemporal database." https://xtdb.com

[9] TerminusDB. "TerminusDB: Revision control for data." https://terminusdb.com

[10] Zep. "Graphiti: Build Real-Time Knowledge Graphs for AI Agents." https://github.com/getzep/graphiti

---

## Appendix A: Glossary

| Term | Definition |
|------|------------|
| **Brane** | A point-in-time snapshot of the knowledge graph |
| **String** | The transformation/diff between two branes |
| **Ghost** | A soft-deleted entity that remains queryable for context |
| **HEAD** | The most recent brane (current state) |
| **Timeline** | The sequence of states for a single entity across branes |
| **Brane Report** | Semantic summary attached to a brane |
| **String Report** | Semantic summary of changes between branes |
| **Materialization Point** | A fully-stored brane (not delta-only) for efficient reconstruction |

---

## Appendix B: API Quick Reference

### Core Operations

```javascript
// Create collection
db.createCollection({ name: 'entities', fields: [] });

// Insert document (edges auto-extracted)
db.insert('entities', 'company:acme', {
  name: 'Acme',
  owns: ['domain:acme.com']
});

// Search
db.search('entities', 'query', {
  filter_by: 'type:company',
  sort_by: 'name:asc'
});

// Graph expansion
db.expand('entities', ['company:acme'], { depth: 2 });

// Path traversal
db.traverse('entities', ['company:acme'], '-owns-> domain');

// PageRank
db.computePagerank('entities');
```

### Temporal Operations

```javascript
// Enable temporal features
db.enableTemporal('entities');

// Create snapshot
const braneId = db.commitSnapshot('entities', {
  name: 'Q4 Update',
  metadata: { gitCommit: 'abc123' }
});

// Query historical state
const oldDoc = db.at(braneId).get('entities', 'company:acme');
const oldResults = db.at(braneId).search('entities', 'query');

// Get delta between branes
const delta = db.getDelta('entities', oldBrane, newBrane);

// Get entity timeline
const timeline = db.getTimeline('entities', 'company:acme');

// Attach semantic report
db.setStringReport('entities', oldBrane, newBrane, 'summary', {
  title: 'Q4 Updates',
  highlights: ['Added new regions', 'Deprecated legacy API']
});
```

---

*Document Version: 0.1 (Draft)*
*Last Updated: December 2024*
