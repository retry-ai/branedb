# BraneDB: Academic Research Paper Outline

**Target Venues**: VLDB, SIGMOD, or ICDE (systems paper)
**Secondary Venues**: ACL/EMNLP (NLP innovations), SIGIR (retrieval innovations)
**Expected Length**: 12-14 pages (ACM double-column format)

---

## Paper Strategy

This document outlines the structure for an academic research paper based on BraneDB. The white paper (`whitepaper-branedb.md`) serves as comprehensive documentation; this research paper focuses on novel contributions with rigorous evaluation.

### Core Thesis

Temporal knowledge graphs require not just structural versioning (which Fluree, XTDB provide) but **semantic understanding of changes**. BraneDB introduces novel ML innovations that bridge this gap, enabling:
1. Automatic semantic summarization of knowledge graph deltas
2. Evolution-aware entity representations
3. Temporal-aware retrieval with ghost semantics
4. Predictive modeling over graph evolution

---

## Paper Structure

### Abstract (150 words)

Key points to cover:
- Problem: Knowledge graphs treat knowledge as static; temporal databases lack semantic understanding
- Gap: No system combines temporal versioning with LLM-powered semantic analysis
- Solution: BraneDB—temporal knowledge graph with five ML innovations
- Results: Highlight key metrics (TDS accuracy, evolution retrieval MRR, prediction AUC)
- Impact: Enables new class of queries over evolving knowledge

### 1. Introduction (1.5 pages)

**1.1 Motivation**
- Knowledge graphs are essential AI infrastructure
- Current systems: static snapshots (GraphRAG) or structural versioning (Fluree)
- Neither provides semantic understanding of evolution

**1.2 The Semantic Evolution Gap**
- Structural diffs insufficient for AI reasoning
- Example: "Added: OIDCProvider" vs. "Migrated to OIDC per security audit"
- LLMs need context about *why* changes occurred

**1.3 Contributions**
Enumerate clearly:
1. Brane model (Branes, Strings, Ghosts) for temporal KGs
2. Temporal Delta Summarization (TDS)—novel NLP task
3. Evolution-Aware Embeddings—trajectory representations
4. Ghost-Aware Retrieval—intent-sensitive temporal retrieval
5. Temporal Graph Prediction—forecasting KG changes
6. Finnish Business Temporal Graph (FBTG) benchmark

**1.4 Paper Organization**
Brief roadmap of sections

### 2. Background & Related Work (1.5 pages)

**2.1 Knowledge Graphs for AI**
- GraphRAG, LightRAG: Static snapshots
- Limitations for evolving knowledge

**2.2 Temporal Databases**
- Fluree: Time-travel but no semantics
- XTDB: Bitemporal but no LLM integration
- TerminusDB: Git-like but no AI capabilities

**2.3 LLM Memory Systems**
- Zep/Graphiti: Chat memory, not knowledge base evolution
- Different scope than BraneDB

**2.4 Temporal NLP Tasks**
- Existing: temporal question answering, event extraction
- Gap: No task for summarizing structured deltas

### 3. The BraneDB Model (1.5 pages)

**3.1 Core Primitives**
- Documents, Edges, Collections
- Branes (snapshots), Strings (transformations), Ghosts (soft-deletes)

**3.2 Temporal Data Model**
- Copy-on-write chain with materialization points
- O(k) reconstruction, O(n) storage for n changes

**3.3 Query Interface**
- Surface (search, filter) + Bulk (graph traversal)
- Temporal modifiers: `.at(braneId)`, `.delta(from, to)`

### 4. ML Innovation #1: Temporal Delta Summarization (2 pages)

**4.1 Task Definition**
- Formal definition of TDS task
- Input/output specification

**4.2 Model Architecture**
- Delta Encoder, Context Encoder, Historical Encoder
- Fine-tuned LLM decoder (Mistral-7B)

**4.3 Training Methodology**
- Multi-task loss: L_ce + L_factual + L_coverage
- Data sources: FBTG, GitHub commits

**4.4 Evaluation**
- Metrics: ROUGE-L, BERTScore, Factual Accuracy, Coverage
- Comparison: GPT-4, Claude, general summarizers
- Human evaluation: Fluency, Usefulness

### 5. ML Innovation #2: Evolution-Aware Embeddings (1.5 pages)

**5.1 Motivation**
- Standard embeddings lose trajectory information
- Need: Embed evolution, not just state

**5.2 Architecture**
- Temporal Transformer over state sequences
- 768-dim state + 256-dim trajectory = 1024-dim evolution embedding

**5.3 Contrastive Training**
- Positive pairs: Similar trajectories (both grew, both failed)
- Negative pairs: Divergent trajectories
- InfoNCE loss

**5.4 Evaluation**
- Trajectory retrieval MRR
- Evolution clustering NMI
- Application: Find companies with similar histories

### 6. ML Innovation #3: Ghost-Aware Retrieval (1 page)

**6.1 Problem**
- Standard retrieval ignores temporal semantics
- Ghosts require different retrieval strategies

**6.2 Intent Classification**
- Query intents: current_state, deletion_reason, replacement, evolution
- Multi-class classifier on query embedding

**6.3 Fusion Ranking**
- Ghost retriever, String retriever, Current retriever
- Intent-aware score fusion

**6.4 Evaluation**
- Intent classification accuracy
- Intent-aware Recall@10

### 7. ML Innovation #4: Temporal Graph Prediction (1 page)

**7.1 Task**
- Input: Brane sequence [t-k, ..., t]
- Output: Predicted delta Δ(t, t+1)

**7.2 Architecture**
- GNN encoder per brane
- Temporal aggregator (Transformer)
- Prediction heads: node modification, edge changes

**7.3 Evaluation**
- Node/Edge modification AUC
- Delta F1
- MRR@10 for predicted changes

### 8. Experimental Evaluation (2 pages)

**8.1 Datasets**
- Finnish Business Temporal Graph (FBTG)
  - 300K companies, 10 years, quarterly updates
  - Ground truth: bankruptcies, acquisitions, status changes
- GitHub Temporal Codebase (GTC)
  - 1000 repositories, full commit history
  - Ground truth: PR summaries, deprecations

**8.2 Baselines**
- TDS: GPT-4, Claude, T5-large, general summarizers
- Evolution Embeddings: Standard embeddings, temporal embeddings
- Ghost Retrieval: BM25, dense retrieval, ColBERT
- Graph Prediction: TGN, temporal graph baselines

**8.3 Main Results**
Table comparing all methods across metrics

**8.4 Ablation Studies**
- TDS: Effect of each encoder component
- Evolution: Effect of trajectory features
- Retrieval: Effect of intent classification

**8.5 System Performance**
- Query latency for temporal operations
- Memory footprint
- Scalability (up to 1M entities)

### 9. Discussion (0.5 pages)

**9.1 Strengths**
- First system combining temporal + semantic
- Novel benchmark contributions

**9.2 Limitations**
- Single-machine only
- Finnish data may not generalize

**9.3 Future Work**
- Distributed architecture
- Cross-lingual transfer
- Real-time streaming

### 10. Conclusion (0.5 pages)

Summarize contributions, results, and impact

---

## Supplementary Material

### Appendix A: Dataset Details
- FBTG construction process
- Statistics and splits

### Appendix B: Model Hyperparameters
- Full training configurations

### Appendix C: Additional Results
- Per-category breakdowns
- Qualitative examples

---

## Publication Timeline

| Milestone | Target Date |
|-----------|-------------|
| FBTG dataset preparation | Q1 2025 |
| TDS model training & evaluation | Q2 2025 |
| Evolution embeddings & Ghost retrieval | Q2 2025 |
| Graph prediction experiments | Q3 2025 |
| Paper writing | Q3 2025 |
| VLDB 2026 submission | October 2025 |

---

## Related Publications (Spin-offs)

Each ML innovation can also be a standalone paper:

1. **"Temporal Delta Summarization for Knowledge Graphs"**
   - Venue: ACL/EMNLP 2025
   - Focus: NLP task definition, TDS-Bench benchmark

2. **"Evolution-Aware Embeddings for Entity Retrieval"**
   - Venue: SIGIR 2025
   - Focus: Trajectory contrastive learning, retrieval application

3. **"Ghost-Aware Retrieval in Temporal Knowledge Graphs"**
   - Venue: CIKM 2025
   - Focus: Intent classification, fusion ranking

4. **"Temporal Graph Prediction with GNN-Transformers"**
   - Venue: NeurIPS/ICLR 2025
   - Focus: Architecture, prediction task

---

*Document Version: 0.1*
*Last Updated: December 2024*
