# Focused Research Experiments for Temporal Code Understanding

**Status:** Research Proposal
**Version:** 0.1
**Date:** December 2025

---

## Executive Summary

Rather than claiming five broad ML innovations, this document proposes **two focused, tractable research experiments** that address genuinely understudied problems at the intersection of temporal knowledge and LLM-based code understanding.

Both experiments leverage BraneDB's existing temporal infrastructure and target a real, growing problem: **AI coding assistants don't understand how codebases evolved**.

---

## The Core Problem

Current AI coding assistants (Claude Code, Cursor, Copilot, etc.) treat codebases as static snapshots. They cannot:

| Question Type | Example | Why It Fails |
|---------------|---------|--------------|
| Deletion context | "Why was TokenValidator removed?" | No semantic history of deletions |
| Evolution reasoning | "What pattern was this refactored from?" | No trajectory understanding |
| Temporal grounding | "Is this deprecated or current practice?" | No awareness of codebase trajectory |
| Architectural archaeology | "Why is auth structured this way?" | No access to decision history |

This matters because developers frequently need this context, and currently get it through manual git log archaeology—slow and incomplete.

---

## Experiment 1: Ghost-Aware Retrieval for Code RAG

### Hypothesis

RAG systems that incorporate deletion context (ghost nodes) and temporal intent classification will outperform standard RAG on queries about removed, deprecated, or evolved code.

### Novel Contribution

No existing RAG benchmark or system handles queries about **what no longer exists**. Standard retrieval assumes a static corpus. We formalize "ghost-aware retrieval" as a distinct problem.

### Experimental Design

**Dataset Construction:**
1. Select 50-100 actively maintained open-source repositories with rich git history
2. For each repo, construct BraneDB temporal graph from commit history
3. Generate query pairs:
   - **Deletion queries**: "Why was X removed?", "What replaced Y?"
   - **Evolution queries**: "How has Z changed over time?"
   - **Current-state queries**: "What does A do?" (control)
4. Ground truth: Human-annotated answers referencing specific commits/PRs

**Query Categories:**
```
current_state:    "What is AuthService?"
                  → Retrieve current entity

deletion_reason:  "Why was OAuth2Provider removed?"
                  → Retrieve ghost + deletion commit + PR description

replacement:      "What replaced the old session handling?"
                  → Retrieve ghost + successor + migration commit

evolution:        "How has the auth module evolved?"
                  → Retrieve timeline with key change points
```

**Baselines:**
1. Standard dense retrieval (no temporal awareness)
2. BM25 over current codebase
3. Git log search (grep-based)
4. RAG with commit messages only (no structured graph)

**Our System:**
- Intent classifier (fine-tuned on query category)
- Multi-index retrieval (current / ghost / delta indices)
- Fusion ranker with temporal weighting

**Metrics:**
- Recall@10 for each query category
- Answer correctness (human evaluation)
- Latency comparison

### Expected Outcome

Demonstrate 20-40% improvement in recall on deletion/evolution queries vs baselines, with comparable performance on current-state queries.

### Publication Target

**SIGIR or EMNLP 2025** - Novel task formalization + benchmark + system

### Resource Requirements

- 2-3 months for dataset construction
- 1-2 months for system implementation (leverages existing BraneDB)
- 1 month for evaluation

---

## Experiment 2: Temporal Context Improves Code Understanding

### Hypothesis

LLMs provided with structured temporal context (evolution trajectory, deletion history) answer code understanding questions more accurately than LLMs with only current-state context.

### Theoretical Grounding

Recent work on in-context learning (ICL) dynamics provides a theoretical foundation for why temporal context should help:

**Key Insight**: Dherin et al. (2025) established that in-context learning operates through **implicit low-rank weight updates** on transformer MLP layers. When examples are provided in context, the transformer effectively performs LoRA-like adaptation at inference time—the context induces rank-1 weight patches that modify model behavior.

**Implications for Temporal Context**:

| What We Provide | Implicit Effect |
|-----------------|-----------------|
| Sequence of code snapshots | Gradient steps encoding evolution patterns |
| Ghost + successor pairs | Weight updates capturing replacement relationships |
| Chronological deltas | Implicit training on change trajectory |

This reframes our experiment from "does temporal context help?" to **"what weight updates does temporal context induce, and how do they differ from static context?"**

**Related Work**:
- Dherin et al., "Learning without training: The implicit dynamics of in-context learning" (arXiv:2507.16003, 2025)
- "A Simple Generalisation of the Implicit Dynamics of In-Context Learning" (arXiv:2512.11255, 2025)
- "Equivalence of Context and Parameter Updates in Modern Transformer Blocks" (arXiv:2511.17864, 2025)

This theoretical grounding strengthens our research by connecting to a hot area (ICL mechanisms) while positioning temporal context as a specific, understudied application.

### Novel Contribution

Prior work on code LLMs focuses on current-state understanding. We test whether **trajectory information** (how code evolved) improves reasoning about architecture, deprecation, and design decisions.

### Experimental Design

**Task: Code Understanding QA**

Given a question about a codebase, generate an accurate answer.

**Context Conditions:**
1. **Current-only**: LLM sees only current code state
2. **Current + commits**: LLM sees current code + raw commit messages
3. **Current + temporal graph**: LLM sees current code + structured BraneDB timeline (entity states, deltas, ghost info)

**Question Categories:**
1. **Factual**: "What does function X do?" (control - no temporal context needed)
2. **Architectural reasoning**: "Why is the auth module structured this way?"
3. **Deprecation awareness**: "Is this pattern still recommended?"
4. **Decision archaeology**: "What alternatives were tried before the current approach?"

**Dataset:**
- 20-30 well-documented open-source projects
- 200-500 questions across categories
- Ground truth from maintainer documentation, ADRs, or expert annotation

**Evaluation:**
- Factual accuracy (automated + human)
- Reasoning quality (human evaluation)
- Hallucination rate (checking against ground truth)

**Models:**
- GPT-4 / Claude 3.5 (API-based)
- CodeLlama-34B (open weights, for ablations)

### Expected Outcome

Temporal context significantly improves performance on architectural/deprecation/decision questions (categories 2-4) while maintaining parity on factual questions (category 1).

### Publication Target

**EMNLP or ACL 2025** - Empirical study on temporal context for code understanding

### Resource Requirements

- 2 months for dataset construction
- 1 month for experimental runs
- 1 month for analysis and writing

---

## Longer-Term Research Directions

Building on the ICL dynamics theoretical framework, these are potential future research directions (12-24 month horizon):

### Direction A: Context Format Optimization

If ICL = implicit weight updates, then the *format* of temporal context matters beyond just information content.

**Research Questions**:
1. Does chronological vs reverse-chronological ordering cause different weight updates?
2. Are deltas or full snapshots more effective "implicit training data"?
3. Is there an optimal window size for evolution history?
4. How should ghost entities be presented relative to their successors?

**Approach**: Ablation studies on context format using the benchmark from Experiment 2, with analysis of attention patterns and (where possible) implicit weight update estimation.

**Why It Matters**: Practical guidance for building temporal RAG systems—not just "provide temporal context" but "provide it in this specific format."

### Direction B: Temporal-Specific LoRA Adaptation

The connection between ICL and LoRA suggests explicit fine-tuning could enhance temporal reasoning.

**Hypothesis**: LoRA adapters trained on code evolution patterns (before→after pairs, deletion contexts, refactoring examples) will outperform standard code LoRAs on temporal understanding tasks.

**Training Data**:
- Before/after code pairs with evolution labels
- Ghost entities paired with deletion reasons and successors
- Architectural decision records (ADRs) linked to code changes

**Evaluation**: Compare against base models and standard code fine-tunes on the benchmarks from Experiments 1 and 2.

**Why It Matters**: Bridges "use existing LLMs with good context" to "build models that inherently understand temporal code evolution."

### Direction C: Cached Implicit Updates (Speculative)

The rank-1 weight patch formula from Dherin et al. is explicit. For frequently-accessed repositories:

**Concept**: Pre-compute the temporal context's implicit "weight patch" and apply it efficiently at query time—essentially "pre-fine-tuning" on repo evolution without actual model updates.

**Challenges**:
- Model-specific (need to understand internal architecture)
- May not compose well across multiple repos
- Unclear if rank-1 patches remain stable across model versions

**Status**: Highly speculative. Worth monitoring as ICL dynamics research matures.

---

## Why These Experiments?

### Tractability

Both experiments are **completable in 4-6 months** with existing infrastructure:
- BraneDB temporal graph construction already works
- No novel model architecture required
- Clear evaluation methodology

### Novelty

Both address **genuinely understudied problems**:
- No existing benchmark for ghost-aware retrieval
- No systematic study of temporal context for code LLMs
- Both are natural fits for the BraneDB architecture

### Practical Impact

Both directly inform the **BraneRAG product**:
- Experiment 1 → Ghost-aware retrieval becomes a feature
- Experiment 2 → Validates the value proposition of temporal context for AI coding assistants

### Academic Defensibility

Unlike the broad "5 ML innovations" framing, these are:
- Focused (one clear hypothesis each)
- Reproducible (concrete datasets and baselines)
- Modest claims (empirical improvements, not paradigm shifts)

---

## What We're NOT Claiming

To be explicit about scope:

| Not Claiming | Reality |
|--------------|---------|
| Novel model architectures | We use existing LLMs and retrievers |
| State-of-the-art on standard benchmarks | We define new benchmarks for understudied problems |
| Revolutionary breakthroughs | Incremental but useful improvements |
| Solved problems | We identify open questions and provide initial results |

This honest framing is more likely to be accepted than overclaiming.

---

## Relationship to BraneDB Systems Paper

These experiments are **complementary** to a systems paper on BraneDB:

**Systems Paper (VLDB/OSDI):**
- Contribution: BraneDB architecture, temporal storage, ghost semantics
- Evaluation: Performance benchmarks, comparison to Datomic/XTDB/Fluree
- Framing: Engineering integration solving real problem

**Research Papers (SIGIR/EMNLP):**
- Contribution: New tasks (ghost retrieval, temporal code understanding)
- Evaluation: Task-specific benchmarks with human evaluation
- Framing: Empirical studies on understudied problems

Together, they tell a complete story without overclaiming.

---

## Next Steps

### Immediate (0-6 months)
1. **Prioritize**: Choose one experiment to start (recommend Experiment 1 - more tractable)
2. **Dataset scoping**: Select target repositories, estimate annotation effort
3. **Baseline implementation**: Set up retrieval baselines for comparison
4. **Iterate**: Run small-scale pilot before full experiment

### Medium-term (6-12 months)
5. **Run Experiment 2**: With theoretical grounding from ICL dynamics work
6. **Analyze format effects**: Begin ablations on context format (Direction A)
7. **Build benchmark suite**: Consolidate into reusable temporal code understanding benchmarks

### Longer-term (12-24 months)
8. **Explore LoRA adaptation**: If Experiments 1-2 show promise, investigate Direction B
9. **Track ICL dynamics research**: Monitor for advances that enable Direction C
10. **Community building**: Release benchmarks, engage with temporal IR and code LLM communities

---

## References

### Core ICL Dynamics Papers

1. B. Dherin, M. Munn, H. Mazzawi, M. Wunder, and J. Gonzalvo. "Learning without training: The implicit dynamics of in-context learning." arXiv:2507.16003, 2025. https://arxiv.org/abs/2507.16003

2. "A Simple Generalisation of the Implicit Dynamics of In-Context Learning." arXiv:2512.11255, 2025. https://arxiv.org/abs/2512.11255

3. "Equivalence of Context and Parameter Updates in Modern Transformer Blocks." arXiv:2511.17864, 2025. https://arxiv.org/abs/2511.17864

### Related Areas

4. Microsoft GraphRAG. "GraphRAG: Unlocking LLM discovery on narrative private data." 2024. https://github.com/microsoft/graphrag

5. Snodgrass, R. "Developing Time-Oriented Database Applications in SQL." Morgan Kaufmann, 1999.

6. Rossi, E. et al. "Temporal Graph Networks for Deep Learning on Dynamic Graphs." arXiv:2006.10637, 2020.

---

*This document replaces the broader ML innovations framing with focused, defensible research contributions grounded in emerging theoretical understanding of in-context learning.*
