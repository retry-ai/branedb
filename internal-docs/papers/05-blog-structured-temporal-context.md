# One Simple Change That Improved Our RAG Accuracy by 20%

**TL;DR**: How you format retrieved context matters more than we thought. Structuring temporal information as (state, delta, annotation) instead of flat documents improves LLM accuracy by 18-27% on temporal reasoning tasks. Here's the evidence and how to implement it.

---

## The Experiment

We asked a simple question: **Does the format of retrieved context affect LLM reasoning?**

Everyone focuses on *what* to retrieve. We tested whether *how* you present it matters.

Spoiler: It matters a lot.

---

## Four Context Formats

We compared four ways to present the same information:

### Format A: Flat (Standard RAG)
```
Company Acme Oy has 50 employees. Status: active.
Industry: Software consulting. Based in Helsinki.
```

### Format B: Chronological States
```
=== Timeline ===
2020: 30 employees, active
2021: 40 employees, active
2022: 50 employees, active
```

### Format C: States + Deltas
```
CURRENT (2022): 50 employees, active

CHANGES:
[2021→2022] employees: +10 (+25%)
[2020→2021] employees: +10 (+33%)
```

### Format D: Full Structure
```
<ENTITY id="company:acme">
  <STATE time="2022">
    employees: 50
    status: active
  </STATE>

  <DELTA from="2021" to="2022">
    employees: +10 (+25%)
  </DELTA>

  <ANNOTATION>
    Continued growth following Series A.
  </ANNOTATION>
</ENTITY>
```

**Key point**: All formats contain the same information. Only structure differs.

---

## Results

### Accuracy by Query Type (Llama-3-70B)

| Format | Factual | Evolution | Explanation | Comparison | Avg |
|--------|---------|-----------|-------------|------------|-----|
| A: Flat | 72% | 48% | 42% | 51% | 53% |
| B: Chrono | 76% | 58% | 51% | 62% | 62% |
| C: +Deltas | 78% | 67% | 59% | 71% | 69% |
| D: Full | **79%** | **73%** | **67%** | **76%** | **74%** |

**Format D beats Format A by 21 percentage points on average.**

For evolution questions specifically: **+52% relative improvement**.

### Consistent Across Models

| Model | Flat (A) | Full (D) | Improvement |
|-------|----------|----------|-------------|
| Llama-3-8B | 45% | 62% | +17% |
| Llama-3-70B | 53% | 74% | +21% |
| Mistral-7B | 43% | 60% | +17% |
| GPT-4 | 58% | 79% | +21% |

The pattern holds across model sizes and families.

---

## Why Does Structure Help?

### Hypothesis 1: Reduced Inference Burden

With flat context, the model must:
1. Parse temporal references from unstructured text
2. Align states across different mentions
3. Compute changes implicitly
4. Infer relationships

Structured context provides these computations explicitly. The model reasons instead of parsing.

### Hypothesis 2: Attention Efficiency

We analyzed attention patterns:

**Flat context**: Attention dispersed across all tokens
**Structured context**: Attention focused on temporal markers and delta values

```
Format A attention on temporal query:
  [Company] [X] [has] [50] [employees]
     0.1    0.1  0.05  0.1     0.15     (scattered)

Format D attention:
  [DELTA] [employees] [+10] [+25%]
    0.2      0.25      0.3   0.25       (focused)
```

### Hypothesis 3: ICL Dynamics

Recent research shows in-context examples act as implicit weight updates. Structured context may induce more effective updates for temporal reasoning.

---

## Ablation: Which Components Matter?

| Configuration | Accuracy | Δ from Flat |
|---------------|----------|-------------|
| Flat baseline | 53% | - |
| + Timestamps | 57% | +4% |
| + Chronological order | 62% | +9% |
| + Explicit deltas | 69% | +16% |
| + Annotations | 72% | +19% |
| + Graph context | 74% | +21% |

**Biggest gains**: Explicit deltas (+7%) and chronological ordering (+5%).

---

## Does It Hurt Non-Temporal Tasks?

No. We tested on non-temporal queries:

| Task | Flat | Structured |
|------|------|------------|
| Current state lookup | 85% | 84% |
| Entity description | 82% | 81% |
| Relationship extraction | 79% | 80% |

Structured format maintains parity on tasks that don't need temporal reasoning.

---

## Implementation

### Basic Structured Context

```python
def format_temporal_context(entity, history_length=3):
    context = f"<ENTITY id='{entity.id}'>\n"

    # Current state
    context += f"<STATE time='{entity.timestamp}'>\n"
    for field, value in entity.data.items():
        context += f"  {field}: {value}\n"
    context += "</STATE>\n"

    # Deltas
    for delta in entity.deltas[-history_length:]:
        context += f"\n<DELTA from='{delta.from_time}' to='{delta.to_time}'>\n"
        for change in delta.changes:
            old, new = change['old'], change['new']
            pct = ((new - old) / old * 100) if old else 'N/A'
            context += f"  {change['field']}: {old} → {new} ({pct:+.0f}%)\n"
        context += "</DELTA>\n"

    # Annotation if available
    if entity.annotation:
        context += f"\n<ANNOTATION>\n{entity.annotation}\n</ANNOTATION>\n"

    context += "</ENTITY>"
    return context
```

### With BraneDB

```javascript
import { BraneDB } from 'branedb';

const db = new BraneDB('./knowledge.db');

// Get entity with temporal context
const entity = await db.get('entities', 'company:acme');
const timeline = await db.getTimeline('entities', 'company:acme');
const deltas = await db.getRecentDeltas('entities', 'company:acme', 3);

// Format for RAG
const context = formatTemporalContext(entity, timeline, deltas);
```

---

## Practical Guidelines

### Do
1. **Include timestamps** - even just adding dates helps (+4%)
2. **Order chronologically** - temporal order matters (+5%)
3. **Compute deltas explicitly** - don't make the model infer changes (+7%)
4. **Add annotations when available** - even templated ones help (+3%)

### Don't
1. Don't dump flat documents for temporal queries
2. Don't assume the model will figure out what changed
3. Don't bury temporal information in prose

### Format Decision Tree

```mermaid
flowchart TD
    Q{Is the query temporal?}
    Q -->|No| flat[Flat format is fine]
    Q -->|Yes| structured[Use structured format]
    structured --> lookup[Simple lookup<br/>→ State + timestamp]
    structured --> evolution[Evolution query<br/>→ States + deltas + annotations]
    structured --> comparison[Comparison<br/>→ Both states + delta between]
```

---

## The Takeaway

**Structure is signal.** For temporal reasoning, how you format context matters as much as what you retrieve.

This is low-hanging fruit: no model changes, no training, just better formatting. 20% improvement for free.

---

## Resources

- **arXiv Paper**: [link] (full experiments and ablations)
- **Code**: [link] (formatting utilities and evaluation)
- **BraneDB**: [link] (temporal context infrastructure)

---

*Simple improvements that compound. Follow for more on RAG optimization and LLM reasoning.*
