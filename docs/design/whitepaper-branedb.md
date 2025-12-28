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

### Conceptual Overview

```mermaid
graph LR
    subgraph B1["BRANE 1 (Jan)"]
        A1[A] --> B1a[B]
        B1a --> C1[C]
    end

    subgraph B2["BRANE 2 (Feb)"]
        A2[A] --> B2a["B'"]
        B2a --> C2[C]
    end

    subgraph B3["BRANE 3 (Mar)"]
        A3["A'"] --> B3a["B'"]
        B3a -.-> C3["C (ghost)"]
    end

    B1 -->|"STRING 1→2<br/>B modified"| B2
    B2 -->|"STRING 2→3<br/>A modified, C deleted"| B3

    style C3 stroke-dasharray: 5 5
```

| SURFACE (Query Layer) | BULK (Graph Layer) |
|----------------------|-------------------|
| Full-text search | BFS expansion |
| Filtering | Path traversal |
| Sorting | PageRank |
| Faceting | Temporal overlay |

**Branes** capture point-in-time snapshots. **Strings** capture semantic transformations between them. **Ghosts** (dashed) preserve deleted entities for context. The **Surface** provides search/filter operations; the **Bulk** provides graph traversal—both work across time.

---

## Table of Contents

1. [Introduction](#1-introduction)
2. [Background & Problem Analysis](#2-background--problem-analysis)
3. [The BraneDB Model](#3-the-branedb-model)
4. [System Architecture](#4-system-architecture)
5. [Semantic Evolution Tracking](#5-semantic-evolution-tracking)
6. [BraneRAG: Integrated AI Pipeline](#6-branerag-integrated-ai-pipeline)
7. [Evaluation](#7-evaluation)
8. [Machine Learning Innovations](#8-machine-learning-innovations)
9. [Related Work](#9-related-work)
10. [Applications & Future Directions](#10-applications--future-directions)
11. [Conclusion](#11-conclusion)
12. [References](#12-references)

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

### 1.2 The Bigger Picture: Temporal Knowledge for AI Reasoning

As AI systems become more capable, they increasingly need to *reason* about the world—not just retrieve facts. This has profound implications:

**Grounded Reasoning**: LLMs are prone to hallucination when operating on their parametric knowledge alone. Knowledge graphs provide grounding, but static graphs force a choice: use stale facts or lose history. Temporal knowledge graphs enable grounded reasoning across time—the model can access what was true last month, understand what changed, and reason about trajectories.

**Auditability and Trust**: As AI systems make consequential decisions, organizations need to understand *why* recommendations were made. A temporal knowledge graph provides a complete audit trail: what knowledge was available, what had changed recently, and how that context influenced the output. This is essential for regulated industries and high-stakes applications.

**Alignment Through Context**: Aligned AI systems need to understand not just rules, but the *reasoning* behind them. When code was deprecated, why? When a policy changed, what motivated it? Temporal semantic diffs capture this reasoning, enabling AI systems to apply principles rather than blindly follow outdated patterns.

**Continuous Learning Infrastructure**: AI systems that operate over time need infrastructure that evolves with them. Rather than periodic retraining on static snapshots, temporal knowledge graphs enable continuous knowledge updates with preserved context—the system always knows what it knew when.

BraneDB provides this infrastructure layer, positioning temporal knowledge graphs as essential for the next generation of AI systems that reason, explain, and adapt.

### 1.3 Requirements for AI-Native Knowledge Infrastructure

Modern AI applications, particularly those involving large language models (LLMs), place specific demands on knowledge infrastructure:

**Temporal queries as primitives**: Applications need to ask "What did the auth module look like last month?" as easily as "What does it look like now?"

**Semantic understanding of change**: Raw diffs are insufficient. LLMs need context about *why* changes occurred to reason effectively.

**Lightweight deployment**: Development teams need embedded solutions that don't require infrastructure management.

**Security by design**: For sensitive domains like codebases, storing structure and references—not content—addresses security concerns at the architectural level.

### 1.4 Contributions

This paper presents BraneDB, a temporal knowledge graph database that addresses these requirements. Our contributions are:

1. **The Brane model**: A principled approach to temporal knowledge graphs with snapshots (Branes), transformations (Strings), and preserved deletions (Ghosts)

2. **Semantic evolution tracking**: Automatic delta computation with field-level change detection and a report attachment API for semantic narratives

3. **Copy-on-write storage**: Efficient temporal storage using materialization points, balancing query performance with storage efficiency

4. **Embedded architecture**: SQLite-based implementation requiring no external infrastructure, with full-text search (FTS5), graph traversal, and PageRank computation

5. **BraneRAG integration**: A commercial extension demonstrating practical application to software codebase understanding with LLM-powered semantic reports

6. **Machine learning innovations**: Five novel ML contributions that transform BraneDB from engineering into research:
   - *Temporal Delta Summarization*: A new NLP task for generating semantic explanations of knowledge graph changes
   - *Evolution-Aware Embeddings*: Entity representations that capture trajectory, not just state
   - *Temporal Graph Prediction*: Forecasting future graph changes using GNN + Temporal Transformer
   - *Ghost-Aware Retrieval*: Intent-sensitive retrieval for deleted entities
   - *Temporal Consistency Training*: Loss function ensuring LLM temporal coherence

The remainder of this paper is organized as follows: Section 2 analyzes the problem space and existing solutions. Section 3 presents the BraneDB data model. Section 4 describes the system architecture. Section 5 details semantic evolution tracking. Section 6 presents the BraneRAG integration. Section 7 provides evaluation. Section 8 presents machine learning innovations. Section 9 discusses related work. Section 10 explores applications and future directions. Section 11 concludes.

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

```mermaid
graph LR
    A[company:acme] -->|owns| B[domain:acme.fi]
    A -->|owns| C[domain:acme.com]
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

> **Implementation Note**: In the API, Branes are implemented as `snapshot` and Strings as `delta` to avoid reserved word conflicts in programming languages. The conceptual terms remain useful for documentation and mental models; the practical terms appear in code.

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

```mermaid
graph TB
    B1["🔷 Brane 1 [Full]<br/>A, B, C"]
    B2["⬡ Brane 2 [Delta]<br/>+D, B*"]
    B3["⬡ Brane 3 [Delta]<br/>+E, -C"]
    B4["🔷 Brane 4 [Full]<br/>A, B*, D, E"]
    B5["⬡ Brane 5 [Delta]<br/>A*, +F"]
    B6["🔷 Brane 6 [Full]<br/>A*, B*, D, E, F"]

    B1 -->|"String 1→2"| B2
    B2 -->|"String 2→3"| B3
    B3 -->|"String 3→4"| B4
    B4 -->|"String 4→5"| B5
    B5 -->|"String 5→6"| B6

    style B1 fill:#4CAF50,color:#fff
    style B4 fill:#4CAF50,color:#fff
    style B6 fill:#2196F3,color:#fff
```

**Legend:** 🔷 = Fully materialized (anchor/materialization point), ⬡ = Delta only, 🔵 = HEAD

**Key properties:**

1. **HEAD is always materialized**: Current-state queries execute directly, no reconstruction needed
2. **First brane is always materialized**: Provides anchor for historical reconstruction
3. **Intermediate branes store deltas**: Space-efficient storage for large histories
4. **Materialization points**: Configurable full snapshots (every N branes) bound reconstruction cost

**Query resolution** walks the chain from the requested brane to the nearest full materialization, reconstructing state efficiently.

### 3.5 Entity Lifecycle

Entities progress through a lifecycle tracked across branes:

```mermaid
graph LR
    B1((●))
    B2((●))
    B3((●))
    B4((●))
    B5((◌))

    B1 --> B2 --> B3 --> B4 --> B5

    subgraph " "
        B1 --- L1["created"]
        B2 --- L2["active"]
        B3 --- L3["modified"]
        B4 --- L4["modified"]
        B5 --- L5["deleted<br/>(ghost)"]
    end

    style B5 stroke-dasharray: 5 5
```

When an entity is deleted, it becomes a **ghost**—soft-deleted but queryable. This preserves several important capabilities:

- **Contextual queries**: "What did this entity used to reference?"
- **Relationship integrity**: Ghost nodes explain dangling references
- **Evolution understanding**: "What was removed and when?"

### 3.6 Algorithmic Innovations

BraneDB introduces several algorithmic contributions that distinguish it from existing temporal and graph database systems:

**1. Copy-on-Write Chain with Bounded Reconstruction**

Unlike traditional snapshot systems that either store full copies (expensive) or unbounded deltas (slow reconstruction), BraneDB uses a hybrid approach:

```
Reconstruction Cost = O(k) where k = distance to nearest materialization point
Storage Cost = O(n) for n changes (not O(n × document_size))
```

Materialization points are strategically placed to bound k while minimizing storage overhead. The algorithm:
- Always materializes HEAD (O(1) current-state queries)
- Always materializes first brane (anchor for reconstruction)
- Configurable intermediate materialization (every N branes or based on delta size)

**2. Automatic Edge Extraction**

Rather than requiring explicit edge creation, BraneDB infers graph structure from document content:

```python
# Pseudo-algorithm
for field, value in document.fields():
    if is_array(value) and all(looks_like_id(v) for v in value):
        for target_id in value:
            create_edge(document.id, target_id, edge_type=field)
```

This enables graph emergence from existing data without schema changes or migration.

**3. Ghost Node Preservation**

When entities are deleted, standard databases remove them entirely. BraneDB preserves them as queryable ghosts:

```
delete(entity) → ghost = {
    id: entity.id,
    last_state: entity.data,
    deleted_at: current_brane,
    references: find_all_references(entity.id)
}
```

This is particularly valuable for:
- Explaining dangling references without data corruption
- Answering "what used to exist here?" queries
- Providing context for architectural decisions (why was X removed?)

**4. Field-Level Delta Computation**

String computation goes beyond document-level diffs to provide field-level granularity:

```python
def compute_string(old_brane, new_brane):
    for doc_id in changed_documents(old_brane, new_brane):
        old_doc = get_at(old_brane, doc_id)
        new_doc = get_at(new_brane, doc_id)

        field_changes = {}
        for field in union(old_doc.keys(), new_doc.keys()):
            if old_doc.get(field) != new_doc.get(field):
                field_changes[field] = {
                    'old': old_doc.get(field),
                    'new': new_doc.get(field)
                }

        yield StringChange(doc_id, field_changes)
```

This enables queries like "which entities had their `status` field changed?" without scanning full document content.

**5. Temporal Graph Traversal**

Graph expansion is extended to operate across time:

```python
def expand_with_history(seed_ids, brane_range, depth):
    current_graph = expand(seed_ids, depth)  # Standard BFS

    for brane in brane_range:
        historical_graph = expand_at(seed_ids, depth, brane)
        annotate_node_states(current_graph, historical_graph, brane)

    ghosts = find_ghosts_referenced_by(current_graph)
    return TemporalSubgraph(current_graph, ghost_overlay=ghosts)
```

This produces a graph with temporal annotations: which nodes existed at each brane, which were added/removed/modified.

---

## 4. System Architecture

### 4.1 Design Principles

BraneDB's architecture follows four guiding principles:

**Embedded-first**: No external infrastructure required. The database is a single SQLite file that applications link directly.

**Metadata-only philosophy**: Store structure and references, not content. For code repositories, store entity metadata (class names, signatures, line numbers) and link to GitHub for actual content.

**Copy-on-write temporal storage**: Efficient historical storage through delta encoding with strategic materialization points.

**Query interface preservation**: Standard operations work on HEAD; temporal modifiers (`.at(braneId)`) enable historical queries without API complexity.

### 4.2 System Overview

```mermaid
graph TB
    subgraph APP["APPLICATION LAYER"]
        Rust["Rust Library<br/>(branedb-core)"]
        Node["Node.js Binding<br/>(branedb-node)"]
        REST["REST API Server<br/>(branedb-server)"]
    end

    subgraph API["BRANEDB API"]
        Collections["Collections (CRUD)"]
        Documents["Documents (CRUD)"]
        Branes["Branes (CRUD)"]
        Strings["Strings (Query)"]
        Reports["Reports (CRUD)"]
    end

    subgraph QUERY["QUERY ENGINE"]
        FTS["Full-Text Search<br/>(FTS5/BM25)"]
        Graph["Graph Expansion<br/>(BFS)"]
        Path["Path Traversal<br/>(Patterns)"]
        Temporal["Temporal Queries<br/>(at/delta)"]
        PageRank["PageRank"]
    end

    subgraph STORAGE["STORAGE ENGINE"]
        Tables["_collections, _documents, _branes<br/>_edges, _document_states, _strings<br/>_brane_reports, _ghosts"]
        Cache["LRU CACHE LAYER<br/>Document Cache (10K) | Snapshot Chain Cache (1K)"]
    end

    SQLite[(SQLite<br/>Embedded)]

    Rust & Node & REST --> API
    API --> QUERY
    QUERY --> STORAGE
    STORAGE --> SQLite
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

```mermaid
graph LR
    subgraph Before
        A1[OAuth2Provider]
        B1[AuthService.oauth2]
    end
    subgraph After
        A2[OIDCProvider]
        B2[AuthService.oidc]
    end
    A1 -.->|replaced by| A2
    B1 -.->|replaced by| B2

    style A1 fill:#ffcccc
    style B1 fill:#ffcccc
    style A2 fill:#ccffcc
    style B2 fill:#ccffcc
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

BraneDB provides temporal knowledge graph infrastructure. **BraneRAG** is the commercial companion—a general-purpose temporal RAG platform that transforms evolving data sources into queryable, AI-ready knowledge graphs.

While software codebases represent the primary initial focus (with deep GitHub/GitLab integration), BraneRAG's architecture supports importing data from diverse sources:

**Core Platform:**
- Universal data import API (JSON, structured documents)
- LLM-powered semantic report generation
- REST API for custom integrations
- MCP Server for AI assistant integration
- Web-based visualizer with temporal navigation

**Source Connectors (current and planned):**
- **GitHub/GitLab** (primary): OAuth integration, webhook sync, AST parsing
- **Documentation systems**: Notion, Confluence, wikis
- **Legal databases**: Statute feeds, contract management systems
- **Custom sources**: API-based import for proprietary systems

### 6.2 The Semantic Report Pipeline

The code intelligence pipeline (GitHub/GitLab) demonstrates the general pattern:

```mermaid
graph LR
    A[Source<br/>Webhook] --> B[Parse<br/>Content]
    B --> C[Build<br/>Delta]
    C --> D[LLM<br/>Report]
    B --> E[(Entities<br/>+ Edges)]
    D --> F[(String<br/>Report)]
```

For code repositories (when a PR merges):
1. Webhook triggers processing
2. AST parser extracts entities (classes, functions, modules)
3. Edges extracted from imports/references
4. Delta computed from previous brane
5. LLM generates semantic report explaining the change

The same pipeline pattern applies to other sources—only the parser changes. Legal documents use NLP entity extraction; documentation uses heading/link structure; custom sources provide pre-structured entities via API.

### 6.3 Metadata-Only Security Model

BraneRAG stores **structure and references**, not source code:

```mermaid
graph LR
    subgraph STORED["STORED (Metadata)"]
        Entity["Entity: AuthService<br/>type: class<br/>file: src/auth.ts<br/>lines: 42-156<br/>sha: abc123"]
    end

    subgraph LINKED["LINKED (Source of Truth)"]
        GitHub["github.com/org/repo/<br/>blob/abc123/src/auth.ts#L42"]
    end

    Entity -->|"references"| GitHub

    style STORED fill:#e3f2fd
    style LINKED fill:#fff3e0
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

```mermaid
sequenceDiagram
    participant User
    participant Claude
    participant BraneRAG

    User->>Claude: "Help me understand the auth module"
    Claude->>BraneRAG: branerag_search({ query: "auth" })
    BraneRAG-->>Claude: [AuthService, OIDCProvider, ...]
    Claude->>BraneRAG: branerag_expand({ entityId: "AuthService", depth: 2, includeTimeline: true })
    BraneRAG-->>Claude: { entity, relationships, timeline }
    Claude->>User: "The auth module centers around AuthService..."
```

**Claude's Response:**

> The auth module centers around **AuthService** (`src/auth/AuthService.ts:42`).
>
> **Evolution:**
> - PR #41: Initial OAuth2 implementation
> - PR #42: Added OIDC support, deprecated OAuth2Provider
> - PR #47: Removed deprecated TokenValidator
>
> **Current structure:**

```mermaid
graph TD
    A[AuthService] --> B[OIDCProvider]
    A --> C[TokenValidator]
    A --> D[SessionManager]
```

---

## 7. Evaluation

### 7.1 Benchmarking Philosophy

BraneDB sits at an intersection of capabilities: search (like Typesense), graph (like Neo4j), and temporal versioning (like Datomic). Pure speed benchmarks against specialized systems would be misleading—they're optimized for a single domain while BraneDB integrates multiple capabilities.

We therefore employ **feature-equivalent benchmarking**: comparing systems when configured to provide equivalent functionality. This reveals the true cost of achieving BraneDB's feature set with alternative approaches.

### 7.2 Feature Profiles

| Profile | Features Required | BraneDB | Alternative Stack |
|---------|-------------------|---------|-------------------|
| **Basic Search** | FTS only | Single query | Typesense/Meilisearch |
| **Search + Filter** | FTS + complex filters | Single query | Typesense |
| **Search + Graph** | FTS → graph expansion | Single query | Typesense + Neo4j (2 services) |
| **Full Pipeline** | FTS → filter → graph → PageRank → sort | Single query | Typesense + Neo4j + custom code |
| **Temporal Query** | Historical state + diff | Native `.at()` API | Manual snapshots or Datomic |

For use cases requiring multiple features, BraneDB's integrated approach eliminates:
- Inter-service network latency
- Data synchronization complexity
- Operational overhead of multiple systems

### 7.3 Performance Benchmarks

**Deployment Modes**

BraneDB supports two storage modes:
- **Memory mode** (`:memory:`): Maximum performance for development and small datasets
- **File mode**: Persistent SQLite with WAL for production workloads

**Preliminary Results** (500 company dataset with relationships)

| Phase | Duration | Documents | Throughput |
|-------|----------|-----------|------------|
| Database initialization | 107ms | - | - |
| Bulk import (classifications) | 492ms | 1,806 | 3,671/s |
| PageRank computation | 8.3s | 1,806 nodes | - |
| Company import (6 rounds) | 38.7s | 3,000 | 45-2,285/s* |
| Company PageRank | 2.6s | 3,000 nodes | - |
| Temporal queries | 17.2ms | - | - |
| **Total** | **47.2s** | **4,806** | **101.8/s** |

*Throughput varies by import complexity (basic info vs. full metadata with edges)

**Memory Usage**
- Heap used: 17.1 MB
- Heap total: 19.7 MB
- RSS: 64.0 MB

[TODO: Additional benchmarks at scale - 100K, 1M documents]

### 7.4 Operational Comparison

| Metric | BraneDB | Typesense + Neo4j |
|--------|---------|-------------------|
| Services to deploy | 1 | 2+ |
| Config files | 0 | 2+ |
| Data sync complexity | N/A | High |
| Single-file backup | ✓ | ✗ |
| Embedded option | ✓ | ✗ |

### 7.5 Honest Positioning

We acknowledge trade-offs explicitly:

| System | Speed | Features | Simplicity |
|--------|-------|----------|------------|
| Typesense | ██████ High | ██ Low | ████ Medium |
| Neo4j | ████ Medium | ████ Medium | ██ Low |
| **BraneDB** | ███ Moderate | ██████ **High** | ██████ **High** |
| ES + Neo4j | ████ Medium | █████ High | █ Very Low |

**On raw FTS throughput**, specialized search engines like Typesense are faster. **However**, BraneDB provides graph traversal, PageRank, and temporal features for that cost—capabilities that would otherwise require multiple services and complex integration.

### 7.6 Temporal Feature Benchmarks

Temporal features represent largely **uncontested territory**—most competitors don't offer native temporal capabilities.

| Operation | Latency | Notes |
|-----------|---------|-------|
| Point-in-time query (`.at()`) | ~17ms | Retrieves historical state |
| Delta computation | [TODO] | Automatic on snapshot creation |
| Timeline retrieval | [TODO] | Full entity history |
| Ghost node query | [TODO] | Soft-deleted entity access |

### 7.7 Limitations

**Current Scale**
- Tested up to ~5K documents with preliminary benchmarks
- Single-machine only (no distributed mode)
- [TODO: Test at 100K, 1M scale]

**Not Yet Implemented**
- Branching (git-like parallel histories)
- Cross-collection temporal queries
- Real-time streaming updates

### 7.8 ML Innovation Benchmarks (Planned)

The machine learning innovations described in Section 8 will be evaluated on the Finnish Business Temporal Graph (FBTG) dataset:

| Innovation | Primary Metrics | Target | Dataset |
|------------|----------------|--------|---------|
| Temporal Delta Summarization | ROUGE-L, Factual Accuracy | >0.45, >90% | FBTG + GitHub |
| Evolution Embeddings | Trajectory Retrieval MRR | >0.70 | FBTG |
| Temporal Graph Prediction | Node/Edge AUC, Delta F1 | >0.80, >0.70 | FBTG |
| Ghost-Aware Retrieval | Intent-aware Recall@10 | >0.85 | FBTG |
| Temporal Consistency | Consistency Score | >0.95 | FBTG |

**Benchmark Release**: TDS-Bench and FBTG benchmarks will be released alongside the research publications (see Section 8.8 for timeline).

---

## 8. Machine Learning Innovations

Beyond the core temporal infrastructure, BraneDB introduces five novel machine learning contributions that address fundamental limitations in current temporal knowledge systems. Each innovation is designed for academic publication while integrating seamlessly into the product architecture.

### 8.1 Overview: From Engineering to Research

Existing temporal databases provide structural capabilities—versioning, time-travel queries, immutable history. What they lack is **semantic understanding** of temporal data. BraneDB bridges this gap with ML innovations that enable:

- Automatic generation of semantic change summaries (not just structural diffs)
- Entity representations that capture evolution trajectories
- Predictive models for anticipating knowledge graph changes
- Retrieval systems that understand temporal intent
- Training methods that ensure temporal consistency in LLM outputs

```mermaid
graph TB
    subgraph Core["BraneDB Core"]
        DB["BraneDB<br/>(SQLite)"] --> ES["Entity States<br/>Deltas"]
        ES --> TG["Temporal Graphs<br/>Branes"]
    end

    DB & ES & TG --> FS["ML Feature Store"]

    FS --> I2["#2 Evolution<br/>Embeddings"]
    FS --> I3["#3 Temporal<br/>Prediction"]
    FS --> I4["#4 Ghost<br/>Retrieval"]

    I2 & I3 & I4 --> I1["#1 Temporal Delta<br/>Summarization"]

    I1 --> API["User-Facing APIs"]

    style I1 fill:#e3f2fd
    style I2 fill:#fff3e0
    style I3 fill:#fff3e0
    style I4 fill:#fff3e0
```

### 8.2 Innovation #1: Temporal Delta Summarization

**Problem**: Current systems provide structural diffs ("Added: OIDCProvider, Removed: OAuth2Provider") but lack semantic understanding of *why* changes occurred.

**Solution**: Temporal Delta Summarization (TDS)—a novel seq2seq task that transforms structured deltas into natural language explanations.

```
Input:  Structured delta D = {added, removed, modified, context}
Output: "Migrated authentication from OAuth2 to OpenID Connect
         for improved security standards compliance, following
         the Q3 security audit recommendations."
```

**Architecture**: Fine-tuned LLM (Mistral-7B) with:
- Delta Encoder: Linearizes structured changes with special tokens
- Context Encoder: Incorporates brane metadata, commit messages
- Historical Encoder: Captures previous delta patterns

**Training Objective**: Combined loss for language modeling, factual consistency (NLI-based), and entity coverage.

**Target Metrics**: ROUGE-L > 0.45, Factual Accuracy > 90%, Human Usefulness > 4.0/5.0

**Research Contribution**: First formal definition and benchmark (TDS-Bench) for temporal delta summarization.

### 8.3 Innovation #2: Evolution-Aware Embeddings

**Problem**: Standard embeddings capture entity state at a single point—losing critical trajectory information.

**Solution**: Embed not just current state, but the *sequence* of states using trajectory contrastive learning.

```python
# Standard embedding (768-dim)
embed("AuthService") → [0.23, 0.87, ...]

# Evolution-aware embedding (1024-dim)
embed_evolution("AuthService", trajectory=[b1, b2, b3]) → [
    0.23, 0.87, ...,  # Current state (768-dim)
    0.45, 0.12, ...,  # Trajectory features (256-dim)
]
```

**Architecture**: Temporal Transformer over state sequence with contrastive training:
- **Positive pairs**: Entities with similar evolution (both grew 50%, both bankrupted)
- **Negative pairs**: Divergent trajectories (growth vs. decline)

**Novel Retrieval**: Find entities with similar evolution trajectories—companies that followed similar patterns, code modules with similar refactoring histories.

**Research Contribution**: First embedding model capturing entity evolution in temporal knowledge graphs.

### 8.4 Innovation #3: Temporal Graph Prediction

**Problem**: Given a sequence of knowledge graph states, can we predict future changes?

**Solution**: Combined GNN + Temporal Transformer architecture for graph forecasting.

```
Input:  Brane[t-3], Brane[t-2], Brane[t-1], Brane[t]
Output: Predicted Δ(Brane[t], Brane[t+1])
```

**Architecture**:
1. **GNN Encoder**: Graph Transformer layers encode each brane's structure
2. **Temporal Aggregator**: Transformer over node histories across time
3. **Prediction Heads**: Node modification, edge addition/removal, delta forecasting

**Applications**:
- Proactive alerts: "Company X shows bankruptcy indicators"
- Planning support: "Module Y shows refactoring patterns"
- Risk assessment: "These dependencies are likely to change"

**Research Contribution**: Temporal knowledge graph forecasting with semantic understanding.

### 8.5 Innovation #4: Ghost-Aware Retrieval

**Problem**: Standard retrievers don't understand ghost semantics—deleted entities require different retrieval strategies.

**Solution**: Intent-aware retrieval that handles temporal query types differently.

```mermaid
graph LR
    Q["Query: 'Why was TokenValidator removed?'"]
    Q --> IC["Intent Classifier<br/>→ deletion_reason"]
    IC --> QE["Query Expansion"]

    QE --> GR["Ghost Retriever"]
    QE --> SR["String Retriever"]
    QE --> CR["Current Retriever"]

    GR & SR & CR --> FR["Fusion Ranker"]

    style GR fill:#ffcccc
    style SR fill:#fff3e0
    style CR fill:#e8f5e9
```

**Query Intents**:
- `current_state`: "What is AuthService?" → retrieve current entity
- `deletion_reason`: "Why was X removed?" → retrieve ghost + deletion string
- `replacement`: "What replaced OAuth2?" → retrieve ghost + successor + explanation
- `evolution`: "How has auth evolved?" → retrieve timeline with strings

**Training**: Contrastive learning with intent-aware positive/negative sampling.

**Research Contribution**: First formalization of ghost-aware retrieval for temporal knowledge graphs.

### 8.6 Innovation #5: Temporal Consistency Training

**Problem**: LLMs fine-tuned on temporal data produce inconsistent outputs:
- ❌ "In 2020, they had 50 employees. The company has always had 30 employees."

**Solution**: Temporal consistency loss during fine-tuning:

```
L = L_task + λ * L_temporal_consistency
```

**Components**:
1. **Temporal Claim Extraction**: Identify claims with time references in generated text
2. **Consistency Verification**: NLI-based checking against temporal fact database
3. **Constrained Decoding**: Reduce probability of tokens creating inconsistencies

**Evaluation Metrics**:
- Internal consistency: Within single response
- Factual consistency: With ground truth temporal facts
- Cross-query consistency: Across related queries

**Research Contribution**: Novel loss function and decoding strategy for temporal LLM coherence.

### 8.7 Dataset: Finnish Business Temporal Graph

Primary benchmark leveraging unique Finnish open data:

| Component | Scale |
|-----------|-------|
| PRH business register | 1.5GB, ~300K companies |
| TOL industry codes | Full classification hierarchy |
| Business web crawl | ~500K domains, ~10M pages |
| DNS records | ~2M records |
| Link graph | Full Finnish business web |
| Temporal coverage | 2015-2024 (10 years, quarterly) |

This dataset enables training and evaluation across all five innovations with real-world temporal dynamics (bankruptcies, acquisitions, growth patterns, website changes).

### 8.8 Research Roadmap

| Phase | Timeline | Deliverables |
|-------|----------|--------------|
| Foundation | Q1 2025 | Dataset preparation, baseline models |
| Core Innovations | Q2 2025 | TDS model, evolution embeddings, ghost retriever |
| Advanced | Q3 2025 | Temporal prediction, consistency training |
| Integration | Q4 2025 | Production models (GGUF/ONNX), branedb-ml library |

**Publication Targets**:
- ACL/EMNLP: Temporal Delta Summarization, Temporal Consistency
- SIGIR/CIKM: Evolution Embeddings, Ghost-Aware Retrieval
- NeurIPS/ICLR: Temporal Graph Prediction
- VLDB/SIGMOD: System paper on BraneDB with embedded ML

---

## 9. Related Work

The temporal graph and RAG space is emerging but fragmented. No existing solution combines full temporal versioning with LLM-powered semantic analysis. This section provides a comprehensive analysis of the competitive landscape.

### 9.1 Comprehensive Comparison

| Solution | Temporal Features | LLM/RAG | Target Use Cases | Business Model |
|----------|-------------------|---------|------------------|----------------|
| **Microsoft GraphRAG** | None (static) | Strong | Document Q&A | Open-source research |
| **Fluree** | Time-travel, immutable ledger | Partial | Enterprise KG, compliance | Open-core + enterprise |
| **TerminusDB** | Git-like versioning | None | Data collaboration | Open-source + cloud |
| **XTDB** | Bitemporal | None | Audit logs, compliance | Open-source |
| **Zep/Graphiti** | Temporal KG | Strong | LLM agent memory | Commercial SaaS |
| **Memgraph** | None | Adding | Real-time analytics | Commercial + community |
| **Neo4j** | Manual modeling | External | General-purpose graph | Open-core + cloud |
| **WhyHow** | LLM-filtered | Strong | Low-code KG for RAG | Startup (beta) |
| **BraneDB** | **Branes + Strings** | **Strong** | **Temporal RAG** | **OSS + Commercial** |

### 9.2 Graph Databases

**Neo4j** [3] is the market-leading graph database with extensive enterprise adoption. However, it offers no native temporal versioning. The official documentation provides guidelines for modeling temporal data through design patterns—adding timestamped nodes, maintaining version chains, or implementing validFrom/validTo properties [11]—but this requires significant manual effort. Users have expressed the need for tracking graph changes over time [12], but Neo4j's solution remains manual modeling or third-party tools. BraneDB differs by making time a first-class dimension with automatic snapshot management.

**Dgraph** [4] provides a distributed graph database with native GraphQL support. Like Neo4j, it lacks temporal features. BraneDB's embedded architecture also contrasts with Dgraph's distributed-first design.

**Memgraph** focuses on real-time graph analytics with streaming data. Memgraph 3.0 added community detection (Leiden algorithm) and vector embedding indexes specifically to support GraphRAG patterns [13]. While it can ingest timestamped streaming data, any temporal aspect must be modeled by the user. The push into RAG is recent, with community demonstrations of "Hierarchical GraphRAG" integration [14].

### 9.3 Knowledge Graphs for AI

**Microsoft GraphRAG** [1] demonstrates the power of combining knowledge graphs with LLMs. The technique uses an LLM to extract entities and relationships from text, builds community hierarchies, and generates semantic reports. It achieves significant improvements in question-answering quality over naive RAG approaches [15]. However, GraphRAG fundamentally treats knowledge as frozen—it builds a static snapshot with no mechanism to track how the graph evolves over time. This is the core limitation BraneDB addresses.

**LightRAG** [5] offers a lighter-weight alternative to GraphRAG with focus on efficiency. Like GraphRAG, it operates on static snapshots.

**WhyHow** [16] is an emerging platform for rapid knowledge graph construction. Rather than maintaining full version history, WhyHow includes timestamps in the graph and relies on the LLM at query time to filter and reason about temporal aspects. For example, their medical transcript case study stored date information with events, and queries like "What was the patient's condition before 2018?" were handled by retrieving relevant nodes and using an LLM to assemble the timeline [17]. This approach avoids complex temporal schema but requires LLM reasoning for every temporal query.

### 9.4 Temporal & Immutable Databases

**Fluree** [6] provides time-travel queries and a blockchain-like immutable ledger. Marketed as "Secure Knowledge Graph for Trusted AI," Fluree treats time as a first-class citizen—every change is immutable and queryable in a historical timeline [18]. It supports "block queries" (state at a given time) and "history queries" (full change log of an entity) [19]. Fluree was named a Gartner Cool Vendor 2024 in Data Management for GenAI [20] and has been deployed in government projects including U.S. Department of Defense data-sharing platforms [21]. However, Fluree excels at structural queries ("what was the state at time T?") but leaves interpretation of changes to the user—it cannot summarize *what* a change means, only that it occurred.

**Datomic** [7] pioneered immutable database design with its "database as a value" philosophy. Datomic provides excellent temporal queries but is focused on transactional data, not knowledge graphs.

**XTDB** (formerly Crux) [8] offers fully bitemporal queries—each fact has both transaction time (when the DB learned it) and valid time (when it's true in the domain). This enables "AS OF" queries and temporal joins across time ranges, all without separate snapshots [22]. XTDB is popular in industries requiring perfect auditability (finance, compliance) but lacks AI/LLM integration.

**TerminusDB** [9] provides git-like version control for data with branching and merging. It stores a full commit history of the graph, supporting diffing of JSON/graph data with immutable history [23]. While excellent for data collaboration, it lacks any native AI/RAG capabilities.

### 9.5 LLM Memory Systems

**Zep/Graphiti** [10] is the closest system to BraneDB in combining temporal and LLM capabilities. Zep acts as a "memory layer" for LLM agents, building a temporally-aware knowledge graph that continuously ingests dialogue and data while preserving historical context [24]. The system enables time-travel in memory (an agent can recall what was true last week vs. now) and has demonstrated state-of-the-art results on LLM memory benchmarks [25]. However, Graphiti focuses specifically on **conversation memory** (facts extracted from chat history), while BraneDB targets **knowledge base evolution** (structured domain knowledge like codebases, legal documents, or scientific literature). This represents a fundamental difference in scope.

### 9.6 The Semantic Diff Innovation

BraneDB's "String" concept represents a novel contribution not present in any competing system. While Fluree and TerminusDB can tell you *that* something changed, and Zep tracks conversation evolution, none provide **semantic understanding of changes**.

Consider the difference:

| System | Change Representation |
|--------|----------------------|
| Fluree | "Triple (entity, attribute, value) was added at block 42" |
| TerminusDB | "JSON diff between commit A and commit B" |
| Neo4j (manual) | "Compare two snapshot subgraphs manually" |
| **BraneDB** | "AuthService refactored to use OIDC per security audit; OAuth2Provider deprecated and replaced with OIDCProvider" |

Instead of just listing changed triples, a String can summarize *why* a community split or an entity was deprecated. This "evolution narrative" capability enables LLMs to reason about architectural decisions, understand deprecation rationale, and avoid repeating past mistakes.

### 9.7 Market Positioning

```mermaid
quadrantChart
    title Market Positioning
    x-axis No LLM Integration --> Rich LLM Integration
    y-axis Static/No Versioning --> Temporal Versioning
    quadrant-1 BraneDB Target
    quadrant-2 Temporal DB
    quadrant-3 Traditional DB
    quadrant-4 LLM Memory
    Fluree: [0.25, 0.85]
    BraneDB: [0.85, 0.9]
    TerminusDB: [0.15, 0.45]
    XTDB: [0.2, 0.5]
    Zep/Graphiti: [0.8, 0.4]
    Neo4j: [0.3, 0.15]
    Memgraph: [0.35, 0.2]
    GraphRAG: [0.7, 0.1]
```

**Quadrant Analysis:**
- **Top-right (BraneDB)**: Full temporal versioning + rich LLM integration for knowledge base evolution
- **Top-left (Fluree, TerminusDB)**: Strong versioning, minimal AI integration
- **Bottom-right (Zep/Graphiti)**: LLM-focused but chat-centric, limited versioning
- **Bottom-left (Neo4j, GraphRAG)**: Static snapshots, varying LLM integration

BraneDB occupies a unique position: full temporal versioning with semantic understanding of changes and LLM integration for knowledge base (not just chat) evolution. No existing system combines these capabilities.

---

## 10. Applications & Future Directions

Beyond software codebases and competitive intelligence, temporal knowledge graphs unlock value in any domain where knowledge evolves. The common thread: understanding *trajectory* is as valuable as understanding *state*.

### 10.1 Vertical Opportunities

| Vertical | Evolving Knowledge | Temporal RAG Value |
|----------|-------------------|-------------------|
| **Software Development** | Architecture, dependencies, decisions | Evolution tracking, decision archaeology, onboarding |
| **Legal** | Statutes, contracts, case law | Amendment tracking, version comparison, audit trails |
| **Medical/Clinical** | Patient records, treatment guidelines | Patient timelines, guideline evolution, outcome prediction |
| **Financial** | Regulatory filings, compliance rules | Regulatory change tracking, report diffs, audit |
| **Scientific** | Research consensus, publications | Trend analysis, consensus shifts, literature evolution |

### 10.2 Software Development (Primary Focus)

Understanding codebases through temporal knowledge graphs enables:

- **Architecture evolution tracking**: How did the auth module evolve from basic login to OAuth to OIDC?
- **Decision archaeology**: Why is the code structured this way? What was tried before?
- **Impact analysis**: What depends on this component, and how has that changed?
- **Onboarding acceleration**: New developers understand not just *what* exists, but *how* it got there

### 10.3 Legal & Regulatory

**Market Validation**: Thomson Reuters built Westlaw's "Statutes Compare"—a custom tool for diffing law versions [26]. This validates significant demand for temporal legal analysis.

**Pain Points**:
- Lawyers spend hours manually comparing law versions across amendments
- Contract revisions require careful tracking through negotiation cycles
- Regulatory compliance requires querying historical state ("what was the rule on date X?")

**BraneDB Solution**:
```
Query: "Show changes to Section 10(b) between 2018 and 2021"

Response:
- Brane 2018-01: Original text [link to source]
- String 2019-06: Amendment added clause (c) [link to legislation]
- String 2021-03: Penalty amounts updated [link to legislation]
- Summary: "Two amendments strengthened enforcement provisions..."
```

A temporal knowledge graph represents each version of a statute as a Brane and each amendment as a String, enabling queries that took hours to execute in seconds—with semantic summaries explaining *what* changed.

### 10.4 Medical & Clinical

**Research Validation**: Studies demonstrate that temporal knowledge graphs improve disorder prediction by modeling patient history as snapshot series [27]. WhyHow demonstrated medical transcript → temporal graph conversion for complex patient queries [17].

**Pain Points**:
- Patient history scattered across systems with no unified timeline
- Treatment guidelines change; difficult to track what was recommended when
- Clinical decision support needs temporal context for outcome analysis

**BraneDB Solution**:
```
Query: "What interventions preceded improvement in patient's blood pressure?"

Response:
- Timeline of patient states (Branes) with vital measurements
- Medication changes (Strings with dates and dosages)
- Correlation analysis with outcomes
- Links to relevant guidelines at each point in time
```

**Consideration**: HIPAA compliance and data sensitivity require enterprise/on-premises deployment with the metadata-only architecture providing additional security benefits.

### 10.5 Financial & Regulatory

**Use Cases**:
- Tracking regulatory changes across jurisdictions
- Comparing annual report disclosures year-over-year
- Maintaining audit trails for compliance
- Analyzing how risk factor disclosures evolved

**BraneDB Solution**:
```
Query: "What changed in Company X's risk disclosures between 2021 and 2023?"

Response:
- Semantic diff of risk factor sections
- New risks added, removed risks, modified language
- Summary explaining the evolution
- Links to original SEC filings
```

Knowledge graphs are already recognized as valuable for tracking regulatory changes [28]. Adding temporal RAG means a system could explain those changes in plain language with citations.

### 10.6 Scientific Literature

**Use Cases**:
- Tracking how scientific consensus evolves over time
- Understanding when and why theories gain or lose support
- Monitoring rapidly evolving fields (e.g., COVID-19 understanding during the pandemic)
- Identifying key papers that shifted consensus

**BraneDB Solution**:
```
Query: "How has the consensus on [treatment X] evolved in the last 5 years?"

Response:
- Timeline of key findings (Branes representing literature snapshots)
- Strings showing when new evidence emerged
- Semantic summary of consensus shifts
- Links to primary publications
```

Some initiatives already model evolving scientific knowledge [29]. Adding RAG enables conversational exploration of those changes.

### 10.7 Vertical Expansion Strategy

```mermaid
graph TB
    P1["Phase 1: Software Development<br/>(current focus)"]
    P2["Phase 2: Competitive Intelligence / SEO"]
    P3["Phase 3: Legal<br/>(proven demand, high value)"]
    P4["Phase 4: Financial / Regulatory"]
    P5["Phase 5: Medical<br/>(high value, complex compliance)"]

    P1 --> P2 --> P3 --> P4 --> P5

    style P1 fill:#4CAF50,color:#fff
```

Each vertical can be served by the same core BraneDB infrastructure with domain-specific:
- **Parsers/connectors**: Law databases, medical records, financial filings
- **Community detection rules**: Domain-appropriate entity clustering
- **Report templates**: Industry-standard output formats
- **Compliance features**: HIPAA, SOC2, regulatory requirements

### 10.8 Roadmap

**ML Innovations (2025)**

The machine learning innovations represent BraneDB's primary research investment:

```mermaid
gantt
    title ML Innovation Roadmap
    dateFormat YYYY-Q
    section Foundation
    Dataset preparation     :2025-Q1, 90d
    Baseline models         :2025-Q1, 90d
    section Core
    Delta Summarization     :2025-Q2, 90d
    Evolution Embeddings    :2025-Q2, 90d
    Ghost Retrieval         :2025-Q2, 90d
    section Advanced
    Graph Prediction        :2025-Q3, 90d
    Consistency Training    :2025-Q3, 90d
    section Integration
    Production models       :2025-Q4, 90d
    branedb-ml library      :2025-Q4, 90d
```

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

### 10.9 Open Questions

Several research questions remain:

1. **Optimal materialization strategy**: How to dynamically choose materialization points based on query patterns?

2. **Merge semantics**: What are principled approaches to merging divergent knowledge graph branches?

3. **Semantic diff quality**: How to evaluate the quality of LLM-generated string reports?

4. **Scale limits**: At what scale does embedded SQLite become insufficient, and what's the migration path?

---

## 11. Conclusion

Knowledge graphs are essential infrastructure for AI applications, but current solutions treat knowledge as static. This paper presented BraneDB, a temporal knowledge graph database that addresses this limitation through four key innovations:

1. **The Brane model**: Principled temporal primitives (Branes, Strings, Ghosts) that make time a first-class dimension

2. **Semantic evolution tracking**: Automatic delta computation with field-level changes and report attachment API for semantic narratives

3. **Embedded architecture**: SQLite-based implementation with no infrastructure requirements, suitable for development teams that need temporal knowledge graphs without operational complexity

4. **Machine learning innovations**: Five novel contributions—Temporal Delta Summarization, Evolution-Aware Embeddings, Temporal Graph Prediction, Ghost-Aware Retrieval, and Temporal Consistency Training—that transform temporal knowledge graphs from engineering into research-grade AI infrastructure

BraneDB enables a new class of queries: "How has this evolved?", "What was removed and why?", "When did this change?" These questions are increasingly important as AI systems need to reason about knowledge evolution, not just current state.

The ML innovations address a critical gap: existing temporal databases provide structural capabilities but lack semantic understanding. By combining temporal versioning with specialized ML models, BraneDB enables automatic semantic summarization of changes, trajectory-based entity retrieval, predictive analytics over graph evolution, and temporally-consistent LLM outputs.

BraneRAG demonstrates practical application through GitHub integration and LLM-powered semantic reports, showing how temporal knowledge graphs enhance AI-assisted code understanding.

BraneDB is available as open source at [TODO: GitHub URL]. BraneRAG is available at [TODO: URL].

---

## 12. References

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

[11] Neo4j Documentation. "Versioning - Getting Started." https://neo4j.com/docs/getting-started/data-modeling/versioning/

[12] Neo4j Community. Discussions on graph versioning and temporal modeling requirements.

[13] Memgraph Blog. "How Would Microsoft GraphRAG Work Alongside a Graph Database?" https://memgraph.com/blog/how-microsoft-graphrag-works-with-graph-databases

[14] Memgraph. "Hierarchical GraphRAG" demonstrations and community integrations, 2025.

[15] Microsoft Research. "Project GraphRAG Overview." https://www.microsoft.com/en-us/research/project/graphrag/

[16] WhyHow. "KG Studio Platform for RAG-Native Graphs." https://github.com/whyhow-ai/knowledge-graph-studio

[17] WhyHow Case Study. "Turning Doctor Transcripts into Temporal Medical Record Knowledge Graphs." Medium, 2024. https://medium.com/enterprise-rag/case-study-turning-doctor-transcripts-into-temporal-medical-record-knowledge-graphs

[18] Fluree. "Secure Knowledge Graph for Trusted AI." https://flur.ee/fluree-home-new/

[19] Fluree Blog. "Time Traveling with Fluree." https://flur.ee/fluree-blog/time-traveling-with-fluree/

[20] Gartner. "Cool Vendors in Data Management for GenAI, 2024."

[21] Fluree. Case studies including U.S. Department of Defense data-sharing platform and supply chain traceability.

[22] XTDB GitHub. "An immutable SQL database for time-travel reporting and data compliance." https://github.com/xtdb/xtdb

[23] TerminusDB. "Git-for-Data: Immutable history with branching and merging." https://terminusdb.org/

[24] Zep Blog. "Zep: A Temporal Knowledge Graph Architecture for Agent Memory." https://blog.getzep.com/zep-a-temporal-knowledge-graph-architecture-for-agent-memory/

[25] Zep. Benchmark results demonstrating state-of-the-art performance on LLM memory tasks.

[26] Thomson Reuters. "Westlaw Edge: Statutes Compare - Seeing how statutes change over time." https://legal.thomsonreuters.com/blog/westlaw-edge-tip-accessing-historical-versions-of-statutes/

[27] Postiglione, A., et al. "Predicting Future Disorders via Temporal Knowledge Graphs and Medical Ontologies." PubMed, 2024. https://pubmed.ncbi.nlm.nih.gov/38635388/

[28] Quinnox. "Knowledge Graph For Financial Modeling and Regulatory Compliance." https://www.meegle.com/en_us/topics/knowledge-graphs/knowledge-graph-for-financial-modeling

[29] Frontiers in Research Metrics and Analytics. "Analysis of the evolution of COVID-19 disease understanding through knowledge graphs." 2023. https://www.frontiersin.org/journals/research-metrics-and-analytics/articles/10.3389/frma.2023.1204801/full

[30] Alcaraz, A. "How Temporal Knowledge Graphs Can Augment RAG System Reasoning." Medium/CodeX. https://medium.com/codex/how-temporal-knowledge-graphs-can-augment-rag-system-reasoning

[31] Xcential. "Version Control for Law: Tracking Changes in the U.S. Congress." https://www.xcential.com/resources/version-control-for-law-tracking-changes-in-the-u-s-congress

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
