# The Web Seismograph

## Design Document v0.7

**Date:** July 2026
**Status:** Draft / Proposal
**Classification:** Internal — architecture + research program
**Pilot cohort:** ~155,000 Finnish limited-company (`Oy`/`Oyj`) websites

> **What the cohort is, precisely.** A *registry-defined national business-web
> cohort*, not a "complete national web": Finnish limited companies whose domains
> can be identified (an imperfect, confidence-scored join, §9.3), whose page sets
> can be discovered, and whose sites permit capture. Coverage is a **measured
> quantity reported with every statistic**, not an assumption. Per site we track a
> bounded sample of ~30–50 pages — a bounded crawl, not the complete website.

> **Start with [`THESIS-web-seismograph.md`](./THESIS-web-seismograph.md)** —
> a ~15-minute statement of the claim, its failure conditions, and the evidence
> plan. **This document is the architecture and delivery spec**, written for
> implementers; it assumes the argument rather than making it.

**Changes in v0.7 (fourth review response):** Theorem **repaired** — it was
dimensionally invalid (bytes added to compute). Resources now accounted
separately; `λ` (per-page) and `Λ` (aggregate) disambiguated; **change volume
`V_v(T)` replaces change rate** as the storage variable; the raw tier is
acknowledged to follow byte novelty rather than semantic change, so only the
canonical layer obeys the bound (§1.3.2, §1.3.4). New **observability condition**
(§1.3.3) — an information-theoretic limit, not an implementation gap.
**Temporal resolution** redefined as a tuple (§1.6). Scheduler gains budget
feasibility, overflow behaviour, per-action rewards and a partial-observability
admission; the "no analogue in the literature" claim is **withdrawn** in favour
of age-of-information and minimum-service bandits. Observer registry **audited**
against the recording rule — four misclassifications corrected. Integrity,
population and cost-headline claims narrowed. Phase 0 reframed as
theorem revision.

**Changes in v0.6:** Theorem stated **formally**, with
cost expressions, two named failure conditions, and the admission that `R`
dependence survives in the probe and floor terms. Semantic change redefined as
**equivalence classes under canonicalizer `C_v`**, with the residual dependency
stated. Scheduler promoted to a formal **Adaptive Observation Policy** (state,
action, cost, reward, budget, hard coverage constraint) with the implemented
heuristic separated from it. Paper 1 scoped to theorem + scheduler +
measurement, everything else explicitly out. **Companion thesis document split
out** for reviewers and funders.

**Changes in v0.5:** Central hypothesis elevated to a stated **design theorem**
with named conditions. New **definitions**
resolving the circularity in "semantic change rate" — the thesis is anchored to
a machine-measurable quantity, appraisal to a human-labelled one (§1.4). New
**contribution taxonomy** separating genuine novelty from thoughtful
integration (§1.5). Scheduling reframed as expected information gain under
budget. CQRS lineage named. Experiments tiered by whether they gate the thesis.
Annotation protocol specified.

**Changes in v0.4:** Claims restated as hypotheses with named tests. Spatial
reference–variant encoding demoted to an optimization layer behind a Phase-1
go/no-go. Scheduler gained **risk floors**. Appraisal reframed as triage under
human oversight and moved to delta-scoped prompts. Appendices F–H (cost,
failure, threat).

**Changes in v0.3:** Restructured around **two primitives — content and
metadata**, with a pluggable **observer** registry; provenance, bitemporality,
confidence and the recording rule became properties of the metadata envelope.
Instruments moved to appendices.

---

> ### Design theorem (proposed, to be tested)
>
> **The cost of preserving a web corpus at temporal resolution `R` is bounded
> by its semantic change rate, not by `|corpus| × R`** — provided that:
>
> **(a)** observation is **adaptive** — capture effort follows predicted change,
> subject to coverage floors;
> **(b)** storage is **delta-native** — the unit of storage is the change, not
> the snapshot;
> **(c)** derived state is **recomputable** — only capture-time-only
> observations are preserved.
>
> **Corollary.** At fixed budget, temporal resolution becomes a *policy choice*
> rather than a storage constraint.

Each condition is a design commitment made below — (a) §10, (b) §8, (c) §3.2.
Stated informally the theorem is rhetorically clean but technically wrong, in
three ways corrected below: costs in different resources cannot be summed;
change *rate* is not change *volume*; and only one of the three storage layers
obeys the bound at all.

### 1.3.1 Stated precisely

| Symbol | Meaning | Unit |
|---|---|---|
| `N`, `T` | pages in cohort; observation period | — |
| `λ_{p,v}` | per-page semantic change rate under canonicalizer `C_v` | events / page / time |
| `Λ_v = Σ_p λ_{p,v}` | **aggregate** cohort change rate | events / time |
| `V_v(T) = Σ_e ‖encoded_delta(e)‖` | **canonical change volume** — the honest variable | bytes |
| `U(T)` | raw-byte novelty retained after chunk dedup | bytes |
| `P(T)`, `F(T)`, `A(T)` | probes; floor renders; adaptive renders. `R(T) = F+A` | counts |
| `s_c` | bytes per full canonical capture | bytes |

**Resources are accounted separately, because they cannot be added:**

```
Canonical storage  =  B_c + Θ( V_v(T) )                    bytes
Raw storage        =  B_r + Θ( U(T) )                      bytes
Metadata storage   =  Θ( P(T) + R(T) )                     bytes
Render compute     =  Θ( R(T) )                            CPU-s
Probe compute      =  Θ( P(T) )                            CPU-s
Inference compute  =  Θ( |change events| )                 GPU-s
Network            =  Θ( R(T)·s_page + P(T)·s_probe )      bytes
Human review       =  Θ( |escalations| )                   hours
```

A monetary rollup exists only to determine **which resource binds** under given
hardware, and must never re-enter the asymptotic claim:

```
Cost = k_s·storage + k_r·R(T) + k_p·P(T) + k_b·network + k_g·GPU-s + k_h·hours
```

**Fixed-cadence baseline** at resolution `R`: `R_snap(T) = N·R·T` full captures,
so canonical storage is `Θ(N·R·T·s_c)` and render compute `Θ(N·R·T)`.

### 1.3.2 What is claimed, and what is not

> **Claimed.** For a cohort whose semantic changes are sparse, sufficiently
> persistent, and partly predictable from low-cost signals, adaptive full capture
> with delta-native canonical storage reduces the **dominant render and
> canonical-storage costs** relative to fixed-cadence capture, while hard revisit
> floors provide a **measurable bound on observation gaps**.

> **Not claimed.** That *every* preservation cost is bounded by semantic change.
> Explicitly:
> - **Raw evidence storage follows raw-byte novelty `U(T)`, not `V_v(T)`.** A page
>   with rotating nonces, personalized markup or churning third-party payloads can
>   have `λ_v = 0` while accumulating novel chunks at every capture. Chunk dedup
>   reduces this; it does not bound it by semantic change.
> - **Metadata storage scales with observation count**, hence with probe and floor
>   cadence.
> - Raw storage therefore scales with `R(T)`, which floors drive — see §1.3.4.

Three conditions, all empirical:

| # | Condition | Fails if |
|---|---|---|
| **1 — Sparsity** | `V_v(T) ≪ N·R·T·s_c` | Finnish business sites change more, or more voluminously, than expected. Note this is about **volume**: a rate of one change per page per month means little if each change is a full redesign |
| **2 — Floor affordability** | `F(T) ≪ N·R·T` | Security or completeness requirements force floors near fixed cadence, and the design degenerates to a snapshot regime with extra machinery |
| **3 — Observability** | Cheap signals detect target changes at recall `ρ`, and changes persist long enough to intersect an observation | See §1.3.3 — this is information-theoretic, not an implementation gap |

Appendix F already shows floors dominating render volume at plausible
parameters, so **condition 2 is the tighter constraint** and the likelier to
fail.

### 1.3.3 The observability assumption

A page can change semantically without altering any cheap signal — no `ETag`
shift, no sitemap update, no DNS or certificate event. A change can also appear
and revert entirely between two renders. **No scheduler recovers an unobserved
past event**, and no amount of engineering repairs this; it is a property of
sampling, not of our implementation.

Consequently the guarantee this system offers is **expected detection bounded by
the maximum observation gap**, never complete detection:

- Changes signalled by cheap probes are detected at the probe cadence, times the
  probe's recall `ρ` for that change class.
- Changes invisible to probes are detected only at render, so their worst-case
  detection delay is the coverage floor `F(risk_class)`.
- Changes shorter-lived than the gap between renders **may never be observed at
  all**, and the archive cannot know they occurred.

Measuring `ρ` per change class is part of experiment 3, and a low `ρ` for
security-relevant changes would be a direct argument for tighter floors — i.e.
it trades against condition 2.

### 1.3.4 The raw-retention tension

Condition (c) says derived state is recomputable, and §1.4 notes the raw tier is
what keeps `Λ_v` re-measurable under a future canonicalizer `C_v′`. But raw
retention is exactly what breaks the storage bound.

The conflict is real and cannot be fully resolved:

- **Retain raw at every render** → exact re-derivability, but raw storage scales
  with `R(T)` and therefore with floors.
- **Retain raw only when the canonical form changed** → bounded growth, but a
  future `C_v′` that would have seen a change where `C_v` saw none has no bytes
  to re-derive from. Re-measurability is silently lost.

**Decision: retain raw at every render**, accept that raw storage scales with
render count, and control it through render *count* (floor policy, §10) rather
than by discarding evidence. Progressive fidelity (Appendix B) applies to
screenshots and traces, not to raw payloads.

This makes the floor policy the single lever governing both the compute budget
and the raw storage budget — one more reason it is the design's tightest
constraint.

Today we photograph the web once a year. This design gives it a
**seismograph**: a continuous, appraised, verifiable, queryable record of every
meaningful tremor — at a fraction of the cost, built so the archived can
consent and the archive can answer questions.

---

## Table of Contents

**Part I — Model** *(the contribution; read this first)*
1. [Problem Statement](#1-problem-statement) · [Definitions](#14-definitions) · [Novelty vs. integration](#15-what-is-novel-and-what-is-integration)
2. [Two Primitives](#2-two-primitives)
3. [Metadata](#3-metadata)
4. [Temporal Model](#4-temporal-model)

**Part II — Architecture**
5. [Tiers](#5-tiers)
6. [Capture and Observers](#6-capture-and-observers)
7. [Canonicalization](#7-canonicalization)
8. [Storage](#8-storage)
9. [Integrity](#9-integrity)
10. [Scheduling](#10-scheduling)
11. [Appraisal](#11-appraisal)

**Part III — Program**
12. [Access, Ethics, Disclosure](#12-access-ethics-disclosure)
13. [Evaluation](#13-evaluation)
14. [Research Program](#14-research-program)
15. [Risks and Open Questions](#15-risks-and-open-questions)
16. [Roadmap](#16-roadmap)

**Appendices** — [A: Observer registry](#appendix-a--observer-registry) ·
[B: Implementation notes](#appendix-b--implementation-notes) ·
[C: Pitches](#appendix-c--pitches) ·
[D: Related work](#appendix-d--related-work) ·
[E: Design method](#appendix-e--design-method) ·
[F: Cost model](#appendix-f--cost-model) ·
[G: Failure modes](#appendix-g--failure-modes) ·
[H: Threat model](#appendix-h--threat-model)

---

# Part I — Model

## 1. Problem Statement

### 1.1 The state of the art

| System | What it is | What it cannot do |
|---|---|---|
| **Internet Archive / Wayback** | WARC files + a 20 TB sorted CDX index of `(url, date, pointer)` | Answer anything that isn't "what was at this URL?" Dedup is exact-byte `revisit` records only; the IIPC documents that WARC "does not adequately address spatial duplicates." Integrity rests on institutional reputation, not proof. |
| **Common Crawl** | Periodic broad crawl, published for reuse | No JS rendering, truncated fetches, no per-page temporal continuity — each crawl is an unrelated sample. Now also in a legitimacy crisis (June 2026 cease-and-desist; documented misrepresentation of paywall and removal handling). |
| **HTTP Archive** | Monthly crawl of 15M+ sites → HAR in BigQuery | **Measures** the web without **preserving** it. No replayable content, top-sites sample, fixed cadence, cloud-dependent analysis. |
| **National legal deposit** (e.g. Kansalliskirjasto) | 300+ TB, annual `.fi` harvest since 2006 | ~**Annual** resolution; access restricted to physical legal-deposit workstations. Storage is the binding constraint on frequency. |

### 1.2 The field's own diagnosis (IIPC WAC 2026)

Anti-bot infrastructure now blocks *archival* crawlers as collateral damage of
commercial scraping. The open-source stack runs on tiny teams and fragile
funding. Researchers want pipelines that **distinguish important from
unimportant changes**. The semantic-change community states its bottleneck
outright: no gold-standard datasets at **fine temporal resolution**.

### 1.3 Synthesis

> The Internet Archive preserves the web without measuring it.
> HTTP Archive measures the web without preserving it.
> Nobody does both, on the same objects, for a registry-defined national
> cohort — and nobody can prove their archive hasn't changed since it was
> written.

## 1.4 Definitions

Precise enough to evaluate against, because two of these terms carry the whole
thesis.

| Term | Definition |
|---|---|
| **Capture event** | One scheduled visit to one URL by one observer set, at one instant. The atomic unit of *work*. |
| **Observation** | A single metadata envelope (§3.1) emitted by one observer during a capture event. The atomic unit of *record*. |
| **Archival object** | A `(subject, time)` pair, reconstructible from baseline + delta chain + the observations valid at that time. |
| **Change event** | A `derived` record produced by comparing two consecutive canonical forms of the same subject. |
| **Semantic change** | A transition between **equivalence classes under canonicalizer `C_v`**: two observations of a subject are equivalent iff `C_v` maps them to the same canonical form. Machine-detectable; requires no judgment. |
| **Semantic change rate** | `λ_{p,v}` — events per page per unit time under `C_v`. Aggregate `Λ_v = Σ_p λ_{p,v}`. **Measurable without any model — but always relative to a canonicalizer version.** |
| **Canonical change volume `V_v(T)`** | Total encoded delta bytes over period `T`. **The variable the storage claim actually depends on** — rate alone conflates a typo fix with a full redesign. |
| **Temporal resolution** | Never a single number. Always the tuple in §1.6. |
| **Meaningful change** | A semantic change that a human annotator, following the appraisal rubric (§13.4), labels significant. **Definitionally human-anchored.** |

### The circularity this avoids

The design theorem's central quantity is the **semantic change rate**, defined
by deterministic, versioned code and therefore measurable independently of any
model. Appraisal targets **meaningful change**, a strictly narrower,
human-labelled construct, for which the model is an *estimator* evaluated
against annotator ground truth (§13.4).

> Keeping these separate matters: if the thesis were stated in terms of
> *meaningful* change, its key quantity would be defined by a component under
> test, and the economic claim would be unfalsifiable. It is not — the storage
> and scheduling results stand or fall on a quantity no model touches.

### The residual dependency, stated plainly

`Λ_v` is model-independent but **not** canonicalizer-independent: an aggressive
canonicalizer suppresses more variation and reports a lower change rate. So the
theorem is properly read as *"holds under `C_v`"*, and two consequences follow:

- **Every reported change rate carries its canonicalizer version.** Comparing
  `Λ_v` across versions is invalid without re-derivation.
- **The raw tier is what makes `Λ` re-computable for a future `C_v′`** (§8).
  This is the strongest practical argument for never discarding raw bytes: it
  keeps the theorem's central quantity re-measurable rather than frozen at
  whatever the 2026 canonicalizer happened to suppress.

An adversarial reading — "tune the canonicalizer until the numbers look good" —
is answered by publishing `C_v` alongside results and reporting sensitivity of
`Λ_v` to canonicalizer aggressiveness as part of experiment 3.

## 1.5 What is novel, and what is integration

Reviewers will make this distinction whether or not the document does, so it is
made here. Claiming novelty for engineering choices would undermine the claims
that are genuinely new.

| Tier | Contribution |
|---|---|
| **Core claim** | Event-sourced archiving — preservation cost scaling with semantic change rather than corpus × frequency (the theorem) |
| **Novel mechanisms** | The recording rule (recorded vs. derived, §3.2) · semantic-change scheduling with coverage floors (§10) · the two-primitive + observer-registry structuring (§2, §6) |
| **Novel application of proven constructions** | Transparency logs for archives (CT invented the construction; the application is ours, §9) · bitemporal metadata for archival provenance (standard formalism, §3) · cross-site reference–variant encoding (novel, but **gated**, §8.1) |
| **Thoughtful integration, not contribution** | Parquet/DuckDB · FastCDC · Zstd dictionaries · Merkle trees · Playwright · rrweb · Wappalyzer · Lighthouse · SimHash · HNSW |

**Reading guide.** Part I is the contribution. Part II is how it is built —
mostly sound engineering, with the scheduler (§10) as the exception that carries
novel weight. Part III is the research and delivery program. A reader with
fifteen minutes should read Part I and §10.

## 1.6 What "temporal resolution" means here

"Daily resolution" is not a claim this system can make, and using it as shorthand
overstates the evidence. A page receiving daily probes and a 90-day render floor
is not observed daily in any archival sense — probes see headers, not
JavaScript-only changes, interaction-triggered payloads, or personalized markup.

Resolution is therefore always reported as a tuple, per risk class:

| Quantity | Meaning |
|---|---|
| **Probe cadence** | How often cheap signals are checked |
| **Render cadence** (expected) | Adaptive full captures actually performed |
| **Behavioral cadence** | T2 interaction probes |
| **Maximum guaranteed gap** | The coverage floor — the only *hard* guarantee |
| **Expected detection delay**, per change class | Derived from probe recall `ρ` and floor |

**Headline claims must use the guaranteed quantity, not the cheapest one.** The
defensible summary of the pilot design is:

> *Daily corpus-wide monitoring, with adaptively selected full-fidelity captures
> and a bounded maximum render interval per risk class* —
> **not** "a daily archive."

---

## 2. Two Primitives

Everything in the archive is one of two things.

| | **Content** | **Metadata** |
|---|---|---|
| **What** | The bytes, and their canonical forms | Typed observations *about* content |
| **Shape** | Large, heterogeneous, blob-like | Small, uniform, tabular |
| **Redundancy** | Across time and across sites | Across rows |
| **Storage** | Delta-encoded (§8.1) | Columnar (§8.2) |
| **Examples** | Raw payloads, canonical DOM, screenshots | TLS certificate, CMS fingerprint, audit result, change event, appraisal label, CVE verdict |

Posture, composition, quality, security manifests, risk verdicts, triage labels
and change events were separate concepts in earlier drafts. They are all
**metadata**, differing only in which observer produced them and whether they
are recorded or derived (§3.2).

**Consequence:** adding a new signal is a new *observer*, never a new
architecture. The design extends without redesign.

---

## 3. Metadata

### 3.1 The envelope

Every observation, from any instrument, has the same shape:

```json
{
  "subject":    "page:acme.fi/palvelut",
  "type":       "tls.certificate",
  "class":      "recorded",
  "value":      { "issuer": "…", "sans": ["acme.fi"], "not_after": "…" },
  "confidence": 0.99,

  "valid_time":  "2026-07-26T04:12:33Z",
  "asserted_at": "2026-07-26T04:12:33Z",

  "observer":  { "name": "tls-probe", "version": "0.4.1" },
  "inputs":    [],
  "integrity": { "leaf": "…", "cycle_root": "…" }
}
```

Five properties are carried by *every* fact, which is what lets the rest of the
system stay simple:

- **`class`** — `recorded` or `derived` (§3.2). Governs retention and trust.
- **`confidence`** — never booleans. Fingerprinting is heuristic; `unknown` is
  its own state, distinct from "absent" and emphatically not "safe."
- **Bitemporality** — `valid_time` (when true of the world) and `asserted_at`
  (when the archive learned it). Standard bitemporal modelling, so existing
  query semantics apply.
- **`observer`** — name and version. Non-negotiable: every instrument here is
  versioned software whose behaviour drifts (§3.4).
- **`integrity`** — commitment into the transparency log (§9).

### 3.2 Recorded vs. derived: the recording rule

The single rule that decides archive scope, and settles future
"should we capture X?" arguments before they become scope creep:

> **If I do not record this at capture time, can I re-derive it from the
> archived bytes in ten years?**
> **No → `recorded`. Yes → `derived`.**

| Class | Property | Examples |
|---|---|---|
| **`recorded`** | Capture-time-only. Lost forever if not observed. **Immutable, preserved.** | TLS chain, DNS records, HTTP headers, redirect chain, response timing, third-party origins actually contacted |
| **`derived`** | Recomputable from content + oracles. **Disposable, regenerable.** | Extracted text, embeddings, entity links, fingerprint matches, CVE verdicts, appraisal labels, change events |

**Why this is an archival argument, not a product one.** Archives have always
recorded a document's physical characteristics — paper stock, watermark,
binding — not merely its text. The medium and circumstances of delivery are
part of the object. Web archives have never treated serving infrastructure as
bibliographic description, though it plainly is.

**The self-improving property.** Because derived metadata is never trusted as
the record, better instruments later produce better answers over the same
observations: improved signatures, a matured CVE corpus, a 2031 model re-run on
2026 captures. Bake conclusions into the record and you freeze today's judgment
quality permanently.

### 3.3 Derived metadata binds to oracles

Derived facts cite their inputs, and external oracles are versioned like any
other input:

```json
{ "subject": "domain:acme.fi", "type": "risk.cve_match", "class": "derived",
  "value": { "cve": "CVE-2026-XXXX", "severity": "high" },
  "valid_time": "2026-03-14T00:00:00Z", "asserted_at": "2026-05-12T09:00:00Z",
  "observer": { "name": "cve-join", "version": "1.2.0" },
  "inputs": ["metadata:tech.version@acme.fi", "oracle:wp-safety@2026-07-25"] }
```

Note the two timestamps diverging. A WordPress 6.4.2 install that was "clean"
in January becomes vulnerable in May **with zero bytes changed on the site** —
the site moves on the crawl clock, the verdict on the disclosure clock.
Recording both enables *"what did we know on 1 June, versus what was true on
1 June?"*, and a metric no one currently produces: **national mean
time-to-patch**, with per-site exposure windows.

**Bind to oracles; do not build them.** wp-safety.org, WPScan, OSV and national
CVE feeds are maintained by teams whose full-time job that is. A verdict is
meaningful only paired with the oracle snapshot that produced it.

### 3.4 Why observer versioning is load-bearing

Without it: a Lighthouse upgrade looks like a **national simultaneous
regression of 155k websites**; a canonicalizer bugfix silently redefines
"changed" for all history; a CVE verdict is unfalsifiable. Cross-version
comparison is therefore suspect by default — pin per cycle-era, or model
version transitions as explicit events.

### 3.5 Schema commitment

`recorded` metadata cannot be silently redesigned, because old captures must
stay readable. This is a real commitment: a versioned, documented schema plus a
migration policy. Columnar storage (§8.2) makes it enforceable rather than
merely promised — files are self-describing and support additive evolution.

---

## 4. Temporal Model

BraneDB's existing primitives carry over directly:

| Primitive | Here |
|---|---|
| **Brane** (snapshot) | A crawl cycle |
| **String** (delta) | The change-event stream between cycles |
| **Ghost** (soft-delete) | Disappearance — vanished sites, removed pages, lapsed domains |
| **Bitemporal facts** | §3.1 |

**Ghosts are the sleeper feature.** Disappearance is precisely the
distress/bankruptcy/acquisition signal the business corpus needs ground truth
for, and it is what every existing archive handles worst — link rot is
currently studied as archaeology.

**Change events are metadata.** Comparing two content versions produces a
`derived` fact of type `change.*`, carrying magnitude, affected regions, and an
appraisal label (§11). This is what makes the change stream queryable rather
than merely reconstructible.

---

# Part II — Architecture

## 5. Tiers

```
   ACCESS          RAG · graph queries · cycle reports · replay · export
       │
   HOT             Temporal graph (BraneDB)
                   entities · edges · embeddings · current + recent metadata
                   → point lookups, traversal, semantic search
       │
   ANALYTICAL      Columnar metadata mirror (Parquet + DuckDB)
                   cycle-partitioned · self-describing · offline OLAP
                   → corpus-wide scans, research distribution
       │
   WARM            Canonical content + delta chains
                   temporal deltas · spatial reference–variant encoding
       │
   COLD            Content-addressed raw store
                   exact bytes · CDC dedup · WARC/WACZ on export
       ▲
   CAPTURE         Observers (§6) — probe → render → behavioral
       
   INTEGRITY       Append-only Merkle log, spanning all tiers (§9)
```

Two rules worth stating explicitly:

- **WARC/WACZ is an export format, not the storage format.** Standards
  compliance buys interoperability (pywb replay, institutional ingest) without
  forcing snapshot-shaped storage.
- **Hot and analytical hold the same metadata in two shapes**, because access
  patterns genuinely diverge: *"what does acme.fi look like now, and what links
  to it?"* is a point lookup plus traversal; *"what fraction of TOL 62 sites had
  DMARC each month of 2026?"* is a single-column scan across all cycles.

> **This is CQRS, and the lineage is worth naming.** The archive is an immutable
> event log; the graph and the columnar mirror are **read models projected from
> it**, each shaped for its query pattern. Both are rebuildable by replaying the
> log — which is also the disaster-recovery story (Appendix G) and the reason
> schema evolution on a read model is cheap while schema change on the log is
> not. Event sourcing is not a metaphor here; the tier structure is its standard
> consequence.

## 6. Capture and Observers

### 6.1 One pass, many observers

A single scripted browser visit produces content *and* every metadata type
simultaneously. Observers are pluggable instruments implementing one interface:
*given a capture session, emit metadata envelopes.* Marginal cost of an
additional observer is near zero — they read data the browser already produced.

The concrete instrument list — TLS, DNS, headers, fingerprinting, Lighthouse,
sketches, screenshots — is **[Appendix A](#appendix-a--observer-registry)**, not
architecture. Adding one is configuration.

### 6.2 Three capture intensities

Browser capture costs 10–100× a raw fetch, so the scheduler (§10) allocates
across:

| Tier | Method | Applied to |
|---|---|---|
| **T0 — Probe** | Conditional GET, sitemap `lastmod`, feeds, DNS/CT watch | Everything, frequently |
| **T1 — Render** | Full browser pass: network log, DOM, screenshot, all observers | Where change is signalled or predicted |
| **T2 — Behavioral** | Scripted interaction: focus payment fields, tab forms, dismiss consent, trigger lazy load | High-risk pages; triage escalation |

**T2 exists because some changes are only observable behaviourally.** A skimmer
that attaches listeners on payment-field focus is invisible to any passive
load, however good the diffing.

### 6.3 Lifecycle stages

Capture DOM at defined stages — `raw`, `domready`, `hydrated`, `consented`,
`interacted` — rather than one arbitrary moment. Each diffs independently
across cycles, which yields a triage primitive available nowhere else:

> A change present in `hydrated` but absent in `raw` is **runtime injection** —
> the attack vector is identified by the diff's *position in the lifecycle*,
> before anyone reads the payload.

### 6.4 Determinism is upstream of cleanup

Pin viewport, locale, timezone; freeze the clock; seed randomness; block ad
networks. **Churn never captured needs no canonicalization.** Cheaper than
cleaning it afterwards.

## 7. Canonicalization

### 7.1 The tension

Clean diffs require suppressing volatile DOM. But **the noisy regions are
exactly where attacks live** — hashed bundles, inline scripts, injected tags.
Strip them for readability and you strip the skimmer with them.

**Principle: canonicalize, don't discard.** Volatile values become *typed
placeholders*, never deletions:

```
app.3f2a1b.js  →  app.[hash].js        nonce="a8f3…"  →  [nonce]
?v=1721984400  →  (stripped)           csrf token     →  [token]
```

Substitution is **origin-scoped**: a hash changing within the same first-party
path is churn, but `cdn.acme.fi/app.[hash].js` → `cdn.evil.example/app.[hash].js`
leaves the origin outside the placeholder, so the diff lights up.

### 7.2 Self-calibrating churn masks

Rather than maintaining global cleanup heuristics: render twice in the same
session, diff the two renders, and treat anything differing as intra-render
noise **by definition**. Record those paths as a per-site volatility mask.

The mask is itself metadata — a site whose volatile-region count jumps changed
its stack. **Adversarial caveat:** mutations *inside* a masked region inherit a
blind spot; mitigate by randomly re-baselining masked regions.

### 7.3 Governed lossiness

> A canonicalizer bug silently corrupts what "changed" means, forever after.

Therefore: canonicalizer version on every delta (§3.4), raw tier always permits
re-derivation, round-trip reconstruction tested in CI.

## 8. Storage

The two primitives have two redundancy profiles, so two strategies.

### 8.1 Content — delta encoding on two axes

**Temporal** (same page over time): canonical baseline plus typed deltas, with
periodic keyframes bounding reconstruction cost. Raw bytes stay in the cold tier
under content-defined chunking, so exact replay is always possible.

**Spatial** (different sites, same template) — **an optimization layer, not a
dependency.** A large fraction of 155k Finnish SMB sites run a small number of
WordPress themes. Cluster by fingerprint and sketch similarity, derive a
**reference skeleton** per cluster, store each site as a **variant** against it.
Borrowed from reference-genome variant calling, which solved the identical
problem of storing millions of near-identical sequences.

A page is then `reference → site variant → temporal delta chain`; without the
layer it is simply `baseline → temporal delta chain`, and everything else in the
design is unaffected.

> **Proposed contribution, not an assumption.** Temporal delta storage for
> archives has prior art; to our knowledge cross-site template-relative encoding
> at national scale does not, and it targets the "spatial duplicates" gap the
> IIPC documents in WARC.
>
> **It is also the highest-risk idea here, and it is gated.** Two things could
> kill it: (a) canonicalization may already remove most cross-site similarity,
> leaving little to encode; (b) spatial savings may substantially overlap
> temporal savings, since stable templates barely contribute to delta chains
> anyway. Neither is knowable without measurement.
>
> **Phase-1 go/no-go:** run the clustering and ablation on the 100-site sample
> (§13.3 experiments 1–2). Adopt only on a material, non-overlapping saving.
> The added reconstruction dependency — a corrupted reference damages every
> variant — is not worth paying for a marginal win.

### 8.2 Metadata — columnar

Metadata is wide, sparse and absurdly repetitive across 155k sites × N cycles:
most sites share TLS versions, header configurations, platforms, audit outcomes.
Dictionary encoding and RLE eat that alive. Materialize to Parquet,
cycle-partitioned, alongside the graph.

Four benefits, in order of importance:

1. **Preservation.** Self-describing files — the schema travels inside the data,
   in an open, broadly implemented standard. A 2026 capture is readable in 2040
   without our code surviving. This is what makes §3.5's schema commitment
   structural rather than aspirational.
2. **Compression.** Estimated 10–50× over equivalent JSON. **To be measured.**
3. **A better CDX.** A columnar index over `(url, date, pointer, hash)` with
   row-group statistics supports predicate pushdown that a sorted text index
   structurally cannot. Common Crawl already moved this way.
4. **Distribution.** Nobody will install BraneDB to use the dataset (§14).
   Parquet is the lingua franca.

**DuckDB is what keeps this sovereign.** It reads Parquet in place and attaches
SQLite, so graph and columnar tables join in one query, on a laptop, offline.
HTTP Archive's analytical power requires BigQuery — precisely the dependency
this design forbids.

### 8.3 Expectation setting

**Content encoding moves the headline storage number; columnar metadata does
not.** Content dominates bytes. Columnar storage buys query capability,
distribution and format longevity. Keep the claims separate — folding them
together would misrepresent the compression result.

Supporting techniques (trained dictionaries, progressive retention fidelity,
table-format evolution) are **[Appendix B](#appendix-b--implementation-notes)**.

## 9. Integrity

Rich capture context proves what was *observed*. It does not prove the archive
hasn't been *altered since*. Every existing web archive shares this gap: their
guarantee is institutional reputation.

**Borrowed from Certificate Transparency** — an append-only Merkle log making
tampering publicly detectable *without trusting the operator*. Note the irony
that this design already consumes CT as a signal source while ignoring its
architecture.

**Construction.** Every stored object — content chunk, delta, metadata row
group, appraisal — is hashed as a leaf. Each cycle publishes a **Merkle root**
where it is widely witnessed (RFC 3161 timestamping, partner cross-signing, or
a public log; no blockchain). **Inclusion proofs** verify a specific capture
existed at a specific time; **consistency proofs** verify the log is
append-only.

| Property | Consequence |
|---|---|
| Tamper-evidence | Retroactive alteration detectable by anyone, including against us |
| Deletion accountability | Lawful takedowns remain possible but leave a **visible hole**, not an invisible edit |
| Institutional trust | A partner library verifies log integrity without auditing our infrastructure |

### 9.1 What the log does *not* prove

Earlier drafts claimed this makes *"this site served a skimmer on this date"*
defensible. **That is too strong**, and the precise boundary matters because the
evidentiary claim is the commercially and legally interesting one.

A Merkle transparency log proves exactly two things: that **the operator
committed to particular bytes by a witnessed time**, and that **the log has not
been silently rewritten** (given working witnesses and consistency proofs).

It does **not** prove:

- that the target website actually served those bytes;
- that the recorded capture timestamp is truthful;
- that the crawler was not compromised or misconfigured;
- that the capture was not fabricated *before* commitment;
- that what we observed is what ordinary users saw (cloaking, §H).

**The defensible claim is therefore:**

> *The operator committed, by a witnessed time, to a capture represented as
> having been observed under the recorded capture conditions.*

Strengthening it toward genuine evidentiary weight requires machinery this
design does not yet have: capture attestation, trusted third-party timestamping,
reproducible tooling, independent vantage points, formal chain-of-custody, or
corroborating witnesses. Several are plausible extensions; none should be
assumed. **Roadmap item, not a current property.**

**Design notes.** The log commits to hashes, not content, so publishing roots
leaks nothing and integrity stays publicly verifiable at every access tier
(§12). Append-only integrity and the right to erasure are in genuine tension —
resolve by logging commitments and treating erasure as a recorded, provable
event. **Needs legal review before Phase 4.**

> This is the property no incumbent offers, it is cheap relative to everything
> else here, and it converts "our archive says so" into "verify it yourself."

## 10. Scheduling

The scheduler allocates capture budget and is the system's central novel
mechanism. It is also the single point where a prediction error becomes a
permanent hole in the record — there is no going back to re-observe a moment
that was not captured.

Existing crawlers schedule by fixed interval, popularity, or PageRank. This is a
different problem, and stating it formally is what makes it a research
contribution rather than a heuristic.

### 10.0 The Adaptive Observation Policy

A constrained sequential decision problem — **maximize expected information gain
under a resource budget, subject to hard coverage constraints.**

| Element | Definition |
|---|---|
| **State** `s_p(t)` | Per page: time since last render, change-event history, mask volatility, risk class, last sketch, sector/template priors, latest cheap signals |
| **Action** `a ∈ A` | `{probe, render, behavioral, skip}` |
| **Cost** `c(a)` | CPU, GPU, bandwidth (Appendix F); `c(probe) ≪ c(render) ≪ c(behavioral)` |
| **Reward** `IG(a, s)` | Expected information gain, **defined per action** — see below |
| **Budget** | `Σ_p c(a_p) ≤ B_t` per cycle |
| **Coverage constraint** | `∀p : t − t_render(p) ≤ F(risk_class(p))` — a **hard constraint**, not a penalty term (§10.3) |

```
maximize   Σ_p  IG(a_p, s_p)
subject to Σ_p  c(a_p) ≤ B_t                            (budget)
           t − t_render(p) ≤ F(risk_class(p))  ∀p        (coverage)
```

**Reward by action.** Each action reveals something different, so a single
render-shaped reward is insufficient:

| Action | Information gain |
|---|---|
| `render` | `P(semantic change since last render) × E[‖delta‖ ∣ change]` — resolves the hidden state fully for that page |
| `probe` | Expected reduction in uncertainty about whether a render is warranted. **Non-zero even when it finds nothing** — a negative probe is evidence of stability and updates the state |
| `behavioral` | Lower probability of firing, but far higher value for high-risk classes: it is the only action that observes interaction-triggered payloads at all |
| `skip` | Zero gain, zero cost — the baseline action |

**Partial observability.** The true state — whether and how a page changed since
the last observation — is *hidden until an action reveals it*. This is formally a
partially observable control problem, not a deterministic allocation. We do not
solve the POMDP, and naming the assumption is more honest than implying the
belief state is known.

**Budget feasibility.** Hard floors can demand more work than `B_t` allows:

```
feasibility:  Σ_p c(render) · 1[t − t_render(p) ≥ F(risk_class(p))]  ≤  B_t
```

If this fails there is **no valid action assignment**, and the system must
degrade deliberately rather than silently. In priority order: (1) drop all
optional adaptive renders; (2) borrow budget from subsequent cycles, up to a
bounded debt; (3) demote the lowest risk tier's floor, recording the demotion as
metadata; (4) **record an explicit coverage violation** — a first-class fact, so
the archive documents its own gaps rather than hiding them; (5) escalate for
capacity provisioning. A coverage violation is never silent.

**Relation to existing literature.** Earlier drafts claimed these constraints
have "no analogue" in restless bandits or active learning. **That was too
strong.** Closely related formulations include *age-of-information* scheduling
(which bounds staleness directly), persistent monitoring and patrolling
problems, maintenance scheduling, deadline-constrained bandits, and bandits with
minimum-service constraints. Age-of-information in particular is close to what
coverage floors express.

The novelty claim is therefore narrowed to the **application and objective**:
adaptive observation of a web corpus where the reward is semantic change volume
and the constraint is archival coverage. Whether the formulation is novel *as a
scheduling problem* awaits a proper literature review — and if it is not, the
right move is to import the existing solution rather than reinvent it.

**We do not solve this optimally.** §10.2 is a greedy heuristic that respects the
constraints; whether a principled policy beats it materially is experiment 4.

### 10.2 The implemented heuristic

```
cheap_signal     = T0 probe ∪ external events (CT log, DNS delta)
sketch_delta     = distance(sketch_now, sketch_last)        # near-free
predicted_change = f(change history, mask volatility,
                     sector/template priors, cheap_signal, sketch_delta)

if elapsed_since_render > F(risk_class)        → T1   # coverage: hard, wins
if cheap_signal or predicted_change > θ_render → T1
if risk_profile > θ_behavioral                 → T2
else                                           → probe only
```

`predicted_change` is a cheap proxy for `IG`, not a calibrated posterior;
treating it as one would be false precision.

Properties: **adaptive temporal grain** (fine where history is being made),
**polite by construction** (expensive fetches only where change is real), and
**self-improving** (each cycle refines the model).

### 10.3 The persistent-quiet-compromise failure — why coverage is a hard constraint

The scheduler's core assumption — *stable pages carry little information* — is
false in precisely the case the security use case cares about most:

> A site is compromised on day 1, and then **stays quiet**. The injected
> skimmer persists unchanged for months. Prediction sees a page that changed
> once and settled, concludes it is stable, and stops rendering it. The
> compromise is never re-observed, and the exposure window in the record is
> wrong.

Worse, it is adversarially exploitable: an attacker who understands the
scheduler wants exactly this profile — one change, then silence.

Three mitigations, in order of importance:

1. **Risk floor.** Every page has a guaranteed maximum interval between full
   renders, independent of prediction, set by risk class. Payment pages, login
   flows and admin surfaces get a tight floor; brochure pages a loose one. The
   floor takes precedence over the model — the model may only make observation
   *more* frequent, never less than the floor. This is the primary defence and
   it is a hard bound, not a heuristic.
2. **Escalate on the transition, not the state.** A `suspicious` appraisal, a
   new third-party origin, or a posture regression should raise the page's risk
   class — and therefore tighten its floor — *persistently*, not just trigger a
   single re-check. A site that once looked compromised stays watched.
3. **Randomized re-baselining.** A sampled fraction force-rendered regardless of
   prediction, guarding against model drift, churn-mask blind spots, and
   correlated failures the floor did not anticipate.

**The floors are what turn a cost optimizer into an archive.** Without them the
scheduler optimizes for change detection and silently sacrifices coverage — and
coverage is the thing an archive is for. Their cost must be budgeted explicitly
(Appendix F), not treated as slack.

**Open question:** floors are set by risk class, but risk class is itself
derived from observations that only exist if we looked. Bootstrapping is
circular for pages never yet rendered; the initial pass must be uniform.

## 11. Appraisal

**Everything runs locally.** Cloud dependence would disqualify the system as
preservation infrastructure and break the offline-corpus requirement. Model
stack in [Appendix A](#appendix-a--observer-registry).

### 11.0 What the model is trusted to do

Stated plainly, because it bounds every claim in this section:

| The model **does** | The model **does not** |
|---|---|
| Rank and route — order thousands of daily changes so humans see the important ones first | Decide what is preserved. Capture and retention of `recorded` metadata never depend on it |
| Label changes into a coarse taxonomy (§11.2) | Produce ground truth. Labels are `derived` and regenerable (§3.2) |
| Escalate suspicious changes for human review and tighter scheduling (§10.1) | Confirm a compromise, or close one out |
| Draft cycle summaries for human editing | Publish unreviewed findings, ever (§12) |

Its failure mode is therefore **a worse queue ordering**, not a corrupted
archive. If the GPU is unavailable for a week, capture continues and the backlog
drains later (Appendix G).

### 11.1 The four archival functions

Framing the contribution in archival science's own vocabulary — **appraisal** is
*the* loaded term of art in that field, and note the word is *assisted*
throughout:

| Function | Machine assistance |
|---|---|
| **Selection** | The change model proposes what to crawl next, bounded by risk floors (§10) |
| **Appraisal** | Rank changes by likely significance — the capability IIPC researchers are asking for, as triage rather than verdict |
| **Description** | Draft summaries, entity graphs, manifests as `derived` archival metadata |
| **Access** | RAG over the temporal graph instead of a URL box |

Appraisal also informs **retention fidelity** — what is kept at full fidelity
versus base fidelity (Appendix B). Note this is the one place a model decision
has irreversible consequences, so fidelity demotion runs on a lag, applies only
to `derived` and bulk-content tiers, and never drops `recorded` metadata.

**Whether it could do more than triage is Paper 3's open question (§14) — not an
assumption this architecture rests on.**

### 11.2 Triage

Every change event gets a `derived` label:

```
content-update · structural · stack-change · posture-change
regression · suspicious (→ escalate) · disappearance (→ ghost)
```

At 155k sites, even 2% per-cycle change is thousands of diffs — machine triage
is not optional, it is the only thing that makes the archive legible. Labelled
deltas power the per-cycle "notable changes" surface.

### 11.3 Context assembly — delta-scoped, not document-scoped

Graph expansion builds the prompt from the **typed delta** plus surrounding
context: company node, domain edges, prior summary, prior incident labels, and
the template reference — so the model sees site-specific change rather than
boilerplate.

> **This is an economic constraint, not a style preference.** Feeding
> before/after canonical DOM runs ~20–50k tokens per triage; the delta plus
> context runs ~2–5k. At national scale that is roughly a **10× difference in
> GPU fleet size** (Appendix F). Bulk triage is delta-scoped by design.

Full-document and long-context prompting is reserved for **escalated** cases,
where the volume is small enough that the cost is irrelevant and the extra
context earns its keep.

**Open risk:** no published Finnish evals for the model stack. Build a Finnish
eval set from the corpus before committing. Finnish morphology is brutal and
"140 languages" claims hide wide per-language spread.

---

# Part III — Program

## 12. Access, Ethics, Disclosure

The version→CVE join is a defender's dream and an attacker's shopping list.
This is the most sensitive derived metadata in the system.

| Tier | Contents |
|---|---|
| **Public** | Cohort-level aggregates ("34% of TOL 62 runs EOL PHP"), adoption curves, the research dataset with per-company vulnerability records removed, **transparency-log roots and proofs** |
| **Restricted** | Per-company posture, fingerprints, quality trajectories |
| **Confidential** | Per-company vulnerability records, exposure windows, active-compromise evidence |

**Rules.** Per-company vulnerability records are never published in any research
output — aggregate to sector. Active-compromise findings go to affected parties
via **NCSC-FI coordinated disclosure**. Crawling stays polite by design
(robots.txt, rate limits, contactable UA); the scheduler makes this cheap.
The archive preserves **observations, not verdicts** (§3.2), so what is
preserved is a record rather than a targeting database.

> "We detected your site serving a skimmer before you did" is a compelling
> door-opener. It is also the exact capability that must never be published as
> a list.

## 13. Evaluation

### 13.1 Headline metrics

| Metric | Why |
|---|---|
| **Bytes per observation** | Direct test of the thesis |
| **Temporal resolution at fixed budget** | Observations/page/year per TB — the headline |
| **Redundancy attribution** | Savings from temporal vs. spatial vs. columnar, separately and combined — tests whether the axes are independent or double-counted |
| **Fetch-to-novelty ratio** | Bytes fetched ÷ bits of semantic novelty — scheduler efficiency, and the politeness metric |
| **Change recall vs. cadence** | What fraction of meaningful changes monthly/annual regimes **miss** |
| **Appraisal precision/recall** | Machine vs. human archivist labels; skimmer subset reported separately |
| **Replay fidelity** | Reconstructed vs. stored raw; and vs. Wayback replay of the same URL/date |
| **Proof overhead** | Log growth, proof size, verification latency |
| **Join accuracy** | `company -owns-> domain` — gates every business-facing claim |

### 13.2 Head-to-head

| | Wayback | Common Crawl | HTTP Archive | National FWA | **Seismograph** |
|---|---|---|---|---|---|
| Content preserved & replayable | ✅ | partial | ❌ | ✅ | ✅ |
| JS-rendered capture | partial | ❌ | ✅ | partial | ✅ + lifecycle |
| Cohort definition | opportunistic | opportunistic | top-sites | national domain | registry-defined, coverage measured |
| Temporal resolution | irregular | discontinuous | monthly | ~annual | **adaptive, daily** |
| Temporal dedup | revisit only | ❌ | n/a | revisit only | ✅ delta chains |
| **Spatial dedup** | ❌ | ❌ | n/a | ❌ | ✅ reference–variant |
| Semantic change detection | ❌ | ❌ | ❌ | ❌ | ✅ |
| Queryable beyond URL | ❌ | ❌ | ✅ cloud | ❌ | ✅ offline |
| Disappearance modelled | ❌ | ❌ | ❌ | ❌ | ✅ ghosts |
| Serving posture as facts | incidental | ❌ | partial | incidental | ✅ first-class |
| Bitemporal | ❌ | ❌ | ❌ | ❌ | ✅ |
| **Tamper-evidence** | ❌ | ❌ | ❌ | ❌ | ✅ |
| Provenance / consent | ❌ | ❌ | ❌ | legal deposit | ✅ ledger |
| Sovereign / offline | ❌ | ❌ | ❌ | ✅ | ✅ |

### 13.3 Experiments

Eleven is too many to run at equal depth. They are tiered: **core** experiments
gate the theorem and must be run properly; **supporting** experiments validate
individual mechanisms; **opportunistic** ones are cheap and rhetorically
valuable but prove nothing structural. If resources compress, cut upward from
the bottom.

**Core — these gate the theorem (1, 3, 4):**

1. **Compression frontier** — re-encode N months as snapshots / WARC+revisit /
   CDC / temporal / temporal+spatial / +dictionaries. *The crossover curve is
   Paper 1's headline figure.* Tests condition (b).
3. **Change volume, novelty, and probe recall** — daily capture on a stratified
   sample, subsampled to monthly and annual. Measures, *separately*:
   canonical change volume `V_v(T)`; raw-byte novelty `U(T)`; the distribution
   of delta magnitudes (not just counts); **probe recall `ρ` per change class**;
   what each coarser cadence misses; and `Λ_v`'s sensitivity to canonicalizer
   aggressiveness across a family of `C_v`. *The single most important experiment
   in this document — it decides conditions 1 and 3 and constrains the form of
   the theorem itself.*
4. **Scheduler ablation** — fixed vs. probe-driven vs. learned vs. learned+floors,
   at equal request budget; report change recall, coverage, and requests per
   captured change. Tests condition (a), and prices the floors.

**Supporting — validate mechanisms:**

5. **Redundancy ablation** — each storage axis alone and combined, to attribute
   savings honestly and detect overlap. Decides the §8.1 gate.
6. **Appraisal agreement** — against the annotation protocol in §13.4; ablate
   thinking mode, graph context, template reference.
7. **Replay round-trip** — reconstruct k historical versions from
   reference+variant+deltas, byte-compare against raw, report failure taxonomy.
8. **Integrity cost** — proof sizes, verification latency; adversarial test
   attempting an undetected retroactive edit.

**Opportunistic — cheap, high rhetorical value, structurally unimportant:**

9. **Query battery** — ~30 real analyst questions scored answerable / partial /
   not for each incumbent.
10. **Offline analytics benchmark** — corpus-wide aggregates on DuckDB+Parquet,
    single machine, vs. the warehouse-shaped alternative.
11. **Security case study** — known Finnish incidents: would the pipeline have
    caught them, how early?
12. **Finnish NLP eval** — embedding and appraisal quality vs. English baseline,
    gap reported honestly. *(Blocks nothing structural, but blocks Paper 3.)*

### 13.4 Annotation protocol

**The empirical bottleneck of the whole program.** Paper 3 evaluates against
these labels and Paper 2's dataset value *is* these labels, so quality here
bounds two of four outputs.

- **Rubric first.** Written guidelines with worked examples, designed with an
  archivist rather than by engineers alone — "meaningful" is a term of art in
  appraisal theory, not a common-sense notion.
- **Multi-annotator.** 2–3 annotators per item, inter-annotator agreement (κ)
  reported, disagreements adjudicated and *retained* as a hard-cases subset.
  Where humans cannot agree, no model result should be trusted either.
- **Stratified, not random.** A random sample of diffs is ~90% trivial content
  updates and would teach nothing. Stratify by sketch distance, sector, and
  template, oversampling likely-significant changes — then **correct for the
  sampling bias** when estimating population rates.
- **Bootstrapping.** Pre-filter with cheap signals (sketch distance, structural
  distance) to concentrate annotator effort. This is a labelling-efficiency
  measure only; it must not enter the evaluation set's ground truth, or the
  estimator would be scored against its own prior.
- **Budget.** ~1–2k diffs × 3 annotators × ~2 min ≈ **100–200 person-hours**.
  Real, tractable, and to be planned in Phase 3 rather than discovered in
  Phase 5.

## 14. Research Program

| # | Venue | Working title | Contribution |
|---|---|---|---|
| **1** | VLDB / JCDL / WebSci | *Event-Sourced Web Archiving: Preservation Cost as a Function of Semantic Change* | **The theorem, the scheduler, and the measurement of `Λ_v`. Nothing else.** Storage is enabling infrastructure, reported as evidence for condition (b); appraisal, transparency logs, Finnish NLP, fingerprinting and the product surface are all **out of scope** and belong to Papers 2–4. A reader should finish able to state the theorem, its two failure conditions, and whether `.fi` satisfies them. |
| **2** | NeurIPS D&B | *FIN-WEB-Δ: A Fine-Grained Temporal Web Change Corpus with Appraisal Labels* | The gold standard the semantic-change community says it lacks: fine temporal resolution, human-verified labels, multi-modal, a registry-defined national cohort with measured coverage, PRH ground-truth business events. Distributed as Parquet. |
| **3** | SIGIR / TPDL / IIPC | *Machine-Assisted Archival Appraisal* | Can a consumer-GPU local model match human archivists on meaningful-change judgments? Framed in archival science's own vocabulary. **Highest empirical risk** — its result is bounded by annotation quality (§13.4), not by model capability. |
| **4** | IIPC / iPRES / security | *Verifiable Web Archives: Transparency Logs for Tamper-Evident Preservation* | CT-style logs for archival storage: construction, overhead, the erasure tension. Small, self-contained, addresses a gap **every** web archive shares. Lowest-risk paper here — the construction is proven elsewhere, so only the application and its costs are novel. |

**Spin-offs:** national mean-time-to-patch (a metric no CERT produces); the
agentic-web adoption curve captured contemporaneously; whether web-quality
trajectory predicts business distress (testable against PRH).

## 15. Risks and Open Questions

| Risk | Mitigation |
|---|---|
| Canonicalization is lossy and version-fragile | Raw tier permits re-derivation; version per delta; round-trip CI |
| Replay fidelity for JS-heavy sites | Field-wide hard problem; lifecycle capture improves it, doesn't solve it — scope honestly |
| Reference–variant adds a reconstruction dependency | Gated behind a Phase-1 go/no-go (§8.1); if adopted, replicate references aggressively, hash-verify, version as provenance |
| **Compute, not storage, may bind temporal resolution** | Appendix F sizes it; Phase 0 measures render and inference cost per page before Phase 2 commits to a cadence |
| **Scheduler under-observes quiet compromises** | Risk floors as a hard bound, persistent risk escalation, randomized re-baselining (§10.1) |
| Churn masks are adversarially gameable | Random re-baselining; mask volatility monitored as signal |
| Anti-bot blocking of archival crawlers | Politeness by construction; contactable UA; institutional legitimacy |
| Fingerprint bias (hardened sites unfingerprintable) | Confidence scores; `unknown ≠ safe`; report coverage in every statistic |
| Observer version drift | §3.4 — pin per cycle-era or model transitions as events |
| Append-only log vs. right to erasure | Log commitments not content; erasure as provable event; legal review |
| Columnar immutability vs. corrections | Cycle partitioning bounds rewrites; table formats only when rewrites go routine |
| Dual-use vulnerability data | Access tiers; coordinated disclosure; aggregate-only publication |
| Scope creep | The recording rule (§3.2) is the arbiter |
| Sustainability (IIPC's own top concern) | Monitoring products fund the archive; the archive is their moat |

**Open questions.** (1) Embedding granularity — where does page-level start
paying? (2) Does lifecycle-stage diffing earn its complexity, or is `hydrated`
alone enough for 95% of pages? (3) Is git worth keeping once deltas mature?
(4) Keyframe interval, and does it interact with reference-version churn?
(5) How much do spatial and temporal redundancy overlap? (6) Can appraisal
labels be bootstrapped semi-supervised from cheap sketch distance? (7) Legal
footing for behavioural probing of checkout flows. (8) Where to publish
transparency roots for maximum witness value without third-party dependency.

## 16. Roadmap

| Phase | Scope | Gate |
|---|---|---|
| **0** | **Theorem-revision phase**, 1 site → 100. Capture, one fixed canonicalizer family, temporal index. Deliberately excludes reference–variant encoding, appraisal, CVE joins and public transparency infrastructure | Measure **both** canonical change volume `V_v(T)` and raw novelty `U(T)` separately; probe recall `ρ` per change class; render and inference cost per page. **Expect the theorem's form to change** — this phase revises the claim, it does not merely validate the implementation. Everything downstream is gated here |
| **1** | Observer registry, metadata schema v1 frozen, columnar mirror, provenance end-to-end; spatial clustering experiment | Schema stable enough to commit to; **§8.1 go/no-go on reference–variant encoding** |
| **2** | Pilot corpus 155k: registry join, full graph, reference–variant at scale | Storage frontier measured for real |
| **3** | Scheduler, sketches, tiered capture, appraisal, cycle reports | Scheduler + redundancy ablations |
| **4** | Transparency log, proof API, WACZ export, legal review, institutional conversations | Third-party verification demonstrated |
| **5** | Papers; monitoring products (vulnerability exposure, EAA accessibility compliance, competitive intelligence, sovereign corpus) | — |

---

## Appendix A — Observer registry

Instruments, not architecture. Adding one is configuration; each emits
metadata envelopes (§3.1) and is version-pinned (§3.4).

| Observer | Emits | Class | Tier |
|---|---|---|---|
| `http-probe` | Status, `ETag`, `Last-Modified`, redirect chain | recorded | T0 |
| `tls-probe` | Version, cipher, certificate chain, SANs, HSTS, OCSP | recorded | T0/T1 |
| `dns-probe` | A/AAAA/NS/MX, SPF, DMARC, DKIM selectors, CAA | recorded | T0 |
| `header-scan` | CSP, frame options, referrer policy, permissions policy, cookie flags, SRI | recorded | T1 |
| `network-log` | Third-party origins, request counts, blocking time, form actions | recorded | T1 |
| `dom-capture` (raw stage) | Server response DOM, pre-JS | content | T1 |
| `dom-capture` (post-hydration) | DOM after script execution | **content, recorded-class** — see audit | T1 |
| `sketch` | SimHash/MinHash | **derived** | T1 |
| `screenshot` | Rendered image per stage | **content, recorded-class** — see audit | T1 |
| `fingerprint` | CMS, framework, libraries, CDN, versions (Wappalyzer OSS signatures) | derived | T1 |
| `lighthouse-runtime` | Timing, network waterfall, runtime measurements | **recorded** | T1 |
| `lighthouse-audit` | Categorical audit outcomes, scores, interpretation | derived | T1 |
| `behavior` | Interaction-triggered requests, listener attachment, form behaviour | recorded | T2 |
| `cve-join` | Version × oracle → risk verdict, exposure window | derived | async |
| `appraiser` | Change classification, magnitude, summaries | derived | async |

### Classification audit

External review found four entries violating the recording rule (§3.2). The rule
did its job — it made the errors visible — and the corrections are above.

| Observer | Was | Now | Why |
|---|---|---|---|
| `sketch` | recorded | **derived** | A SimHash over preserved canonical content is trivially recomputable. Nothing about it is capture-time-only |
| `lighthouse` | derived (whole) | **split** | The LHR mixes kinds. Timing, network waterfall and runtime measurements exist *only* at capture time and are `recorded`; audit outcomes, scores and interpretation are recomputable from preserved content and are `derived` |
| `screenshot` | ordinary content | **recorded-class content** | A screenshot is *not* reproducible in ten years even from preserved HTML: rendering depends on browser version, font availability, external dependencies, timing and platform. It is a capture-time representation, not a derivable view |
| post-hydration `dom-capture` | ordinary content | **recorded-class content** | The hydrated DOM is only re-derivable if every script, dependency, environment state and execution behaviour is preserved *and* replays deterministically. In practice it is not. The `raw` stage is genuinely re-derivable; the hydrated stage is evidence |

> **The general lesson:** anything whose production depended on a *runtime
> environment we do not fully preserve* is capture-time-only, even when it looks
> like a derived view. Re-derivability requires preserving the deriving
> environment, not just the inputs.

**Lighthouse handling.** The LHR is three data kinds in one JSON coat:
*categorical audits* are stable and diff directly (flips are change events);
*continuous metrics* are stochastic and belong in time series with variance-aware
promotion, never naive diffing; *network detail* is an independent second witness
to `network-log` — disagreement between them indicates dynamic injection.

**Agentic Browsing** (Lighthouse 13.3, May 2026) scores N/4: llms.txt, WebMCP
registration, accessibility tree, CLS. High-value *because* it is new — capture
from the start and the archive owns the definitive record of agentic-web
adoption across a national domain, uncapturable retroactively. Experimental, so
the check set will churn: store the raw LHR so re-derivation survives
redefinition.

**Model stack.** Gemma 4 26B-A4B (MoE, ~4B active, 16–18 GB at Q4_K_M, 256K
context) for triage and appraisal — thinking mode off for bulk, on for
escalation; native structured JSON. EmbeddingGemma 308M for vectors —
100+ languages, Matryoshka 768→256/128, which also keeps the HNSW index
tractable. Vision via Gemma 4 for screenshot diffing.

## Appendix B — Implementation notes

- **Content-defined chunking** (FastCDC-class) in the cold tier — transparent
  byte-level dedup beneath the WARC abstraction.
- **Trained compression dictionaries** — Zstd dictionaries trained on the corpus
  markedly improve small-payload compression (deltas, metadata, manifests).
- **Progressive retention fidelity** — borrowed from video bitrate ladders:
  retain everything at base fidelity, high fidelity (traces, all lifecycle
  stages, screenshots) only where appraisal earns it. Lets old captures degrade
  gracefully instead of forcing binary retain/delete.
- **Table-format evolution** — Parquet immutability suits an append-only,
  cycle-partitioned archive and aligns with the integrity log. If corrections
  become routine, adopt an Iceberg-class format, whose snapshot isolation and
  time travel are the same primitive as branes and strings. **Defer until the
  pain is real.**
- **Avoid small files** — batch columnar output by cycle and metadata type,
  sorted on the common filter key.
- **WARC placement for metadata** — `warcinfo` carries capture context and tool
  versions; `metadata` records associate derived-at-capture facts to responses;
  WACZ handles signing and packaging. Matters for institutional ingest.
- **rrweb mutation streams** — delta-native *capture*: a page load arrives as a
  timestamped mutation stream rather than being diffed afterwards. Capture,
  storage and index then all speak deltas, with no snapshot-shaped seam.
- **Playwright traces are debugging artifacts**, not preservation formats:
  version-unstable and externally governed. Retain as forensic evidence blobs
  for flagged pages only.
- **Git**, if kept, is one commit per cycle across a few sharded mono-repos —
  never 155k repos. It buys line-level prose diffs and human inspectability;
  BraneDB stores `(commit_sha, path)`. Lowest-loss layer to drop.
- **Entity/edge model** — `company:1234567-8`, `domain:`, `page:`, `tol:`,
  `tech:`, `template:`, `cve:`; edges `owns` (confidence-scored),
  `classified_as`, `hosted_on`, `serves`, `links_to`, `loads_script_from`,
  `posts_form_to`, `variant_of`, `uses`, `affected_by`.
- **The registry join is the hard part.** Traficom holders vs. PRH registrants
  disagree; agencies register for clients; parked domains abound. Corroborate
  with cert SANs, DNS and content; score confidence; evaluate as its own stage.
- **Scale.** 155k sites × 30–50 pages ≈ 5–8M page documents. Company- and
  domain-level docs are first-class with embeddings; page-level carries FTS plus
  pointers with selective embeddings. Benchmark snapshot-delta cost on a
  synthetic 1M-doc collection before committing to page-level granularity.

## Appendix C — Pitches

**Grant:** Today we photograph the web once a year. This gives it a seismograph
— a continuous, appraised, verifiable record of every meaningful tremor, at a
fraction of the cost, built so the archived can consent and the archive can
answer questions.

**Academic:** Web archiving cost scales with *semantic change rate* rather than
corpus size × frequency; a national web is redundant across time, across sites,
and across facts; and a local model can perform archival appraisal at national
scale.

**Customer:** We know what every Finnish company's website said, ran and exposed
— every day, not every year. And we can prove we didn't change the record.

**Institution:** The same capture that preserves the page records how it was
served, what it was built from and how well it worked — none of which is
recoverable if you don't record it today — and every byte of it is
tamper-evident.

## Appendix D — Related work

WARC / ISO 28500 and the IIPC deduplication spec (documented `revisit`
limitations for spatial duplicates) · Wayback's CDX two-level index ·
Common Crawl (2026 legitimacy disputes, columnar index migration) ·
HTTP Archive / Web Almanac (closest prior art: measurement, not preservation) ·
Kansalliskirjasto Finnish Web Archive · FastCDC and delta-compression
literature (Ddelta, Edelta) · Apache Parquet / Arrow / DuckDB, Iceberg-class
table formats · VCF and reference-genome variant calling · SimHash / MinHash ·
Certificate Transparency (RFC 6962), RFC 3161 timestamping · bitemporal data
modelling · InterPlanetary Wayback (ipwb) · Memento · rrweb · semantic change
detection on the UK Web Archive · IIPC WAC 2026 · Lighthouse 13.3 ·
Wappalyzer, wp-safety.org, WPScan, OSV.

## Appendix E — Design method

Most non-obvious content here came from one move: **take a problem web
archiving treats as open, and find the field that already solved it.** Recorded
because it outperformed domain-internal brainstorming.

| From | Idea | § |
|---|---|---|
| Application architecture | Event sourcing — the archive as an append-only change log | 2 |
| Temporal databases | Bitemporality — valid vs. transaction time | 3 |
| Backup systems | Content-defined chunking | 8 |
| Video codecs | Keyframes; bitrate ladders → progressive retention | 8, B |
| Genomics | Reference + variant → cross-site template encoding | 8 |
| Analytics / data lakes | Columnar storage, self-describing schemas, embedded OLAP | 8 |
| Certificate Transparency | Append-only Merkle log → tamper-evident archive | 9 |
| Session replay | rrweb mutation streams — delta-native capture | B |
| Near-dup detection | SimHash sketches → cheap change magnitude | 10 |
| Archival science | Selection / appraisal / description / access | 11 |

**Not yet mined:** distributed-systems consensus (federated multi-operator
archives), IR index compression (posting-list techniques for the metadata
index), digital forensics (chain-of-custody for the evidence tier),
epidemiology (sampling design for the change-rate estimate).

## Appendix F — Cost model

**Illustrative order-of-magnitude estimates, not measurements.** Every number
below is replaced by Phase 0 results. They exist because compute — not storage —
may turn out to be the binding constraint on temporal resolution, in which case
the central hypothesis fails for reasons unrelated to compression.

**Assumptions:** 155k sites · 30 tracked pages/site = 4.65M pages · 1–3% of
pages materially change per day · full Lighthouse on every render.

### F.1 Capture

| Tier | Volume/day | Unit cost | Total |
|---|---|---|---|
| T0 probe | 4.65M conditional requests | ~0 CPU, ~1 KB | ~5 GB/day, 54 req/s, ~30 req/domain/day |
| T1 render | ~200k (see F.2) | ~35 CPU-s (browser + observers + Lighthouse) | ~1,950 CPU-h/day ≈ **81 cores sustained** |
| T2 behavioral | ~2k | ~60 CPU-s | ~33 CPU-h/day (negligible) |
| Bandwidth | 200k × ~2 MB | — | ~400 GB/day ≈ **37 Mbps sustained** |

### F.2 Where renders actually come from

| Driver | Renders/day |
|---|---|
| Predicted / signalled change (2% of pages) | ~93k |
| **Risk floors** (5 key pages/site at 7-day floor; remainder at 90-day) | ~154k |
| Overlap | ~-45k |
| **Total** | **~200k** |

> **The floors cost more renders than the change prediction does.** They are the
> dominant budget line, which makes floor *policy* — not model accuracy — the
> main cost lever. This is the right trade (§10.1), but it must be priced
> deliberately rather than treated as slack.

### F.3 Inference

| Workload | Volume/day | Per unit | Total |
|---|---|---|---|
| Bulk triage, **delta-scoped** (~3k tokens) | ~93k | ~2 s batched | ~52 GPU-h/day ≈ **2.2 GPUs** |
| *Same, document-scoped (~30k tokens)* | *93k* | *~10 s* | *~258 GPU-h/day ≈ **11 GPUs*** |
| Escalations (full context + thinking) | ~1.5k | ~30 s | ~12 GPU-h/day |
| Embeddings (EmbeddingGemma 308M) | ~93k | ms | fraction of a GPU |

**The delta-scoped vs. document-scoped row is the 10× in §11.3.** It is the
single largest architectural lever on inference cost.

### F.4 Storage per year

| Component | Estimate |
|---|---|
| Raw content, change-driven (200k × 600 KB × 365) | ~44 TB/yr before dedup |
| — after CDC dedup (most bytes unchanged even on changed pages) | ~2–4 TB/yr |
| Canonical + temporal deltas (warm) | ~5% of the above |
| Screenshots (200k × 150 KB), with perceptual-hash skip | ~1 TB/yr |
| Metadata, columnar | ~12–36 GB/yr (rounding error) |
| **Total** | **~3–6 TB/yr** |

**For comparison:** a single annual full harvest of the same 4.65M pages is
~2.8 TB, and a hypothetical daily full-snapshot regime ~1 PB/yr — which is
precisely why archives crawl annually.

> **Stated carefully.** "Annual-harvest storage for ~100× the resolution" compares
> unlike things: one *complete* annual capture versus corpus-wide daily probes
> plus ~200k *selected* renders/day, with many pages rendered far less often. The
> defensible form is:
>
> *Storage volume comparable to one full annual harvest, while providing
> corpus-wide daily probing and adaptively selected full-fidelity captures with a
> bounded maximum render interval per risk class* (§1.6).
>
> Less striking, and it survives contact with a reviewer.

**Sanity check:** the Finnish Web Archive holds 300+ TB accumulated over ~20
years for the entire `.fi` domain without JS rendering or screenshots. Our
3–6 TB/yr for a rendered 155k-site subset sits in a plausible band.

### F.5 Footprint and sensitivities

**~80–100 CPU cores · ~3 GPUs (24 GB class) · ~50–100 TB usable with
replication · <50 Mbps.** One rack, or a handful of colo servers.

Most sensitive to, in order: (1) the **change rate** — the whole thesis;
(2) **Lighthouse cost per render**, which dominates CPU and may warrant running
it on a subset cadence; (3) **risk-floor policy**, which dominates render
volume; (4) **screenshot retention**, the largest storage line after content.

## Appendix G — Failure modes

The two-primitive model provides failure isolation for free: `recorded`
metadata is independent per observer, `derived` metadata is regenerable, and
**capture never blocks on analysis**. Most failures below degrade rather than
corrupt.

| Failure | Blast radius | Response |
|---|---|---|
| Chromium/Playwright breaking change | Capture stops, or silently changes behaviour | Pin versions; golden-page regression suite gates every upgrade; version in provenance so a behaviour shift reads as a tool event, not a web-wide change |
| Single observer crashes or times out | That metadata type missing for that capture | Observers isolated; partial captures are valid; **failure recorded as metadata** — never abort the session |
| Renderer deadlock | Worker stuck | Hard timeouts; persist partial state; mark capture incomplete |
| GPU unavailable | No triage | Capture and storage continue; queue drains later; only queue *ordering* degrades (§11.0) |
| Oracle unavailable (CVE feed down) | Derived verdicts go stale | `recorded` facts unaffected; verdicts regenerate on return; `asserted_at` makes the gap visible in the record |
| Columnar schema change | Old files unreadable | Additive-only policy; schema version in file; migration tests in CI |
| Merkle log corruption | Integrity unverifiable | Replicate the log; roots published externally, so corruption is detectable and recoverable from witnesses rather than silent |
| Reference corruption (if §8.1 adopted) | Every variant in the cluster unreconstructable | Replicate references aggressively; hash-verify before use; raw tier is the ultimate fallback — **this risk is why the layer is gated** |
| Canonicalizer bug | History semantics corrupted going forward | Version per delta; round-trip CI; raw tier permits full re-derivation |
| Disk exhaustion | Writes fail | Degrade to probe-only; prioritise raw tier over derived; alert |
| Registry join drift (PRH/Traficom format change) | Entity graph degrades | Join is its own stage with its own eval; confidence scores absorb partial failure |
| **Target blocks the crawler** | Coverage hole | Recorded explicitly as a `capture.blocked` fact |

> **Absence of observation must never be recorded as observation of absence.**
> A blocked, timed-out or skipped capture is a distinct state from "unchanged"
> and from "the feature was gone." Collapsing them would silently corrupt every
> longitudinal statistic the archive produces — this is a data-model
> requirement, not an operational nicety.

## Appendix H — Threat model

The archive detects adversarial change, runs untrusted code at scale, and holds
dual-use data. It therefore has adversaries of its own.

| # | Adversary | Goal | Mitigation |
|---|---|---|---|
| 1 | **Attacker on a compromised site** | Keep the skimmer unobserved | Risk floors (§10.1) defeat the quiet-persistence strategy; realistic browser fingerprint and vantage diversity defeat headless detection; T2 behavioural probes catch interaction-triggered payloads; random mask re-baselining defeats hiding inside volatile regions |
| 2 | **Site operator cloaking** | Present a different record to the archive than to users | Vary vantage points and UA; cross-check against independent observers (CT logs, DNS, third-party origins); record vantage in provenance so divergence is at least *attributable* |
| 3 | **Hostile network position** (MITM, compromised CDN) | Feed us different bytes | TLS chain is `recorded` (§3) precisely for this; cross-vantage sampling; CT log cross-check |
| 4 | **Supply chain on our observers** — poisoned fingerprint signatures, compromised CVE oracle, malicious dependency in the capture stack | Corrupt metadata at scale | **The nastiest case: the transparency log does not help, because we would faithfully record poisoned data.** Mitigate by pinning and reviewing observer versions, recording oracle snapshots, reproducible builds, and — critically — the fact that `derived` metadata is regenerable, so a poisoned run can be re-derived clean once detected |
| 5 | **Us** — insider, breach, or legal coercion | Alter the record retroactively | The transparency log (§9); this is the threat it exists for |
| 6 | **Consumer of our output** | Use the archive as a targeting database | Access tiers and aggregate-only publication (§12) |
| 7 | **Crawler traps** — zip bombs, infinite URL spaces, decompression bombs, huge media | Exhaust our resources | Fetch size caps (Common Crawl's truncation exists for exactly this), per-site page and time budgets, URL-space heuristics |
| 8 | **Malicious content executing in our infrastructure** | Pivot from the capture fleet into us | We run untrusted JavaScript ~200k times/day: sandboxed ephemeral containers, no credentials in the capture environment, restricted egress, **every capture worker treated as compromised by default** |
| 9 | **Coercive erasure demand** | Remove inconvenient records | Erasure as a recorded, provable event (§9.3); jurisdictional planning; legal review before Phase 4 |

**Residual risk we accept:** a sufficiently resourced adversary who cloaks
perfectly to all our vantage points is undetectable by us alone. Cross-archive
comparison — the same page as seen by us, the Wayback Machine and a national
harvest — is the only real defence, and it is an argument for federation rather
than something a single operator can solve.

---

*Related:* `temporal-graph-rag.md` (BraneDB temporal model),
`../papers/04-arxiv-fbtg-dataset.md`, `../papers/08-arxiv-temporal-web-graphs.md`.
