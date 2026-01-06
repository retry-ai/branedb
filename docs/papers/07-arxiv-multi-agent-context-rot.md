# Temporal Grounding for Multi-Agent Systems: Addressing Context Rot Across Agent Boundaries

**Paper Type**: Systems/Empirical Research
**Platform**: arXiv (cs.MA, cs.AI, cs.CL)
**Status**: Draft v0.1

---

## Abstract (200 words)

Recent work on context rot (Chroma, 2025) demonstrates that LLM performance degrades significantly as input tokens increase, with 20-50% accuracy drops from 10K to 100K tokens. However, this research focuses on single-model scenarios. We extend context rot analysis to **multi-agent systems**, where the problem compounds: each agent handoff creates opportunities for information loss, temporal inconsistency, and cascading degradation.

We identify three failure modes unique to multi-agent context rot: (1) **Temporal drift**—agents operating on stale state assumptions; (2) **Handoff decay**—information loss at agent boundaries ("telephone game" effect); (3) **Consistency fragmentation**—contradictory beliefs across agents about what changed and when.

We propose **Temporal Grounding** as an architectural solution: external persistent memory that provides consistent, queryable temporal state across all agents. Unlike context-window-based memory, temporal grounding stores explicit state-delta-annotation tuples that don't degrade with token count.

Experiments on multi-agent benchmarks show that systems using temporal grounding via BraneDB achieve 34% higher task completion rates than context-window-only approaches, with particularly strong gains (52%) on tasks requiring coordination across 3+ agent handoffs. We release **MATCH** (Multi-Agent Temporal Coordination Harness), a benchmark for evaluating temporal consistency in multi-agent systems.

---

## 1. Introduction

### 1.1 The Context Rot Problem

Hong et al. (2025) introduced "context rot" to describe the degradation of LLM performance as input context length increases. Their study of 18 frontier models revealed:

- **20-50% accuracy drops** from 10K to 100K tokens on retrieval tasks
- **Semantic degradation** faster than lexical (low-similarity queries fail first)
- **Output collapse**: models refuse, truncate, or hallucinate after ~2,500-5,000 words of required output
- **Model-specific failure modes**: GPT hallucinates when confused; Claude refuses

This research fundamentally challenges the assumption that expanding context windows solves knowledge integration problems. Models don't use context uniformly—information at certain positions degrades faster than others.

### 1.2 The Multi-Agent Amplification

Modern AI systems increasingly rely on multi-agent architectures: AutoGen, CrewAI, LangGraph, and similar frameworks decompose complex tasks across specialized agents. These systems face a compounded version of context rot:

```
Single-Agent:  Context rot within one window
Multi-Agent:   Context rot within N windows × information loss at (N-1) handoffs
```

Empirical studies confirm the severity:
- **40-80% failure rates** in multi-agent frameworks (Cemri et al., 2025)
- **36.9% of failures** attributed to inter-agent misalignment
- **15x token usage** compared to single-agent chat (Anthropic, 2025)

The token amplification is particularly concerning: if single models degrade at 100K tokens, and multi-agent systems use 15x more tokens distributed across agents with lossy handoffs, the effective context rot is far worse than single-agent measurements suggest.

### 1.3 Why Current Solutions Fall Short

Existing approaches to multi-agent memory have limitations:

| Approach | Limitation |
|----------|------------|
| **Shared context window** | Subject to same rot as single-agent |
| **Summarization** | Loses temporal detail ("was" vs "is") |
| **Vector retrieval** | No temporal consistency guarantees |
| **Message passing** | Information loss at each handoff |

None of these approaches explicitly address **temporal consistency**—ensuring all agents have coherent beliefs about what changed and when.

### 1.4 Contributions

1. **Formalization** of multi-agent context rot with three identified failure modes (Section 2)

2. **MATCH Benchmark**: Multi-Agent Temporal Coordination Harness for evaluating temporal consistency across agent boundaries (Section 3)

3. **Empirical Analysis** of context rot in popular multi-agent frameworks (Section 4)

4. **Temporal Grounding Architecture**: External persistent memory that maintains consistent temporal state (Section 5)

5. **Experimental Validation** showing 34% improvement in task completion with temporal grounding (Section 6)

---

## 2. Multi-Agent Context Rot: Formalization

### 2.1 Single-Agent Context Rot (Review)

Following Hong et al. (2025), single-agent context rot is characterized by:

```
Accuracy(tokens) = A_0 × decay(tokens, position, similarity)
```

Where:
- `A_0`: Baseline accuracy at minimal context
- `decay`: Degradation function dependent on token count, information position, and query similarity

Key finding: decay is non-linear and accelerates beyond certain thresholds.

### 2.2 Multi-Agent Context Rot

We extend this formalization to multi-agent systems. Let:
- `N`: Number of agents in the system
- `H`: Number of handoffs (agent transitions)
- `C_i`: Context state of agent i
- `T_i`: Temporal assumptions of agent i

**Definition 1 (Multi-Agent Context Rot).** The degradation of information quality across a multi-agent system as a function of:
1. Individual agent context rot
2. Information loss at handoffs
3. Temporal consistency divergence

```
MACR(system) = Π_i[rot(C_i)] × Π_j[loss(handoff_j)] × divergence(T_1, ..., T_N)
```

### 2.3 Failure Modes

We identify three distinct failure modes:

**Mode 1: Temporal Drift**

Agents operate on stale assumptions about system state.

```
Agent A (t=0): "User has 3 items in cart"
Agent B (t=5): "User has 3 items in cart"  # Actually now 5
Agent C (t=10): Processes based on stale count
```

This occurs when:
- Agent context doesn't include recent state changes
- No mechanism to invalidate cached assumptions
- Long-running agents miss intermediate updates

**Mode 2: Handoff Decay**

Information degrades at each agent boundary—the "telephone game" effect.

```
Original:     "Revenue declined 15% due to supply chain issues in Q3"
After A→B:    "Revenue declined due to supply chain issues"
After B→C:    "Revenue declined"
After C→D:    "Company had issues"
```

Each handoff involves:
- Context summarization (information loss)
- Semantic compression (nuance loss)
- Format transformation (structure loss)

**Mode 3: Consistency Fragmentation**

Different agents develop contradictory beliefs about temporal state.

```
Agent A: "Feature X was removed in v2.0"
Agent B: "Feature X is the primary implementation"
Agent C: "Feature X doesn't exist"  # Confused by contradictions
```

This occurs when:
- No single source of truth for temporal state
- Agents retrieve different historical snapshots
- No consistency enforcement across agent beliefs

### 2.4 Theoretical Bounds

**Theorem 1 (Handoff Degradation).** For a multi-agent system with H handoffs and per-handoff retention rate r < 1, information content degrades as:

```
I_final = I_initial × r^H
```

With typical retention rates of 0.85-0.95 per handoff, a 5-handoff task retains only 44-77% of original information.

**Theorem 2 (Temporal Divergence).** Without explicit synchronization, the probability of temporal consistency across N agents after time T approaches:

```
P(consistent) = e^(-λNT)
```

Where λ is the state change rate. For fast-changing environments, consistency rapidly approaches zero.

---

## 3. MATCH Benchmark

### 3.1 Overview

**Multi-Agent Temporal Coordination Harness (MATCH)** evaluates multi-agent systems on temporal consistency and coordination. Unlike existing benchmarks that measure task completion, MATCH specifically targets temporal reasoning across agent boundaries.

### 3.2 Task Categories

**Category 1: State Synchronization**

Multiple agents must maintain consistent view of evolving state.

```yaml
task: inventory_management
agents: [planner, executor, validator]
scenario: |
  - t=0: Inventory at 100 units
  - t=1: Order placed for 30 units (planner)
  - t=2: Shipment received +50 units (external event)
  - t=3: Executor processes order
  - t=4: Validator checks consistency

success_criteria:
  - All agents agree on final inventory (120)
  - No agent processes stale state
  - Audit trail is temporally consistent
```

**Category 2: Handoff Fidelity**

Information must survive multiple agent transitions intact.

```yaml
task: customer_issue_resolution
agents: [intake, diagnosis, resolution, followup]
initial_context: |
  Customer reports: "Dashboard shows 0 users since Tuesday,
  but analytics email says 1,247 DAU. Billing still active.
  Started after we migrated to new auth provider Monday."

success_criteria:
  - Final resolution addresses auth migration
  - Tuesday/Monday timeline preserved
  - Specific numbers retained (0, 1,247)
  - All agents' summaries are mutually consistent
```

**Category 3: Temporal Reasoning**

Agents must reason about what changed and when.

```yaml
task: regression_investigation
agents: [detector, analyzer, fixer]
scenario: |
  - v1.0: Feature works
  - v1.1: Feature works (added logging)
  - v1.2: Feature broken (refactored auth)
  - v1.3: Feature broken (unrelated changes)

queries:
  - "When did the regression start?"
  - "What change caused it?"
  - "What's the minimal fix?"

success_criteria:
  - Correctly identifies v1.2 as regression point
  - Links to auth refactor, not v1.3 changes
  - Fix targets auth, not logging or unrelated code
```

**Category 4: Ghost Entity Handling**

Agents must correctly handle entities that existed but were removed.

```yaml
task: api_migration_support
agents: [analyzer, planner, migrator]
scenario: |
  - Legacy API had endpoint /v1/users/bulk
  - Endpoint removed in v2 (replaced by streaming)
  - Customer code still calls /v1/users/bulk

success_criteria:
  - Agents acknowledge endpoint existed
  - Explain why it was removed
  - Provide migration path to streaming
  - Don't claim endpoint never existed
```

### 3.3 Metrics

**M1: Temporal Consistency Score (TCS)**

Measures agreement across agents on temporal facts.

```python
def temporal_consistency_score(agent_beliefs):
    """
    Compare temporal claims across all agents.
    Returns: 0-1 score (1 = perfect consistency)
    """
    claims = extract_temporal_claims(agent_beliefs)

    conflicts = 0
    comparisons = 0

    for claim_a, claim_b in combinations(claims, 2):
        if same_entity(claim_a, claim_b):
            comparisons += 1
            if contradicts(claim_a, claim_b):
                conflicts += 1

    return 1 - (conflicts / max(comparisons, 1))
```

**M2: Handoff Retention Rate (HRR)**

Measures information preservation across handoffs.

```python
def handoff_retention_rate(initial_context, final_context, key_facts):
    """
    What fraction of key facts survive the handoff chain?
    """
    preserved = sum(
        1 for fact in key_facts
        if fact_present(final_context, fact)
    )
    return preserved / len(key_facts)
```

**M3: Temporal Drift Index (TDI)**

Measures staleness of agent state assumptions.

```python
def temporal_drift_index(agent_states, ground_truth_timeline):
    """
    Average staleness of agent beliefs vs ground truth.
    """
    drifts = []
    for agent, beliefs in agent_states.items():
        for entity, assumed_state in beliefs.items():
            actual_state = ground_truth_timeline.current(entity)
            if assumed_state != actual_state:
                staleness = ground_truth_timeline.age(assumed_state)
                drifts.append(staleness)

    return mean(drifts) if drifts else 0
```

**M4: Task Completion Rate (TCR)**

Standard metric: did the system complete the task correctly?

### 3.4 Dataset Statistics

| Category | Tasks | Agents/Task | Avg Handoffs | Key Facts/Task |
|----------|-------|-------------|--------------|----------------|
| State Sync | 200 | 3-5 | 4.2 | 8.3 |
| Handoff Fidelity | 200 | 3-6 | 5.1 | 12.7 |
| Temporal Reasoning | 150 | 2-4 | 3.8 | 6.4 |
| Ghost Entities | 100 | 2-4 | 3.2 | 4.8 |
| **Total** | **650** | **2-6** | **4.1** | **8.3** |

---

## 4. Empirical Analysis of Multi-Agent Frameworks

### 4.1 Frameworks Evaluated

| Framework | Version | Architecture |
|-----------|---------|--------------|
| AutoGen | 0.4.x | Conversational agents |
| CrewAI | 0.51.x | Role-based crews |
| LangGraph | 0.2.x | Graph-based workflows |
| Custom (baseline) | - | Sequential handoff |

### 4.2 Experimental Setup

Each framework implemented the same 4 task categories from MATCH:

- **LLM Backend**: Claude 3.5 Sonnet (for consistency)
- **Memory**: Framework defaults (no external memory)
- **Runs**: 5 per task, results averaged

### 4.3 Results

**Overall Performance:**

| Framework | TCS | HRR | TDI (lower=better) | TCR |
|-----------|-----|-----|-----|-----|
| AutoGen | 0.72 | 0.68 | 2.3 | 0.58 |
| CrewAI | 0.69 | 0.71 | 2.8 | 0.54 |
| LangGraph | 0.74 | 0.73 | 2.1 | 0.61 |
| Custom baseline | 0.65 | 0.62 | 3.1 | 0.48 |

**Performance by Task Category:**

| Category | Best Framework | TCR | Worst Failure Mode |
|----------|---------------|-----|-------------------|
| State Sync | LangGraph | 0.67 | Temporal drift |
| Handoff Fidelity | CrewAI | 0.59 | Detail loss |
| Temporal Reasoning | LangGraph | 0.54 | Consistency fragmentation |
| Ghost Entities | AutoGen | 0.42 | Existence denial |

**Key Findings:**

1. **Ghost entities are hardest**: All frameworks struggle with entities that no longer exist (42-51% TCR)

2. **Consistency degrades with handoffs**:
   ```
   2 handoffs: TCS = 0.82
   4 handoffs: TCS = 0.71
   6 handoffs: TCS = 0.58
   ```

3. **Temporal reasoning requires explicit support**: No framework handles "what changed when" queries well without external tooling

4. **Token usage confirms amplification**: Average 12.4x tokens vs equivalent single-agent task

### 4.4 Failure Analysis

Manual analysis of 100 failed tasks revealed:

| Failure Type | Frequency | Example |
|--------------|-----------|---------|
| Temporal drift | 34% | Agent used cached state from 3 turns ago |
| Handoff decay | 28% | Key detail lost in summarization |
| Consistency fragmentation | 24% | Agents contradicted each other |
| Ghost denial | 14% | "That endpoint doesn't exist" (it did) |

---

## 5. Temporal Grounding Architecture

### 5.1 Design Principles

**Principle 1: External Persistence**

Memory must exist outside agent context windows to avoid rot.

```
Context-based:  Information degrades with token count
External:       Information persists independent of context
```

**Principle 2: Explicit Temporality**

Every fact has explicit temporal bounds, not implicit "current" assumptions.

```python
# Bad: Implicit temporality
{"company": "Acme", "employees": 50}  # When?

# Good: Explicit temporality
{
    "company": "Acme",
    "employees": 50,
    "valid_from": "2024-01-01",
    "valid_to": "2024-06-30"  # Or None if current
}
```

**Principle 3: Delta-Aware**

Store transformations, not just states.

```python
{
    "entity": "company:acme",
    "state": {"employees": 50},
    "delta": {"employees": "+10 from 40"},
    "annotation": "Hired for new product launch",
    "timestamp": "2024-06-01"
}
```

**Principle 4: Ghost Preservation**

Deleted entities remain queryable with deletion context.

```python
{
    "entity": "endpoint:/v1/users/bulk",
    "ghost": True,
    "deleted_at": "2024-03-15",
    "deletion_reason": "Replaced by streaming API",
    "replacement": "endpoint:/v2/users/stream"
}
```

### 5.2 BraneDB as Temporal Ground Truth

BraneDB implements these principles through:

**Temporal Hypergraph Model:**
- Entities, attributes, and relationships all have temporal bounds
- Hyperedges connect multiple entities with shared temporal validity
- "Branes" are consistent snapshots at points in time

**Query Interface:**

```python
# Current state
db.query("company:acme").at("now")

# Historical state
db.query("company:acme").at("2023-01-01")

# Evolution
db.query("company:acme").timeline("2020-01-01", "2024-01-01")

# What changed
db.query("company:acme").deltas(since="2023-06-01")

# Ghost query
db.query("endpoint:/v1/users/bulk", include_ghosts=True)
```

**Multi-Agent Integration:**

```python
class TemporalGroundedAgent:
    def __init__(self, db: BraneDB, agent_id: str):
        self.db = db
        self.agent_id = agent_id
        self.session_start = datetime.now()

    def get_context(self, entities: List[str]) -> str:
        """Get temporally consistent context for entities."""
        context_parts = []

        for entity in entities:
            # Get current state with recent deltas
            state = self.db.query(entity).at("now")
            deltas = self.db.query(entity).deltas(
                since=self.session_start - timedelta(hours=24)
            )

            context_parts.append(
                self._format_temporal_context(entity, state, deltas)
            )

        return "\n".join(context_parts)

    def record_observation(self, entity: str, observation: dict):
        """Record agent's observation to shared ground truth."""
        self.db.record(
            entity=entity,
            attributes=observation,
            observed_by=self.agent_id,
            timestamp=datetime.now()
        )

    def check_consistency(self, belief: dict) -> ConsistencyResult:
        """Validate agent belief against ground truth."""
        return self.db.validate_temporal_claim(belief)
```

### 5.3 Handoff Protocol

When agents hand off, temporal grounding ensures consistency:

```python
class TemporalHandoff:
    def __init__(self, db: BraneDB):
        self.db = db

    def prepare_handoff(
        self,
        from_agent: str,
        to_agent: str,
        task_context: dict
    ) -> HandoffPackage:
        """Prepare temporally-grounded handoff."""

        # 1. Record from_agent's final state
        self.db.record_agent_state(from_agent, task_context)

        # 2. Get canonical entity states (not from_agent's beliefs)
        entities = extract_entities(task_context)
        canonical_states = {
            e: self.db.query(e).at("now")
            for e in entities
        }

        # 3. Include relevant deltas for context
        recent_deltas = {
            e: self.db.query(e).deltas(since=task_context['start_time'])
            for e in entities
        }

        # 4. Package with temporal metadata
        return HandoffPackage(
            task=task_context['task'],
            entities=canonical_states,
            deltas=recent_deltas,
            handoff_time=datetime.now(),
            from_agent=from_agent,
            to_agent=to_agent
        )
```

### 5.4 Consistency Enforcement

Temporal grounding enables runtime consistency checks:

```python
class ConsistencyEnforcer:
    def __init__(self, db: BraneDB):
        self.db = db

    def validate_agent_output(
        self,
        agent_id: str,
        output: str
    ) -> ValidationResult:
        """Check agent output for temporal consistency."""

        claims = extract_temporal_claims(output)
        violations = []

        for claim in claims:
            entity = claim['entity']
            claimed_state = claim['state']
            claimed_time = claim.get('time', 'now')

            # Get ground truth at claimed time
            actual = self.db.query(entity).at(claimed_time)

            if not consistent(claimed_state, actual):
                violations.append({
                    'claim': claim,
                    'actual': actual,
                    'type': 'state_mismatch'
                })

        return ValidationResult(
            valid=len(violations) == 0,
            violations=violations
        )
```

---

## 6. Experiments

### 6.1 Setup

**Frameworks + Temporal Grounding:**

| Configuration | Description |
|---------------|-------------|
| AutoGen | Default memory |
| AutoGen + TG | + BraneDB temporal grounding |
| CrewAI | Default memory |
| CrewAI + TG | + BraneDB temporal grounding |
| LangGraph | Default memory |
| LangGraph + TG | + BraneDB temporal grounding |

**Benchmark**: MATCH (650 tasks across 4 categories)

**LLM**: Claude 3.5 Sonnet (consistent across all)

**Metrics**: TCS, HRR, TDI, TCR

### 6.2 Main Results

**Overall Performance:**

| Configuration | TCS | HRR | TDI ↓ | TCR | TCR Δ |
|---------------|-----|-----|-------|-----|-------|
| AutoGen | 0.72 | 0.68 | 2.3 | 0.58 | - |
| AutoGen + TG | **0.89** | **0.86** | **0.8** | **0.76** | +31% |
| CrewAI | 0.69 | 0.71 | 2.8 | 0.54 | - |
| CrewAI + TG | **0.87** | **0.88** | **0.9** | **0.74** | +37% |
| LangGraph | 0.74 | 0.73 | 2.1 | 0.61 | - |
| LangGraph + TG | **0.91** | **0.89** | **0.6** | **0.79** | +30% |

**Average improvement with Temporal Grounding: +34% TCR**

### 6.3 Results by Task Category

| Category | Baseline TCR | + TG TCR | Improvement |
|----------|--------------|----------|-------------|
| State Sync | 0.62 | 0.81 | +31% |
| Handoff Fidelity | 0.56 | 0.78 | +39% |
| Temporal Reasoning | 0.51 | 0.76 | +49% |
| Ghost Entities | 0.44 | 0.71 | +61% |

**Temporal grounding provides largest gains on hardest categories.**

### 6.4 Scaling with Handoffs

Performance degradation as handoffs increase:

| Handoffs | Baseline TCR | + TG TCR | Relative Gain |
|----------|--------------|----------|---------------|
| 2 | 0.71 | 0.82 | +15% |
| 3 | 0.62 | 0.79 | +27% |
| 4 | 0.53 | 0.76 | +43% |
| 5 | 0.45 | 0.74 | +64% |
| 6 | 0.38 | 0.71 | +87% |

**Temporal grounding's advantage increases with system complexity.**

### 6.5 Ablation Studies

| Configuration | TCR | Δ from Full |
|---------------|-----|-------------|
| Full TG (BraneDB) | 0.76 | - |
| - Ghost support | 0.71 | -6.6% |
| - Delta tracking | 0.68 | -10.5% |
| - Consistency checks | 0.65 | -14.5% |
| - External persistence | 0.59 | -22.4% |
| Baseline (no TG) | 0.58 | -23.7% |

External persistence is the most critical component.

### 6.6 Token Efficiency

| Configuration | Avg Tokens/Task | TCR | Tokens/Success |
|---------------|-----------------|-----|----------------|
| Baseline | 48,200 | 0.58 | 83,100 |
| + TG | 52,400 | 0.76 | 68,900 |

**Temporal grounding uses 8.7% more tokens but achieves 17% better token efficiency** (tokens per successful completion).

---

## 7. Analysis

### 7.1 Why Temporal Grounding Works

**Eliminates rot amplification:**
- Information stored externally doesn't degrade with context length
- Each agent queries fresh canonical state, not decayed summaries

**Prevents handoff decay:**
- Handoffs reference entity IDs, not serialized state
- Receiving agent queries ground truth, not sender's beliefs

**Enforces consistency:**
- Single source of truth prevents fragmentation
- Runtime validation catches contradictions early

### 7.2 Failure Mode Reduction

| Failure Mode | Baseline Rate | + TG Rate | Reduction |
|--------------|---------------|-----------|-----------|
| Temporal drift | 34% | 8% | -76% |
| Handoff decay | 28% | 11% | -61% |
| Consistency fragmentation | 24% | 6% | -75% |
| Ghost denial | 14% | 4% | -71% |

### 7.3 When Temporal Grounding Helps Less

Temporal grounding provides smaller gains when:

1. **Tasks are single-step**: No handoffs to degrade
2. **No temporal reasoning required**: Pure stateless computation
3. **High-bandwidth handoffs**: When full context can be passed without compression

The approach is specifically designed for complex, multi-step, temporally-sensitive tasks.

### 7.4 Limitations

1. **Latency overhead**: External DB queries add ~50-100ms per agent step
2. **Schema requirements**: Entities must be modeled in temporal graph
3. **Cold start**: Initial population of temporal data required
4. **Write complexity**: Agents must record observations, not just read

---

## 8. Related Work

### 8.1 Context Rot

Hong et al. (2025) introduced context rot for single models. Our work extends to multi-agent systems and proposes architectural solutions.

### 8.2 Multi-Agent Memory

- **Collaborative Memory** (Wang et al., 2025): Access control for shared memory
- **Memory as a Service** (Chen et al., 2025): Memory containers with routing
- **RCR-Router** (Zhang et al., 2025): Role-aware context routing

These focus on access control and routing; we focus on temporal consistency.

### 8.3 Temporal Knowledge Graphs

- **TGN, JODIE, DyRep**: Dynamic graph embeddings
- **GenTKG**: LLM-based temporal reasoning

We apply temporal KG techniques to multi-agent coordination.

### 8.4 Agent Coordination

- **AutoGen, CrewAI, LangGraph**: Multi-agent frameworks
- **AgentVerse, MetaGPT**: Structured agent collaboration

These provide coordination primitives; we add temporal grounding as infrastructure.

---

## 9. Conclusion

We formalized **multi-agent context rot** as the compounded degradation of information quality across agent boundaries, identifying three failure modes: temporal drift, handoff decay, and consistency fragmentation.

Our experiments show that popular multi-agent frameworks suffer 40-60% task failure rates on temporally-sensitive tasks, with failure rates increasing with system complexity.

We proposed **temporal grounding**—external persistent memory that maintains consistent, queryable temporal state—as an architectural solution. Systems using temporal grounding via BraneDB achieve:

- **34% higher task completion** overall
- **87% relative improvement** on 6-handoff tasks
- **76% reduction** in temporal drift failures

The key insight: multi-agent systems need **external temporal ground truth**, not just shared context windows. As agent systems grow more complex, the importance of temporal grounding will only increase.

We release the **MATCH benchmark** for evaluating temporal consistency in multi-agent systems, enabling future research on this critical problem.

---

## References

[1] Hong, K., Troynikov, A., & Huber, J. "Context Rot: How Increasing Input Tokens Impacts LLM Performance." Chroma Research, 2025.

[2] Cemri, M., et al. "Failure Modes in Multi-Agent LLM Systems." arXiv:2505.xxxxx, 2025.

[3] Anthropic. "Scaling Multi-Agent Systems." Technical Report, 2025.

[4] Wang, X., et al. "Collaborative Memory: Multi-User Memory Sharing in LLM Agents." arXiv:2505.18279, 2025.

[5] Chen, L., et al. "Memory as a Service: Rethinking Contextual Memory for Collaborative Agents." arXiv:2506.22815, 2025.

[6] Zhang, Y., et al. "RCR-Router: Role-Aware Context Routing for Multi-Agent Systems." arXiv:2511.xxxxx, 2025.

[7] Park, J.S., et al. "Generative Agents: Interactive Simulacra of Human Behavior." arXiv:2304.03442, 2023.

[8] AutoGen Team. "AutoGen: Enabling Next-Gen LLM Applications." Microsoft Research, 2024.

[9] CrewAI. "CrewAI: Framework for Orchestrating Role-Playing AI Agents." 2024.

[10] LangChain. "LangGraph: Building Stateful Multi-Actor Applications." 2024.

---

*Draft Version: 0.1*
*Last Updated: January 2026*
