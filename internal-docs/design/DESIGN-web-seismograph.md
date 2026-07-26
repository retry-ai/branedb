# The Web Seismograph

### A method for adaptive web preservation — and its first controlled measurement

## Design Document v0.15

**Date:** July 2026
**Status:** Draft / Proposal
**Classification:** Internal — architecture + research program
**Pilot cohort:** ~155,000 Finnish limited-company (`Oy`/`Oyj`) websites

> **The cohort is the control, not the subject.** The contribution is the method
> — architecture plus measurement protocol — which is domain-general. Finland
> supplies the first parameter set because measuring change requires a bounded
> population with a denominator, which global crawls do not offer. What transfers
> and what is a Finnish parameter is stated in the thesis companion; a second
> cohort needs a population frame, a domain denominator, a legal basis, and one
> sentinel panel.
>
> **Precisely, the cohort is** a *registry-defined national business-web
> cohort*. There were **309,714 Finnish limited liability companies** in the
> Trade Register on 9 January 2026, so a ~155,000-site cohort is roughly half the
> company population. **That shortfall is selection to be modelled, not a caveat
> to be mentioned** (Phase 0, workstream 1). Per site we track a bounded page
> panel — a sample, not the complete website.
>
> **Page identity and population are both non-trivial.** `page:acme.fi/palvelut`
> is not a stable archival identity: scheme, port, query semantics, redirects,
> canonical tags, language variants and ownership changes all matter. And the
> population is **time-varying** — pages appear and disappear, sitemaps change —
> so `N` is not a fixed set. The design distinguishes the *site population*, the
> *discovered URL population* and the *tracked-page panel*, with explicit
> admission, retirement and rediscovery rules. Without them, measured page-level
> rates would be conditioned on survivorship and initial discovery.

> **Start with [`THESIS-web-seismograph.md`](./THESIS-web-seismograph.md)** —
> a ~15-minute statement of the claim, its failure conditions, and the evidence
> plan. **This document is the architecture and delivery spec**, written for
> implementers; it assumes the argument rather than making it.

**Changes in v0.15:** Comparison restructured from **deployment-vs-deployment to
design-vs-design**. The previous table set a 155k validation cohort against
production systems' operating scale, which is a category error — scale is a
property of a deployment, not an architecture. Now split into what each
architecture can *express* (deployment-independent), a **scaling profile where
our design is the weaker one**, and deployment status kept separate. States the
central architectural trade plainly: per-page guarantees and queryability are
bought with per-page state, and that state is what caps scale.

**Changes in v0.14:** Comparison table re-audited after the cadence correction.
It had been comparing operating systems to an unbuilt specification cell-for-cell;
every Seismograph entry is now explicitly marked *designed, not built*. Two stale
cells fixed: HTTP Archive was still marked as not preserving content, which
contradicts §1.1's own correction, and Wayback's cadence was described as
"irregular" rather than adaptive. Wayback's homepage-level site search is now
acknowledged. New **§13.2.1 honest positioning**: we do not beat any incumbent at
what it does, and the differentiation reduces to six rows.

**Changes in v0.13:** Corrected a false premise carried since v0.1. "Archives
capture once a year" is wrong — the Internet Archive's cadence is genuinely
adaptive, capturing prominent sites many times daily and long-tail sites years
apart. The real gap is not frequency but **guarantees**: existing archives
allocate by popularity (unbounded, unstated per-page gaps) or by uniform domain
sweep (one coarse bound for dormant and active pages alike), and **no archive can
state how long it may have been since it last observed a given page**. Gap
framing, competitor descriptions and all pitches rewritten accordingly.

**Changes in v0.12:** Reframed. The contribution is a **method** — architecture
plus measurement protocol — and the Finnish cohort is the **control**, not the
subject. Added an explicit split between what generalizes and what is a Finnish
parameter, plus the replication requirements a second cohort needs. Paper titles
and pitches no longer read as a regional product.

**Changes in v0.11:** Storage design for the two tiers that dominate the cost
model. Raw payloads **size-tiered** — small text inline in Parquet with a trained
dictionary, large payloads by reference — driven by the ~10M objects/day
small-files problem rather than by compression. Screenshots encoded as
**lossless video timelines** (FFV1/Matroska, an accepted archival format), with
tile-hash dedup for cross-site sharing; both are exact, so both are compatible
with the evidence tier. New rule: **integrity commitments hash decoded pixels,
not container bytes**, so storage encoding stays migratable — the opposite of the
rule for received payloads. Elevator pitch added.

**Changes in v0.10 (independent adversarial review + self-audit):** Fixed
contradictions that six rounds of local patching had left between distant
sections. **Condition 2 was `F ≪ F`** — a fossil of the pre-v0.9 comparator, now
restated as allocative slack and flagged as already marginal. **Experiment 3 now
specifies its referee**: arms are scored on recall against a nested sentinel
panel, with a contamination firewall and separately budgeted sentinel renders —
without which (A) could be "confirmed" by a sampling artifact §0.2 already
describes. **Estimand tiers and the positivity failure ported into §13.5**, which
the v0.9 changelog wrongly claimed already contained them. New **§12.1 legal
basis** — copyright and GDPR were entirely absent and now gate Phase 2. The
**deterministic capture profile is fingerprintable**, which contradicts the
threat model and undermines skimmer detection; security captures must run
`naturalistic`. **Risk class is a class-4 interpretation** carrying the system's
only hard guarantee, and its accuracy is measured by no experiment. Provenance
and DOM-stage renaming actually propagated this time. Aspirational ✅ marks in the
comparison table gated; the orphaned "consent ledger" removed.

**Changes in v0.9:** Hypothesis (A) restated in fixed-budget form after refutation from definitions; storage split into magnitude/encoded/physical; three-gap coverage taxonomy.

**Changes in v0.8:** Estimand made policy-indexed; semantic renamed canonical; randomized observation design; cost model corrected; competitive claims narrowed.

**Changes in v0.7:** Theorem repaired after dimensional-validity failure; change volume replaced change rate; observability added; observer registry audited.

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

## 0. The claim

> ### Adaptive-preservation hypothesis (not a theorem — nothing here is proved)
>
> **(A) Scheduling — fixed-budget form.** Subject to **identical maximum-gap
> constraints and the same resource-budget vector**, an adaptive observation
> policy detects **greater risk-weighted transition utility** than the best
> nonadaptive policy.
> *Dual:* at a fixed detection-utility target, adaptive requires less render work
> than the best nonadaptive policy reaching that target.
>
> **(B) Encoding.** Change-relative canonical encoding yields **lower total
> physical storage** than strong snapshot baselines — conditional on measured
> transition properties, and counting keyframes, indexes, dictionaries, manifests
> and fragmentation.
>
> **Excluded from both.** Raw-evidence storage, probe traffic and metadata are
> governed by raw-byte novelty and observation count.

Design commitments: (A) §10, (B) §8, provenance discipline §3.

### 0.0 Why (A) was restated — a refutation from definitions

Versions up to v0.8 claimed adaptive scheduling *reduces render work* relative to
the best nonadaptive policy with the same coverage guarantees. **This was false by
construction and required no experiment to refute.**

If the only service constraint is a maximum render gap, then *render each page
exactly when its floor expires* is **render-minimal** — it performs the fewest
renders compatible with the constraint. Any policy that honours the same floors
and additionally reacts to signals performs **at least** as many renders, and in
practice more.

The corrected framing exposes the real mechanism. Floor cost is common to all
compliant policies; the question is how the **surplus budget above the floor
minimum** is allocated:

| Policy | Surplus allocation | Detection |
|---|---|---|
| Floor-only | None; surplus unspent | Limited to floor cadence |
| Nonadaptive + surplus | Uniform or fixed-prior | Better, undirected |
| **Adaptive** | Steered by change-indicating signals | **The claim under test** |

**Adaptivity is a claim about allocative efficiency, not about doing less work.**
It is falsifiable in the obvious way: if cheap signals carry no predictive
information, adaptive allocation performs no better than uniform allocation of
the same surplus.

> **Earlier drafts also over-promised on coverage.** "Hard guarantee" conflates
> three distinct quantities — see §0.7.

### 0.1 Resource accounting

Resources cannot be summed. Each is tracked separately, and a monetary rollup
exists only to identify **which resource binds** — never to re-enter an
asymptotic claim.

| Symbol | Meaning |
|---|---|
| `X_p(t)` | latent page state — **not continuously observable** |
| `Y_{p,v}(t) = C_{v,m,p,t}(X_p(t))` | canonical state under canonicalizer + mask + profile |
| `τ_{p,0}, τ_{p,1}, …` | observation times **chosen by policy `π`** |
| `M_{v,π}(T)` | **canonical-state change magnitude** — encoder-independent (tree edit distance / changed-node count / token distance) |
| `E^{enc}_{v,π}(T)` | **encoded delta bytes** under a specific versioned encoder `enc` |
| `S_phys(T)` | **total physical storage** — encoded deltas *plus* keyframes, indexes, dictionaries, manifests, fragmentation |
| `U(T)` | retained raw-byte novelty after dedup |
| `P, F, A` | probe, floor-render and adaptive-render counts |

**Three storage quantities, deliberately distinct.** Earlier drafts used a single
`V` that silently meant both "how much the page changed" and "how many delta bytes
we wrote," which made the storage claim nearly definitional — of course storage
equals delta bytes plus overhead.

- `M` characterizes **the corpus**: how much canonical state actually moves,
  measured without reference to any encoder. This is the scientifically
  interesting quantity and it is what Phase 0 reports.
- `E^{enc}` characterizes **an encoder** applied to that corpus.
- `S_phys` is **what the disks hold**, and is the only quantity a cost claim may
  use.

Hypothesis (B) is therefore empirical, not tautological: *does `S_phys` under
change-relative encoding beat `S_phys` under strong snapshot baselines,
conditional on measured `M`?* A corpus with large `M` may well answer no.

```
Canonical storage  =  B_c + E^{enc}_{v,π}(T) + h·|E_observed|      bytes
                        + K(T)·s_keyframe + I(T) + D(T) + frag
Raw storage        =  B_r + Θ( U(T) )                              bytes
Metadata storage   =  Θ( P + F + A )                               bytes
Render compute     =  Θ( F + A )                                   CPU-s
Probe compute      =  Θ( P )                                       CPU-s
Inference compute  =  Θ( |observed transitions| )                  GPU-s
Network            =  Θ( (F+A)·s_page + P·s_probe )                bytes
Human review       =  Θ( |escalations| )                           hours
```

The overhead terms are load-bearing, not decoration: `h` per-event framing,
`K` keyframes, `I` indexes and manifests, `D` dictionary and reference
management. **Delta schemes usually die in overhead**, and omitting these terms
was what made the earlier claim look stronger than it was.

### 0.2 The estimand is policy-dependent

The deepest problem in this design, and the one most likely to invalidate naive
measurement.

The archive never observes `X_p(t)`. It observes `Y_{p,v}` at times its own
scheduler chose. Therefore:

| Latent behaviour between two renders | What the archive records |
|---|---|
| `A → B → A` | **no transition** |
| `A → B → C` | **one** transition, not two |
| Many small edits | one large merged delta |

So observed transition count *and* volume depend on when we looked — and since
the scheduler looks more often where it predicts change, **the measurement
process is endogenous to the measured process.**

> There is no "canonical change rate of the corpus" to go and measure. There is
> only `V_{v,π}(T)`. Every reported quantity carries both subscripts;
> any claim to have measured a corpus property without them is false.

**Consequences that propagate through the whole program:**

- Comparisons against monthly/annual cadence are comparisons *between observation
  policies*, not against truth.
- Scheduler evaluation cannot use the scheduler's own observations as ground
  truth (§13.5).
- A daily reference panel is a **daily-observed reference**, not ground truth.
  "Monthly misses X%" means "X% of transitions observed by the daily reference"
  unless persistence is independently estimated.

### 0.3 Naming: canonical, not semantic

Two pages are called equivalent when a deterministic canonicalizer maps them to
the same representation. That is an **operational equivalence relation**, not
semantic equivalence. A canonicalizer may preserve layout changes with no
meaning, suppress a meaningful same-origin script change, miss text rendered to
canvas or state exposed only after interaction, and will produce different
outputs after a mask update.

**The machine quantity is therefore renamed throughout: *canonical transition*,
never "semantic change."** The human-anchored notion keeps the name *meaningful
change* (§1.4). This costs nothing and removes an avoidable fight over a term the
system does not need.

The equivalence relation is also not merely `C_v`: it depends on the learned
site mask `m`, the capture profile `p`, and time. Write it `C_{v,m,p,t}` and
version all four as part of canonicalizer state (§7, §13).

### 0.4 Conditions and falsification

| # | Condition | Fails if |
|---|---|---|
| **1 — Sparsity** | `V_{v,π}(T) + overhead ≪` compressed full canonical captures | Sites change more voluminously than expected, or per-delta overhead dominates at small deltas |
| **2 — Allocative slack** | Floor cost `≪` total budget, leaving material surplus for signal-steered allocation | Floors consume the budget. **Note this was previously stated as `F ≪` the equivalent-guarantee nonadaptive render count — which is `F ≪ F`, since floor-expiry rendering *is* that policy (§0.0). A fossil of the pre-v0.9 comparator.** Appendix F's illustrative split (floors ~154k of ~200k renders) makes this condition **already marginal** |
| **3 — Signal value** | Cheap signals carry predictive information at usable recall `ρ`, and transitions persist long enough to intersect an observation | Changes are probe-invisible or transient (§0.5) |

Appendix F shows floors dominating render volume at plausible parameters, so
**condition 2 is the tightest**, and because raw retention follows render count,
floors govern both the compute and the raw-storage budget.

### 0.5 The observability limit

A page can change canonically without altering any cheap signal, and a change can
appear and revert entirely between renders. **No scheduler recovers an unobserved
past event** — this is a property of discrete sampling, not an implementation
gap.

The guarantee is **expected detection bounded by the maximum observation gap**,
never complete detection. Changes shorter-lived than that gap may never be
observed, and the archive cannot know they occurred. Measuring `ρ` per change
class and the persistence distribution is workstream 2 of Phase 0.

### 0.6 The raw-retention tension

Raw retention is what keeps `V_{v,π}` re-measurable under a future `C_{v′}` — and
it is exactly what breaks any change-bounded storage claim. Retaining raw at
every render gives exact re-derivability but scales raw storage with render
count; retaining only on canonical change bounds growth but silently loses
re-measurability for periods a future canonicalizer would have seen differently.

**Decision: retain raw at every render**, control it through render *count*
(floor policy), and state plainly that raw storage is outside claim (B).

### 0.7 Coverage: three gaps, only one of them guaranteed

The design repeatedly called the maximum render interval a *hard guarantee* while
elsewhere admitting blocks, timeouts, resource exhaustion and recorded coverage
violations. Both cannot be true. Three quantities must be kept distinct:

| Gap | Determined by | Guaranteed? |
|---|---|---|
| **Scheduled-attempt gap** | Policy alone | **Yes** — the only hard bound the system can offer |
| **Successful-observation gap** | Capture success, target accessibility, blocks, timeouts, budget | No — bounded only under stated assumptions, and violations are recorded facts |
| **Detection delay** | The above, plus transition persistence and probe visibility (§0.5) | No — **unbounded** for transient or probe-invisible transitions |

A persistent, visible transition has bounded detection delay *conditional on
successful capture*. A transient one has no bound at all. Public claims use the
scheduled-attempt gap and state the conditionality; the other two are reported as
measured distributions.

## 1. Problem Statement

### 1.1 The state of the art

| System | What it is | What it cannot do |
|---|---|---|
| **Internet Archive / Wayback** | WARC files + a 20 TB sorted CDX index of `(url, date, pointer)`; cadence allocated by popularity, crawl lists, partner crawls and user submissions | Answer anything that isn't "what was at this URL?" **Per-page observation gaps are neither bounded nor stated** — prominent sites may be captured many times daily while long-tail pages sit months or years apart, and no one can say what the maximum gap for a given URL was. Dedup is exact-byte `revisit` records only; the IIPC documented inadequacies here. **Precisely:** WARC 1.1 *does* permit identical-payload `revisit` records referencing captures at different target URIs, so the standard can represent spatial dedup — it is **common indexes, playback tooling and operational practice** that do not support it. Integrity rests on institutional reputation, not proof. |
| **Common Crawl** | Periodic broad crawl, published for reuse | No JS rendering, truncated fetches, no per-page temporal continuity — each crawl is an unrelated sample. Now also in a legitimacy crisis (June 2026 cease-and-desist; documented misrepresentation of paywall and removal handling). |
| **HTTP Archive** | Monthly crawl of 15M+ sites → BigQuery; **does include response bodies and execution traces** | Not designed or operated as a *provenance-complete, preservation-grade replay archive* with per-page continuity and bounded capture gaps. Top-sites sample, fixed cadence, warehouse-dependent analysis. (Earlier drafts said "no replayable content" — that was wrong.) |
| **National legal deposit** (Kansalliskirjasto) | 300+ TB; annual `.fi` harvest covering ~600,000 websites | ~**Annual** resolution; access restricted to legal-deposit workstations. *That storage cost is the binding reason for annual cadence is our hypothesis to investigate — legal, staffing and access constraints are equally plausible and the published sources do not settle it.* |

### 1.2 The field's own diagnosis (IIPC WAC 2026)

Anti-bot infrastructure now blocks *archival* crawlers as collateral damage of
commercial scraping. The open-source stack runs on tiny teams and fragile
funding. Researchers want pipelines that **distinguish important from
unimportant changes**. The semantic-change community states its bottleneck
outright: no gold-standard datasets at **fine temporal resolution**.

### 1.3 Synthesis

> The Internet Archive preserves at enormous scale with genuinely adaptive
> cadence, but allocates by popularity and states no per-page bound. HTTP Archive
> measures richly but is not operated as a preservation-grade replay archive.
> National deposit archives cover a domain completely, but on one coarse cycle
> applied uniformly to dormant and active pages alike.
>
> **No existing archive can state, for a given page, how long it might have been
> since it last looked.**
>
> **What appears unaddressed** is the combination: per-page continuity with
> bounded, auditable observation gaps, over a registry-defined cohort, with
> canonical transitions and raw novelty measured on the same capture stream.

Note the deliberately weaker verb. Large-scale web-change studies and adaptive
crawl-policy studies exist; the absolute forms — "nobody", "first", "never
measured" — are unnecessary and vulnerable, and have been removed throughout.

## 1.4 Definitions

Precise enough to evaluate against, because two of these terms carry the whole
thesis.

| Term | Definition |
|---|---|
| **Capture event** | One scheduled visit to one URL by one observer set, at one instant. The atomic unit of *work*. |
| **Observation** | A single metadata envelope (§3.1) emitted by one observer during a capture event. The atomic unit of *record*. |
| **Archival object** | A `(subject, time)` pair, reconstructible from baseline + delta chain + the observations valid at that time. |
| **Change event** | A `derived` record produced by comparing two consecutive canonical forms of the same subject. |
| **Canonical transition** | A change between **equivalence classes under `C_{v,m,p,t}`** — canonicalizer, site mask, capture profile, time. An *operational* relation, deliberately **not** called semantic (§0.3). |
| **Observed transition count / volume** | `n_{v,π}(T)`, `V_{v,π}(T)` — always indexed by **both** canonicalizer and observation policy `π`. Not corpus properties (§0.2). |
| **Temporal resolution** | Never a single number. Always the tuple in §1.6. |
| **Meaningful change** | A canonical transition that a human annotator, following the appraisal rubric (§13.4), labels significant. **Definitionally human-anchored.** |

### The circularity this avoids

The study's central quantity is **observed canonical transition volume**,
produced by deterministic versioned code and therefore measurable without any
model — though never without a policy index (§0.2). Appraisal targets
**meaningful change**, a strictly narrower human-labelled construct for which the
model is an *estimator* evaluated against annotator ground truth (§13.4).

> Keeping these separate matters: were the claim stated over *meaningful* change,
> its central quantity would be defined by a component under test and the
> economic argument would be unfalsifiable. It is not — storage and scheduling
> results rest on a quantity no model touches.

### The residual dependency, stated plainly

`M_{v,π}` is model-independent but **not** canonicalizer-independent: an aggressive
canonicalizer suppresses more variation and reports a lower change rate. So the
theorem is properly read as *"holds under `C_v`"*, and two consequences follow:

- **Every reported change rate carries its canonicalizer version.** Comparing
  `M` across canonicalizer versions is invalid without re-derivation.
- **The raw tier is what makes `Λ` re-computable for a future `C_v′`** (§8).
  This is the strongest practical argument for never discarding raw bytes: it
  keeps the study's central quantity re-measurable rather than frozen at
  whatever the 2026 canonicalizer happened to suppress.

An adversarial reading — "tune the canonicalizer until the numbers look good" —
is answered by publishing `C_v` alongside results and reporting sensitivity of
`M_{v,π}` to canonicalizer aggressiveness as part of experiment 2.

## 1.5 What is novel, and what is integration

Reviewers will make this distinction whether or not the document does, so it is
made here. Claiming novelty for engineering choices would undermine the claims
that are genuinely new.

| Tier | Contribution | Prior art to position against |
|---|---|---|
| **The study** | Measuring canonical **transition volume and persistence** for a registry-defined national business-web cohort; raw novelty and canonical deltas on the **same capture stream** | Large-scale web-change studies exist, but measure page-change frequency or byte checksums, not canonicalized transition volume |
| **Novel objective** | Adaptive observation combined with **explicit maximum-gap constraints**, and coverage violations recorded as archival facts | Adaptive refresh scheduling is established (change-rate policies, noisy-signal refresh); age-of-information and minimum-service bandits are adjacent |
| **Useful operationalization** | The recording rule and four provenance classes | Archival appraisal theory; sold as a clear operationalization, **not** a new principle |
| **Application + evaluation** | Cross-object resemblance encoding across sites; transparency logs for archives | Resemblance-based delta encoding has been evaluated on web collections; Xyleme did change-centric web/XML version storage; WACZ supports digests and optional signing, and ARCHANGEL addressed archival fixity |
| **Integration, not contribution** | Parquet · DuckDB · FastCDC · Merkle trees · Playwright · rrweb · Wappalyzer · Lighthouse · SimHash | — |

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
  "provenance_class":  "received_evidence",
  "retention_policy":  "immutable",
  "derivation_status": "source",
  "reproducibility_requirements": [],
  "value":      { "issuer": "…", "sans": ["acme.fi"], "not_after": "…" },
  "confidence": 0.99,

  "valid_time":  "2026-07-26T04:12:33Z",
  "asserted_at": "2026-07-26T04:12:33Z",

  "observer":  { "name": "tls-probe", "version": "0.4.1" },
  "inputs":    [],

  "capture_id": "cap_01J…",
  "policy":     { "version": "sched-0.4", "action": "render",
                  "reason": "floor_expiry", "selection_probability": 1.0 },
                  // deterministic actions carry 0/1 — positivity fails, so these
                  // observations are excluded from design-based estimation (§13.5)
  "vantage":    { "egress": "fi-hel-1", "capture_profile": "deterministic" },
  "environment":{ "browser": "chromium/141.0.7390.54", "os": "linux",
                  "fonts": "bundled-v3", "locale": "fi-FI", "tz": "Europe/Helsinki" },
  "completion": "ok", "error": null,
  "manifest_ref": "sha256:…",
  "access_class": "restricted", "retention_class": "evidence",
  "integrity":  { "content_hash": "sha256:…" }
}
```

Every fact carries the same envelope, which is what lets the rest of the system
stay simple:

- **Provenance, as four orthogonal fields** rather than one overloaded enum
  (§3.2). `provenance_class` says *what kind of thing this is*;
  `retention_policy` says *how long we keep it*; `derivation_status` says
  *whether we computed it*; `reproducibility_requirements` names the code,
  oracle, runtime or environment needed to reproduce it. Collapsing preservation
  status, epistemic status and derivation status into a single value was what
  forced the earlier awkward `recorded-class content` hybrid.
- **`confidence`** — **optional and calibrated, with method-specific semantics.**
  Exact protocol facts (a TLS version, a response header) carry none; an
  arbitrary `0.99` on them is worse than no field. Heuristic classifications
  carry a calibrated score, and `unknown` is its own state, distinct from
  "absent" and emphatically not "safe."
- **Bitemporality** — `valid_time` (when true of the world) and `asserted_at`
  (when the archive learned it). Standard bitemporal modelling, so existing
  query semantics apply.
- **`observer`** — name and version. Non-negotiable: every instrument here is
  versioned software whose behaviour drifts (§3.4).
- **`integrity`** — the observation carries **its own canonical hash only**. A
  cycle root cannot be known when an observer emits a record; a separate **log
  receipt** later binds the hash to a tree size, signed root, inclusion proof and
  witness (§9).
- **Capture context** — `capture_id`, policy version, **the action taken and why**,
  **selection probability** (required for design-based estimation, §13.5),
  vantage and capture profile, full environment, completion and error state,
  manifest reference, access class. Without the action reason and propensity, the
  archive cannot later reconstruct why it looked when it did.

### 3.2 The recording rule, and the four provenance classes

The operating rule that decides archive scope, and settles future
"should we capture X?" arguments before they become scope creep:

> **If it cannot be re-derived later, record it.**

Best understood as a clear **operationalization** of existing archival practice
rather than a new principle — its value is that it forces explicit decisions.

A two-class split (`recorded` / `derived`) strained at the edges: screenshots
and hydrated DOM are neither capture-time metadata nor freely recomputable.
**Four classes make the preservation dependency explicit:**

| Class | Examples | Preservation consequence |
|---|---|---|
| **1 · Received source evidence** | HTTP bodies and headers, DNS answers, TLS chains, redirect chains, origins actually contacted | Capture-time only. **Preserve.** |
| **2 · Environment-bound representations** | Screenshots, hydrated DOM, Playwright traces, runtime timings and network waterfalls | Reproducible only with the producing environment — browser build, fonts, dependency availability, timing — which we do not preserve. **Therefore evidence, not a view.** |
| **3 · Deterministic derivatives** | Text extraction, canonical forms, hashes, sketches | Recomputable **given preserved code and inputs**. Regenerable. |
| **4 · Interpretations** | Fingerprints, CVE matches, model labels, appraisal | Oracle- and model-dependent. Regenerable, **never evidence**. |

The line that matters runs between 2 and 3: **re-derivability requires
preserving the deriving environment, not merely the inputs.** Classes 1–2 are
preserved immutably; 3–4 are disposable and improve as instruments improve.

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

Capture at defined stages — `response_bytes`, `parsed_dom`, `executed_dom`,
`consented_dom`, `interacted_dom` — rather than one arbitrary moment. Each diffs independently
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

### 7.2 Two channels, not one

Normalizing churn away is right for *analysis* and wrong for *evidence*.
Nondeterminism is itself a signal, and a volatile region is exactly where an
attacker would prefer to operate. Canonicalization therefore produces two
outputs from the same capture:

| Channel | Purpose | Content |
|---|---|---|
| **Stable-analysis** | Legible diffs, transition detection, appraisal | Known churn normalized to typed placeholders |
| **Evidence / security** | Forensics, injection detection, integrity | **All** raw differences, script origins, resource hashes, and volatile-region activity retained |

Transition counting uses the analysis channel; security triage reads the evidence
channel. Collapsing them — the earlier design's mistake — would have made the
archive blind precisely where it most needs sight.

### 7.2.1 Self-calibrating churn masks

Rather than maintaining global cleanup heuristics: render twice in the same
session, diff the two renders, and treat differences as intra-render churn —
**for the analysis channel only.**

The mask is versioned state, not a fixed rule. The operative equivalence relation
is therefore `C_{v,m,p,t}` — canonicalizer, mask, capture profile, time — and all
four are recorded per delta (§0.3, §13).

**Adversarial caveat:** mutations inside a masked region are invisible to the
analysis channel. They remain visible in the evidence channel, and masked regions
are randomly re-baselined.

### 7.2.2 Capture profiles change what is observed

Blocking ad networks, freezing the clock and pinning locale do not merely reduce
noise — **they change the page being observed.** A site may behave differently
without advertising scripts, and the archive would be recording that different
behaviour as if it were the page.

Named profiles, recorded in provenance:

| Profile | Use |
|---|---|
| **`deterministic`** | Blocked ad networks, frozen clock, seeded randomness, pinned viewport/locale/fonts — for stable diffing |
| **`naturalistic`** | Nothing blocked or frozen — what an ordinary visitor would receive |

The sentinel panel (§13.5) runs a `naturalistic` fraction, so the archive can
measure how much its own capture profile distorts what it records.

> **The deterministic profile is a beacon, and this undercuts the security
> story.** A frozen clock is detectable in three lines of JavaScript
> (`Date.now()` twice); seeded `Math.random` likewise; pinned fonts and blocked
> ad origins are equally visible. So our most distinctive capture choice makes
> our renders **trivially fingerprintable** — which means a skimmer operator can
> serve the clean page to any frozen-clock visitor and defeat detection entirely.
>
> This is not a residual risk; it is a direct contradiction of threat H1's claim
> that a realistic browser fingerprint defeats detection evasion. **Security-motivated
> captures must run `naturalistic`**, accepting noisier diffs, and the
> deterministic profile is for stable longitudinal analysis only. Measuring the
> detectability gap between profiles belongs in Phase 0.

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

**Construction — and what it commits to.** Earlier drafts made *every stored
object* a leaf, including Parquet row groups and graph projections. **That was
an architectural error.** Those are rebuildable physical projections: routine
recompaction or a rebuilt read model produces different bytes for an unchanged
logical archive, so normal maintenance would register as historical alteration.

This is the CQRS structure of §5 applied to integrity — **commit to the event
log, never to its projections:**

| Committed as log leaves | Covered by operational manifests only |
|---|---|
| Capture events | Parquet files and row groups |
| Received-evidence hashes | Graph read models, indexes |
| Immutable logical metadata events | HNSW structures, caches |
| Versioned derivation manifests | Compaction and rebuild artifacts |
| Deletion and correction events | — |

**What a leaf commits to differs by evidence type.** For received payloads it is
the exact bytes. For artifacts we generate — screenshots above all — it must be
the **canonical decoded form** (the pixel buffer), never our chosen container, or
the archive is locked into its first encoding forever and any storage migration
invalidates historical proofs (Appendix B.3).

Each cycle publishes a **Merkle root** where it is widely witnessed (RFC 3161
timestamping, partner cross-signing, or a public log; no blockchain).
**Inclusion proofs** verify a specific capture existed at a specific time;
**consistency proofs** verify the log is append-only.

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

**A Merkle root alone is not a protocol.** It does not prevent split views or
equivocation. The following are core requirements, not refinements:

canonical leaf serialization · signed tree heads · tree size and consistency
proofs · **independent witnesses or gossip** · key rotation · fork detection ·
documented recovery rules · privacy analysis for membership proofs (an inclusion
proof reveals that a given capture exists).

**Integrity must start in Phase 0.** Commitments cannot be added retroactively to
captures already taken, so internal append-only commitment begins during the
sentinel study even though public witnessing and proof APIs come later.

**Design notes.** The log commits to hashes, not content, so publishing roots
leaks nothing and integrity stays publicly verifiable at every access tier (§12).
Append-only integrity and the right to erasure are in genuine tension — resolve by
logging commitments and treating erasure as a recorded, provable event. **Needs
legal review before Phase 4.**

> Cryptographic integrity for archives is **not** untouched ground — WACZ supports
> package digests and an optional signing extension, and projects such as
> ARCHANGEL have addressed cryptographic trust in preserved material. What is
> proposed here is a *routine, per-cycle, witnessed* log covering every tier,
> integrated with policy and coverage records — an operational integration rather
> than a new cryptographic idea.

## 10. Scheduling

The scheduler allocates capture budget and is the system's central novel
mechanism. It is also the single point where a prediction error becomes a
permanent hole in the record — there is no going back to re-observe a moment
that was not captured.

Existing crawlers schedule by fixed interval, popularity, or PageRank. This is a
different problem, and stating it formally is what makes it a research
contribution rather than a heuristic.

### 10.0 The Adaptive Observation Policy

A constrained sequential decision problem — **maximize risk-weighted expected
detected transition volume under a resource-budget vector, subject to hard
scheduling-coverage constraints.** (Earlier drafts called the objective
"information gain"; see below for why that was wrong.)

| Element | Definition |
|---|---|
| **State** `s_p(t)` | Per page: time since last render, change-event history, mask volatility, risk class, last sketch, sector/template priors, latest cheap signals |
| **Action** `a ∈ A` | **Sequential, not a flat set.** `{skip}`, `{probe}`, `{probe → render}`, `{render}`, `{render + behavioral}` — probe output updates the belief *before* the render decision, so this is a two-stage observation problem |
| **Cost** `c(a)` | CPU, GPU, bandwidth (Appendix F); `c(probe) ≪ c(render) ≪ c(behavioral)` |
| **Objective** `R(a, s)` | **Risk-weighted expected detected transition volume** — see below. Deliberately *not* called information gain |
| **Budget** | **A vector.** `Σ_p c_j(a_p) ≤ B_{j,t}` for each resource `j` ∈ {CPU, GPU, bandwidth, storage, human-hours}. Scalarizing requires shadow prices, and those change as bottlenecks change |
| **Coverage constraint** | `∀p : t − t_attempt(p) ≤ F(risk_class(p))` — a **hard constraint on scheduling**, not a penalty term. Bounds attempts, not successful observations (§0.7, §10.2) |

```
maximize   Σ_p  R(a_p, s_p)
subject to Σ_p  c_j(a_p) ≤ B_{j,t}   ∀ resources j       (budget vector)
           t − t_render(p) ≤ F(risk_class(p))  ∀p        (coverage)
```

**The objective is not information gain, and calling it that was wrong.**
`P(change) × E[‖delta‖]` is *expected detected transition volume* — a byte
quantity, not an entropy reduction. The distinction is not pedantic: a rare
security-relevant change has tiny expected byte volume and enormous utility, so
a pure volume objective actively misranks the cases the archive most needs.

The objective is therefore **risk-weighted expected detected transition
volume**, with an explicit utility weight per risk class:

| Action | Contribution to `R` |
|---|---|
| `render` | `w(risk_class) · P(transition since last render) · E[‖Δ‖ ∣ transition]` — fully resolves the hidden state for that page |
| `probe` | Expected value of the *information* it supplies to the subsequent render decision. **Non-zero when it finds nothing** — a negative probe is evidence of stability |
| `behavioral` | Low firing probability, high `w` for high-risk classes: the only action that observes interaction-triggered payloads at all |
| `skip` | Zero |

Alternatives considered and rejected for now: pure entropy reduction (requires a
calibrated posterior we do not have), and expected downstream decision value
(requires modelling consumers). **Whichever is chosen must be stated, because
they rank pages differently** — this is a research question in its own right,
not an implementation detail.

**Partial observability.** The true state — whether and how a page changed since
the last observation — is *hidden until an action reveals it*. This is formally a
partially observable control problem, not a deterministic allocation. We do not
solve the POMDP, and naming the assumption is more honest than implying the
belief state is known.

**Budget feasibility over a horizon.** Counting only pages *already* at their
floor is insufficient — the schedule must also admit pages whose deadlines expire
before the next scheduling opportunity, plus action durations, retry capacity and
carried budget debt. This is deadline-constrained scheduling with uncertain
rewards, not a per-cycle independent assignment:

```
feasibility over horizon H, per resource j:
  Σ_p c_j(render) · 1[ deadline(p) ≤ t + H ]  +  retry_reserve_j  ≤  Σ_{t..t+H} B_{j,t}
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
adaptive observation of a web cohort where the objective is risk-weighted detected transition volume
and the constraint is archival coverage. Whether the formulation is novel *as a
scheduling problem* awaits a proper literature review — and if it is not, the
right move is to import the existing solution rather than reinvent it.

**We do not solve this optimally.** §10.1 is a greedy heuristic that respects the
constraints; whether a principled policy beats it materially is experiment 3.

### 10.1 The implemented heuristic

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

`predicted_change` is a cheap proxy for `R(a,s)`, not a calibrated posterior;
treating it as one would be false precision.

Properties: **adaptive temporal grain** (fine where history is being made),
**polite by construction** (expensive fetches only where change is real), and
**self-improving** (each cycle refines the model).

### 10.2 The persistent-quiet-compromise failure — why floors are a hard *scheduling* constraint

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

1. **Risk floor.** Every page has a bounded maximum interval between scheduled
   render *attempts*, independent of prediction, set by risk class. **This bounds
   the scheduled-attempt gap only** — a blocked, failed or budget-starved attempt
   still leaves an observation hole, recorded as a coverage violation (§0.7). Payment pages, login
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

**Two unresolved problems with risk class, and they are serious because the
system's only hard guarantee is routed through it.**

1. **Risk class is a class-4 interpretation** (§3.2) — a model or heuristic
   judgement, which the taxonomy says is "never evidence." Yet floors depend on
   it. A misclassified payment page receives a loose floor, and the §10.2
   adversary wins by attacking *the classifier* rather than the scheduler.
   **Risk-class assignment accuracy is therefore a first-order metric and is
   currently measured by no experiment** — it belongs in §13.1.
2. **Bootstrapping is circular**: risk class derives from observations that only
   exist if we looked, so the initial pass must be uniform.

**And robots.txt can make the guarantee vacuous.** A site that disallows
crawling can never satisfy any floor — the scheduled-attempt gap is meaningless
where attempts are forbidden. What fraction of the cohort disallows archival
crawlers (a rising figure since 2025) is a cohort-shaping question that Phase 0
workstream 1 must measure, not an operational footnote.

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
| Escalate suspicious changes for human review and tighter scheduling (§10.2) | Confirm a compromise, or close one out |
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

### 12.1 Legal basis — currently absent, and it gates Phase 2

**Neither document has said the word "copyright" until now, and that is a
material omission.** The national library harvests under legal-deposit statute.
This operator has no such standing, and the program proposes to copy, retain
indefinitely, and — via the published dataset — **redistribute** content from
155,000 companies' copyrighted websites.

| Question | Status |
|---|---|
| **Copyright basis for retention** | Unresolved. EU TDM exceptions plausibly cover *analysis*; they do not clearly cover redistributing the works themselves. Article 4 opt-outs (increasingly machine-readable) would also carve the cohort non-randomly, which is a *sampling* problem as well as a legal one |
| **Copyright basis for the published dataset** | Unresolved, and this threatens **Paper 2 — the program's most defensible output**. Derived measurements (transition magnitudes, labels, posture facts) are on far safer ground than content, DOM or screenshots |
| **GDPR lawful basis** | Unresolved. SMB sites carry personal data (names, photos, contact details), and the system builds longitudinal per-company profiles including security posture and inferred distress. Legitimate interest is arguable but must be assessed and documented, not assumed |
| **Reputational harm beyond vulnerabilities** | §12 restricts *vulnerability* records to aggregates, but the distress-prediction spin-off attaches damaging inferences to identifiable companies with no equivalent restriction |

**Consequence for sequencing.** Legal review was scheduled for Phase 4 — *after*
Phases 0–3 have already collected the data in question. That ordering is wrong.
**Copyright and GDPR assessment moves into Phase 0 workstream 5, and gates Phase
2 (cohort-scale collection).** Phase 0's own sentinel study is small enough to
proceed under research-exception arguments while the assessment runs, but
cohort-scale retention should not begin without it.

A plausible mitigation, if content redistribution proves untenable: **publish
derived measurements and labels rather than content**, with content access
mediated through a legal-deposit partner. That materially changes Paper 2's
shape and should be decided early rather than discovered late.

## 13. Evaluation

### 13.1 Headline metrics

| Metric | Why |
|---|---|
| **Bytes per observation** | Direct test of the thesis |
| **Detected utility at fixed budget** | Risk-weighted detected transition utility per resource vector, vs. the §13.6 comparators — **the headline, and the direct test of (A)** |
| **Redundancy attribution** | Savings from temporal vs. spatial vs. columnar, separately and combined — tests whether the axes are independent or double-counted |
| **Fetch-to-transition ratio** | Bytes fetched ÷ encoded transition bytes retained, reported per resource — scheduler efficiency and the politeness metric |
| **Change recall vs. cadence** | Fraction of *sentinel-observed canonical transitions* that monthly/annual regimes fail to detect. **Stated relative to the daily reference, never as absolute misses** (§13.5) |
| **Appraisal precision/recall** | Machine vs. human archivist labels; skimmer subset reported separately |
| **Replay fidelity** | Reconstructed vs. stored raw; and vs. Wayback replay of the same URL/date |
| **Proof overhead** | Log growth, proof size, verification latency |
| **Join accuracy** | `company -owns-> domain` — gates every business-facing claim |

### 13.2 Architectural comparison

**Compare designs to designs.** Earlier versions of this table set our 155k-site
validation cohort against Wayback's ~10¹² captures, which is a category error:
scale is a property of a *deployment*, not of an *architecture*. Wayback's design
run on 155k sites would produce 155k sites' worth of captures; the interesting
questions are what each architecture can **express**, and how each **scales** —
and the second cuts against us.

#### What each architecture can express

Deployment-independent. A ❌ here means the design has no way to represent the
property, not that a particular operator has not got round to it.

| Capability | Wayback (WARC + CDX) | Common Crawl (batch corpus) | HTTP Archive (batch + warehouse) | Legal deposit (uniform sweep) | **Seismograph** |
|---|---|---|---|---|---|
| Replay a URL at a time | ✅ | ◐ | ◐ | ✅ | ✅ |
| Capture allocated by **popularity/seeding** | ✅ | — | — | — | ✅ (as a prior) |
| Capture allocated by **observed change** | ❌ | ❌ | ❌ | ❌ | ✅ |
| **Stated per-page observation bound** | ❌ no representation for it | ❌ | ❌ fixed cadence ≠ per-page guarantee | ◐ implicit, uniform | ✅ per risk class |
| Record **why** a capture happened (policy, propensity) | ❌ | ❌ | ❌ | ❌ | ✅ |
| Record a **coverage failure** as a first-class fact | ❌ | ❌ | ❌ | ❌ | ✅ |
| Query by entity/relationship, not URL | ❌ | ❌ | ✅ SQL | ❌ | ✅ graph |
| Model **disappearance** | ❌ | ❌ | ❌ | ❌ | ✅ ghosts |
| Bitemporal facts (knew vs. was true) | ❌ | ❌ | ❌ | ❌ | ✅ |
| Change-relative storage | ◐ revisit records only | ❌ | n/a | ◐ revisit records | ✅ delta chains |
| Cross-object (spatial) dedup | ◐ expressible in WARC 1.1, unsupported in practice | ❌ | n/a | ◐ same | ⚠ gated |
| Routine tamper-evidence | ❌ | ❌ | ❌ | ❌ | ⚠ Phase 0 internal / Phase 4 witnessed |
| External entity join (registry) | ❌ | ❌ | ❌ | ❌ | ✅ |
| Operate fully offline | ❌ | ❌ | ❌ | ✅ | ✅ |

#### 13.2.1 Scaling profile — where our design is the weaker one

The capability table flatters us, so state the counterweight plainly.

| Design | Per-page state carried | Scaling consequence |
|---|---|---|
| **Wayback** | Essentially none. A capture is a WARC record; the index is a sorted `(url, date, pointer)` tuple | **Scales to ~10¹² captures.** The architecture is cheap per page precisely *because* it declines to model per-page policy, guarantees or relationships |
| **Common Crawl** | None | Scales to web-scale batch |
| **HTTP Archive** | None between cycles | Scales to 15M+ sites; buys that by having no continuity |
| **Seismograph** | Scheduler state, churn mask, risk class, propensity history, graph edges, selective embeddings — **all per page** | **Unknown above ~10⁷ pages, and probably breaks first at the graph and vector layers** (Appendix B.4). The per-page guarantees and queryability *are* the per-page state; they are the same fact seen from two sides |

> **The honest architectural trade: we buy per-page guarantees, provenance and
> queryability by carrying per-page state, and that state is exactly what caps
> our scale.** A design that can state a bound for every page must track every
> page. Wayback's design cannot state such a bound — and that is why it can hold
> a trillion captures.
>
> **This is not a defect to be engineered away; it is the shape of the trade.**
> Whether the architecture reaches a national domain (~10⁷–10⁸ pages) is an open
> engineering question. Whether it reaches global scale is, on present evidence,
> *no* — and any framing that implies otherwise is overclaiming.

#### 13.2.2 Deployment status

Kept separate from capability on purpose, because conflating them is how the
earlier table went wrong.

| | Status |
|---|---|
| Wayback, Common Crawl, HTTP Archive, Finnish Web Archive | **Production systems**, years of operating history, at scales this design has not attempted |
| Seismograph | **Specification. Nothing built.** The Finnish cohort is the validation instrument — the population where the method's parameters can be measured — not the product and not a scale claim |

#### 13.2.3 Honest positioning

**At the architectural level**, the design expresses things no incumbent
architecture can: capture allocated by observed change, a stated per-page
observation bound, the reason and propensity behind each capture, coverage
failure as a recorded fact, and entity-level query. Those are representational
capabilities, not operational advantages, and they hold independently of how
much anyone deploys.

**At the scaling level**, we are the weaker design, and for a reason intrinsic to
what we chose to represent.

**At the deployment level**, we have nothing and they have decades.

The defensible claim is therefore about *kind*, never about *amount*: **an
architecture that can state what it might have missed, at a scale that remains to
be established.** Any comparison that reaches for scale — theirs or ours — has
left the argument this work can actually win.

### 13.3 Experiments

Eleven is too many to run at equal depth. They are tiered: **core** experiments
gate the hypotheses and must be run properly; **supporting** experiments validate
individual mechanisms; **opportunistic** ones are cheap and rhetorically
valuable but prove nothing structural. If resources compress, cut upward from
the bottom.

**Core — these gate the hypotheses (1–3):**

1. **Compression frontier** — re-encode N months as snapshots / WARC+revisit /
   CDC / temporal / temporal+spatial / +dictionaries. *The crossover curve is
   Paper 1's headline figure.* Tests hypothesis (B).
2. **Transition magnitude, novelty, and probe recall** — daily capture on a stratified
   sample, subsampled to monthly and annual. Measures, *separately*:
   canonical change volume `V_{v,π}(T)`; raw-byte novelty `U(T)`; the distribution
   of delta magnitudes (not just counts); **probe recall `ρ` per change class**;
   what each coarser cadence misses; and `M_{v,π}`'s sensitivity to canonicalizer
   aggressiveness across a family of `C_v`. *The single most important experiment
   in this document — it decides conditions 1 and 3 and constrains the form of
   the hypotheses themselves.*
3. **Scheduler ablation — the direct test of (A).** Site-level randomization
   across the §13.6 comparator set, at identical resource *vectors* and identical
   maximum-gap constraints.

   **The referee must be external to the arms, or the experiment does not test
   (A).** Detected transition utility is a `V_{v,π}` quantity, and §0.2 forbids
   comparing those across policies — so arms are **not** compared on their own
   observation counts. Instead:

   - A **sentinel panel is nested within every arm**, rendered on a fixed
     high-frequency schedule, defining the reference transition set for those
     pages.
   - Each arm is scored on **recall and timeliness against that common reference**
     — what fraction of sentinel-observed transitions the arm detected, and how
     quickly.
   - **Contamination firewall:** arm schedulers must not observe sentinel
     captures, or the sentinel becomes a free signal and the comparison collapses.
   - **Sentinel renders are budgeted outside the arms' resource vectors**, and
     reported separately.

   Without this, (A) could be "confirmed" by a pure sampling artifact: an arm that
   looks more often records `A→B→C` as two transitions where a slower arm records
   one merged transition (§0.2), inflating its apparent detected volume over an
   identical latent trajectory.

**Supporting — validate mechanisms:**

4. **Redundancy ablation** — each storage axis alone and combined, to attribute
   savings honestly and detect overlap. Decides the §8.1 gate.
5. **Appraisal agreement** — against the annotation protocol in §13.4; ablate
   thinking mode, graph context, template reference.
6. **Replay round-trip** — reconstruct k historical versions from
   reference+variant+deltas, byte-compare against raw, report failure taxonomy.
7. **Integrity cost** — proof sizes, verification latency; adversarial test
   attempting an undetected retroactive edit.

**Opportunistic — cheap, high rhetorical value, structurally unimportant:**

8. **Query battery** — ~30 real analyst questions scored answerable / partial /
   not for each incumbent.
9. **Offline analytics benchmark** — corpus-wide aggregates on DuckDB+Parquet,
    single machine, vs. the warehouse-shaped alternative.
10. **Security case study** — known Finnish incidents: would the pipeline have
    caught them, how early?
11. **Finnish NLP eval** — embedding and appraisal quality vs. English baseline,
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

### 13.5 Observation design — why naive measurement would be biased

**An adaptive scheduler observes volatile pages more often.** Estimating change
rates from its own observations therefore overrepresents volatile pages and
underrepresents quiet or poorly-signalled ones. Every population statistic this
program reports depends on correcting for that, and no amount of care in the
scheduler substitutes for design.

Required, and standing up **before** the adaptive policy is trusted:

1. **Randomized sentinel panel** — a stratified sample rendered on a fixed
   high-frequency schedule **regardless of probes or predictions**. This is the
   reference against which the adaptive policy is scored.
2. **Exploration allocation** — a known random fraction of all pages
   force-rendered independently of the model.
3. **Recorded propensities** — every action stores its selection probability
   (§3.1). Without it, nothing downstream can be reweighted.
4. **Design-based estimation where it is valid — and only there.** IPW corrects
   unequal *selection* when the outcome is observable once selected. It cannot
   reconstruct an event that occurred and reverted between observations, and does
   not handle interval censoring, merged transitions, duration-dependent
   detection, panel discovery/survivorship, or failed captures.

   **Positivity fails for floor renders.** They are deterministic, so their
   selection probability is 0 or 1 and design-based weighting is simply invalid
   for them. Only the randomized exploration fraction and the sentinel panel
   support design-based inference at all.

   Estimands are therefore tiered:

   | Tier | Examples | Method | Status |
   |---|---|---|---|
   | **Design-estimable** | Sentinel-panel outcomes; exploration-fraction quantities | Design-based weighting | Defensible as population estimates |
   | **Model-assisted latent** | Transient-event incidence; true transition count behind merged observations | Interval-censored duration models, canary-calibrated | Model-dependent; report sensitivity, never as fact |
   | **Policy-relative descriptive** | `V_{v,π}(T)` itself | Direct measurement | **Not a corpus property.** Comparable only across identical `π` |
5. **Dense subpanel** — a smaller set observed *more* often than daily, to
   estimate short-duration transitions and the persistence distribution that
   §0.5 requires.
6. **Synthetic and partner canaries** — controlled changes with known onset,
   duration and class, giving direct measurement of detection rather than
   inference.

> **A daily panel is not ground truth; it is a daily-observed reference.** Any
> statement of the form "monthly crawling misses X%" means "X% of transitions
> observed by the daily reference." Claims about transitions nobody observed
> require the independently estimated persistence distribution, and carry its
> uncertainty.

### 13.6 Comparator set

Comparing against "daily full snapshots" is dramatic and unfair — it does not
hold service constant. **The fair comparator is the best nonadaptive policy with
the same risk-class maximum gaps.** The ablation (experiment 3) runs, at
identical resource *vectors* and identical gap guarantees:

| Policy | Role |
|---|---|
| Uniform fixed cadence | Naive baseline |
| Per-risk-class fixed cadence | The honest nonadaptive comparator |
| Floor-only | Isolates what coverage alone costs |
| Classical estimated-change-rate refresh | Established adaptive-crawl prior art |
| Modern noisy-signal refresh policy | Current adaptive state of the art |
| Our heuristic (§10.1) | The proposal |
| Learned policy + floors | The ceiling |

Adaptive refresh scheduling has a substantial literature; a result that beats
only uniform cadence demonstrates nothing.

## 14. Research Program

| # | Venue | Working title | Contribution |
|---|---|---|---|
| **1** | VLDB / JCDL / WebSci | *Adaptive Observation and Change-Relative Storage for Web Archives: Method and First Measurement* | **Hypotheses (A) and (B), the scheduler, and the measurement of `M_{v,π}`. Nothing else.** Storage is enabling infrastructure, reported as evidence for condition (b); appraisal, transparency logs, Finnish NLP, fingerprinting and the product surface are all **out of scope** and belong to Papers 2–4. A reader should finish able to state both hypotheses, their failure conditions, and whether the cohort satisfies them. |
| **2** | NeurIPS D&B | *FIN-WEB-Δ: A Fine-Grained Temporal Web Change Corpus with Appraisal Labels* — released with the **protocol** so other national domains can produce comparable corpora | The gold standard the semantic-change community says it lacks: fine temporal resolution, human-verified labels, multi-modal, a registry-defined national cohort with measured coverage, PRH ground-truth business events. Distributed as Parquet. |
| **3** | SIGIR / TPDL / IIPC | *Machine-Assisted Archival Appraisal* | Can a consumer-GPU local model match human archivists on meaningful-change judgments? Framed in archival science's own vocabulary. **Highest empirical risk** — its result is bounded by annotation quality (§13.4), not by model capability. |
| **4** | IIPC / iPRES / security | *Verifiable Web Archives: Transparency Logs for Tamper-Evident Preservation* | CT-style logs for archival storage: construction, overhead, the erasure tension. Small, self-contained, addresses a gap **every** web archive shares. Lowest-risk paper here — the construction is proven elsewhere, so only the application and its costs are novel. |

**External validity is a deliverable, not a caveat.** Each paper states which
findings are method-level (transferable) and which are Finnish parameters, and
Paper 1 ships the replication requirements: a population frame, a domain
denominator, a legal basis, and one sentinel panel. A method that cannot be
re-run elsewhere is a case study; the difference is whether we publish the
protocol at the same standard as the result.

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
| **Scheduler under-observes quiet compromises** | Floors bound scheduled attempts; persistent risk escalation; randomized re-baselining (§10.2). Residual risk where captures fail repeatedly — tracked as successful-observation gap (§0.7) |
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

**Phase 0 system boundary is frozen.** The scheduler cannot be evaluated until
page identity, capture instruments, canonicalization, the sentinel panel, cost
models and legal clearance all exist — so everything not on that critical path is
**excluded from the gating build**:

| In the Phase 0 system | Deferred until (A) and (B) survive |
|---|---|
| Registry and domain sampling | Spatial reference–variant encoding |
| Deterministic + naturalistic capture profiles | Behavioural (T2) probing |
| `response_bytes` + one canonical representation | Appraisal models and triage |
| Sentinel panel and exploration design | Temporal graph / RAG surface |
| 2–3 scheduler baselines | CVE joins and vulnerability inference |
| Snapshot / CDC / temporal-delta storage comparison | Public transparency witnessing and proof APIs |
| Immutable event manifests | Product surfaces |

Deferring these is not a judgement on their value — it is that each adds
dependencies to a critical path that already spans six areas.

| Phase | Scope | Gate |
|---|---|---|
| **0** | **Estimand-revision phase — five workstreams, not a site count.** (1) *Cohort and coverage audit*: sample from the 309,714-company PRH population; estimate P(findable domain), join accuracy, P(live site), capture availability, pages discoverable, and sector/size bias in each — producing a population-flow diagram and inclusion weights. (2) *Dense sentinel study*: stratified panel observed **independently of predictions**, plus a high-frequency subpanel; measures persistence, `A→B→A` reversions, probe recall by change class, conditional-GET body-return distribution, mask failures, lifecycle-stage marginal value, p50/p95/p99 costs. **Sample size by power analysis after an instrumentation pilot — not 100 sites because it is convenient.** (3) *Randomized policy trial*: site-level randomization across the §13.6 comparator set at constant resource vector and identical gap guarantees. (4) *Storage frontier on one common capture stream*, including keyframe/index/manifest/dictionary overhead, reconstruction latency and corruption blast radius. (5) *Governance and integrity from the start*: legal and ethics review preceding behavioural probing and vulnerability inference; internal append-only commitments running during the sentinel study | **Expect the hypothesis to be reformulated, not merely confirmed.** Deliverables are the population-flow diagram, the persistence and recall distributions, design-estimable quantities on the sentinel panel, plus model-assisted latent estimates with stated sensitivity (§13.5), and measured cost distributions replacing Appendix F |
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
| `response-bytes` | Received HTTP body | class 1 · received evidence | T1 |
| `dom-capture` (`parsed_dom`) | Browser-parsed, pre-script | class 2 · environment-bound (parser-dependent) | T1 |
| `dom-capture` (`executed_dom`) | DOM after script execution | class 2 · environment-bound | T1 |
| `sketch` | SimHash/MinHash | class 3 · deterministic derivative | T1 |
| `screenshot` | Rendered image per stage | class 2 · environment-bound | T1 |
| `fingerprint` | CMS, framework, libraries, CDN, versions (Wappalyzer OSS signatures) | derived | T1 |
| `lighthouse-runtime` | Timing, network waterfall, runtime measurements | class 2 · environment-bound | separate cadence |
| `lighthouse-audit` | Categorical audit outcomes, scores | class 3 · deterministic derivative | separate cadence |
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

### B.1 Raw payload storage — size-tiered

The driver is **the small-files problem, not compression**: ~200k renders/day ×
~50 subresources is on the order of **10M objects/day**, which as individual
files defeats any filesystem or object store. Parquet as a *container* fixes that
regardless of what it does to bytes.

| Payload | Storage |
|---|---|
| Small and text-like (HTML, JSON, CSS, JS; under ~256 KB–1 MB) | **Inline binary column in Parquet**, cycle-batched, compressed with a **Zstd dictionary trained on the corpus** — Finnish SMB HTML is heavily self-similar, so dictionary training should pay disproportionately |
| Large or binary (images, fonts, large bundles) | **Content-addressed store**; Parquet holds only `hash + pointer` |

Two consequences worth having: `url / status / content_type / hash` become
scannable columns without touching payload bytes at all; and **CDC is applied
only at the large end**, since on a 20 KB HTML page chunk overhead eats the
benefit — whole-content hash dedup suffices for small payloads.

### B.2 Screenshot storage — treat the timeline as video, not as images

A page's screenshot history is a sequence of near-identical frames, which is
exactly what inter-frame compression exists for. Encode each page's screenshot
timeline as a **lossless video stream with keyframes plus delta frames**: a page
that changed one headline costs a small delta rather than another ~150 KB image.

- **This is the keyframe/delta model already accepted for DOM** (§8.1), applied
  to a second modality — architecturally consistent rather than a new concept.
- **FFV1 in Matroska is an accepted archival preservation format**, already used
  by film and AV archives. That matters for institutional credibility in a way
  that a bespoke scheme would not.
- **Caveat: test screen-content-coding settings.** Codecs tuned for natural video
  underperform on text and flat UI regions; AV1 and HEVC have screen-content
  tools that must be enabled deliberately.
- Random access to a single frame requires decoding from its keyframe — the same
  tradeoff already accepted for delta chains.

**Complementary lever — tile-hash dedup.** Split each screenshot into tiles, hash
each tile, store unique tiles with the grid as a manifest. This captures
**cross-site** sharing: a small number of shared themes means thousands of sites
carry pixel-identical headers and footers. It is the spatial reference–variant
idea (§8.1) applied to images, and it may pay off *better* there, because visual
boilerplate is more literally identical than markup.

Crucially, **tile hashing is exact**, so unlike perceptual skipping it is
compatible with the evidence tier (F.4.1).

**Floor option.** If neither is built, lossless WebP or JPEG XL instead of PNG
buys roughly 25–35% for a one-line configuration change.

### B.3 Commit to pixels, not to containers

A direct consequence of §9 that governs both of the above:

> **Screenshot integrity commitments must hash the decoded pixel buffer, not the
> encoded file bytes.**

If the Merkle leaf is a PNG's bytes, the archive is locked into PNG forever —
any re-encode, including the video migration above, breaks every historical
proof. Hashing pixels makes storage encoding a free variable that can be migrated
later without touching the integrity record.

**Note this is the opposite rule from HTTP payloads**, where the exact received
bytes *are* the evidence and must be committed as-is. The distinction: a response
body is something the world sent us; a screenshot is an artifact *we produced*,
so the pixels are the evidence and the container is merely our storage choice.

### B.4 Other implementation notes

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

**Elevator (30 seconds).** No web archive today can tell you how long it might
have been since it last looked at a given page. The Internet Archive captures
prominent sites many times a day and long-tail sites years apart — excellent
coverage, but emergent and unbounded. National archives sweep a whole domain on
one coarse annual cycle, treating a dormant brochure page and an active commerce
site identically. Neither allocates capture by *change*, and neither offers a
stated bound. We're building the alternative — continuous cheap monitoring, full
capture steered to where change actually happens, and a guaranteed maximum
interval per page — and proving it on the Finnish business web, 155,000 companies
with a complete registry denominator, because you cannot measure how much a web
changes without a controlled population to measure it in. The method transfers to
any national domain; Finland supplies the first numbers.

**One line.** A seismograph for the web: capture allocated by change rather than
popularity, over a defined population, with an auditable bound on what we might
have missed — which no archive offers today.

**Grant:** Web archives today cannot state how long it may have been since they
last observed a given page. This gives web preservation a seismograph —
continuous monitoring with auditable bounds on what we might have missed, at a
cost we intend to measure rather than assert, with per-observation provenance and
robots compliance recorded for every capture.

**Academic:** A measurement and systems study of how much adaptive observation
and change-relative encoding reduce the cost of preserving a defined web cohort,
while maintaining explicit, auditable bounds on observation gaps.

**Customer:** Continuous monitoring of the Finnish business web with bounded,
auditable observation gaps — and a tamper-evident record of what we committed to,
and when.

**Institution:** The same capture that preserves the page records how it was
served, what it was built from and how well it worked — none of which is
recoverable if you don't record it today — and the archive commits to its own
history in a witnessed, append-only log.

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
> main cost lever. This is the right trade (§10.2), but it must be priced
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

### F.4 Storage per year — with explicit stage counts

The previous revision fixed a ~11× screenshot understatement but left a new
inconsistency: it costed **one** screenshot per render while the architecture
proposes captures at several lifecycle stages. Stage count is now explicit,
because it is the largest controllable line.

| Component | Arithmetic | Estimate |
|---|---|---|
| Bytes **fetched** | 200k × 2 MB × 365 | ~146 TB/yr transferred |
| Raw evidence **retained** | 200k × 600 KB × 365 | ~44 TB/yr before dedup |
| — after chunk dedup *(assumed 10–20×, unmeasured)* | | ~2–4 TB/yr |
| Canonical + deltas | ~5% of retained raw | ~0.1–0.2 TB/yr |
| **Screenshots — 1 stage** | 200k × 150 KB × 365 | **~11 TB/yr** |
| **Screenshots — 3 stages** | ×3 | **~33 TB/yr** |
| — *with temporal video encoding (B.2)* | unmeasured; near-static pages should collapse hard | **potentially the largest single saving available — measure in Phase 0** |
| Metadata — renders | 200k × 5 KB × 365 → columnar | ~15–40 GB/yr |
| Metadata — probes | 1.70 × 10⁹ events/yr, realistic provenance record | **~0.2–1.7 TB/yr**, not 54 GB |

| Configuration | Total | Footprint verdict |
|---|---|---|
| 1 screenshot stage, probe-event suppression | **~14–18 TB/yr** | One rack holds a few years |
| 3 screenshot stages, full probe records | **~37–43 TB/yr** | **Single-rack claim fails** past year one with replication |

**The single-rack framing is therefore conditional, not a property.** It holds
only under an explicitly reduced capture policy — one screenshot stage, probe-event
suppression storing transitions rather than every negative probe. Those are
legitimate choices, but they must be *stated as reductions in what is preserved*,
not assumed silently.

**Assumptions still load-bearing and unmeasured** — quotable as sensitivity
placeholders only:

- **600 KB retained of 2 MB fetched.** Discarding 70% sits awkwardly with the
  rule to preserve received source evidence (§3.2, class 1). Either the retention
  rule or the number is wrong; Phase 0 must resolve which.
- **10–20× dedup ratio** — assumed, never measured.
- **1 KB per probe** — assumes `304` responses. Absent, ignored or changed
  validators return full bodies; must be measured as a *distribution*.
- **35 CPU-s per render** — no allowance for retries, timeouts, browser startup
  variance, pathological sites or peak scheduling.
- **Probe metadata at 32 B/event** was unrealistically small; a complete
  provenance record (§3.1) is far larger, hence the corrected range above.

**Lighthouse needs its own cadence.** It is an additional, stochastic, audited
page load — not a free rider on the original render, and treating it as one
contradicts "one pass, many observers." Decouple it from the render schedule.

### F.4.1 The screenshot contradiction

Screenshots are class-2 evidence (§3.2) — not reproducible without the producing
environment. **Perceptual-hash skipping is therefore incoherent with their
classification**: it makes an irreversible judgement that two visually similar
images are interchangeable, which is exactly the kind of interpretation evidence
must not be subjected to.

**Resolution — split the tiers:**

| Tier | Policy |
|---|---|
| **Evidence** | Exact-image dedup only, with a revisit pointer to the identical prior capture. Byte-identical means byte-identical; nothing perceptual |
| **Derived preview** | Perceptual-hash skipping, downsampling and progressive fidelity live here, where lossy decisions are legitimate |

This raises the storage figure and is the correct trade. If the evidence tier
proves unaffordable, the honest options are *fewer screenshot stages* or *fewer
screenshotted renders* — explicit reductions in what we claim to preserve, not
silent lossy skipping.

### F.4.2 The fair comparator

A single annual full harvest of the same pages is ~2.8 TB, and a hypothetical
daily full-snapshot regime ~1 PB/yr. **Neither is the right comparison**, because
neither holds service constant.

> The defensible comparator is **the best nonadaptive policy offering the same
> risk-class maximum gaps** (§13.6). Against it the advantage is smaller and
> genuinely attributable to adaptivity rather than to reduced service.

**Sanity check:** the Finnish Web Archive holds 300+ TB accumulated over ~20 years
covering ~600,000 websites per annual harvest, without JS rendering or
screenshots. Our corrected ~13–18 TB/yr for a rendered, screenshotted 155k-site
cohort remains in a plausible band — and makes clear that **rendering and
screenshots, not archival depth, are what cost.**

### F.5 Footprint and sensitivities

**~80–100 CPU cores · ~3 GPUs (24 GB class) · ~40–90 TB usable over the first
years with replication · <50 Mbps sustained.** One rack, or a handful of colo
servers.

Most sensitive to, in order: (1) **screenshot policy and stage count**, now the
largest controllable line; (2) **raw retention ratio and dedup effectiveness**,
both currently assumptions; (3) **coverage-floor policy**, which drives render
count and therefore raw storage *and* compute; (4) **Lighthouse cadence**;
(5) **probe-metadata schema**, at 1.7 billion events/yr.

**None of these figures is a result.** They are pre-measurement estimates whose
purpose is to identify which resource binds; Phase 0 workstream 2 replaces them
with measured p50/p95/p99 distributions.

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
| 1 | **Attacker on a compromised site** | Keep the skimmer unobserved | Risk floors (§10.2) defeat the quiet-persistence strategy; vantage diversity and **naturalistic capture profiles** raise the cost of cloaking — but note our `deterministic` profile is trivially fingerprintable (§7.2.2), so security-motivated captures must not use it; T2 behavioural probes catch interaction-triggered payloads; random mask re-baselining defeats hiding inside volatile regions |
| 2 | **Site operator cloaking** | Present a different record to the archive than to users | Vary vantage points and UA; cross-check against independent observers (CT logs, DNS, third-party origins); record vantage in provenance so divergence is at least *attributable* |
| 3 | **Hostile network position** (MITM, compromised CDN) | Feed us different bytes | TLS chain is `recorded` (§3) precisely for this; cross-vantage sampling; CT log cross-check |
| 4 | **Supply chain on our observers** — poisoned fingerprint signatures, compromised CVE oracle, malicious dependency in the capture stack | Corrupt metadata at scale | **The nastiest case: the transparency log does not help, because we would faithfully record poisoned data.** Mitigate by pinning and reviewing observer versions, recording oracle snapshots, reproducible builds, and — critically — the fact that `derived` metadata is regenerable, so a poisoned run can be re-derived clean once detected |
| 5 | **Us** — insider, breach, or legal coercion | Alter the record retroactively | The transparency log (§9); this is the threat it exists for |
| 6 | **Consumer of our output** | Use the archive as a targeting database | Access tiers and aggregate-only publication (§12) |
| 7 | **Crawler traps** — zip bombs, infinite URL spaces, decompression bombs, huge media | Exhaust our resources | Fetch size caps (Common Crawl's truncation exists for exactly this), per-site page and time budgets, URL-space heuristics |
| 8 | **Malicious content executing in our infrastructure** | Pivot from the capture fleet into us | We run untrusted JavaScript ~200k times/day: sandboxed ephemeral containers, no credentials in the capture environment, restricted egress, **every capture worker treated as compromised by default** |
| 9 | **Coercive erasure demand** | Remove inconvenient records | Erasure as a recorded, provable event (§9); jurisdictional planning; legal review before Phase 4 |

**Residual risk we accept:** a sufficiently resourced adversary who cloaks
perfectly to all our vantage points is undetectable by us alone. Cross-archive
comparison — the same page as seen by us, the Wayback Machine and a national
harvest — is the only real defence, and it is an argument for federation rather
than something a single operator can solve.

---

*Related:* `temporal-graph-rag.md` (BraneDB temporal model),
`../papers/04-arxiv-fbtg-dataset.md`, `../papers/08-arxiv-temporal-web-graphs.md`.
