# Ghost-Aware RAG: Retrieving What No Longer Exists

**TL;DR**: Standard retrieval assumes all documents exist. But knowledge evolves — entities get deleted, deprecated, replaced. We formalize "ghost-aware retrieval" for temporal knowledge graphs and show 34% improvement on queries about removed entities.

---

## The Query Your RAG Can't Answer

```
User: "Why was OAuth2Provider removed from the codebase?"

Standard RAG: "I couldn't find OAuth2Provider in your codebase."

User: "It was there last month. I need to understand why it was removed."

Standard RAG: 🤷
```

The problem: OAuth2Provider isn't in the index anymore. Standard retrieval can only find what exists now.

---

## Ghost Nodes: Remembering the Deleted

In BraneDB, deleted entities don't disappear. They become **ghosts**:

```javascript
// When you delete an entity
await db.delete('entities', 'OAuth2Provider');

// It becomes a ghost with:
ghost = {
  id: 'OAuth2Provider',
  lastState: { /* full entity data */ },
  deletedAt: 'snapshot_v2.3',
  references: ['AuthService', 'SessionManager'],
  successor: 'OIDCProvider'  // if known
}
```

Ghosts are queryable:
```javascript
const ghost = await db.getGhost('entities', 'OAuth2Provider');
const relatedGhosts = await db.getRelatedGhosts('entities', ['AuthService']);
```

---

## The Ghost-Aware Retrieval Task

We define a new retrieval task with six query intents:

| Intent | Example | What to Retrieve |
|--------|---------|------------------|
| `current_state` | "What is AuthService?" | Current entity |
| `historical_state` | "What was AuthService in v1?" | Entity at time T |
| `deletion_reason` | "Why was OAuth2 removed?" | Ghost + deletion context |
| `replacement` | "What replaced OAuth2?" | Ghost + successor |
| `evolution` | "How has auth evolved?" | Timeline + deltas |
| `comparison` | "Compare auth v1 vs v3" | States at both times |

Standard retrieval handles only `current_state`. Ghost-aware retrieval handles all six.

---

## Multi-Index Architecture

We use three separate indices:

```
┌─────────────┐  ┌─────────────┐  ┌─────────────┐
│   CURRENT   │  │    GHOST    │  │    DELTA    │
│    INDEX    │  │    INDEX    │  │    INDEX    │
├─────────────┤  ├─────────────┤  ├─────────────┤
│ Active      │  │ Deleted     │  │ Changes     │
│ entities    │  │ entities    │  │ between     │
│             │  │ with last   │  │ snapshots   │
│             │  │ state       │  │             │
└─────────────┘  └─────────────┘  └─────────────┘
```

### Intent-Based Routing

Before retrieval, classify the query's temporal intent:

```python
intent = classify_intent("Why was OAuth2 removed?")
# → deletion_reason

# Route to appropriate indices
if intent == "deletion_reason":
    weights = {"ghost": 0.6, "delta": 0.3, "current": 0.1}
elif intent == "current_state":
    weights = {"current": 1.0}
# ...
```

### Fusion Ranking

Combine results across indices with intent-weighted scores:

```python
def retrieve(query, top_k=10):
    intent = classify_intent(query)
    weights = get_index_weights(intent)

    results = {}
    for index, weight in weights.items():
        results[index] = search(index, query)

    return fusion_rank(results, weights)
```

---

## Results

On our benchmark (2000 temporal queries):

| Method | Overall | Deletion | Evolution | Replacement |
|--------|---------|----------|-----------|-------------|
| Standard DPR | 58% | 21% | 42% | 28% |
| DPR on all indices | 68% | 52% | 61% | 58% |
| **Ghost-aware** | **79%** | **72%** | **78%** | **75%** |

Key findings:
- **+34% on deletion queries** vs standard retrieval
- **+28% on evolution queries**
- No degradation on current-state queries

---

## Example: Ghost-Aware Retrieval in Action

**Query**: "Why was OAuth2Provider deprecated?"

### Standard Retrieval
```
1. OIDCProvider (0.82) - mentions OAuth in passing
2. AuthConfig (0.71) - configuration file
3. SecurityAudit (0.65) - unrelated
```

### Ghost-Aware Retrieval
```
1. [GHOST] OAuth2Provider (0.95)
   - Last state before deletion
   - Deleted in snapshot v2.3
   - References: AuthService, SessionManager

2. [DELTA] v2.2 → v2.3 (0.89)
   - "Removed OAuth2, added OIDC per security audit"
   - Entities affected: OAuth2Provider, AuthService

3. OIDCProvider (0.85)
   - The replacement entity
   - Marked as successor to OAuth2Provider
```

The LLM now has everything it needs to explain the deprecation.

---

## Implementation

### Building the Ghost Index

```python
def build_ghost_index(db):
    documents = []
    for ghost in db.get_all_ghosts():
        doc = {
            "id": ghost.id,
            "text": f"[DELETED at {ghost.deleted_at}] {serialize(ghost.last_state)}",
            "metadata": {
                "deleted_at": ghost.deleted_at,
                "references": ghost.references,
                "successor": ghost.successor
            }
        }
        documents.append(doc)
    return DenseIndex(documents)
```

### Intent Classification

```python
from transformers import pipeline

classifier = pipeline("text-classification", model="temporal-intent-classifier")

def classify_intent(query):
    result = classifier(query)
    return result[0]["label"]  # deletion_reason, evolution, etc.
```

### Full Retrieval Pipeline

```python
def ghost_aware_retrieve(query, db, top_k=10):
    # 1. Classify intent
    intent = classify_intent(query)

    # 2. Get index weights for this intent
    weights = INTENT_WEIGHTS[intent]

    # 3. Query each index
    results = {}
    for index_name, weight in weights.items():
        if weight > 0.05:
            index = INDICES[index_name]
            results[index_name] = index.search(query, top_k * 2)

    # 4. Fuse and rerank
    fused = fusion_rank(results, weights, intent)

    return fused[:top_k]
```

---

## When to Use Ghost-Aware Retrieval

**Use it when:**
- Your knowledge base changes over time
- Users ask about deprecated/removed entities
- You need to explain "what happened to X"
- Historical context matters for answers

**Standard retrieval is fine when:**
- Knowledge is static
- Only current state matters
- No temporal dimension to queries

---

## Try It Yourself

Ghost-aware retrieval is built into BraneDB:

```bash
npm install branedb
```

```javascript
import { BraneDB } from 'branedb';

const db = new BraneDB('./knowledge.db');

// Enable ghost-aware search
const results = await db.searchWithGhosts('entities', 'oauth deprecation', {
  includeGhosts: true,
  includeDeltas: true,
  ghostBoost: 1.5
});

// Results include ghosts and deltas alongside current entities
```

---

## Resources

- **arXiv Paper**: [link] (task formalization and experiments)
- **Benchmark**: [link] (2000 annotated temporal queries)
- **Code**: [GitHub link] (retrieval implementation)
- **BraneDB**: [link] (temporal KG infrastructure)

---

*Helping RAG systems remember what was forgotten. Follow for more on temporal retrieval and knowledge graphs.*
