# Building a Temporal Database for RAG: Introducing BraneDB

**TL;DR**: We built BraneDB, an embedded temporal knowledge graph that makes time a first-class dimension. It tracks how your data evolves, remembers deleted entities as "ghosts," and enables queries like "What changed?" and "What was removed?" — things standard databases can't answer.

---

## The Problem: RAG Doesn't Understand Time

You're building a RAG application. Your knowledge base changes constantly — documents get updated, deprecated, replaced. But your retrieval system treats everything as a static snapshot.

Ask your current RAG system:
- "Why was the OAuth module removed?" → 🤷 No idea, it's not in the index
- "How has our authentication evolved?" → Returns current state only
- "What did the API look like before the refactor?" → Can't tell you

**The fundamental issue**: Knowledge evolves, but databases don't remember how.

---

## What BraneDB Does Differently

BraneDB tracks **evolution**, not just state. Three core concepts:

### 1. Branes (Snapshots)
Point-in-time snapshots of your entire knowledge graph. Like git commits for your database.

```javascript
// Commit a snapshot after your changes
const snapshotId = await db.commitSnapshot('entities', {
  name: 'Q4 Update',
  metadata: { version: '2.1.0' }
});

// Query any point in time
const oldState = await db.at('snapshot_v1').search('entities', 'auth');
```

### 2. Strings (Deltas)
The changes between snapshots — what was added, modified, deleted, and optionally *why*.

```javascript
// Get what changed between versions
const delta = await db.getDelta('entities', 'v1.0', 'v2.0');

// Returns:
// {
//   added: ['OIDCProvider'],
//   removed: ['OAuth2Provider'],
//   modified: [{ entity: 'AuthService', changes: {...} }]
// }
```

### 3. Ghosts (Deleted Entities)
Soft-deleted entities that remain queryable. They remember what existed and why it was removed.

```javascript
// Find ghosts related to your current entities
const ghosts = await db.getRelatedGhosts('entities', ['AuthService']);

// Returns OAuth2Provider with its last state and deletion context
```

---

## Why This Matters for RAG

### Before: Standard RAG
```
User: "Why was TokenValidator removed?"
RAG: "I don't see TokenValidator in your codebase."
User: "It was there last month..."
RAG: 🤷
```

### After: BraneDB-Powered RAG
```
User: "Why was TokenValidator removed?"
RAG: "TokenValidator was removed in v2.3 and replaced with JWTValidator.
      The migration was part of the security audit (PR #472).
      It had dependencies from AuthService and SessionManager."
```

The difference: BraneDB gives your RAG system **temporal context**.

---

## How It Works Under the Hood

### Copy-on-Write Storage
We don't duplicate everything for each snapshot. Only changes are stored.

```
Snapshot chain:
B1 [Full] → B2 [Delta] → B3 [Delta] → B4 [Full] → B5 [Delta] → HEAD
     ✓                                    ✓
  materialized                        materialized
```

- HEAD is always fully materialized → instant current-state queries
- Historical states reconstructed from nearest materialization point
- Configurable materialization interval (default: every 10 snapshots)

### Embedded Architecture
Single SQLite file. No external services.

```javascript
import { BraneDB } from 'branedb';

const db = new BraneDB('./my-knowledge-base.db');
// That's it. No Postgres, no Redis, no Elasticsearch.
```

Includes:
- Full-text search (FTS5 with BM25)
- Graph traversal (BFS expansion, PageRank)
- Temporal queries (point-in-time, deltas, timelines)

---

## Real Example: Business Intelligence

We built the Finnish Business Temporal Graph (FBTG+) using BraneDB:

- **300K companies** tracked over 10 years
- **Registry + financial + web + DNS** data fused
- **Bankruptcies, acquisitions, status changes** as ground truth

Query examples:
```javascript
// What companies went bankrupt after their Lighthouse scores dropped?
const atRisk = await db.search('companies', 'status:active', {
  filter: 'lighthouse_trend:declining'
});

// How did Company X's web presence evolve?
const timeline = await db.getTimeline('companies', 'company:1234567-8');

// What did their site look like before the redesign?
const oldState = await db.at('2022-Q4').get('companies', 'company:1234567-8');
```

---

## Getting Started

### Install
```bash
npm install branedb
```

### Basic Usage
```javascript
import { BraneDB } from 'branedb';

// Create database
const db = new BraneDB('./knowledge.db');

// Create collection with temporal features
await db.createCollection({
  name: 'entities',
  temporal: true
});

// Insert documents (edges auto-extracted from arrays)
await db.insert('entities', 'AuthService', {
  type: 'service',
  description: 'Handles authentication',
  uses: ['OIDCProvider', 'TokenCache']  // Auto-creates edges
});

// Commit snapshot
const v1 = await db.commitSnapshot('entities', { name: 'v1.0' });

// Make changes...
await db.insert('entities', 'MFAService', { ... });
await db.delete('entities', 'LegacyAuth');

// Commit another snapshot
const v2 = await db.commitSnapshot('entities', { name: 'v2.0' });

// Query the delta
const changes = await db.getDelta('entities', v1, v2);
console.log(changes.added);    // ['MFAService']
console.log(changes.removed);  // ['LegacyAuth'] (now a ghost)

// Find the ghost
const ghost = await db.getGhost('entities', 'LegacyAuth');
console.log(ghost.lastState);  // Full entity data before deletion
```

---

## When to Use BraneDB

**Good fit:**
- Knowledge bases that change over time
- RAG systems needing historical context
- Compliance/audit trails
- Code intelligence tools
- Business data with lifecycle events

**Not the right fit:**
- High-frequency transactional data
- Simple key-value storage
- Data that never changes

---

## What's Next

BraneDB is the foundation. Coming soon:
- **Ghost-aware retrieval** for temporal RAG
- **Temporal LoRA adapters** for LLM fine-tuning
- **FBTG+ dataset** release for research

---

## Try It Yourself

```bash
npm install branedb
```

- **GitHub**: [github.com/branedb/branedb](https://github.com/branedb/branedb)
- **Docs**: [branedb.dev](https://branedb.dev)
- **arXiv Paper**: [link to paper]

---

*Building AI systems that understand time. Follow for more on temporal knowledge graphs and RAG.*
