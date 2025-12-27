# BraneDB: Temporal Graph Database for RAG

## Design Document v0.2

**Date:** December 2024
**Status:** Draft
**Authors:** BraneDB Team

---

## Executive Summary

BraneDB introduces a novel approach to graph databases by treating **time as a first-class dimension**. While existing Graph RAG solutions like Microsoft GraphRAG excel at static knowledge graph construction with communities and reports, they fundamentally treat knowledge as frozen snapshots. BraneDB addresses this limitation through two core concepts borrowed from string theory:

- **Branes**: Snapshots of the knowledge graph at specific points in time, complete with entities, relationships, communities, and semantic reports
- **Strings**: The rich diffs connecting branes, capturing not just what changed, but the narrative of evolution

This temporal dimension is the key differentiator. For software development, SEO analytics, competitive intelligence, and any domain where **knowledge evolves**, understanding the trajectory is as valuable as understanding the current state.

### Key Architectural Principle: Metadata, Not Content

BraneDB stores **structure and references**, not source content. For code repositories, we store entity metadata (class names, function signatures, file paths, line numbers) and **link to GitHub/GitLab** for actual content. This approach:

- **Eliminates security concerns**: No sensitive code stored
- **Reduces storage**: Orders of magnitude smaller footprint
- **Ensures freshness**: Links always point to source of truth
- **Builds trust**: Easier adoption by security-conscious organizations

**Business Model:**
- **BraneDB (OSS)**: Core temporal graph infrastructure with automatic diff computation
- **BraneRAG (Commercial SaaS)**: GitHub integration, LLM-powered reports, REST API, MCP server for AI assistants

---

## Table of Contents

1. [Problem Statement](#problem-statement)
2. [Core Concepts](#core-concepts)
3. [Differentiation](#differentiation)
4. [Architecture](#architecture)
5. [Data Model](#data-model)
6. [Metadata-Only Storage](#metadata-only-storage)
7. [Embedding Strategy](#embedding-strategy)
8. [API Design](#api-design)
9. [BraneRAG SaaS](#branerag-saas)
10. [User Experience](#user-experience)
11. [Implementation Roadmap](#implementation-roadmap)
12. [Business Model](#business-model)
13. [Competitive Landscape](#competitive-landscape)
14. [Vertical Opportunities](#vertical-opportunities)
15. [Future Considerations](#future-considerations)

---

## Problem Statement

### The Static Knowledge Problem

Current Graph RAG implementations suffer from a fundamental limitation: they treat knowledge graphs as static artifacts. When you build a knowledge graph today, you capture the state of the world at this moment. Tomorrow, when things change, you have two options:

1. **Rebuild everything**: Expensive, loses historical context
2. **Incrementally update**: Lose track of what changed and why

Neither approach preserves the **evolution narrative**—the story of how knowledge transformed over time.

### Real-World Impact

**Software Development (Vibe Coding):**
When an LLM assists with code, it needs to understand not just the current codebase, but:
- What has changed recently?
- Why were certain architectural decisions made?
- How did this module evolve?
- What was removed and why?

Currently, LLMs must parse commit histories linearly, losing context as conversations grow.

**SEO and Competitive Intelligence:**
- When did competitor X start ranking for keyword Y?
- How has our backlink profile evolved?
- What content changes correlated with ranking improvements?

**Knowledge Management:**
- How has our understanding of topic X evolved?
- What information was deprecated and why?
- When did conflicting information enter the knowledge base?

### The Missing Dimension

The missing dimension is **time**—not as metadata, but as a navigable axis. Users should be able to:
- Query any point in history
- Understand the delta between states
- See the evolution of specific entities
- Access semantic summaries of changes

---

## Core Concepts

### Branes

A **Brane** is a complete snapshot of the knowledge graph at a specific point in time. Inspired by string theory's concept of higher-dimensional membranes, each Brane contains:

| Component | Description |
|-----------|-------------|
| **Entities** | All nodes in the graph with their properties |
| **Relationships** | All edges connecting entities |
| **Communities** | Clusters of related entities (user-defined or auto-detected) |
| **Embeddings** | Vector representations for semantic search |
| **Reports** | Semantic summaries (Brane Report summarizes the state) |
| **Metadata** | Timestamp, name, external references (git commit, etc.) |

Branes are **event-driven**—created when meaningful changes occur:
- Code: Each commit or PR merge
- SEO: Daily/weekly crawl completion
- Knowledge base: Document updates

### Strings

A **String** connects two Branes, capturing the transformation between states. Unlike simple diffs, Strings are rich objects containing:

| Component | Description |
|-----------|-------------|
| **Structural Changes** | Added, modified, deleted, renamed entities |
| **Relationship Changes** | New connections, removed connections |
| **Community Evolution** | Splits, merges, births, deaths of communities |
| **Field-Level Diffs** | Granular property changes |
| **String Report** | Semantic summary of what changed and why |
| **External References** | Links to source events (commits, crawl logs) |

Strings are **automatically computed** when a new Brane is created. The structural diff is always available; semantic reports are added by users (OSS) or generated by LLMs (BraneRAG).

### Entity Lifecycle

Entities have a lifecycle tracked across Branes:

```
created → active → modified → ... → deleted (ghost)
```

**Ghost Nodes**: Deleted entities are soft-deleted and remain queryable as "ghosts." This preserves context—knowing what *used to exist* is valuable information.

```
Brane 1    Brane 2    Brane 3    Brane 4
   ●          ●          ●          ◌      (entity A)
 created    active    modified   deleted
                                  (ghost)
```

### Visual Model

```
┌─────────────────────────────────────────────────────────────────────┐
│                    TEMPORAL GRAPH STRUCTURE                         │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│   Brane₀        Brane₁        Brane₂        Brane₃                 │
│   ┌─────┐       ┌─────┐       ┌─────┐       ┌─────┐                │
│   │ ● ● │       │ ● ● │       │ ● ● │       │ ● ● │                │
│   │  ╲  │       │ ●╲● │       │●╲●╲●│       │●╲●╲●│                │
│   │   ● │       │  ╲● │       │ ╲●╲●│       │●╲●╲●│                │
│   └─────┘       └─────┘       └─────┘       └─────┘                │
│       │             │             │             │                   │
│       └──String₀₁───┴──String₁₂───┴──String₂₃───┘                  │
│          +2 nodes      +3 nodes      modified                       │
│          +1 edge       +5 edges      community                      │
│                                      split                          │
│                                                                     │
│   Each Brane: Complete graph state + communities + reports          │
│   Each String: Diff + change narrative + external refs              │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Differentiation

### Comparison with Existing Solutions

| Feature | Neo4j | Microsoft GraphRAG | BraneDB |
|---------|-------|-------------------|---------|
| Graph storage | ✓ | ✓ | ✓ |
| Community detection | Plugin | ✓ Built-in | ✓ Pluggable |
| Semantic reports | ✗ | ✓ LLM-generated | ✓ User/LLM |
| **Temporal snapshots** | ✗ | ✗ | ✓ **Branes** |
| **Rich diffs** | ✗ | ✗ | ✓ **Strings** |
| **Time-travel queries** | ✗ | ✗ | ✓ |
| **Entity timeline** | ✗ | ✗ | ✓ |
| **Ghost nodes** | ✗ | ✗ | ✓ |
| Embedded (no server) | ✗ | ✗ | ✓ SQLite |

### The Temporal Advantage

**Static Graph RAG Query:**
> "What is the authentication module?"

Returns: Current state of auth module and related entities.

**Temporal Graph RAG Query:**
> "What is the authentication module and how has it evolved?"

Returns:
- Current state with full context
- Timeline of changes (added OAuth, then 2FA, renamed classes)
- String reports explaining each evolution
- Ghost nodes (deprecated approaches)
- Community evolution (auth split into auth-core + auth-oauth)

This richer context enables LLMs to:
- Understand *why* code is structured a certain way
- Avoid repeating past mistakes
- Build on established patterns
- Identify volatile vs stable components

---

## Architecture

### System Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                         APPLICATION LAYER                        │
├─────────────────────────────────────────────────────────────────┤
│  Visualizer    │    RAG Pipeline    │    Custom Apps            │
│  (React/D3)    │    (LangChain/etc) │    (User code)            │
└───────┬────────┴─────────┬──────────┴──────────┬────────────────┘
        │                  │                     │
        ▼                  ▼                     ▼
┌─────────────────────────────────────────────────────────────────┐
│                         BRANEDB API                              │
├─────────────────────────────────────────────────────────────────┤
│  Collections  │  Documents  │  Branes  │  Strings  │  Reports   │
│  (CRUD)       │  (CRUD)     │  (CRUD)  │  (Query)  │  (CRUD)    │
├─────────────────────────────────────────────────────────────────┤
│                      QUERY ENGINE                                │
├─────────────────────────────────────────────────────────────────┤
│  Point-in-Time  │  Timeline  │  Diff  │  Graph    │  Search     │
│  Queries        │  Queries   │  Comp  │  Traversal│  (FTS+Vec)  │
└───────┬─────────┴─────┬──────┴────┬───┴─────┬─────┴──────┬──────┘
        │               │           │         │            │
        ▼               ▼           ▼         ▼            ▼
┌─────────────────────────────────────────────────────────────────┐
│                      STORAGE ENGINE                              │
├─────────────────────────────────────────────────────────────────┤
│  _collections  │  _branes  │  _document_states  │  _strings     │
│  _documents    │  _edges   │  _brane_reports    │  _string_rpts │
└─────────────────────────────────────────────────────────────────┘
                              │
                              ▼
                    ┌─────────────────┐
                    │     SQLite      │
                    │   (Embedded)    │
                    └─────────────────┘
```

### Storage Strategy: Copy-on-Write

To balance storage efficiency with query performance:

1. **HEAD Brane**: Always fully materialized for fast current-state queries
2. **Historical Branes**: Store only deltas (changed/added/deleted docs)
3. **Materialization Points**: Every N branes, store full state for faster historical queries

```
Brane 1: [A, B, C]           ← Full (first brane)
Brane 2: [Δ: +D, B*]         ← Delta only
Brane 3: [Δ: +E, -C]         ← Delta only
Brane 4: [A, B*, D, E]       ← Full (materialization point)
Brane 5: [Δ: A*, +F]         ← Delta only
Brane 6: [A*, B*, D, E, F]   ← HEAD (always full)
```

**Query Resolution:**
```
get(doc_id, brane_id):
  1. Check brane for doc → found? return
  2. Walk to parent brane → repeat
  3. Stop at materialization point or first brane
```

---

## Data Model

### Schema

```sql
-- Brane snapshots
CREATE TABLE _branes (
  collection      TEXT NOT NULL,
  brane_id        TEXT NOT NULL,
  parent_id       TEXT,                    -- NULL for first brane
  branch          TEXT DEFAULT 'main',     -- For future branching
  created_at      INTEGER NOT NULL,
  metadata        TEXT,                    -- JSON: name, description, refs
  PRIMARY KEY (collection, brane_id),
  FOREIGN KEY (collection, parent_id)
    REFERENCES _branes(collection, brane_id)
);

-- Document state per brane (copy-on-write)
CREATE TABLE _document_states (
  collection      TEXT NOT NULL,
  brane_id        TEXT NOT NULL,
  doc_id          TEXT NOT NULL,
  state           TEXT NOT NULL,           -- 'active' | 'deleted'
  data            TEXT,                    -- JSON (NULL = inherit from parent)
  PRIMARY KEY (collection, brane_id, doc_id),
  FOREIGN KEY (collection, brane_id)
    REFERENCES _branes(collection, brane_id)
);

-- Edge state per brane
CREATE TABLE _edge_states (
  collection      TEXT NOT NULL,
  brane_id        TEXT NOT NULL,
  source          TEXT NOT NULL,
  target          TEXT NOT NULL,
  edge_type       TEXT NOT NULL,
  state           TEXT NOT NULL,           -- 'active' | 'deleted'
  PRIMARY KEY (collection, brane_id, source, target, edge_type),
  FOREIGN KEY (collection, brane_id)
    REFERENCES _branes(collection, brane_id)
);

-- String diffs (auto-computed)
CREATE TABLE _strings (
  collection      TEXT NOT NULL,
  from_brane      TEXT NOT NULL,
  to_brane        TEXT NOT NULL,
  doc_id          TEXT NOT NULL,
  operation       TEXT NOT NULL,           -- 'created'|'modified'|'deleted'|'renamed'
  old_data        TEXT,                    -- JSON (NULL for created)
  new_data        TEXT,                    -- JSON (NULL for deleted)
  field_changes   TEXT,                    -- JSON: {"field": {"old": x, "new": y}}
  PRIMARY KEY (collection, from_brane, to_brane, doc_id)
);

-- User/LLM-provided brane reports
CREATE TABLE _brane_reports (
  collection      TEXT NOT NULL,
  brane_id        TEXT NOT NULL,
  report_type     TEXT NOT NULL,           -- 'summary' | 'community:X' | custom
  content         TEXT NOT NULL,           -- JSON
  created_at      INTEGER NOT NULL,
  PRIMARY KEY (collection, brane_id, report_type)
);

-- User/LLM-provided string reports
CREATE TABLE _string_reports (
  collection      TEXT NOT NULL,
  from_brane      TEXT NOT NULL,
  to_brane        TEXT NOT NULL,
  report_type     TEXT NOT NULL,
  content         TEXT NOT NULL,           -- JSON
  created_at      INTEGER NOT NULL,
  PRIMARY KEY (collection, from_brane, to_brane, report_type)
);

-- Indexes for efficient queries
CREATE INDEX idx_branes_time ON _branes(collection, created_at);
CREATE INDEX idx_doc_states_doc ON _document_states(collection, doc_id);
CREATE INDEX idx_strings_doc ON _strings(collection, doc_id);
```

### Data Structures

```typescript
interface Brane {
  id: string;
  parentId: string | null;
  branch: string;
  createdAt: number;
  metadata: {
    name?: string;
    description?: string;
    gitCommit?: string;
    [key: string]: any;
  };
}

interface DocumentState {
  docId: string;
  state: 'active' | 'deleted';
  data: Record<string, any> | null;
}

interface StringChange {
  docId: string;
  operation: 'created' | 'modified' | 'deleted' | 'renamed';
  oldData: Record<string, any> | null;
  newData: Record<string, any> | null;
  fieldChanges: Record<string, { old: any; new: any }>;
}

interface String {
  fromBrane: string;
  toBrane: string;
  changes: StringChange[];
  summary?: {
    created: number;
    modified: number;
    deleted: number;
  };
}

interface BraneReport {
  type: string;
  content: {
    title?: string;
    summary?: string;
    communities?: string[];
    entities?: number;
    [key: string]: any;
  };
}

interface StringReport {
  type: string;
  content: {
    title?: string;
    highlights?: string[];
    breakingChanges?: boolean;
    [key: string]: any;
  };
}
```

---

## Metadata-Only Storage

### Philosophy: Index, Not Mirror

BraneDB functions as a **semantic index layer** over source control systems, not a mirror. We store structure and references; GitHub/GitLab remains the source of truth for actual content.

### What We Store vs Link

```
┌─────────────────────────────────────────────────────────────────────┐
│                         BraneDB Storage Model                        │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  STORE (Metadata + Structure)         LINK (Source of Truth)        │
│  ─────────────────────────────        ──────────────────────        │
│                                                                     │
│  Entity: {                            →  github.com/org/repo/       │
│    id: "AuthService",                    blob/abc123/src/auth.ts#L42│
│    type: "class",                                                   │
│    file_path: "src/auth.ts",                                        │
│    line_start: 42,                                                  │
│    line_end: 156,                                                   │
│    signature: "class AuthService",                                  │
│    commit_sha: "abc123",              →  github.com/org/repo/       │
│    embedding: [0.12, ...],               commit/abc123              │
│  }                                                                  │
│                                                                     │
│  Relationship: {                                                    │
│    source: "AuthService",                                           │
│    target: "OAuth2Provider",                                        │
│    type: "imports",                                                 │
│  }                                                                  │
│                                                                     │
│  Brane: {                             →  github.com/org/repo/       │
│    id: "brane_xyz",                      pull/42                    │
│    pr_number: 42,                                                   │
│    commit_sha: "def456",                                            │
│  }                                                                  │
│                                                                     │
│  String: {                            →  github.com/org/repo/       │
│    from: "brane_a",                      compare/abc123...def456    │
│    to: "brane_b",                                                   │
│    changes: [...],                                                  │
│  }                                                                  │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

### Stored Data Categories

**Structural Metadata:**
- Entity names, types, signatures (function/class declarations)
- File paths + line numbers (start/end)
- Relationships (imports, calls, extends, implements)

**Semantic Layer:**
- Vector embeddings (computed from signatures + context)
- Community assignments
- LLM-generated reports and summaries

**Temporal Layer:**
- Branes with commit/PR references
- Strings with change summaries
- Entity lifecycle (created, modified, deleted)

**External References (Links):**
- Commit SHAs → GitHub commit URLs
- PR numbers → GitHub PR URLs
- Line references → GitHub blob URLs with anchors
- Compare links → GitHub compare URLs for diffs

### Benefits

| Concern | How This Architecture Helps |
|---------|----------------------------|
| **Security** | No code stored = no code to leak |
| **Compliance** | "We index structure, not content" - simpler audits |
| **Storage** | Orders of magnitude smaller footprint |
| **Freshness** | Links always point to current source of truth |
| **Trust** | Easier adoption by security-conscious organizations |
| **Legal** | No intellectual property hosting concerns |

### Ghost Nodes and Deleted Content

When code is deleted, GitHub retains it in history. Ghost nodes link to the last commit where the entity existed:

```typescript
ghost: {
  id: "OldTokenValidator",
  deletedAtBrane: "brane_5",
  lastKnown: {
    commit: "xyz789",
    path: "src/auth/token.ts",
    lines: [10, 45],
    url: "https://github.com/org/repo/blob/xyz789/src/auth/token.ts#L10-L45"
  }
}
```

History is preserved without storing any actual code content.

---

## Embedding Strategy

### The Challenge

If we don't store code, what do we embed for semantic search?

### Approach: Fetch-Embed-Discard (Default)

For convenience and ease of use, BraneRAG uses a "fetch-embed-discard" approach:

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│   GitHub    │────▶│   Fetch     │────▶│  Generate   │────▶│   Store     │
│   Content   │     │   Code      │     │  Embedding  │     │  Embedding  │
└─────────────┘     └─────────────┘     └─────────────┘     └─────────────┘
                           │                                       │
                           ▼                                       ▼
                    ┌─────────────┐                         ┌─────────────┐
                    │   Discard   │                         │  Embedding  │
                    │   Code      │                         │  Vector     │
                    └─────────────┘                         │  [0.12,...] │
                                                            └─────────────┘
```

**Process:**
1. Fetch code content from GitHub temporarily
2. Build context string: signature + relationships + file context
3. Generate embedding via embedding model
4. Store embedding vector only
5. Discard original code content

**Embedding Input Example:**
```
"class AuthService in src/auth/AuthService.ts
 implements IAuthProvider
 imports: OAuth2Provider, TokenValidator, UserRepository
 exports: authenticate(), validateToken(), refreshSession()
 community: auth-core
 description: Main authentication service handling OAuth and session management"
```

The embedding captures semantic meaning without retaining the actual implementation.

### Enterprise Option: User-Provided Embeddings

For organizations with strict data policies, BraneRAG supports user-provided embeddings:

```
┌─────────────────────────────────────────────────────────────────────┐
│                    Enterprise Embedding Flow                         │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  Customer Infrastructure              BraneRAG Service              │
│  ────────────────────────            ─────────────────              │
│                                                                     │
│  ┌─────────────┐                                                    │
│  │   Private   │                                                    │
│  │    Repo     │                                                    │
│  └──────┬──────┘                                                    │
│         │                                                           │
│         ▼                                                           │
│  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐           │
│  │   Parse     │────▶│  Embedding  │────▶│   Upload    │──────────▶│
│  │  Structure  │     │   Model     │     │  Metadata + │           │
│  └─────────────┘     │  (on-prem)  │     │  Embeddings │           │
│                      └─────────────┘     └─────────────┘           │
│                                                                     │
│  Code never leaves customer infrastructure                          │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

**Benefits:**
- Code never leaves customer's infrastructure
- Customer controls embedding model choice
- Full compliance with data residency requirements
- BraneRAG only receives metadata + pre-computed vectors

**API:**
```typescript
// Enterprise: Push pre-computed embeddings
await branerag.pushEntities('my-repo', [
  {
    id: 'AuthService',
    type: 'class',
    signature: 'class AuthService implements IAuthProvider',
    filePath: 'src/auth/AuthService.ts',
    lines: [42, 156],
    relationships: ['imports:OAuth2Provider', 'imports:TokenValidator'],
    embedding: [0.12, -0.34, 0.56, ...],  // Pre-computed by customer
  },
  // ...
]);
```

### Embedding Model Options

| Tier | Model | Use Case |
|------|-------|----------|
| **Default** | OpenAI text-embedding-3-small | Cost-effective, good quality |
| **Premium** | OpenAI text-embedding-3-large | Higher dimensional, better quality |
| **Enterprise** | Customer-provided | Full control, on-premises |

---

## API Design

### Design Principles

1. **Backward Compatible**: Existing API works unchanged (operates on HEAD)
2. **Explicit Commits**: Users control when branes are created
3. **Automatic Diffs**: Strings computed automatically, never manual
4. **Temporal Modifiers**: `.at(braneId)` chains for point-in-time queries

### Collection Management

```typescript
// Enable temporal features on a collection
db.enableBranes(collection: string): void

// Check if collection has branes enabled
db.hasBranes(collection: string): boolean

// Disable branes (requires migration)
db.disableBranes(collection: string): void
```

### Brane Operations

```typescript
// Create a new brane from current working state
db.commitBrane(collection: string, options?: {
  name?: string;
  description?: string;
  metadata?: Record<string, any>;
}): string  // Returns brane_id

// List branes
db.listBranes(collection: string, options?: {
  branch?: string;
  limit?: number;
  offset?: number;
}): Brane[]

// Get specific brane
db.getBrane(collection: string, braneId: string): Brane

// Get HEAD brane
db.getHeadBrane(collection: string): Brane

// Get brane at specific time
db.getBraneAtTime(collection: string, timestamp: number): Brane
```

### Document Operations (Temporal)

```typescript
// Standard operations (work on HEAD)
db.get(collection, docId): Document
db.upsert(collection, docId, data): void
db.delete(collection, docId): void

// Point-in-time operations
db.at(braneId).get(collection, docId): Document
db.at(braneId).search(collection, query, options): SearchResult
db.at(braneId).expand(collection, seeds, options): Subgraph

// Convenience: query by timestamp
db.atTime(timestamp).get(collection, docId): Document
```

### String Operations

```typescript
// Get string (diff) between two branes
db.getString(collection: string, fromBrane: string, toBrane: string): String

// Get entity timeline across all branes
db.getTimeline(collection: string, docId: string, options?: {
  braneRange?: [string, string];  // Limit to range
  includeData?: boolean;          // Include full doc data
}): TimelineEntry[]

interface TimelineEntry {
  braneId: string;
  timestamp: number;
  state: 'created' | 'active' | 'modified' | 'deleted';
  data?: Record<string, any>;
  changes?: Record<string, { old: any; new: any }>;
}
```

### Report Operations

```typescript
// Brane reports (user-provided)
db.setBraneReport(collection, braneId, reportType, content): void
db.getBraneReport(collection, braneId, reportType): BraneReport | null
db.listBraneReports(collection, braneId): BraneReport[]

// String reports (user-provided)
db.setStringReport(collection, fromBrane, toBrane, reportType, content): void
db.getStringReport(collection, fromBrane, toBrane, reportType): StringReport | null
```

### Graph Operations (Temporal)

```typescript
// Standard graph expansion (HEAD)
db.expand(collection, seeds, options): Subgraph

// Temporal graph expansion with history
db.expandWithHistory(collection: string, seeds: string[], options: {
  depth?: number;
  braneRange?: [string, string] | 'all';
  includeGhosts?: boolean;
  includeStrings?: boolean;
}): TemporalSubgraph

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
  }[];

  // Deleted entities still relevant to query
  ghosts: {
    docId: string;
    deletedAtBrane: string;
    lastData: Record<string, any>;
  }[];
}
```

---

## BraneRAG SaaS

### Overview

BraneRAG is the commercial SaaS offering built on BraneDB, providing a complete "connect and go" solution for temporal code intelligence.

```
┌─────────────────────────────────────────────────────────────────────┐
│                        BraneRAG SaaS Architecture                    │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│   ┌──────────┐      ┌───────────────┐      ┌──────────────────┐    │
│   │  GitHub  │ ───▶ │  BraneRAG     │ ───▶ │  Temporal Graph  │    │
│   │  GitLab  │      │  Ingestion    │      │  (Branes/Strings)│    │
│   └──────────┘      └───────────────┘      └────────┬─────────┘    │
│                            │                        │               │
│                     ┌──────┴──────┐                 │               │
│                     │ LLM Service │                 │               │
│                     │ (Communities│                 │               │
│                     │  + Reports) │                 │               │
│                     └─────────────┘                 │               │
│                                                     │               │
│              ┌──────────────────────────────────────┤               │
│              │                    │                 │               │
│              ▼                    ▼                 ▼               │
│      ┌─────────────┐      ┌─────────────┐   ┌─────────────┐        │
│      │ Visualizer  │      │  REST API   │   │  MCP Server │        │
│      │ (Web UI)    │      │             │   │             │        │
│      └─────────────┘      └─────────────┘   └─────────────┘        │
│              │                    │                 │               │
│              ▼                    ▼                 ▼               │
│         Humans              OpenAI/Custom      Claude Code         │
│                             Integrations       AI Assistants       │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

### GitHub Integration

**Connect Flow:**
1. User authenticates via GitHub OAuth
2. Selects repositories to index
3. BraneRAG clones repo history (temporarily)
4. Parses code structure (AST analysis per language)
5. Extracts entities, relationships, creates initial brane
6. Generates embeddings (fetch-embed-discard)
7. LLM generates community reports
8. Webhook registered for future updates

**Sync Modes:**
| Mode | Trigger | Brane Creation |
|------|---------|----------------|
| **PR Merge** | Webhook on merge to main | One brane per PR |
| **Daily** | Scheduled job | One brane per day |
| **Manual** | User-triggered | On-demand snapshot |

**Extracted Data:**

| Source | Entities | Relationships |
|--------|----------|---------------|
| Code (AST) | Files, Classes, Functions, Modules, Interfaces | imports, calls, extends, implements |
| Git | Commits, Branches, Tags | parent_of, merged_to, tagged_at |
| GitHub | PRs, Issues, Authors, Reviews | authored_by, reviewed_by, closes, references |

### Community Detection

**Hybrid Approach:**

```
┌─────────────────────────────────────────────────────────────────────┐
│                    Community Detection Pipeline                      │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  Stage 1: Structural (Instant)                                      │
│  ─────────────────────────────                                      │
│  • Directory-based: src/auth/* → "auth"                             │
│  • Language-aware: Python packages, JS modules, Go packages         │
│  • Dependency clustering                                            │
│                                                                     │
│           ▼                                                         │
│                                                                     │
│  Stage 2: Semantic Refinement (LLM)                                 │
│  ─────────────────────────────────                                  │
│  • Split: "auth" → "auth-core", "auth-oauth"                        │
│  • Merge: "utils", "helpers" → "shared-utilities"                   │
│  • Cross-cutting: "All payment-related code"                        │
│  • Naming: Human-readable community names                           │
│                                                                     │
│           ▼                                                         │
│                                                                     │
│  Stage 3: Report Generation (LLM)                                   │
│  ────────────────────────────────                                   │
│  • Community summaries                                              │
│  • Brane reports (state of the codebase)                            │
│  • String reports (what changed and why)                            │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

### Access Interfaces

#### REST API

Standard HTTP API for custom integrations:

```typescript
// Search entities
GET /api/v1/repos/{repo}/search?q=auth&limit=10

// Get entity with history
GET /api/v1/repos/{repo}/entities/{id}?includeTimeline=true

// Get graph expansion
POST /api/v1/repos/{repo}/expand
{
  "seeds": ["AuthService"],
  "depth": 2,
  "includeGhosts": true,
  "braneRange": "all"
}

// Get string (diff) between branes
GET /api/v1/repos/{repo}/strings/{fromBrane}/{toBrane}

// List branes
GET /api/v1/repos/{repo}/branes?limit=20
```

**OpenAI Function Calling Integration:**
```json
{
  "name": "search_codebase",
  "description": "Search the codebase knowledge graph",
  "parameters": {
    "query": "authentication",
    "includeHistory": true,
    "depth": 2
  }
}
```

#### MCP Server (Model Context Protocol)

Native integration with Claude and MCP-compatible AI assistants:

```typescript
// MCP Tool Definitions
{
  tools: [
    {
      name: "branerag_search",
      description: "Search codebase for entities matching query",
      inputSchema: {
        query: { type: "string" },
        limit: { type: "number", default: 10 }
      }
    },
    {
      name: "branerag_expand",
      description: "Get entity with relationships and history",
      inputSchema: {
        entityId: { type: "string" },
        depth: { type: "number", default: 2 },
        includeTimeline: { type: "boolean", default: true }
      }
    },
    {
      name: "branerag_recent_changes",
      description: "Get recent changes to the codebase",
      inputSchema: {
        days: { type: "number", default: 7 },
        entityFilter: { type: "string", optional: true }
      }
    },
    {
      name: "branerag_string_report",
      description: "Get summary of changes between two points",
      inputSchema: {
        fromBrane: { type: "string" },
        toBrane: { type: "string" }
      }
    }
  ]
}
```

**Claude Code Integration Example:**
```
User: "Help me understand the auth module"

Claude: [calls branerag_search({ query: "auth" })]
        [calls branerag_expand({ entityId: "AuthService", depth: 2, includeTimeline: true })]

Claude: "The auth module centers around AuthService (src/auth/AuthService.ts:42).

It has evolved significantly over the past month:
- Day 1: Basic username/password authentication
- Day 12: Added OAuth2 support (PR #42)
- Day 18: Added 2FA via TOTP (PR #47)

Current structure:
- AuthService (main entry point)
  ├── OAuth2Provider (handles external auth)
  ├── TokenValidator (JWT validation)
  └── SessionManager (session handling)

The deprecated TokenValidator at src/auth/legacy/token.ts was removed in PR #47.

[View AuthService on GitHub](https://github.com/...)"
```

#### Visualizer (Web UI)

Interactive web interface for human exploration:

**Features:**
- Real-time graph visualization (D3.js/WebGL)
- Timeline scrubber for temporal navigation
- Entity search with autocomplete
- Community highlighting
- Ghost node toggle
- String report tooltips
- Direct links to GitHub for code viewing

**Access:**
```
https://app.branerag.com/repos/{org}/{repo}/visualize
```

### API Response Format

All interfaces return consistent data shapes with GitHub links:

```typescript
// Entity response
{
  entity: {
    id: "AuthService",
    type: "class",
    signature: "class AuthService implements IAuthProvider",
    community: "auth-core",

    // Links to GitHub (never actual code)
    source: {
      provider: "github",
      repo: "org/repo",
      path: "src/auth/AuthService.ts",
      lines: [42, 156],
      commit: "abc123",
      url: "https://github.com/org/repo/blob/abc123/src/auth/AuthService.ts#L42-L156"
    }
  },

  relationships: [
    { type: "imports", target: "OAuth2Provider", targetUrl: "https://..." },
    { type: "imports", target: "TokenValidator", targetUrl: "https://..." }
  ],

  timeline: [
    {
      brane: "brane_1",
      timestamp: 1703654321,
      state: "created",
      pr: { number: 41, url: "https://github.com/org/repo/pull/41" }
    },
    {
      brane: "brane_2",
      timestamp: 1703740721,
      state: "modified",
      pr: { number: 42, url: "https://github.com/org/repo/pull/42" },
      stringReport: {
        title: "OAuth Integration",
        highlights: ["Added OAuth2 provider support", "Refactored for extensibility"]
      }
    }
  ]
}
```

### Pricing Model

| Tier | Repos | Features | Price |
|------|-------|----------|-------|
| **Free** | 1 public repo | Structural communities, basic visualizer, 100 API calls/day | $0 |
| **Pro** | 5 repos | LLM communities/reports, full API, MCP, 10k calls/day | $29/mo |
| **Team** | 20 repos | Team features, SSO, priority support, 100k calls/day | $99/mo |
| **Enterprise** | Unlimited | On-prem option, user-provided embeddings, SLA, dedicated support | Custom |

**Metered Add-ons:**
- Additional repos: $5/repo/month
- Additional API calls: $0.001/call beyond tier limit
- History depth beyond 1 year: $10/repo/month

---

## User Experience

### Visualizer Integration

The temporal graph model enables a powerful visualization experience:

```
┌─────────────────────────────────────────────────────────────────────┐
│  BraneDB Visualizer                                          [─][□][×]│
├─────────────────────────────────────────────────────────────────────┤
│  Search: [authenticateUser________________] [🔍]                     │
├─────────────────────────────────────────────────────────────────────┤
│                                                                     │
│  ┌─ Timeline ─────────────────────────────────────────────────────┐ │
│  │                                                                │ │
│  │  Day 1    Day 2    Day 3    Day 4    Day 5    Day 6    Day 7  │ │
│  │    ●────────●────────●────────●────────●────────●────────●    │ │
│  │    │        │        │                 │                 │    │ │
│  │  created  active  modified          modified          current │ │
│  │                                                                │ │
│  │  [Hover: Day 3 → Day 4]                                       │ │
│  │  ┌──────────────────────────────────┐                         │ │
│  │  │ String Report:                   │                         │ │
│  │  │ • Added OAuth2 provider support  │                         │ │
│  │  │ • Commit: abc123                 │                         │ │
│  │  └──────────────────────────────────┘                         │ │
│  └────────────────────────────────────────────────────────────────┘ │
│                                                                     │
│  ┌─ Graph (Day 7 - Current) ──────────────────────────────────────┐ │
│  │                                                                │ │
│  │              ┌─────────────┐                                   │ │
│  │              │ AuthService │ ← renamed from Auth               │ │
│  │              └──────┬──────┘                                   │ │
│  │           ┌─────────┼─────────┐                                │ │
│  │           ▼         ▼         ▼                                │ │
│  │     ┌─────────┐ ┌───────┐ ┌───────┐                           │ │
│  │     │  OAuth  │ │ Login │ │◌Token │ ← ghost (deleted Day 5)   │ │
│  │     └─────────┘ └───────┘ └───────┘                           │ │
│  │                                                                │ │
│  └────────────────────────────────────────────────────────────────┘ │
│                                                                     │
│  [◀ Day 6] [Day 7 ▶]  [⏱ Time Travel Mode]                         │
│                                                                     │
└─────────────────────────────────────────────────────────────────────┘
```

### Interaction Model

| Action | Result |
|--------|--------|
| **Search entity** | Highlights in current graph + shows timeline |
| **Hover timeline point** | Preview that brane's state |
| **Click timeline point** | Switch active view to that brane |
| **Hover string segment** | Show string report tooltip |
| **Click string segment** | Expand string details panel |
| **Toggle ghosts** | Show/hide deleted entities |
| **Time travel mode** | Smooth animation between branes |

### RAG Integration

The same data model that powers the UI serves RAG queries:

```typescript
// LLM asks: "Help me understand the auth module"
async function ragQuery(question: string) {
  // 1. Find relevant entities
  const searchResults = await db.search('codebase', 'auth');

  // 2. Get current context with history
  const context = await db.expandWithHistory('codebase',
    searchResults.map(r => r.id),
    { depth: 2, braneRange: 'all', includeGhosts: true }
  );

  // 3. Get recent string reports
  const recentStrings = context.strings.slice(-3);
  const reports = await Promise.all(
    recentStrings.map(s =>
      db.getStringReport('codebase', s.from, s.to, 'summary')
    )
  );

  // 4. Build rich prompt
  return {
    currentState: context.nodes,
    relationships: context.edges,
    history: context.branes,
    recentChanges: reports,
    deletedContext: context.ghosts
  };
}
```

---

## Implementation Roadmap

### Phase 1: Core Infrastructure (Foundation)

**Goal:** Basic brane/string functionality working end-to-end

- [ ] Schema additions (_branes, _document_states, _strings, etc.)
- [ ] `enableBranes()` / `hasBranes()` collection management
- [ ] `commitBrane()` with automatic string computation
- [ ] `at(braneId)` modifier for point-in-time queries
- [ ] Basic `getTimeline()` for single entity
- [ ] `getString()` between two branes

**Deliverable:** Can create branes, query historically, see diffs

### Phase 2: Storage Optimization

**Goal:** Efficient storage for large histories

- [ ] Copy-on-write storage (only store deltas)
- [ ] Materialization points (full snapshots every N branes)
- [ ] Query optimization for historical lookups
- [ ] Index tuning for temporal queries

**Deliverable:** Production-ready storage performance

### Phase 3: Reports API

**Goal:** Support for semantic reports

- [ ] `setBraneReport()` / `getBraneReport()`
- [ ] `setStringReport()` / `getStringReport()`
- [ ] Report schema validation
- [ ] Report querying (list, filter)

**Deliverable:** Users can attach semantic meaning to branes/strings

### Phase 4: Advanced Queries

**Goal:** Rich temporal graph operations

- [ ] `expandWithHistory()` for UI support
- [ ] Ghost node handling in all queries
- [ ] Cross-brane entity resolution
- [ ] Temporal search (search across all branes)

**Deliverable:** Full visualizer support

### Phase 5: Performance & Polish

**Goal:** Production hardening

- [ ] Bulk brane operations
- [ ] Streaming for large timelines
- [ ] Memory optimization
- [ ] Comprehensive testing

**Deliverable:** Production-ready release

### Future: Branching

**Goal:** Git-like branching for knowledge graphs

- [ ] Branch creation / checkout
- [ ] Branch listing / management
- [ ] Merge strategies
- [ ] Conflict resolution

**Deliverable:** Full version control for knowledge graphs

---

## Business Model

### Open Source: BraneDB

**What's Included:**
- Core graph database functionality (SQLite-based, embedded)
- Temporal infrastructure (branes, strings)
- Automatic structural diff computation
- Point-in-time queries via `.at(braneId)`
- Timeline queries for entity history
- Report storage/retrieval API (user-provided content)
- Basic visualizer component

**User Responsibility:**
- Parse their own source data (code, documents, etc.)
- Generate their own community detection
- Write their own brane/string reports
- Build their own LLM integration for RAG
- Host their own infrastructure

**Target Users:**
- Developers building custom knowledge graph applications
- Teams with specific requirements not met by SaaS
- Organizations requiring on-premises deployment
- Contributors to the BraneDB ecosystem

### Commercial: BraneRAG SaaS

**What's Included:**
- Full BraneDB functionality (managed)
- GitHub/GitLab integration (OAuth connect)
- Automatic code parsing (multi-language AST)
- LLM-powered community detection
- LLM-powered brane and string reports
- Embedding generation (fetch-embed-discard)
- REST API for custom integrations
- MCP Server for AI assistant integration
- Advanced web visualizer
- Webhook-based real-time sync

**Value Proposition:**
- **"Connect and Go"**: Link your repo, get instant temporal knowledge graph
- **AI-Native**: Built-in MCP server for Claude Code and other assistants
- **No Code Storage**: Metadata only, links to GitHub for content
- **Zero Infrastructure**: Fully managed SaaS

**Target Users:**
- Development teams wanting AI-assisted code understanding
- Organizations adopting AI coding assistants (Claude Code, Copilot, etc.)
- Teams needing codebase visualization and exploration tools
- Companies wanting temporal RAG without building infrastructure

### Pricing Strategy

| Tier | Target | Key Differentiators |
|------|--------|---------------------|
| **Free** | Individual developers, evaluation | 1 public repo, limited API |
| **Pro** | Small teams, indie developers | Multiple repos, full LLM features |
| **Team** | Growing companies | SSO, team management, higher limits |
| **Enterprise** | Large organizations | On-prem option, user-provided embeddings, SLA |

**Revenue Streams:**
1. **Subscription tiers**: Monthly/annual recurring
2. **Usage-based**: API calls beyond tier limits
3. **Add-ons**: Additional repos, extended history
4. **Enterprise services**: Custom deployment, support SLA

### Competitive Positioning

```
                    High LLM Intelligence
                           │
                           │
         BraneRAG ─────────┼───────── GitHub Copilot
         (temporal +       │          (no graph, no
          graph +          │           temporal)
          RAG)             │
                           │
    ───────────────────────┼───────────────────────
    Static                 │              Dynamic
    Graph                  │              Context
                           │
         Microsoft ────────┼
         GraphRAG          │
         (static           │
          snapshots)       │
                           │
                    Low LLM Intelligence
```

**Key Differentiator**: Temporal dimension + metadata-only storage + native AI integration

---

## Competitive Landscape

### Market Analysis

The temporal graph + RAG space is emerging but fragmented. No single solution combines full temporal versioning with LLM-powered semantic analysis. This creates a strategic window for BraneDB.

### Competitor Comparison

| Solution | Temporal Features | LLM/RAG | Primary Focus | Business Model |
|----------|-------------------|---------|---------------|----------------|
| **Microsoft GraphRAG** | ❌ Static snapshots | ✅ Strong | Research toolkit for document Q&A | Open-source (no commercial) |
| **Fluree** | ✅ Time-travel, immutable ledger | ⚠️ Partial (data prep) | Enterprise KG with auditability | Open-core + enterprise |
| **TerminusDB** | ✅ Git-like versioning | ❌ None | Data collaboration | Open-source + cloud |
| **XTDB** | ✅ Bitemporal | ❌ None | Audit logs, compliance | Open-source |
| **Zep/Graphiti** | ✅ Temporal KG | ✅ Strong | LLM conversation memory | Commercial SaaS |
| **Memgraph** | ❌ Real-time only | ⚠️ Adding | Real-time analytics | Commercial + community |
| **Neo4j** | ❌ Manual modeling | ⚠️ External | General-purpose graph | Open-core + cloud |
| **WhyHow** | ⚠️ LLM-filtered | ✅ Strong | Low-code KG for RAG | Startup (beta) |
| **BraneDB** | ✅ Branes + Strings | ✅ BraneRAG | **Temporal RAG + Semantic Diffs** | **OSS + Commercial** |

### Detailed Competitor Analysis

#### Microsoft GraphRAG
- **Positioning**: Research technique for building knowledge graphs from text
- **Strength**: Demonstrates LLM + graph synergy for better QA
- **Weakness**: No temporal dimension - treats knowledge as frozen
- **Threat Level**: Low (research project, not product)

#### Fluree
- **Positioning**: "Secure Knowledge Graph for Trusted AI"
- **Strength**: Time-travel queries, immutable ledger, DoD customers, Gartner Cool Vendor 2024
- **Weakness**: No semantic diffs, no LLM-generated reports
- **Threat Level**: Medium-High (could add LLM features)
- **Watch**: They have MCP server implementation already

#### TerminusDB
- **Positioning**: "Git for Data" - collaborative database
- **Strength**: Full version control with branching/merging
- **Weakness**: No AI/RAG capabilities
- **Threat Level**: Low (different focus)

#### Zep/Graphiti
- **Positioning**: Temporal KG for LLM agent memory
- **Strength**: Purpose-built for LLM context, benchmark results
- **Weakness**: Focused on conversation memory, not knowledge evolution
- **Threat Level**: Medium (closest competitor in temporal + LLM)
- **Differentiation**: BraneDB targets knowledge bases; Zep targets chat history

#### Neo4j
- **Positioning**: Market-leading general-purpose graph DB
- **Strength**: Massive adoption, ecosystem, enterprise trust
- **Weakness**: No native temporal features, requires manual versioning
- **Threat Level**: Low-Medium (would need significant investment to compete)

### BraneDB's Unique Position

```
                     Temporal Versioning
                            ▲
                            │
              Fluree ───────┼─────── BraneDB
              (time-travel  │        (Branes + Strings +
               but no       │         semantic diffs +
               semantic)    │         LLM reports)
                            │
    ────────────────────────┼────────────────────────
    No LLM                  │                Rich LLM
    Integration             │                Integration
                            │
              TerminusDB ───┼─────── Zep/Graphiti
              XTDB          │        (temporal but
              (versioning   │         chat-focused)
               but no AI)   │
                            │
                            ▼
                     Static/No Versioning
                     (Neo4j, Memgraph, MS GraphRAG)
```

**BraneDB occupies the unique quadrant**: Full temporal versioning + Rich LLM integration + Semantic understanding of changes.

### Competitive Moat: Semantic Diffs

The "String" concept is BraneDB's defensible differentiator:

> "Instead of just listing changed triples, a String summarizes *why* a community split or an entity was deprecated."

No competitor offers this. Fluree has time-travel but not semantic understanding. Zep has LLM integration but not knowledge evolution tracking. This "evolution narrative" capability is novel.

---

## Vertical Opportunities

Beyond software codebases and SEO, temporal RAG enables high-value applications across multiple verticals.

### Validated Verticals

| Vertical | Evolving Knowledge | BraneDB Value Proposition |
|----------|-------------------|---------------------------|
| **Legal** | Laws, regulations, contracts with amendments | Track statute changes, auto-diff versions, answer "How did Section X change?" |
| **Medical/Clinical** | Patient records, treatment guidelines | Patient timeline graphs, treatment evolution, predictive insights |
| **Financial/Regulatory** | Compliance rules, SEC filings, reports | Regulatory change tracking, automatic report diffs, audit trails |
| **Scientific Literature** | Research consensus, publication history | Track how understanding evolves, summarize field changes |

### Legal Vertical Deep Dive

**Market Signal**: Thomson Reuters built Westlaw's "Statutes Compare" - custom tool for law version diffs. This validates demand.

**Pain Points**:
- Lawyers spend hours manually comparing law versions
- Contract revisions need careful tracking
- Regulatory compliance requires historical state queries

**BraneDB Solution**:
```
Query: "Show changes to Section 10(b) between 2018 and 2021"

Response:
- Brane 2018-01: Original text [link to source]
- String 2019-06: Amendment added clause (c) [link to legislation]
- String 2021-03: Penalty amounts updated [link to legislation]
- Summary: "Two amendments strengthened enforcement provisions..."
```

**Go-to-Market**: Partner with legal tech companies or offer "BraneDB Legal" vertical solution.

### Medical Vertical Deep Dive

**Market Signal**: Research shows temporal KGs improve disorder prediction. WhyHow demonstrated medical transcript → temporal graph.

**Pain Points**:
- Patient history scattered across systems
- Treatment guidelines change; hard to track what was recommended when
- Clinical decision support needs temporal context

**BraneDB Solution**:
```
Query: "What interventions preceded improvement in patient's blood pressure?"

Response:
- Timeline of patient states (Branes)
- Medication changes (Strings with dates)
- Correlation with outcomes
- Links to relevant guidelines at each point in time
```

**Consideration**: HIPAA compliance, data sensitivity. Enterprise/on-prem deployment likely required.

### Vertical Expansion Strategy

```
Phase 1: Software Development (current)
         ↓
Phase 2: SEO / Competitive Intelligence
         ↓
Phase 3: Legal (proven demand, high value)
         ↓
Phase 4: Financial / Regulatory
         ↓
Phase 5: Medical (high value but complex compliance)
```

Each vertical can be served by the same core BraneDB + BraneRAG infrastructure with domain-specific:
- Parsers/connectors (law databases, medical records, financial filings)
- Community detection rules
- Report templates
- Compliance features

---

## Future Considerations

### Branching

Git-like branching enables:
- **What-if analysis**: Fork history, explore alternatives
- **Collaborative editing**: Team branches that merge
- **A/B testing**: Parallel knowledge states

```
                    ┌── Brane₂ₐ ── Brane₃ₐ  (experiment-a)
                    │
Brane₀ ── Brane₁ ──┤
                    │
                    └── Brane₂ᵦ ── Brane₃ᵦ  (experiment-b)
```

**Challenge:** Merge semantics for graphs are complex (entity conflicts, relationship reconciliation).

### Cross-Collection Strings

Track changes across related collections:
- Code changes → Documentation changes
- Schema changes → Data migration

### Real-Time Streaming

For applications needing live updates:
- Subscribe to string events
- Real-time visualization updates
- Streaming RAG context

### Distributed Architecture

For large-scale deployments:
- Sharded brane storage
- Distributed query execution
- Multi-region replication

---

## Appendix A: Glossary

| Term | Definition |
|------|------------|
| **Brane** | A snapshot of the knowledge graph at a point in time |
| **String** | The diff/transformation between two branes |
| **Ghost** | A soft-deleted entity that remains queryable for context |
| **HEAD** | The most recent brane (current state) |
| **Timeline** | The sequence of states for a single entity across branes |
| **Brane Report** | Semantic summary of a brane's state |
| **String Report** | Semantic summary of changes between branes |
| **Community** | A cluster of related entities within a brane |

---

## Appendix B: Example Workflows

### Software Development

```typescript
// Initial import
await db.bulkUpsert('repo', parseCodebase('./src'));
await db.commitBrane('repo', {
  name: 'Initial import',
  metadata: { gitCommit: 'abc123' }
});

// After PR merge
await db.bulkUpsert('repo', parseCodebase('./src'));
await db.commitBrane('repo', {
  name: 'PR #42: Add OAuth',
  metadata: { gitCommit: 'def456', pr: 42 }
});

// Generate report (BraneRAG or manual)
await db.setStringReport('repo', prevBrane, newBrane, 'summary', {
  title: 'OAuth Integration',
  highlights: [
    'Added OAuth2 provider abstraction',
    'Refactored AuthService for extensibility',
    'New dependencies: oauth2-client'
  ],
  breakingChanges: false
});
```

### SEO Monitoring

```typescript
// Daily crawl
await db.bulkUpsert('seo', todaysCrawlData);
await db.commitBrane('seo', {
  name: `Crawl ${new Date().toISOString()}`,
  metadata: { crawlId: 'xyz789' }
});

// Query: "What changed with competitor X?"
const timeline = await db.getTimeline('seo', 'competitor-x.com');
const recentStrings = await db.getString('seo', weekAgo, today);
```

---

## Appendix C: References

- Microsoft GraphRAG: https://github.com/microsoft/graphrag
- String Theory (conceptual inspiration): Branes and strings in M-theory
- Git data model: Commits, trees, and diffs

---

*Document Version: 0.3*
*Last Updated: December 2024*

---

## Changelog

### v0.3
- Added comprehensive "Competitive Landscape" section:
  - Detailed competitor comparison table (MS GraphRAG, Fluree, TerminusDB, XTDB, Zep, Neo4j, etc.)
  - Individual competitor analysis with threat levels
  - Market positioning quadrant
  - Competitive moat analysis (semantic diffs)
- Added "Vertical Opportunities" section:
  - Legal, Medical, Financial, Scientific verticals
  - Legal and Medical deep dives with market signals
  - Vertical expansion strategy
- Added references to external research and market validation

### v0.2
- Added "Metadata-Only Storage" architecture (no code stored, links to GitHub)
- Added "Embedding Strategy" section (fetch-embed-discard + enterprise option)
- Added comprehensive "BraneRAG SaaS" section with:
  - GitHub integration flow
  - Community detection pipeline
  - REST API specification
  - MCP Server integration
  - Pricing model
- Expanded "Business Model" with competitive positioning
- Updated executive summary with key architectural principle

### v0.1
- Initial design document
- Core concepts: Branes, Strings, Ghost nodes
- Basic architecture and data model
- API design
- Implementation roadmap
