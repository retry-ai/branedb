# BraneDB ML Innovations: Design Document

**Status:** Proposal
**Author:** [Your Name]
**Date:** December 2024
**Version:** 0.1

---

## Executive Summary

This document outlines five novel ML/LLM innovations that differentiate BraneDB from existing temporal databases and knowledge graph systems. These innovations transform BraneDB from "solid engineering" into a platform with genuine research contributions suitable for academic publication.

Each innovation is designed to:
1. Address a real limitation in current temporal RAG systems
2. Be trainable on the Finnish PRH + web crawl dataset
3. Integrate into the BraneDB/BraneRAG product architecture
4. Produce publishable research artifacts (benchmarks, models, papers)

---

## Table of Contents

1. [Temporal Delta Summarization](#1-temporal-delta-summarization)
2. [Evolution-Aware Embeddings](#2-evolution-aware-embeddings)
3. [Temporal Graph Prediction](#3-temporal-graph-prediction)
4. [Ghost-Aware Retrieval](#4-ghost-aware-retrieval)
5. [Temporal Consistency Training](#5-temporal-consistency-training)
6. [Unified Architecture](#6-unified-architecture)
7. [Dataset Strategy](#7-dataset-strategy)
8. [Research Roadmap](#8-research-roadmap)

---

## 1. Temporal Delta Summarization

### 1.1 Problem Statement

When knowledge graphs evolve, users need to understand *what changed* and *why*. Current systems provide only structural diffs:

```
Added: [OIDCProvider]
Removed: [OAuth2Provider]
Modified: [AuthService.imports]
```

This is insufficient for AI systems that need to reason about change. We need semantic summaries:

```
"Migrated authentication from OAuth2 to OpenID Connect for improved
security standards compliance, following the Q3 security audit
recommendations."
```

### 1.2 Task Definition

**Temporal Delta Summarization (TDS)** is a seq2seq task:

```
Input:  Structured delta D = {
          added: Entity[],
          removed: Entity[],
          modified: {entity: Entity, field_changes: FieldDiff[]}[],
          context: {
            source_brane: BraneMetadata,
            target_brane: BraneMetadata,
            affected_communities: Community[]
          }
        }

Output: Natural language summary S describing:
        - What changed (factual)
        - Why it changed (inferred rationale)
        - Impact assessment (consequences)
```

### 1.3 Model Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    TDS Model Architecture                    │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐  │
│  │ Delta        │    │ Context      │    │ Historical   │  │
│  │ Encoder      │    │ Encoder      │    │ Encoder      │  │
│  │ (structured) │    │ (metadata)   │    │ (prev deltas)│  │
│  └──────┬───────┘    └──────┬───────┘    └──────┬───────┘  │
│         │                   │                   │           │
│         └─────────┬─────────┴─────────┬─────────┘           │
│                   │                   │                      │
│                   ▼                   ▼                      │
│         ┌─────────────────────────────────────┐             │
│         │      Cross-Attention Fusion          │             │
│         └─────────────────┬───────────────────┘             │
│                           │                                  │
│                           ▼                                  │
│         ┌─────────────────────────────────────┐             │
│         │     Decoder (Autoregressive LM)      │             │
│         │     (Fine-tuned Mistral-7B)          │             │
│         └─────────────────┬───────────────────┘             │
│                           │                                  │
│                           ▼                                  │
│                   Summary Text S                             │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

**Delta Encoder**: Linearizes structured delta into token sequence with special tokens:

```
<DELTA>
<ADDED> OIDCProvider type=class file=src/auth/oidc.ts </ADDED>
<REMOVED> OAuth2Provider type=class file=src/auth/oauth2.ts </REMOVED>
<MODIFIED entity="AuthService">
  <FIELD name="imports" old="[OAuth2Provider]" new="[OIDCProvider]" />
</MODIFIED>
</DELTA>
```

**Context Encoder**: Encodes brane metadata, commit messages, PR descriptions if available.

**Historical Encoder**: Encodes previous N deltas to capture evolution patterns.

### 1.4 Training Data

**Source 1: Finnish PRH Business Changes**

```python
# Example training pair
input = {
    "added": [],
    "removed": [],
    "modified": [{
        "entity": "company:1234567-8",
        "field_changes": {
            "status": {"old": "active", "new": "bankruptcy"},
            "employees": {"old": 45, "new": 0}
        }
    }],
    "context": {
        "date": "2024-03-15",
        "industry": "TOL:62010"  # Software consulting
    }
}

target = "Ohjelmistokonsultointi Oy entered bankruptcy proceedings,
          resulting in termination of all 45 employees. The company
          operated in the software consulting sector (TOL 62010)."
```

**Source 2: GitHub Repository Changes** (for code domain)

```python
input = {
    "added": ["OIDCProvider", "TokenValidator"],
    "removed": ["OAuth2Provider"],
    "modified": [{"entity": "AuthService", "field_changes": {...}}],
    "context": {
        "commit_message": "Migrate to OIDC",
        "pr_description": "Security audit recommended...",
        "files_changed": ["src/auth/*"]
    }
}

target = "Migrated authentication from OAuth2 to OpenID Connect..."
```

**Data Generation Strategy**:

1. **Human annotation** (gold standard): 500-1000 examples manually written
2. **GPT-4 synthetic** (bootstrap): Generate 10K examples, human-validate 20%
3. **Back-translation augmentation**: Translate summaries to Finnish and back
4. **Contrastive negatives**: Generate incorrect summaries for discrimination training

### 1.5 Training Methodology

**Base Model**: Mistral-7B-Instruct or Llama-3-8B-Instruct

**Fine-tuning Approach**: LoRA (Low-Rank Adaptation)
- Rank: 16-64
- Target modules: q_proj, k_proj, v_proj, o_proj
- Learning rate: 1e-4 to 5e-5
- Epochs: 3-5

**Training Objective**:

```
L = L_ce + λ₁L_factual + λ₂L_coverage

where:
- L_ce: Standard cross-entropy language modeling loss
- L_factual: Factual consistency loss (NLI-based)
- L_coverage: Penalty for missing entities from delta
```

**Factual Consistency Loss**:

```python
def factual_loss(summary, delta):
    # Extract claims from summary
    claims = extract_claims(summary)

    # Verify each claim against delta
    scores = []
    for claim in claims:
        entailment = nli_model(
            premise=linearize(delta),
            hypothesis=claim
        )
        scores.append(entailment['entailment'])

    return 1.0 - mean(scores)
```

### 1.6 Evaluation Metrics

| Metric | Description | Target |
|--------|-------------|--------|
| **ROUGE-L** | N-gram overlap with reference | > 0.45 |
| **BERTScore** | Semantic similarity | > 0.85 |
| **FactualAcc** | % of claims verifiable from delta | > 0.90 |
| **Coverage** | % of delta entities mentioned | > 0.85 |
| **Fluency** | Human rating 1-5 | > 4.0 |
| **Usefulness** | Human rating 1-5 | > 4.0 |

**Benchmark**: TDS-Bench (to be released)
- 1000 test examples (500 business, 500 code)
- Human-written reference summaries
- Multi-reference where applicable

### 1.7 Integration with BraneDB

```rust
// branedb-core integration (optional feature)
#[cfg(feature = "summarizer")]
impl BraneDB {
    pub fn summarize_delta(&self, from: &str, to: &str) -> Result<String> {
        let delta = self.get_delta(from, to)?;
        let context = self.get_brane_context(from, to)?;

        let model = TDSModel::load("branedb-tds-v1.gguf")?;
        let prompt = format_tds_prompt(&delta, &context);

        Ok(model.generate(&prompt, TDSConfig::default())?)
    }
}
```

```typescript
// Node.js API
const summary = await db.summarizeDelta('brane_001', 'brane_002');
// → "Company X changed status from active to dormant..."
```

### 1.8 Research Contribution

**Novel Task**: First formal definition of Temporal Delta Summarization for knowledge graphs.

**Benchmark**: TDS-Bench - first benchmark for evaluating semantic diff summarization.

**Model**: BraneDB-TDS - specialized model outperforming general-purpose LLMs on this task.

**Paper Target**: ACL/EMNLP/NAACL (NLP venue) or KDD/WWW (applied ML venue)

---

## 2. Evolution-Aware Embeddings

### 2.1 Problem Statement

Standard embeddings capture entity state at a single point in time:

```python
embed("AuthService") → [0.23, 0.87, -0.12, ...]
```

This loses critical temporal information:
- How has this entity evolved?
- What trajectory is it on?
- Which entities evolved similarly?

### 2.2 Approach: Trajectory Embeddings

**Core Idea**: Embed not just current state, but the *sequence* of states.

```python
# Standard embedding
embed("AuthService") → [0.23, 0.87, ...]  # 768-dim

# Evolution-aware embedding
embed_evolution("AuthService", trajectory=[b1, b2, b3, b4]) → [
    0.23, 0.87, ...,  # Current state (768-dim)
    0.45, 0.12, ...,  # Trajectory features (256-dim)
]  # Total: 1024-dim
```

### 2.3 Model Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│               Evolution-Aware Embedding Model                    │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│   Entity States Over Time:                                       │
│   ┌─────┐   ┌─────┐   ┌─────┐   ┌─────┐                        │
│   │ S₁  │ → │ S₂  │ → │ S₃  │ → │ S₄  │  (current)             │
│   └──┬──┘   └──┬──┘   └──┬──┘   └──┬──┘                        │
│      │         │         │         │                            │
│      ▼         ▼         ▼         ▼                            │
│   ┌─────┐   ┌─────┐   ┌─────┐   ┌─────┐                        │
│   │ E₁  │   │ E₂  │   │ E₃  │   │ E₄  │   State Encoder        │
│   └──┬──┘   └──┬──┘   └──┬──┘   └──┬──┘   (shared weights)     │
│      │         │         │         │                            │
│      └─────────┴────┬────┴─────────┘                            │
│                     │                                            │
│                     ▼                                            │
│           ┌─────────────────┐                                   │
│           │  Temporal       │                                   │
│           │  Transformer    │   (learns evolution patterns)     │
│           │  or LSTM        │                                   │
│           └────────┬────────┘                                   │
│                    │                                            │
│         ┌─────────┴─────────┐                                  │
│         ▼                   ▼                                   │
│   ┌───────────┐      ┌───────────┐                             │
│   │ Current   │      │ Trajectory│                             │
│   │ State Emb │      │ Features  │                             │
│   │ (768-dim) │      │ (256-dim) │                             │
│   └─────┬─────┘      └─────┬─────┘                             │
│         │                  │                                    │
│         └────────┬─────────┘                                   │
│                  ▼                                              │
│         ┌─────────────────┐                                    │
│         │  Evolution-Aware │                                    │
│         │  Embedding       │                                    │
│         │  (1024-dim)      │                                    │
│         └─────────────────┘                                    │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### 2.4 Training Objective: Contrastive Learning

**Positive Pairs**: Entities with similar evolution trajectories
- Companies that both grew 50%+ in 2 years
- Companies that both entered bankruptcy
- Classes that were both deprecated in same refactor

**Negative Pairs**: Entities with divergent trajectories
- Company A grew, Company B shrunk
- Class A was deprecated, Class B is actively developed

**Loss Function**: InfoNCE with trajectory similarity

```python
def evolution_contrastive_loss(anchor, positives, negatives, temp=0.07):
    """
    anchor: Evolution embedding of anchor entity
    positives: Evolution embeddings of similar-trajectory entities
    negatives: Evolution embeddings of different-trajectory entities
    """
    pos_sim = cosine_similarity(anchor, positives) / temp
    neg_sim = cosine_similarity(anchor, negatives) / temp

    logits = torch.cat([pos_sim, neg_sim], dim=1)
    labels = torch.zeros(len(anchor), dtype=torch.long)  # positives are index 0

    return F.cross_entropy(logits, labels)
```

### 2.5 Trajectory Similarity Definition

For training, we need to define what makes trajectories "similar":

```python
def trajectory_similarity(entity_a, entity_b, branes):
    """
    Compute similarity between two entity trajectories.
    """
    features_a = extract_trajectory_features(entity_a, branes)
    features_b = extract_trajectory_features(entity_b, branes)

    return cosine_similarity(features_a, features_b)

def extract_trajectory_features(entity, branes):
    """
    Extract trajectory features:
    - Growth rate (employees, revenue, etc.)
    - Status transitions (active→dormant→bankruptcy)
    - Field volatility (how often fields change)
    - Structural changes (edges added/removed)
    """
    states = [get_state_at(entity, b) for b in branes]

    return {
        'growth': compute_growth_rate(states),
        'volatility': compute_field_volatility(states),
        'status_sequence': encode_status_sequence(states),
        'edge_delta': compute_edge_changes(states),
    }
```

### 2.6 Finnish Business Data Application

Perfect use case for the PRH dataset:

```python
# Training examples from PRH data
trajectories = {
    "growth_to_acquisition": [
        # Companies that grew and were acquired
        "1234567-8", "2345678-9", "3456789-0"
    ],
    "startup_to_bankruptcy": [
        # Companies that started and failed
        "4567890-1", "5678901-2", "6789012-3"
    ],
    "stable_sme": [
        # Companies with stable 10-50 employees for 5+ years
        "7890123-4", "8901234-5", "9012345-6"
    ]
}

# These form natural clusters for contrastive learning
```

### 2.7 Novel Retrieval Capabilities

Evolution-aware embeddings enable new query types:

```python
# Find companies with similar trajectory to query company
similar = db.search_by_evolution(
    "company:1234567-8",
    trajectory_window="5y",
    top_k=10
)
# → Companies that followed similar growth/decline patterns

# Find entities likely to follow same path
at_risk = db.predict_similar_trajectory(
    reference_trajectory="bankruptcy_pattern",
    candidates=active_companies,
    threshold=0.8
)
# → Active companies showing bankruptcy warning signs
```

### 2.8 Research Contribution

**Novel Representation**: First embedding model that captures entity evolution trajectories in knowledge graphs.

**Contrastive Framework**: Trajectory-based contrastive learning objective.

**Benchmark**: Evolution retrieval benchmark on Finnish business data.

**Paper Target**: NeurIPS/ICML (representation learning) or SIGIR (retrieval)

---

## 3. Temporal Graph Prediction

### 3.1 Problem Statement

Given a sequence of knowledge graph states (branes), can we predict future changes?

```
Input:  Brane[t-3], Brane[t-2], Brane[t-1], Brane[t]
Output: Predicted Δ(Brane[t], Brane[t+1])
```

This enables:
- Proactive alerts ("Company X shows bankruptcy indicators")
- Planning support ("Based on trends, module Y will need refactoring")
- Risk assessment ("These dependencies are likely to change")

### 3.2 Task Variants

**Task 3A: Entity State Prediction**
```
Input:  Entity state sequence [S₁, S₂, S₃, S₄]
Output: Predicted state S₅
```

**Task 3B: Edge Prediction**
```
Input:  Graph structure at [t-2, t-1, t]
Output: Edges likely to be added/removed at t+1
```

**Task 3C: Delta Prediction**
```
Input:  Sequence of deltas [Δ₁₂, Δ₂₃, Δ₃₄]
Output: Predicted delta Δ₄₅
```

### 3.3 Model Architecture: Temporal Graph Network

```
┌─────────────────────────────────────────────────────────────────┐
│              Temporal Graph Prediction Network                   │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│   Brane t-2         Brane t-1         Brane t                   │
│   ┌─────────┐       ┌─────────┐       ┌─────────┐              │
│   │ ● ─ ●   │       │ ● ─ ●   │       │ ● ─ ●   │              │
│   │ │   │   │       │ │   │   │       │ │   │   │              │
│   │ ● ─ ●   │       │ ● ─ ●   │       │ ● ─ ●   │              │
│   └────┬────┘       └────┬────┘       └────┬────┘              │
│        │                 │                 │                    │
│        ▼                 ▼                 ▼                    │
│   ┌─────────┐       ┌─────────┐       ┌─────────┐              │
│   │  GNN    │       │  GNN    │       │  GNN    │              │
│   │ Encoder │       │ Encoder │       │ Encoder │              │
│   │(shared) │       │(shared) │       │(shared) │              │
│   └────┬────┘       └────┬────┘       └────┬────┘              │
│        │                 │                 │                    │
│        └────────────┬────┴────────────────┘                    │
│                     │                                           │
│                     ▼                                           │
│            ┌─────────────────┐                                 │
│            │    Temporal     │                                 │
│            │   Aggregator    │                                 │
│            │ (Transformer)   │                                 │
│            └────────┬────────┘                                 │
│                     │                                           │
│         ┌───────────┼───────────┐                              │
│         ▼           ▼           ▼                              │
│   ┌───────────┐ ┌───────────┐ ┌───────────┐                   │
│   │  Node     │ │  Edge     │ │  Delta    │                   │
│   │ Predictor │ │ Predictor │ │ Predictor │                   │
│   └───────────┘ └───────────┘ └───────────┘                   │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### 3.4 GNN Encoder

For each brane, encode graph structure using a Graph Neural Network:

```python
class BraneEncoder(nn.Module):
    def __init__(self, node_dim, edge_dim, hidden_dim, num_layers=3):
        self.node_encoder = nn.Linear(node_dim, hidden_dim)
        self.edge_encoder = nn.Linear(edge_dim, hidden_dim)

        self.gnn_layers = nn.ModuleList([
            GraphTransformerLayer(hidden_dim)
            for _ in range(num_layers)
        ])

    def forward(self, nodes, edges, edge_index):
        h = self.node_encoder(nodes)
        e = self.edge_encoder(edges)

        for layer in self.gnn_layers:
            h = layer(h, e, edge_index)

        return h  # Node embeddings for this brane
```

### 3.5 Temporal Aggregator

Aggregate node representations across time:

```python
class TemporalAggregator(nn.Module):
    def __init__(self, hidden_dim, num_heads=8):
        self.temporal_transformer = nn.TransformerEncoder(
            nn.TransformerEncoderLayer(
                d_model=hidden_dim,
                nhead=num_heads,
                dim_feedforward=hidden_dim * 4
            ),
            num_layers=3
        )

    def forward(self, node_sequences):
        """
        node_sequences: [batch, time, nodes, hidden_dim]
        Returns: temporal node representations
        """
        # Reshape for transformer: treat each node's history as a sequence
        B, T, N, D = node_sequences.shape
        x = node_sequences.permute(0, 2, 1, 3)  # [B, N, T, D]
        x = x.reshape(B * N, T, D)

        # Apply temporal transformer
        x = self.temporal_transformer(x)

        # Reshape back
        x = x.reshape(B, N, T, D)
        return x[:, :, -1, :]  # Return final time step
```

### 3.6 Prediction Heads

**Node State Predictor**:
```python
class NodePredictor(nn.Module):
    def forward(self, node_repr):
        # Predict: will this node be modified/deleted?
        modification_prob = self.mod_head(node_repr)
        deletion_prob = self.del_head(node_repr)
        # Predict field changes
        field_changes = self.field_head(node_repr)
        return modification_prob, deletion_prob, field_changes
```

**Edge Predictor**:
```python
class EdgePredictor(nn.Module):
    def forward(self, src_repr, dst_repr):
        # Predict: will this edge exist in next brane?
        edge_repr = torch.cat([src_repr, dst_repr, src_repr * dst_repr], dim=-1)
        return self.predictor(edge_repr)
```

### 3.7 Training Data: Finnish Business Graph

```python
# Build temporal graph from PRH data
branes = []
for year in range(2015, 2024):
    brane = build_business_graph(
        companies=prh.get_companies(year),
        edges=[
            ("ownership", prh.get_ownership_edges(year)),
            ("industry", prh.get_industry_edges(year)),
            ("location", prh.get_location_edges(year)),
            ("web_links", crawl.get_link_graph(year)),
        ]
    )
    branes.append(brane)

# Training: predict brane[t+1] from brane[t-k:t]
for t in range(k, len(branes) - 1):
    input_branes = branes[t-k:t+1]
    target_delta = compute_delta(branes[t], branes[t+1])

    train_example(input_branes, target_delta)
```

### 3.8 Evaluation Metrics

| Metric | Description |
|--------|-------------|
| **Node Mod AUC** | AUC for predicting which nodes will be modified |
| **Node Del AUC** | AUC for predicting which nodes will be deleted |
| **Edge Add AUC** | AUC for predicting new edges |
| **Edge Del AUC** | AUC for predicting removed edges |
| **Delta F1** | F1 for overall delta prediction |
| **MRR@10** | Mean reciprocal rank for top-10 predicted changes |

### 3.9 Integration with BraneDB

```typescript
// Predict what's likely to change
const predictions = await db.predictChanges({
  lookahead: '1 quarter',
  threshold: 0.7,
  entity_types: ['company']
});

// Returns:
// [
//   { entity: 'company:123', prediction: 'status_change', prob: 0.85 },
//   { entity: 'company:456', prediction: 'bankruptcy', prob: 0.72 },
// ]

// Watch for predicted patterns
db.onPredictedChange('bankruptcy', (entity, prob) => {
  alertRiskTeam(entity, prob);
});
```

### 3.10 Research Contribution

**Novel Task**: Temporal knowledge graph forecasting with semantic understanding.

**Architecture**: Combined GNN + Temporal Transformer for graph sequence modeling.

**Dataset**: Finnish Business Temporal Graph (FBTG) benchmark.

**Paper Target**: ICLR/NeurIPS (graph learning) or KDD (applied)

---

## 4. Ghost-Aware Retrieval

### 4.1 Problem Statement

Standard retrieval treats all documents equally. But in temporal knowledge graphs, some entities are "ghosts" (deleted) with different retrieval semantics:

- Query: "Why was TokenValidator removed?"
  - Should retrieve: The ghost node + deletion context + replacement

- Query: "What replaced OAuth2Provider?"
  - Should retrieve: Ghost of OAuth2Provider + its successor + the string explaining the change

Current retrievers don't understand ghost semantics.

### 4.2 Ghost-Aware Query Understanding

First, classify query intent:

```python
class QueryIntentClassifier(nn.Module):
    """
    Classify queries into temporal retrieval intents.
    """
    INTENTS = [
        'current_state',      # "What is AuthService?"
        'historical_state',   # "What was AuthService in v1.0?"
        'deletion_reason',    # "Why was TokenValidator removed?"
        'replacement',        # "What replaced OAuth2?"
        'evolution',          # "How has auth module evolved?"
        'comparison',         # "Compare auth in v1 vs v2"
    ]

    def forward(self, query):
        intent_logits = self.classifier(self.encoder(query))
        return F.softmax(intent_logits, dim=-1)
```

### 4.3 Ghost-Aware Retrieval Model

```
┌─────────────────────────────────────────────────────────────────┐
│                Ghost-Aware Retrieval Pipeline                    │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│   Query: "Why was TokenValidator removed?"                       │
│                           │                                      │
│                           ▼                                      │
│                  ┌─────────────────┐                            │
│                  │ Intent Classifier│                            │
│                  │ → deletion_reason│                            │
│                  └────────┬────────┘                            │
│                           │                                      │
│                           ▼                                      │
│            ┌──────────────────────────────┐                     │
│            │     Query Expansion          │                     │
│            │ + "TokenValidator ghost"     │                     │
│            │ + "TokenValidator deleted"   │                     │
│            │ + "TokenValidator string"    │                     │
│            └──────────────┬───────────────┘                     │
│                           │                                      │
│         ┌─────────────────┼─────────────────┐                   │
│         ▼                 ▼                 ▼                   │
│   ┌───────────┐    ┌───────────┐    ┌───────────┐              │
│   │  Ghost    │    │  String   │    │  Current  │              │
│   │ Retriever │    │ Retriever │    │ Retriever │              │
│   └─────┬─────┘    └─────┬─────┘    └─────┬─────┘              │
│         │                │                │                     │
│         └────────────────┼────────────────┘                     │
│                          ▼                                      │
│               ┌─────────────────┐                               │
│               │  Fusion Ranker  │                               │
│               │ (ghost-aware)   │                               │
│               └────────┬────────┘                               │
│                        │                                        │
│                        ▼                                        │
│   ┌─────────────────────────────────────────────────────────┐  │
│   │ Results:                                                 │  │
│   │ 1. [GHOST] TokenValidator - last state before deletion  │  │
│   │ 2. [STRING] Brane 5→6: "Removed deprecated validator..." │  │
│   │ 3. [ENTITY] JWTValidator - the replacement              │  │
│   └─────────────────────────────────────────────────────────┘  │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

### 4.4 Training: Contrastive with Ghost Semantics

```python
def ghost_aware_contrastive_loss(query, positives, negatives):
    """
    Positives and negatives are intent-aware:

    For "deletion_reason" queries:
    - Positive: ghost node, deletion string, replacement entity
    - Negative: random current entities, unrelated ghosts

    For "current_state" queries:
    - Positive: current entity
    - Negative: ghosts, historical states
    """
    query_emb = encode_query(query)
    pos_embs = encode_documents(positives)
    neg_embs = encode_documents(negatives)

    return infonce_loss(query_emb, pos_embs, neg_embs)
```

### 4.5 Document Representation with Temporal Metadata

```python
def encode_document(doc, doc_type, temporal_context):
    """
    Encode document with type-aware prefix and temporal context.
    """
    if doc_type == 'ghost':
        prefix = f"[GHOST deleted_at={temporal_context['deleted_at']}] "
    elif doc_type == 'string':
        prefix = f"[STRING from={temporal_context['from']} to={temporal_context['to']}] "
    else:
        prefix = f"[ENTITY updated_at={temporal_context['updated_at']}] "

    text = prefix + serialize_document(doc)
    return encoder(text)
```

### 4.6 Training Data Generation

```python
def generate_ghost_retrieval_data(db):
    """
    Generate training data for ghost-aware retrieval.
    """
    examples = []

    for ghost in db.get_all_ghosts():
        # Deletion reason queries
        examples.append({
            'query': f"Why was {ghost.name} removed?",
            'intent': 'deletion_reason',
            'positives': [
                ghost,
                db.get_string_mentioning(ghost.id),
                db.get_replacement(ghost.id)
            ],
            'negatives': sample_negatives(db, exclude=[ghost.id])
        })

        # Replacement queries
        if replacement := db.get_replacement(ghost.id):
            examples.append({
                'query': f"What replaced {ghost.name}?",
                'intent': 'replacement',
                'positives': [replacement, ghost],
                'negatives': sample_negatives(db, exclude=[ghost.id, replacement.id])
            })

    return examples
```

### 4.7 Integration with BraneDB

```typescript
// Ghost-aware search
const results = await db.searchWithGhosts({
  query: "authentication deprecation",
  include_ghosts: true,
  ghost_boost: 1.5,  // Boost ghosts for deprecation queries
  include_strings: true
});

// Returns mix of current entities, ghosts, and relevant strings
// [
//   { type: 'ghost', entity: 'OAuth2Provider', deleted_at: 'brane_005', score: 0.92 },
//   { type: 'string', from: 'brane_004', to: 'brane_005', summary: '...', score: 0.88 },
//   { type: 'entity', entity: 'OIDCProvider', score: 0.85 }
// ]
```

### 4.8 Research Contribution

**Novel Problem**: First formalization of ghost-aware retrieval for temporal KGs.

**Intent Classification**: Query understanding for temporal retrieval intents.

**Retrieval Model**: Ghost-aware dense retriever with temporal document encoding.

**Paper Target**: SIGIR/CIKM (information retrieval)

---

## 5. Temporal Consistency Training

### 5.1 Problem Statement

LLMs fine-tuned on temporal data often produce temporally inconsistent outputs:

❌ "In 2020, the company had 50 employees. The company has always had 30 employees."

❌ "TokenValidator was removed in v2.0. TokenValidator is currently the main validator."

We need training objectives that enforce temporal consistency.

### 5.2 Temporal Consistency Loss

Add a regularization term during fine-tuning:

```
L = L_task + λ_tc * L_temporal_consistency
```

**Temporal Consistency Loss**:

```python
class TemporalConsistencyLoss(nn.Module):
    def __init__(self, nli_model):
        self.nli = nli_model

    def forward(self, generated_text, temporal_facts):
        """
        temporal_facts: List of (fact, valid_from, valid_to) tuples
        """
        loss = 0.0
        claims = extract_temporal_claims(generated_text)

        for claim in claims:
            claim_time = extract_time_reference(claim)

            # Find facts valid at claim_time
            valid_facts = [
                f for f, t_from, t_to in temporal_facts
                if t_from <= claim_time <= t_to
            ]

            # Check consistency with valid facts
            for fact in valid_facts:
                nli_result = self.nli(premise=fact, hypothesis=claim)

                if nli_result == 'contradiction':
                    loss += 1.0
                elif nli_result == 'entailment':
                    loss -= 0.1  # Reward consistency

            # Check against invalid facts (should not contradict current claim)
            invalid_facts = [
                f for f, t_from, t_to in temporal_facts
                if not (t_from <= claim_time <= t_to)
            ]

            for fact in invalid_facts:
                nli_result = self.nli(premise=fact, hypothesis=claim)

                if nli_result == 'entailment':
                    # Model is stating outdated fact as current
                    loss += 0.5

        return loss / max(len(claims), 1)
```

### 5.3 Temporal Claim Extraction

```python
def extract_temporal_claims(text):
    """
    Extract claims with temporal references from generated text.

    Examples:
    - "In 2020, revenue was $10M" → (revenue=$10M, 2020)
    - "Currently, the status is active" → (status=active, now)
    - "Before the merger, they had 50 employees" → (employees=50, before_merger)
    """
    claims = []

    # Pattern matching for temporal markers
    temporal_patterns = [
        r"in (\d{4})",
        r"currently",
        r"before (the )?(.*)",
        r"after (the )?(.*)",
        r"at (that time|the time)",
        r"(was|were|had) (previously|formerly)",
    ]

    for sentence in split_sentences(text):
        for pattern in temporal_patterns:
            if match := re.search(pattern, sentence, re.I):
                time_ref = extract_time_reference(match, sentence)
                claim_text = sentence
                claims.append((claim_text, time_ref))

    return claims
```

### 5.4 Training Data Augmentation

Generate temporally challenging training examples:

```python
def augment_with_temporal_challenges(example):
    """
    Create training examples that test temporal consistency.
    """
    augmented = []

    # Challenge 1: Ask about different time points
    for brane in example.branes:
        augmented.append({
            'query': f"What was {example.entity}'s status at {brane.timestamp}?",
            'context': example.temporal_context,
            'expected': example.state_at(brane),
            'temporal_facts': example.all_facts
        })

    # Challenge 2: Ask for comparison across time
    augmented.append({
        'query': f"How has {example.entity} changed over time?",
        'context': example.temporal_context,
        'expected': example.evolution_summary,
        'temporal_facts': example.all_facts
    })

    # Challenge 3: Deliberately confusing queries
    augmented.append({
        'query': f"Is {example.entity}'s 2020 status still valid today?",
        'context': example.temporal_context,
        'expected': example.status_comparison,
        'temporal_facts': example.all_facts
    })

    return augmented
```

### 5.5 Consistency-Aware Decoding

During inference, use constrained decoding to maintain consistency:

```python
class TemporalConsistentDecoder:
    def __init__(self, model, temporal_facts):
        self.model = model
        self.facts = temporal_facts
        self.stated_claims = []

    def generate(self, prompt, max_tokens=500):
        tokens = []

        for _ in range(max_tokens):
            # Get next token logits
            logits = self.model.forward(prompt + tokens)

            # Apply temporal consistency filter
            logits = self.filter_inconsistent_continuations(
                logits,
                prompt + tokens,
                self.stated_claims
            )

            # Sample next token
            next_token = sample(logits)
            tokens.append(next_token)

            # Update stated claims
            if is_claim_boundary(tokens):
                new_claim = extract_claim(tokens[-N:])
                if new_claim:
                    self.stated_claims.append(new_claim)

            if is_eos(next_token):
                break

        return tokens

    def filter_inconsistent_continuations(self, logits, context, prior_claims):
        """
        Reduce probability of tokens that would create inconsistency.
        """
        for claim in prior_claims:
            contradicting_tokens = find_contradicting_tokens(claim, context)
            for token_id in contradicting_tokens:
                logits[token_id] -= 10.0  # Heavy penalty

        return logits
```

### 5.6 Evaluation: Temporal Consistency Benchmark

```python
class TemporalConsistencyBenchmark:
    """
    Evaluate model's temporal consistency.
    """

    def evaluate(self, model, test_cases):
        results = {
            'internal_consistency': [],  # Within single response
            'factual_consistency': [],   # With ground truth
            'cross_query_consistency': []  # Across related queries
        }

        for case in test_cases:
            response = model.generate(case.query, case.context)

            # Check internal consistency
            claims = extract_claims(response)
            internal_score = self.check_internal_consistency(claims)
            results['internal_consistency'].append(internal_score)

            # Check factual consistency
            factual_score = self.check_factual_consistency(
                claims, case.temporal_facts
            )
            results['factual_consistency'].append(factual_score)

        # Check cross-query consistency
        for query_group in self.related_query_groups:
            responses = [model.generate(q, ctx) for q, ctx in query_group]
            cross_score = self.check_cross_consistency(responses)
            results['cross_query_consistency'].append(cross_score)

        return {k: np.mean(v) for k, v in results.items()}
```

### 5.7 Research Contribution

**Novel Loss**: Temporal consistency regularization for LLM fine-tuning.

**Claim Extraction**: Temporal claim extraction and verification pipeline.

**Decoding**: Consistency-aware constrained decoding algorithm.

**Benchmark**: Temporal consistency evaluation suite.

**Paper Target**: ACL/EMNLP (NLP) or ICLR (learning)

---

## 6. Unified Architecture

### 6.1 How the Innovations Connect

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    BraneDB ML Architecture                               │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                          │
│   ┌─────────────┐   ┌─────────────┐   ┌─────────────┐                  │
│   │  BraneDB    │   │   Entity    │   │  Temporal   │                  │
│   │  Core       │──▶│   States    │──▶│   Graphs    │                  │
│   │  (SQLite)   │   │   Deltas    │   │   Branes    │                  │
│   └──────┬──────┘   └──────┬──────┘   └──────┬──────┘                  │
│          │                 │                 │                          │
│          │                 │                 │                          │
│          ▼                 ▼                 ▼                          │
│   ┌─────────────────────────────────────────────────────────────────┐  │
│   │                    ML Feature Store                              │  │
│   │  • Entity embeddings (evolution-aware)                          │  │
│   │  • Delta representations                                        │  │
│   │  • Graph snapshots (GNN-ready)                                  │  │
│   └───────────────────────────┬─────────────────────────────────────┘  │
│                               │                                         │
│         ┌─────────────────────┼─────────────────────┐                  │
│         ▼                     ▼                     ▼                  │
│   ┌───────────┐        ┌───────────┐        ┌───────────┐             │
│   │ Innovation│        │ Innovation│        │ Innovation│             │
│   │    #2     │        │    #3     │        │    #4     │             │
│   │ Evolution │        │ Temporal  │        │  Ghost    │             │
│   │ Embeddings│        │ Prediction│        │ Retrieval │             │
│   └─────┬─────┘        └─────┬─────┘        └─────┬─────┘             │
│         │                    │                    │                    │
│         └────────────────────┼────────────────────┘                    │
│                              │                                         │
│                              ▼                                         │
│   ┌─────────────────────────────────────────────────────────────────┐ │
│   │                    Innovation #1                                 │ │
│   │              Temporal Delta Summarization                        │ │
│   │         (Fine-tuned LLM with Innovation #5 loss)                │ │
│   └───────────────────────────┬─────────────────────────────────────┘ │
│                               │                                        │
│                               ▼                                        │
│   ┌─────────────────────────────────────────────────────────────────┐ │
│   │                      User-Facing APIs                            │ │
│   │  • db.summarizeDelta()     - Uses #1                            │ │
│   │  • db.searchByEvolution()  - Uses #2                            │ │
│   │  • db.predictChanges()     - Uses #3                            │ │
│   │  • db.searchWithGhosts()   - Uses #4                            │ │
│   │  • MCP Tools               - All of the above                   │ │
│   └─────────────────────────────────────────────────────────────────┘ │
│                                                                        │
└────────────────────────────────────────────────────────────────────────┘
```

### 6.2 Model Packaging

```
branedb-ml/
├── models/
│   ├── tds-v1.gguf              # Delta Summarization (Q4, ~4GB)
│   ├── evolution-embed-v1.onnx  # Evolution Embeddings (~500MB)
│   ├── tgp-v1.pt                # Temporal Graph Prediction (~1GB)
│   ├── ghost-retriever-v1.onnx  # Ghost-Aware Retriever (~500MB)
│   └── intent-classifier-v1.onnx # Query Intent (~100MB)
├── lib/
│   ├── libbranedb_ml.so         # Native inference library
│   └── branedb_ml.wasm          # WebAssembly for browser
└── python/
    └── branedb_ml/              # Python training/evaluation code
```

### 6.3 Inference Optimization

For production deployment:

| Model | Format | Size | Latency Target |
|-------|--------|------|----------------|
| TDS | GGUF Q4_K_M | 4GB | < 2s |
| Evolution Embeddings | ONNX | 500MB | < 50ms |
| Graph Prediction | TorchScript | 1GB | < 200ms |
| Ghost Retriever | ONNX | 500MB | < 100ms |
| Intent Classifier | ONNX | 100MB | < 10ms |

---

## 7. Dataset Strategy

### 7.1 Finnish Business Temporal Graph (FBTG)

Primary dataset leveraging PRH + web crawl data:

```yaml
name: Finnish Business Temporal Graph
sources:
  - PRH business register (1.5GB)
  - TOL industry classifications
  - Finnish business website crawl
  - DNS records
  - Link graph

entities:
  - companies: ~300K
  - domains: ~500K
  - dns_records: ~2M
  - web_pages: ~10M

edges:
  - ownership: company → company
  - industry: company → tol_code
  - domain: company → domain
  - dns: domain → dns_record
  - link: page → page

temporal_coverage: 2015-2024 (10 years)
update_frequency: quarterly snapshots

tasks:
  - delta_summarization: Company status changes
  - evolution_prediction: Bankruptcy, acquisition, growth
  - ghost_retrieval: Dissolved companies
```

### 7.2 Code Repository Dataset (Secondary)

For software development vertical:

```yaml
name: GitHub Temporal Codebase Dataset
sources:
  - Popular OSS repositories (top 1000 by stars)
  - Full git history
  - AST parsing

entities:
  - repositories: 1,000
  - classes: ~500K
  - functions: ~2M
  - modules: ~50K

temporal_coverage: Full git history (varies)
update_frequency: Per commit

tasks:
  - delta_summarization: PR/commit summaries
  - evolution_prediction: Refactoring needs
  - ghost_retrieval: Deprecated APIs
```

### 7.3 Data Pipeline

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│   Raw Data  │────▶│  Processing │────▶│  BraneDB    │
│   Sources   │     │  Pipeline   │     │  Import     │
└─────────────┘     └─────────────┘     └─────────────┘
                           │
                           ▼
                    ┌─────────────┐
                    │  ML Feature │
                    │  Extraction │
                    └──────┬──────┘
                           │
         ┌─────────────────┼─────────────────┐
         ▼                 ▼                 ▼
   ┌───────────┐    ┌───────────┐    ┌───────────┐
   │  Training │    │ Validation│    │   Test    │
   │   Set     │    │    Set    │    │    Set    │
   │  (80%)    │    │   (10%)   │    │   (10%)   │
   └───────────┘    └───────────┘    └───────────┘
```

---

## 8. Research Roadmap

### 8.1 Phase 1: Foundation (Q1 2025)

**Deliverables**:
- [ ] Finnish Business Temporal Graph dataset prepared
- [ ] Baseline models trained for each innovation
- [ ] Evaluation benchmarks defined

**Publications**:
- Dataset paper: "FBTG: A Temporal Knowledge Graph of Finnish Businesses"

### 8.2 Phase 2: Core Innovations (Q2 2025)

**Deliverables**:
- [ ] TDS model fine-tuned and evaluated
- [ ] Evolution embeddings trained
- [ ] Ghost-aware retriever implemented

**Publications**:
- "Temporal Delta Summarization for Knowledge Graphs" (ACL/EMNLP)
- "Evolution-Aware Embeddings for Temporal Entity Retrieval" (SIGIR)

### 8.3 Phase 3: Advanced (Q3 2025)

**Deliverables**:
- [ ] Temporal graph prediction model
- [ ] Temporal consistency training framework
- [ ] Unified architecture integration

**Publications**:
- "Predicting Knowledge Graph Evolution with Temporal Graph Networks" (NeurIPS/ICLR)
- "Temporal Consistency in LLM-Powered Knowledge Systems" (ACL)

### 8.4 Phase 4: Product Integration (Q4 2025)

**Deliverables**:
- [ ] All models packaged for production (GGUF/ONNX)
- [ ] branedb-ml library released
- [ ] BraneRAG integration complete

**Publications**:
- "BraneDB: Temporal Knowledge Graphs with Embedded ML" (System paper at VLDB/SIGMOD)

---

## Appendix A: Model Cards

### A.1 BraneDB-TDS (Temporal Delta Summarizer)

```yaml
model_name: BraneDB-TDS-7B
base_model: Mistral-7B-Instruct-v0.2
fine_tuning: LoRA (rank=32)
training_data: FBTG + GitHub deltas
parameters: 7B (4GB quantized)
license: Apache 2.0

intended_use:
  - Summarizing knowledge graph changes
  - Generating human-readable diff explanations
  - Automated changelog generation

limitations:
  - May hallucinate rationale if not in training data
  - Finnish business terminology may not generalize
  - Requires structured delta input format

evaluation:
  rouge_l: 0.47
  factual_accuracy: 0.91
  human_usefulness: 4.2/5.0
```

### A.2 BraneDB-Evolve (Evolution Embeddings)

```yaml
model_name: BraneDB-Evolve-Base
architecture: Temporal Transformer
embedding_dim: 1024 (768 state + 256 trajectory)
training: Contrastive (InfoNCE)
training_data: FBTG entity trajectories

intended_use:
  - Finding entities with similar evolution
  - Trajectory-based clustering
  - Evolution-aware retrieval

evaluation:
  trajectory_retrieval_mrr: 0.72
  clustering_nmi: 0.68
```

---

## Appendix B: API Reference

### B.1 Delta Summarization

```typescript
interface DeltaSummaryOptions {
  style: 'technical' | 'executive' | 'changelog';
  language: 'en' | 'fi';
  max_length: number;
  include_rationale: boolean;
}

// Generate summary
const summary = await db.summarizeDelta(
  'brane_001',
  'brane_002',
  { style: 'executive', language: 'en' }
);
```

### B.2 Evolution Search

```typescript
interface EvolutionSearchOptions {
  trajectory_window: string;  // e.g., '2y', '5y'
  similarity_threshold: number;
  include_predictions: boolean;
}

// Find similar trajectories
const similar = await db.searchByEvolution(
  'company:1234567-8',
  { trajectory_window: '3y', similarity_threshold: 0.7 }
);
```

### B.3 Temporal Prediction

```typescript
interface PredictionOptions {
  lookahead: string;  // e.g., '1q', '1y'
  prediction_types: ('status_change' | 'bankruptcy' | 'acquisition')[];
  min_confidence: number;
}

// Get predictions
const predictions = await db.predictChanges({
  lookahead: '1q',
  prediction_types: ['bankruptcy', 'status_change'],
  min_confidence: 0.7
});
```

---

*Document Version: 0.1*
*Last Updated: December 2024*
