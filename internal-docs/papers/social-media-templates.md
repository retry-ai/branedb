# Social Media Templates

Ready-to-use templates for each paper across platforms. Customize with your voice and add visuals.

---

## Paper 1: BraneDB Systems

### Twitter/X Thread

```
🧵 We built a temporal knowledge graph database for AI applications.

Standard databases forget. When you delete something, it's gone.
When you update something, the old value is lost.

BraneDB remembers everything. Here's how 👇

(1/10)
```

```
The problem: RAG systems treat knowledge as static.

Ask: "Why was OAuth removed?"
Answer: "I don't see OAuth in your codebase."

It's not there because it was deleted. But the RAG has no memory of what existed before.

(2/10)
```

```
BraneDB introduces three concepts:

🔹 Branes: Point-in-time snapshots (like git commits for your data)
🔹 Strings: Changes between snapshots (what changed and why)
🔹 Ghosts: Deleted entities that remain queryable

(3/10)
```

```
Ghosts are the key insight.

When you delete an entity in BraneDB, it becomes a "ghost":
- Preserves last state
- Tracks what still references it
- Records when/why it was removed

You can query ghosts just like current data.

(4/10)
```

```
This enables queries that standard databases can't answer:

✅ "What was here before?"
✅ "Why was this removed?"
✅ "How has this evolved?"
✅ "What replaced the old approach?"

(5/10)
```

```
Architecture:

- Single SQLite file (no external services)
- Copy-on-write storage (efficient snapshots)
- Full-text search + graph traversal + temporal queries
- 64MB memory footprint

(6/10)
```

```
Performance:

📊 3,671 docs/s bulk import
📊 17ms point-in-time queries
📊 O(k) reconstruction cost (bounded by config)

(7/10)
```

```
We're using it to build FBTG+:

300K Finnish companies tracked over 10 years
Registry + financial + web + DNS data
Ground truth: bankruptcies, acquisitions

First comprehensive temporal business dataset.

(8/10)
```

```
Use cases:

- RAG systems needing historical context
- Code intelligence (deprecation, evolution)
- Compliance and audit trails
- Business intelligence

(9/10)
```

```
BraneDB is open source.

📄 Paper: [arXiv link]
💻 Code: [GitHub link]
📖 Blog: [blog link]

Try it:
npm install branedb

(10/10)
```

### LinkedIn

```
Why your RAG system needs to understand time

We've been building AI applications that treat knowledge as static snapshots. But knowledge evolves—entities are created, modified, deprecated, replaced.

When you ask a RAG system "Why was OAuth removed from the codebase?"—it can't answer. OAuth isn't in the index anymore. The system has no memory of what existed before.

We built BraneDB to solve this. It's a temporal knowledge graph database that:

• Tracks snapshots over time (like git for your data)
• Records changes with context (what changed and why)
• Preserves deleted entities as queryable "ghosts"

This enables queries impossible in standard databases:
• "What was here before?"
• "Why was this removed?"
• "How has this evolved over time?"

We're using it to build FBTG+—300K Finnish companies tracked over 10 years with registry, financial, web, and infrastructure data.

Early results: multi-modal temporal signals improve bankruptcy prediction by 12% over registry-only models.

Open source. Single SQLite file. No external infrastructure.

📄 Paper: [link]
💻 GitHub: [link]

What temporal data would you want to query in your applications?
```

### Reddit (r/MachineLearning)

```
Title: We built an embedded temporal knowledge graph for RAG applications

Hey r/MachineLearning,

We've been working on BraneDB, an embedded temporal knowledge graph database designed for AI applications.

The core problem: RAG systems treat knowledge as static. When something is deleted or changes, the historical context is lost. Ask "why was X removed?" and you get "I don't see X"—because X isn't in the index anymore.

Our approach:
- Branes: Point-in-time snapshots (like git commits for data)
- Strings: Changes between snapshots with field-level granularity
- Ghosts: Soft-deleted entities that remain queryable

Technical details:
- Single SQLite file, no external services
- Copy-on-write storage with configurable materialization
- FTS5 full-text search + graph traversal + temporal queries
- 64MB memory footprint, 3.6K docs/s import

We're using it to build FBTG+ (Finnish Business Temporal Graph)—300K companies over 10 years with multi-modal signals. Ground truth labels for bankruptcies, acquisitions, etc.

Paper: [arXiv link]
Code: [GitHub link]

Limitations:
- Single-machine only (no distributed mode yet)
- SQLite-based, so write throughput has limits
- Temporal features add ~30% storage overhead

Would love feedback on the approach. Anyone else working on temporal aspects of RAG?
```

### Hacker News

```
Title: Show HN: BraneDB – Embedded temporal knowledge graph for AI applications

BraneDB is a temporal knowledge graph database that tracks how your data evolves over time.

Core concepts:
- Branes: Point-in-time snapshots
- Strings: Changes between snapshots
- Ghosts: Deleted entities that remain queryable

This enables queries like "what was removed and why?" that standard databases can't answer.

Use cases: RAG systems needing historical context, code intelligence, compliance trails.

Single SQLite file, no external infrastructure, 64MB memory footprint.

Paper: [link]
GitHub: [link]
```

---

## Paper 2: Temporal Hyper-Connections

### Twitter/X Thread

```
🧵 DeepSeek's hyper-connections paper has a profound insight that extends beyond transformers.

They show that HOW information flows between layers matters—not just what flows.

We applied the same idea to RAG. Here's what we found 👇

(1/12)
```

```
The DeepSeek insight:

Standard residual: y = x + F(x)
Hyper-connection: y = α·x + β·F(x)

Simple addition loses information about the transformation itself.
Parameterized connections preserve it.

(2/12)
```

```
The same problem exists in RAG.

Standard RAG just dumps retrieved documents into context.
No structure. No temporal information. No transformation semantics.

The model has to infer relationships from flat text.

(3/12)
```

```
We call our approach "Temporal Hyper-Connections."

Instead of:
context = flat_documents

We use:
context = (state, delta, annotation)

The transformation is explicit.

(4/12)
```

```
Visual comparison:

FLAT:
"Company X has 50 employees. Status: active."

STRUCTURED:
<STATE> employees: 50 </STATE>
<DELTA> +20 from last year (+66%) </DELTA>
<ANNOTATION> Growth after Series A </ANNOTATION>

(5/12)
```

```
Results on temporal reasoning:

Flat documents: 53%
Chronological: 62%
+ Deltas: 69%
+ Annotations: 74%

+21 percentage points just from structuring context.

(6/12)
```

```
This is consistent across models:

Llama-3-8B: +17%
Llama-3-70B: +21%
Mistral-7B: +17%
GPT-4: +21%

The pattern holds. Structure matters.

(7/12)
```

```
Why does this work?

Recent ICL dynamics research shows in-context examples act as implicit weight updates.

Structured context = better implicit training signal.

(8/12)
```

```
We went further: train on deltas, not just states.

Standard: predict next token
Ours: predict what changes

This teaches models to understand evolution patterns.

(9/12)
```

```
Training on deltas adds another +8% on top of structured context.

Base model: 39%
+ Structured context: 53%
+ Delta training: 66%

Compound improvements.

(10/12)
```

```
The unified view:

DeepSeek: Layer-to-layer info flow should be parameterized
Us: Model-to-knowledge info flow should be parameterized

Same principle, different levels.

(11/12)
```

```
Resources:

📄 Paper: [arXiv]
📊 FBTG+ Dataset: [HuggingFace]
💻 Code: [GitHub]
📖 Blog post: [link]

(12/12)
```

### LinkedIn

```
What DeepSeek's Hyper-Connections Paper Means for RAG

DeepSeek recently published research showing that how information flows between transformer layers matters more than we thought. Simple residual connections (y = x + F(x)) lose information about the transformation itself.

This insight extends beyond transformers.

Look at how RAG systems work: we retrieve documents and dump them into context. Flat text. No structure. No temporal information.

The model has to infer what changed, when, and why from unstructured prose.

We tested an alternative: "Temporal Hyper-Connections"—structured retrieval that explicitly encodes:
• State (current values)
• Delta (what changed)
• Annotation (why it changed)

Results on temporal reasoning tasks:
• Flat documents: 53% accuracy
• Structured temporal context: 74% accuracy

That's +21 percentage points from formatting alone. No model changes. No training.

The improvement is consistent across Llama, Mistral, and GPT-4. Across 8B to 70B parameter models.

The insight: just as DeepSeek's hyper-connections improve layer-to-layer information flow, structured temporal context improves model-to-knowledge information flow.

For anyone building RAG systems that deal with evolving knowledge—this is low-hanging fruit.

📄 Full paper: [link]
📖 Blog post: [link]
```

### Reddit (r/MachineLearning)

```
Title: Applying DeepSeek's hyper-connection insight to RAG: structured temporal context improves accuracy 20%+

We connected an idea from DeepSeek's recent hyper-connections paper to retrieval-augmented generation.

The hyper-connection insight: In transformers, simple residual connections (y = x + F(x)) lose information about the transformation. Parameterized connections (y = α·x + β·F(x)) preserve it.

We observed RAG has the same problem. Retrieved documents are dumped as flat text—no structure, no temporal information, no transformation semantics.

Our approach: Structure retrieved context as (state, delta, annotation):
- State: Current entity values
- Delta: What changed from previous state
- Annotation: Why it changed

Results on temporal QA (2000 queries, held-out test):
- Flat documents: 53%
- Chronological states: 62%
- + Explicit deltas: 69%
- + Annotations: 74%

Consistent across Llama-3 (8B, 70B), Mistral-7B, and GPT-4.

We also tested training on deltas (predicting what changes rather than next token). Adds another +8% on temporal reasoning.

Paper: [arXiv]
Dataset (FBTG+): [HuggingFace]
Code: [GitHub]

Honest limitations:
- Tested primarily on business domain (Finnish companies)
- Structured format uses more tokens
- Annotation quality matters (though templates still help)

Curious if others have explored structured context formats for RAG. Most work focuses on what to retrieve, not how to format it.
```

---

## Paper 3: Ghost-Aware Retrieval

### Twitter/X Thread

```
🧵 Standard retrieval can't answer "why was X removed?"

Because X isn't in the index anymore.

We formalized "ghost-aware retrieval" for temporal knowledge graphs.

+34% improvement on deletion queries. Here's how 👇

(1/8)
```

```
The problem:

User: "Why was OAuth2Provider deprecated?"
RAG: "I couldn't find OAuth2Provider in your codebase."

It's not there because it was deleted.
Standard retrieval only searches what exists NOW.

(2/8)
```

```
Our solution: Ghost nodes

When entities are deleted, they become "ghosts":
- Preserve last state before deletion
- Track deletion timestamp
- Record what still references them
- Link to successor (if any)

Ghosts are queryable.

(3/8)
```

```
Multi-index architecture:

1. Current Index: Active entities
2. Ghost Index: Deleted entities
3. Delta Index: Changes between snapshots

Route queries to appropriate indices based on intent.

(4/8)
```

```
Temporal intent classification:

"What is AuthService?" → current_state → Current Index
"Why was OAuth removed?" → deletion_reason → Ghost + Delta
"How has auth evolved?" → evolution → All indices

(5/8)
```

```
Results:

Standard retrieval: 21% on deletion queries
Ghost-aware: 72% on deletion queries

+34% improvement where it matters.

No degradation on current-state queries.

(6/8)
```

```
Example:

Query: "Why was OAuth2Provider deprecated?"

Standard: Returns OIDCProvider (mentions OAuth in passing)

Ghost-aware:
1. [GHOST] OAuth2Provider (last state)
2. [DELTA] "Removed OAuth2 per security audit"
3. OIDCProvider (the replacement)

(7/8)
```

```
Resources:

📄 Paper: [arXiv]
💻 Code: [GitHub]
📊 Benchmark: 2000 temporal queries
📖 Blog: [link]

Built on BraneDB.

(8/8)
```

### LinkedIn

```
Why Your AI Can't Answer "What Happened to X?"

Ask your RAG system about a deprecated component:
"Why was OAuth2Provider removed from the codebase?"

Response: "I couldn't find OAuth2Provider."

Of course not. It was deleted. It's not in the index anymore.

This is a fundamental limitation of standard retrieval: it only searches what exists now.

We built ghost-aware retrieval to solve this.

When entities are deleted in our system, they become "ghosts"—soft-deleted with preserved state. They remain queryable.

The system classifies query intent:
• "What is X?" → search current entities
• "Why was X removed?" → search ghosts + deletion context
• "What replaced X?" → search ghosts + successors

Results:
• Standard retrieval on deletion queries: 21%
• Ghost-aware retrieval: 72%

For knowledge bases that evolve—code deprecations, product changes, policy updates—this is the difference between "I don't know" and a complete answer.

The architecture adds minimal latency (~30ms) and no degradation on current-state queries.

📄 Paper: [link]
📖 Blog: [link]

What's the last time you needed to understand why something was removed?
```

---

## Paper 4: FBTG+ Dataset

### Twitter/X Thread

```
🧵 Releasing FBTG+: A multi-modal temporal dataset for business AI

300K Finnish companies
10 years of evolution
6 signal modalities
Ground truth labels

The first dataset for temporal business reasoning 👇

(1/8)
```

```
What's in it:

📋 Registry: Status, employees, industry
💰 Financial: Revenue, profit, assets
🌐 Web: Full DOM diffs, Lighthouse scores
🔧 Infrastructure: DNS, SPF/DMARC, TLS certs
🔗 Relationships: Inferred from patterns
🏷️ Labels: Bankruptcies, acquisitions, growth

(2/8)
```

```
Scale:

- 312,847 companies
- 487,293 domains
- 11.2M web pages
- 2.1M DNS records
- 40 quarterly snapshots (2015-2024)

(3/8)
```

```
Ground truth labels:

- 14,892 bankruptcies
- 8,234 acquisitions
- 25,431 dormancy transitions
- 19,847 high-growth events
- 17,923 decline events

Real business lifecycle, not synthetic.

(4/8)
```

```
Why it's unique:

Most datasets: one signal type, one time point

FBTG+: six signal types, ten years

First dataset enabling multi-modal temporal business research.

(5/8)
```

```
Baseline results:

Bankruptcy prediction (12-month):
- Registry only: 72% AUC
- All signals: 84% AUC

+12% from multi-modal signals.
Lighthouse degradation predicts distress 6-12 months early.

(6/8)
```

```
Benchmark tasks:

1. Temporal State QA
2. Business Health Prediction
3. Evolution Summarization
4. Relationship Discovery

Baselines included.

(7/8)
```

```
Get the data:

🤗 HuggingFace: branedb/fbtg-plus
📄 Paper: [arXiv]
💻 Code: [GitHub]

CC-BY 4.0 license.

(8/8)
```

### LinkedIn

```
Releasing 10 Years of Finnish Business Evolution as Open Data

Today we're releasing FBTG+ (Finnish Business Temporal Graph Plus)—a comprehensive dataset for business intelligence research.

What's in it:
• 300K+ Finnish companies tracked quarterly from 2015-2024
• Registry data: status, employees, industry codes
• Financial data: revenue, profit, assets
• Web presence: full DOM changes, Lighthouse quality scores
• Infrastructure: DNS records, email security, TLS certificates
• 15K bankruptcies, 8K acquisitions as ground truth

Why it matters:

Most business datasets are either:
• Static snapshots (no temporal dimension)
• Single-modal (registry OR financial OR web)
• Startup-focused (missing SMEs)

FBTG+ combines all three: temporal + multi-modal + complete coverage.

Early findings:

Website quality degradation (Lighthouse scores) predicts financial distress 6-12 months before it appears in registry data.

Multi-modal signals improve bankruptcy prediction by 12% over registry-only models.

Email security (SPF/DMARC) changes correlate with company status transitions.

The dataset enables research on:
• Temporal reasoning for business AI
• Multi-modal prediction
• Relationship discovery from technical signals

Available on HuggingFace under CC-BY 4.0.

📊 Dataset: [link]
📄 Paper: [link]

What would you build with 10 years of business evolution data?
```

---

## Paper 5: Structured Temporal Context

### Twitter/X Thread

```
🧵 One simple change improved our RAG accuracy by 20%.

We tested how FORMATTING affects LLM reasoning.

Same information. Different structure. Very different results.

Here's what we found 👇

(1/7)
```

```
The experiment:

Four ways to present the same temporal information:
A: Flat text
B: Chronological list
C: States + explicit deltas
D: Full structure with annotations

(2/7)
```

```
Results:

Format A (flat): 53%
Format B (chrono): 62%
Format C (+deltas): 69%
Format D (full): 74%

+21 percentage points from structure alone.

(3/7)
```

```
Ablation—what matters most:

+ Timestamps: +4%
+ Chronological order: +5%
+ Explicit deltas: +7%
+ Annotations: +3%

Deltas are the biggest contributor.

(4/7)
```

```
Why it works:

With flat text, the model must:
1. Parse temporal references
2. Align states across mentions
3. Compute changes implicitly
4. Infer relationships

Structured context provides these explicitly.

(5/7)
```

```
Does it hurt non-temporal tasks?

No.

Current state lookup: 85% → 84%
Entity description: 82% → 81%

Maintains parity on non-temporal queries.

(6/7)
```

```
The takeaway:

For temporal reasoning, structure is signal.

How you format context matters as much as what you retrieve.

Paper: [link]
Code: [link]

(7/7)
```

### LinkedIn (Short version for this one)

```
How Context Formatting Affects LLM Reasoning: An Empirical Study

We ran a controlled experiment: same information, different structure.

Four formats for temporal context:
• Flat text: "Company X has 50 employees..."
• Chronological: "2020: 30, 2021: 40, 2022: 50"
• With deltas: "Current: 50, Change: +10 (+25%)"
• Full structure: State + Delta + Annotation

Results on temporal reasoning:
• Flat: 53%
• Full structure: 74%

+21 percentage points. Same underlying information.

The insight: For temporal reasoning, how you format retrieved context matters as much as what you retrieve.

Consistent across Llama, Mistral, and GPT-4. No degradation on non-temporal tasks.

Implementation is simple—just format your context differently. No model changes needed.

📄 Paper: [link]
📖 Blog: [link]
```

---

## Paper 6: Temporal LoRA

### Twitter/X Thread

```
🧵 Releasing Temporal LoRA adapters

Improve temporal reasoning by 31% using 0.1% additional parameters.

Trained on delta prediction + change classification.
Composable with other LoRAs.

Free to use. Here's what they do 👇

(1/8)
```

```
The idea:

Instead of training on next-token prediction alone, add:
- Delta prediction: given T1, predict changes to T2
- Change classification: growth, decline, stable, pivot
- Temporal consistency: penalize contradictions

(2/8)
```

```
Results:

Base model: 39%
Standard LoRA: 55%
Temporal LoRA: 66%

+27% over base with 0.1% parameters.

(3/8)
```

```
Training objective ablation:

LM only: 55%
+ Delta prediction: 61%
+ Classification: 58%
+ Consistency: 57%
All combined: 66%

Delta prediction contributes most. Combination is synergistic.

(4/8)
```

```
Composability:

Temporal LoRA composes with other adapters.

Temporal only: 42%
Finnish only: 35%
Temporal + Finnish: 51%

Combined > individual.

(5/8)
```

```
Cross-domain transfer:

Trained on Finnish business data.

Swedish business (zero-shot): 58%
US code evolution (zero-shot): 52%

Temporal patterns transfer.

(6/8)
```

```
Released adapters:

- temporal-lora-business-fi-8b (Llama-3-8B)
- temporal-lora-business-fi-7b (Mistral-7B)
- temporal-lora-code-8b
- temporal-lora-code-7b

All on HuggingFace.

(7/8)
```

```
Usage:

from peft import PeftModel
model = PeftModel.from_pretrained(
    base_model,
    "branedb/temporal-lora-business-fi-8b"
)

📄 Paper: [arXiv]
🤗 Models: [HuggingFace]
💻 Training code: [GitHub]

(8/8)
```

---

## General Templates

### Dev.to Tutorial Intro

```markdown
# [Tutorial Title]

In this tutorial, you'll learn how to [specific outcome] using [tool/technique].

**What you'll build:**
- [Concrete deliverable]

**Prerequisites:**
- [Requirement 1]
- [Requirement 2]

**Time:** ~15 minutes

Let's get started!

---

## Step 1: [First step]

...
```

### HuggingFace Model Card Summary

```markdown
# [Model Name]

[One-line description]

## Model Details
- **Base model:** [model]
- **Training data:** [dataset]
- **Parameters:** [count]
- **License:** [license]

## Usage

```python
# Quick start code
```

## Training

Trained using [methodology] on [data].

## Evaluation

| Metric | Value |
|--------|-------|
| [metric] | [value] |

## Limitations

- [limitation 1]
- [limitation 2]

## Citation

```bibtex
@article{...}
```
```

---

*Customize these templates with your voice, add visuals, and engage with comments!*
