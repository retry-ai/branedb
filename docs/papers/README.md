# BraneDB Research Papers

This folder contains paper drafts for the BraneDB research publication strategy.

## Publication Tracks

### Track 1: Systems Paper
**File**: `01-systems-branedb.md`
**Title**: "BraneDB: Temporal Knowledge Graphs for AI-Native Applications"
**Venue**: VLDB, SIGMOD, or OSDI
**Focus**: Architecture, storage model, query engine, benchmarks
**Status**: Draft

### Track 2: ML Training Paper
**File**: `02-ml-temporal-hyper-connections.md`
**Title**: "Temporal Hyper-Connections: Structured Evolution as Training Signal for LLMs"
**Venue**: NeurIPS, ICML, or COLM
**Focus**: Delta-as-training-signal, DeepSeek parallel, novel pre-training objectives
**Status**: Draft

### Track 3: Retrieval Paper
**File**: `03-retrieval-ghost-aware-rag.md`
**Title**: "Ghost-Aware Retrieval for Temporal Knowledge Graphs"
**Venue**: SIGIR, EMNLP, or ACL
**Focus**: Intent classification, ghost retrieval, temporal RAG
**Status**: Draft

### Track 4: Dataset Paper
**File**: `04-dataset-fbtg.md`
**Title**: "FBTG+: A Multi-Modal Temporal Graph of Finnish Business Evolution"
**Venue**: NeurIPS Datasets Track, or bundled with Track 2
**Focus**: Dataset construction, statistics, baseline tasks, benchmark suite
**Status**: Draft

### Track 5: Empirical Paper
**File**: `05-empirical-structured-temporal-context.md`
**Title**: "Does Structured Temporal Context Improve LLM Reasoning?"
**Venue**: EMNLP, ACL
**Focus**: Comparing context formats, empirical validation
**Status**: Draft

### Track 6: Temporal LoRA Paper
**File**: `06-temporal-lora.md`
**Title**: "Temporal LoRA: Composable Adapters for Evolution-Aware Language Models"
**Venue**: COLM, NeurIPS (Efficient ML track)
**Focus**: LoRA adapters for temporal patterns, composition
**Status**: Draft

---

## Cross-Paper Dependencies

```
Track 1 (Systems)     ← Foundation for all others
    ↓
Track 4 (Dataset)     ← Enables evaluation for Tracks 2, 3, 5, 6
    ↓
Track 5 (Empirical)   ← Validates approach, informs Tracks 2, 3, 6
    ↓
Track 2 (ML Training) ← Flagship research contribution
Track 3 (Retrieval)   ← Focused task contribution
Track 6 (LoRA)        ← Practical contribution
```

## Recommended Sequencing

1. **Track 1 + Track 4** in parallel (systems + dataset)
2. **Track 5** next (empirical validation)
3. **Track 3** (focused, tractable contribution)
4. **Track 2 + Track 6** (novel ML contributions, requires experimentation)

---

## Key Themes Across Papers

1. **Temporal Hyper-Connections**: The transformation carries information (DeepSeek parallel)
2. **Multi-Modal Signals**: Financial + Web + DNS + Infrastructure + Registry
3. **Ghost Semantics**: Deleted entities remain valuable
4. **Delta-as-Training-Signal**: Not just states, but how states change
5. **Finnish Business Data**: Unique, novel, comprehensive benchmark

---

*Last Updated: January 2026*
