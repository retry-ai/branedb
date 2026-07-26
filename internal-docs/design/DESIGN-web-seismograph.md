# The Web Seismograph

## Design Document v0.3

**Date:** July 2026
**Status:** Draft / Proposal
**Classification:** Internal — architecture + research program
**Pilot corpus:** ~155,000 Finnish limited-company (`Oy`/`Oyj`) websites

**Changes in v0.3:** Restructured around **two primitives — content and
metadata**. The former posture / composition / quality / verdict layers are now
one metadata model with a pluggable **observer** registry; provenance,
bitemporality, confidence and the recording rule are properties of the metadata
envelope rather than separate sections. Specific instruments and techniques
moved to appendices. Main body roughly halved.

---

> **Thesis.** Snapshot archiving costs `O(web size × frequency)`.
> Change-native archiving costs `O(semantic change rate)`.
> The semantic change rate of a national web is small — and nobody has
> measured it, because nobody has built an archive that can.

Today we photograph the web once a year. This design gives it a
**seismograph**: a continuous, appraised, verifiable, queryable record of every
meaningful tremor — at a fraction of the cost, built so the archived can
consent and the archive can answer questions.

---

## Table of Contents

**Part I — Model**
1. [Problem Statement](#1-problem-statement)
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
[E: Design method](#appendix-e--design-method)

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
> Nobody does both, on the same objects, for a complete population —
> and nobody can prove their archive hasn't changed since it was written.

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

This is the whole data model. Posture, composition, quality, security manifests,
risk verdicts, triage labels and change events were separate concepts in earlier
drafts; they are all **metadata**, differing only in which observer produced
them and whether they are recorded or derived (§3.2).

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
  DMARC each month of 2026?"* is a single-column scan across all cycles. An
  ordinary OLTP/OLAP split, not accidental duplication.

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

**Spatial** (different sites, same template): a large fraction of 155k Finnish
SMB sites run a small number of WordPress themes. Cluster by fingerprint and
sketch similarity, derive a **reference skeleton** per cluster, store each site
as a **variant** against it. Borrowed from reference-genome variant calling,
which solved the identical problem of storing millions of near-identical
sequences.

A page is therefore `reference → site variant → temporal delta chain`.

> **Novel contribution.** Temporal delta storage for archives has prior art.
> Cross-site template-relative encoding at national scale does not — and it
> targets exactly the "spatial duplicates" gap the IIPC documents in WARC.
> **Open question:** how much do the two axes overlap? If templates are stable,
> spatial encoding may recover savings temporal encoding already had (§13.3).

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
| Evidentiary use | Compliance timelines and "this site served a skimmer on this date" become defensible, not merely asserted |
| Deletion accountability | Lawful takedowns remain possible but leave a **visible hole**, not an invisible edit |
| Institutional trust | A partner library verifies our archive without auditing our infrastructure |
| Self-defence | We can *prove* we did not fabricate a finding |

**Design notes.** The log commits to hashes, not content, so publishing roots
leaks nothing and integrity stays publicly verifiable at every access tier
(§12). Append-only integrity and the right to erasure are in genuine tension —
resolve by logging commitments and treating erasure as a recorded, provable
event. **Needs legal review before Phase 4.**

> This is the property no incumbent offers, it is cheap relative to everything
> else here, and it converts "our archive says so" into "verify it yourself."

## 10. Scheduling

The scheduler allocates capture budget and is the system's central novel
mechanism.

```
cheap_signal     = T0 probe ∪ external events (CT log, DNS delta)
sketch_delta     = distance(sketch_now, sketch_last)        # near-free
predicted_change = f(change history, mask volatility,
                     sector/template priors, cheap_signal, sketch_delta)

if cheap_signal or predicted_change > θ_render → T1
if risk_profile > θ_behavioral                 → T2
else                                           → probe only
```

Properties: **adaptive temporal grain** (fine where history is being made),
**polite by construction** (expensive fetches only where change is real), and
**self-improving** (each cycle refines the model).

Random re-baselining — a small fraction force-rendered regardless of prediction
— guards against model drift, adversarial exploitation of predicted stability,
and churn-mask blind spots.

## 11. Appraisal

**Everything runs locally.** Cloud dependence would disqualify the system as
preservation infrastructure and break the offline-corpus requirement. Model
stack in [Appendix A](#appendix-a--observer-registry).

### 11.1 The four archival functions

Framing the AI contribution in archival science's own vocabulary — **appraisal**
is *the* loaded term of art in that field, which is why this framing lands:

| Function | Machine assistance |
|---|---|
| **Selection** | The change model decides what to crawl next (§10) |
| **Appraisal** | Judge whether a change is *meaningful* — the exact capability IIPC researchers are asking for |
| **Description** | Summaries, entity graphs, manifests as first-class archival metadata |
| **Access** | RAG over the temporal graph instead of a URL box |

Appraisal also drives **retention fidelity**: what the model judges significant
stays at full fidelity.

### 11.2 Triage

Every change event gets a `derived` label:

```
content-update · structural · stack-change · posture-change
regression · suspicious (→ escalate) · disappearance (→ ghost)
```

At 155k sites, even 2% per-cycle change is thousands of diffs — machine triage
is not optional, it is the only thing that makes the archive legible. Labelled
deltas power the per-cycle "notable changes" surface.

### 11.3 Context assembly

Graph expansion builds the prompt: company node, domain edges, prior summary,
prior incident labels, before/after canonical DOM, and the **template
reference** — so the model sees site-specific change rather than boilerplate.
The archive's own graph is what makes the judgment well-informed.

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
| Population completeness | opportunistic | opportunistic | top-sites | ✅ | ✅ + registry join |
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

1. **Compression frontier** — re-encode N months as snapshots / WARC+revisit /
   CDC / temporal / temporal+spatial / +dictionaries. *The crossover curve is
   Paper 1's headline figure.*
2. **Redundancy ablation** — each axis alone and combined, to attribute savings
   honestly and detect overlap.
3. **Missed-change study** — daily capture on a stratified sample, subsampled to
   monthly and annual; measure what each coarser cadence loses. *Quantifies the
   national-archive gap directly.*
4. **Scheduler ablation** — fixed vs. probe-driven vs. learned, at equal request
   budget.
5. **Appraisal agreement** — 1–2k human-labelled diffs, multi-annotator with κ;
   ablate thinking mode, graph context, template reference.
6. **Query battery** — ~30 real analyst questions scored answerable / partial /
   not for each incumbent. Qualitative but devastating.
7. **Replay round-trip** — reconstruct k historical versions from
   reference+variant+deltas, byte-compare against raw, report failure taxonomy.
8. **Integrity cost** — proof sizes, verification latency; adversarial test
   attempting an undetected retroactive edit.
9. **Offline analytics benchmark** — corpus-wide aggregates on DuckDB+Parquet,
   single machine, vs. the warehouse-shaped alternative.
10. **Security case study** — known Finnish incidents: would the pipeline have
    caught them, how early?
11. **Finnish NLP eval** — embedding and appraisal quality vs. English baseline,
    gap reported honestly.

## 14. Research Program

| # | Venue | Working title | Contribution |
|---|---|---|---|
| **1** | VLDB / JCDL / WebSci | *Event-Sourced Web Archiving: Redundancy in a National Web Corpus* | Architecture + compression/resolution frontier. Delta compression, CDC and columnar storage are individually mature; never composed into an archive with semantic canonicalization above and a temporal graph on top. Plus cross-site reference–variant encoding, and the first measurement of a national web's semantic change rate. |
| **2** | NeurIPS D&B | *FIN-WEB-Δ: A Fine-Grained Temporal Web Change Corpus with Appraisal Labels* | The gold standard the semantic-change community says it lacks: fine temporal resolution, human-verified labels, multi-modal, complete national population, PRH ground-truth business events. Distributed as Parquet. |
| **3** | SIGIR / TPDL / IIPC | *Machine-Assisted Archival Appraisal* | Can a consumer-GPU local model match human archivists on meaningful-change judgments? Framed in archival science's own vocabulary. |
| **4** | IIPC / iPRES / security | *Verifiable Web Archives: Transparency Logs for Tamper-Evident Preservation* | CT-style logs for archival storage: construction, overhead, the erasure tension. Small, self-contained, addresses a gap **every** web archive shares. |

**Spin-offs:** national mean-time-to-patch (a metric no CERT produces); the
agentic-web adoption curve captured contemporaneously; whether web-quality
trajectory predicts business distress (testable against PRH).

## 15. Risks and Open Questions

| Risk | Mitigation |
|---|---|
| Canonicalization is lossy and version-fragile | Raw tier permits re-derivation; version per delta; round-trip CI |
| Replay fidelity for JS-heavy sites | Field-wide hard problem; lifecycle capture improves it, doesn't solve it — scope honestly |
| Reference–variant adds a reconstruction dependency | A corrupted reference damages every variant: replicate aggressively, hash-verify, version as provenance |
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
| **0** | Prototype: 1 site → 100. Capture, canonicalizer, temporal index | **The real temporal compression ratio**, and whether lifecycle diffing earns its complexity. Everything downstream is gated here |
| **1** | Observer registry, metadata schema v1 frozen, columnar mirror, provenance end-to-end; first spatial clustering experiment | Schema stable enough to commit to |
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
| `dom-capture` | Canonical DOM per lifecycle stage | content | T1 |
| `sketch` | SimHash/MinHash — cheap change magnitude + similarity clustering | recorded | T1 |
| `screenshot` | Rendered image per stage | content | T1 |
| `fingerprint` | CMS, framework, libraries, CDN, analytics, versions (Wappalyzer OSS signatures) | derived | T1 |
| `lighthouse` | Full LHR: ~150 categorical audits, continuous metrics, network detail | derived | T1 |
| `behavior` | Interaction-triggered requests, listener attachment, form behaviour | recorded | T2 |
| `cve-join` | Version × oracle → risk verdict, exposure window | derived | async |
| `appraiser` | Change classification, magnitude, summaries | derived | async |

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

---

*Related:* `temporal-graph-rag.md` (BraneDB temporal model),
`../papers/04-arxiv-fbtg-dataset.md`, `../papers/08-arxiv-temporal-web-graphs.md`.
