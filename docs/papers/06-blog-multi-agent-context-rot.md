# Why Your Multi-Agent System Forgets: Context Rot Across Agent Boundaries

**Reading time**: 12 minutes
**Status**: Draft v0.1

---

## The Problem Nobody's Talking About

You've probably seen the Chroma research on [context rot](https://research.trychroma.com/context-rot)—the disturbing finding that LLM accuracy drops 20-50% as you scale from 10K to 100K tokens. Models don't use their context uniformly. Information degrades.

But here's what that research doesn't cover: **multi-agent systems**.

When you're running AutoGen, CrewAI, or LangGraph with multiple specialized agents, context rot doesn't just happen once. It happens in every agent's context window. And then information degrades *again* at every handoff between agents.

We ran experiments. The results aren't pretty.

---

## The Numbers Are Worse Than You Think

We tested four popular multi-agent frameworks on temporally-sensitive tasks—things like "track how this system evolved" or "figure out when this bug was introduced."

**Task completion rates:**

| Framework | Success Rate |
|-----------|--------------|
| AutoGen | 58% |
| CrewAI | 54% |
| LangGraph | 61% |
| Sequential baseline | 48% |

That's **40-50% failure rates** on tasks that require agents to maintain consistent understanding of what changed and when.

When we dug into *why* tasks failed, we found three distinct failure modes.

---

## Failure Mode 1: Temporal Drift

Agents operate on stale assumptions about state.

```
Agent A (start):    "User has 3 items in cart"
[... 5 minutes of processing ...]
Agent B (later):    "User has 3 items in cart"  # Actually 5 now
Agent C (finally):  Processes checkout for 3 items
Result:             2 items never charged
```

This happens constantly. Agent A reads state, does work, hands off to Agent B. By the time Agent B acts, the state has changed. But Agent B inherited Agent A's snapshot, not reality.

**34% of our failures were temporal drift.**

---

## Failure Mode 2: Handoff Decay

Every time agents hand off information, details get lost. It's the telephone game with AI.

Here's a real example from our tests:

```
Original context:
  "Revenue declined 15% due to supply chain disruptions
   in Q3, specifically the semiconductor shortage affecting
   our Taiwan suppliers."

After Agent A → B summarization:
  "Revenue declined due to supply chain issues"

After Agent B → C:
  "Revenue declined"

After Agent C → D:
  "Company had issues with revenue"
```

By the time the final agent acts, critical context is gone. The specific cause (semiconductor shortage), the timing (Q3), the magnitude (15%), the location (Taiwan)—all lost.

**28% of our failures were handoff decay.**

---

## Failure Mode 3: Consistency Fragmentation

Different agents develop contradictory beliefs about what happened.

```
Agent A: "TokenValidator was removed in v2.0"
Agent B: "TokenValidator is the primary validation approach"
Agent C: [sees contradictions, gets confused]
Agent C: "There is no TokenValidator"  # Wrong!
```

Without a single source of truth, agents accumulate inconsistent facts. When a later agent sees these contradictions, it often "resolves" them by picking one arbitrarily—or worse, inventing a third wrong answer.

**24% of our failures were consistency fragmentation.**

---

## The Math Gets Ugly Fast

Here's the formula for multi-agent context rot:

```
Multi-Agent Rot = Individual Rot × Handoff Loss × Consistency Divergence
```

Let's plug in realistic numbers.

**Individual rot:** Each agent loses ~20% of relevant context due to standard context rot.

**Handoff loss:** Each handoff preserves ~85% of information (pretty generous estimate).

**With 5 agents and 4 handoffs:**

```
Effective retention = 0.8 × 0.85^4 = 0.8 × 0.52 = 42%
```

You're retaining **42%** of relevant information by the time the final agent acts.

This explains why our benchmarks showed task completion dropping from 71% (2 handoffs) to 38% (6 handoffs).

---

## Why Current Solutions Don't Work

**"Just share context between agents"**

Shared context windows still rot. You're subject to the same degradation as single-agent systems, just distributed across agents.

**"Use summarization"**

Summarization is literally handoff decay by design. You're trading detail for brevity. Temporal information ("Q3", "after the migration", "before v2.0") is exactly what gets summarized away.

**"Vector databases handle this"**

Vector retrieval is stateless. It doesn't know what changed between retrievals. Ask "what employees does Acme have?" and you get current state. Ask it again after Acme laid off half their staff, and there's no connection—no awareness that something *changed*.

**"Message passing between agents"**

Messages degrade at each hop. See "handoff decay" above.

---

## The Missing Primitive: Temporal Ground Truth

What if agents didn't have to rely on context windows for temporal information?

What if there was an **external source of truth** that:
- Doesn't degrade with token count
- Tracks explicit temporal bounds ("valid from X to Y")
- Preserves what changed, not just current state
- Remains consistent across all agent queries

This is what we call **temporal grounding**.

---

## Temporal Grounding in Practice

Here's how it works with BraneDB:

```python
class TemporalGroundedAgent:
    def __init__(self, db: BraneDB):
        self.db = db

    def get_context(self, entity: str) -> str:
        # Get current state - always fresh, never stale
        state = self.db.query(entity).at("now")

        # Get what changed recently
        deltas = self.db.query(entity).deltas(since="24h")

        # Format for agent consumption
        return f"""
Entity: {entity}
Current state: {state}
Recent changes: {deltas}
"""

    def record_finding(self, entity: str, finding: dict):
        # Agent observations become ground truth
        self.db.record(entity, finding, timestamp=now())
```

The key insight: **agents query external truth, not inherited context**.

When Agent B starts working, it doesn't rely on Agent A's summary. It queries BraneDB directly for current state and recent changes. The information is fresh, not decayed.

---

## Handling Handoffs Without Decay

Traditional handoff:
```
Agent A → [serialize full context] → Agent B
```

Temporal grounded handoff:
```
Agent A → [entity IDs + task description] → Agent B
Agent B → [queries BraneDB for canonical state] → works with fresh data
```

Agent B doesn't inherit Agent A's (potentially stale, definitely summarized) view of entities. It gets the canonical state directly from temporal ground truth.

```python
def temporal_handoff(from_agent, to_agent, task):
    # Record what from_agent learned
    from_agent.flush_observations_to_db()

    # Handoff is lightweight - just entity references
    handoff = {
        "task": task.description,
        "entities": task.relevant_entity_ids,  # IDs, not serialized state
        "started_at": task.start_time
    }

    # to_agent queries fresh state
    to_agent.start_task(handoff)
    # ↳ internally queries db.query(entity).at("now") for each entity
```

---

## Ghost Entities: The Hardest Problem

The single hardest category in our benchmark? **Ghost entities**—things that used to exist but were deleted.

```
Task: "Help migrate code using the /v1/users/bulk endpoint"

Problem: That endpoint was removed in v2. It's a ghost.
```

Without temporal grounding, agents fail badly:
- "That endpoint doesn't exist" (technically true, but unhelpful)
- Hallucinate that it still exists
- Can't explain what replaced it

With temporal grounding:

```python
# Query includes ghosts
result = db.query("endpoint:/v1/users/bulk", include_ghosts=True)

# Returns:
{
    "entity": "endpoint:/v1/users/bulk",
    "ghost": True,
    "existed_from": "2020-03-01",
    "deleted_at": "2024-01-15",
    "deletion_reason": "Replaced by streaming API for better scalability",
    "replacement": "endpoint:/v2/users/stream",
    "migration_guide": "..."
}
```

The agent can now give a helpful answer: "That endpoint was removed in January 2024. Here's the migration path to the streaming API that replaced it."

**Our experiments showed 61% improvement on ghost entity tasks with temporal grounding.**

---

## Results: The Full Picture

We re-ran our multi-agent benchmarks with temporal grounding via BraneDB:

| Configuration | Success Rate | Improvement |
|---------------|--------------|-------------|
| AutoGen | 58% | - |
| AutoGen + TG | **76%** | +31% |
| CrewAI | 54% | - |
| CrewAI + TG | **74%** | +37% |
| LangGraph | 61% | - |
| LangGraph + TG | **79%** | +30% |

**Average improvement: 34%**

But the gains scale with complexity:

| Handoffs | Baseline | + Temporal Grounding | Relative Gain |
|----------|----------|---------------------|---------------|
| 2 | 71% | 82% | +15% |
| 4 | 53% | 76% | +43% |
| 6 | 38% | 71% | +87% |

The more complex your system, the more temporal grounding helps. At 6 handoffs, it nearly doubles your success rate.

---

## Failure Mode Reduction

| Failure Mode | Before | After | Reduction |
|--------------|--------|-------|-----------|
| Temporal drift | 34% | 8% | -76% |
| Handoff decay | 28% | 11% | -61% |
| Consistency fragmentation | 24% | 6% | -75% |
| Ghost denial | 14% | 4% | -71% |

All three failure modes drop dramatically when agents have external temporal ground truth instead of relying on decaying context.

---

## When to Use Temporal Grounding

**Good fit:**
- Multi-agent systems with 3+ agents
- Tasks requiring "what changed" reasoning
- Long-running agent sessions
- Systems with frequently-updated state
- Debugging/investigation tasks (where history matters)

**Less benefit:**
- Single-step tasks
- Purely stateless computation
- Systems where all context fits easily in one window
- Tasks with no temporal reasoning component

---

## Try It Yourself

If you're building multi-agent systems, here's how to add temporal grounding:

1. **Model your entities temporally**
   ```python
   db.create_entity("company:acme", {
       "employees": 50,
       "status": "active"
   }, valid_from="2024-01-01")
   ```

2. **Have agents query ground truth, not inherited context**
   ```python
   def agent_start(task):
       for entity_id in task.entities:
           fresh_state = db.query(entity_id).at("now")
           recent_changes = db.query(entity_id).deltas(since=task.start)
   ```

3. **Record agent observations**
   ```python
   def agent_complete(findings):
       for entity, observation in findings.items():
           db.record(entity, observation, timestamp=now())
   ```

4. **Query ghosts when needed**
   ```python
   result = db.query(entity_id, include_ghosts=True)
   if result.ghost:
       # Handle deleted entity appropriately
   ```

---

## What's Next

We're releasing **MATCH** (Multi-Agent Temporal Coordination Harness)—a benchmark specifically designed to test temporal consistency across agent boundaries. It includes:

- 650 tasks across 4 categories
- Metrics for temporal consistency, handoff retention, and drift
- Baseline results for AutoGen, CrewAI, and LangGraph

If you're building multi-agent infrastructure, we'd love your feedback on the benchmark.

---

## Key Takeaways

1. **Multi-agent context rot is real and severe.** 40-50% failure rates on temporally-sensitive tasks.

2. **It's worse than single-agent rot.** Degradation compounds: individual rot × handoff loss × N agents.

3. **Three failure modes:** Temporal drift (stale state), handoff decay (lost details), consistency fragmentation (contradictory beliefs).

4. **Current solutions don't address temporality.** Shared context still rots. Summarization discards temporal detail. Vector DBs don't track change.

5. **Temporal grounding works.** External persistent memory that tracks state evolution gives agents consistent, fresh, temporally-aware context.

6. **Gains scale with complexity.** 15% improvement at 2 handoffs → 87% improvement at 6 handoffs.

Your multi-agent system is forgetting things. Temporal grounding helps it remember.

---

**Resources:**
- [BraneDB Documentation](/docs)
- [MATCH Benchmark](https://github.com/branedb/match-benchmark)
- [Full Paper (arXiv)](link-pending)

---

*Last Updated: January 2026*
