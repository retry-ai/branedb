# The Web Seismograph

## Design Document v0.2

**Date:** July 2026
**Status:** Draft / Proposal
**Classification:** Internal — architecture + research program
**Pilot corpus:** ~155,000 Finnish limited-company (`Oy`/`Oyj`) websites

**Changes in v0.2:** Consolidated storage design around three axes of redundancy
(§8), adding spatial reference–variant encoding and a columnar analytical tier.
New integrity and verifiability section (§10). Bitemporality named as such.
SimHash added to the scheduler. Design method documented in Appendix C.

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

1. [Problem Statement](#1-problem-statement)
2. [Core Concepts: Three Inversions](#2-core-concepts-three-inversions)
3. [Architecture Overview](#3-architecture-overview)
4. [Capture Layer](#4-capture-layer)
5. [Canonicalization and the Delta Model](#5-canonicalization-and-the-delta-model)
6. [What Gets Recorded: The Recoverability Criterion](#6-what-gets-recorded-the-recoverability-criterion)
7. [Fact Layers](#7-fact-layers)
8. [Storage Design: Three Axes of Redundancy](#8-storage-design-three-axes-of-redundancy)
9. [The Temporal Graph (BraneDB)](#9-the-temporal-graph-branedb)
10. [Integrity and Verifiability](#10-integrity-and-verifiability)
11. [Change-Driven Scheduling](#11-change-driven-scheduling)
12. [The AI Layer: Machine-Assisted Appraisal](#12-the-ai-layer-machine-assisted-appraisal)
13. [Reproducibility and Provenance](#13-reproducibility-and-provenance)
14. [Access Tiers, Ethics, and Disclosure](#14-access-tiers-ethics-and-disclosure)
15. [Evaluation Plan](#15-evaluation-plan)
16. [Research Program](#16-research-program)
17. [Risks and Open Questions](#17-risks-and-open-questions)
18. [Roadmap](#18-roadmap)

---

## 1. Problem Statement

### 1.1 The state of the art is broken in four independent ways

| System | What it is | What it cannot do |
|---|---|---|
| **Internet Archive / Wayback** | ~WARC files + a 20 TB sorted CDX index of `(url, date, pointer)` tuples | Answer any question that isn't "what was at this URL?" Dedup is exact-byte `revisit` records only; the IIPC itself documents that WARC "does not adequately address spatial duplicates." No cryptographic tamper-evidence — the integrity guarantee is institutional reputation. |
| **Common Crawl** | Periodic broad crawl, published for reuse | No JS rendering, truncated fetches (1 MiB → 5 MiB in 2025), no per-page temporal continuity — each crawl is an unrelated sample, not a history. Now also in a legitimacy crisis (June 2026 cease-and-desist; documented misrepresentation of paywall/removal handling). |
| **HTTP Archive** | Monthly crawl of 15M+ sites: Lighthouse + Wappalyzer + WebPageTest → HAR in BigQuery | **Measures** the web without **preserving** it. No replayable content, top-sites sample rather than complete population, fixed monthly cadence, and analysis requires a cloud warehouse. |
| **National legal deposit (e.g. Kansalliskirjasto FWA)** | 300+ TB, annual `.fi` domain harvest, launched 2006 | Roughly **annual** temporal resolution; access restricted to physical legal-deposit workstations. Storage budget is the binding constraint on frequency. |

### 1.2 The field's own 2026 diagnosis

From IIPC WAC 2026 and adjacent literature:

- Anti-bot infrastructure now blocks **archival** crawlers as collateral damage
  of commercial LLM scraping.
- The open-source archiving stack runs on very small teams and fragile funding.
- Researchers explicitly want pipelines that **distinguish important from
  unimportant changes** in archived content.
- The semantic-change-detection community states its bottleneck outright:
  no gold-standard datasets at **fine temporal resolution**.

### 1.3 The synthesis

> **The Internet Archive preserves the web without measuring it.
> HTTP Archive measures the web without preserving it.
> Nobody does both, on the same objects, for a complete population —
> and nobody can prove their archive hasn't changed since it was written.**

Every gap above is a seam this design targets.

---

## 2. Core Concepts: Three Inversions

### Inversion 1 — Store changes, not snapshots

WARC's unit is the HTTP response: each crawl stores full payload bytes.
A page where one `<div>` changed is stored in full. A page where only a
session token changed is stored in full too.

With semantic canonicalization (§5), most revisits reduce to a **typed delta**
of a few hundred bytes against a stored baseline. Storage per observation
collapses, and the freed budget converts directly into **temporal resolution**:
the same disk buys daily or hourly observation of pages that actually change,
instead of annual snapshots of everything.

### Inversion 2 — Crawl on change signals, not on schedule

Archives crawl on a calendar because they have no model of when things change.
Cheap probes exist (conditional GETs, sitemap `lastmod`, feeds, CT-log events,
DNS deltas), and per-site churn masks are implicitly a **learned change-rate
model**. Spend expensive full renders where the model predicts surprise; let
stable pages coast on probes.

> Archive **bits of novelty**, not **bytes of payload**.

This is also **polite by construction** — a decisive property in an era when
sites are blocking crawlers indiscriminately.

### Inversion 3 — The index is part of the archive

The semantic layer (entity graph, embeddings, manifests, summaries, ghosts) is
produced at ingest and is **itself an archival artifact**. This makes the
archive queryable ("every page that gained a payment form in 2026") and, via
ghost nodes, an archive of **disappearance** — which current archives handle
poorly.

This is BraneDB's brane/string model applied to the web at large: snapshots are
**branes**, deltas are **strings**, and the archive is a temporal graph whose
leaves point down into content storage.

---

## 3. Architecture Overview

```
                    ┌─────────────────────────────────────┐
                    │   ACCESS: RAG · graph queries ·     │
                    │   cycle reports · replay · export   │
                    └──────────────────┬──────────────────┘
                                       │
   ┌───────────────────────────────────▼───────────────────────────────────┐
   │  HOT — Temporal Graph (BraneDB)                                       │
   │  entities · edges · embeddings · facts · summaries · ghosts           │
   │  point lookups · traversal · semantic search · current + recent state │
   └───────────────────────────────────┬───────────────────────────────────┘
                                       │
   ┌───────────────────────────────────▼───────────────────────────────────┐
   │  ANALYTICAL — Columnar fact mirror (Parquet + DuckDB)                 │
   │  cycle-partitioned fact tables · scan-heavy aggregates · corpus stats │
   │  self-describing, tool-independent, the research distribution format  │
   └───────────────────────────────────┬───────────────────────────────────┘
                                       │ references
   ┌───────────────────────────────────▼───────────────────────────────────┐
   │  WARM — Canonical baselines + typed deltas                            │
   │  temporal delta chains · spatial reference–variant encoding           │
   │  canonical DOM · security manifest · LHR · posture · fingerprints     │
   └───────────────────────────────────┬───────────────────────────────────┘
                                       │ references
   ┌───────────────────────────────────▼───────────────────────────────────┐
   │  COLD — Content-addressed raw store                                   │
   │  exact payload bytes · CDC dedup · trained-dictionary compression     │
   │  WARC/WACZ materialized ON EXPORT, not as storage format              │
   └───────────────────────────────────▲───────────────────────────────────┘
                                       │ writes
   ┌───────────────────────────────────┴───────────────────────────────────┐
   │  CAPTURE — tiered: probe → render → behavioral                        │
   │  Playwright · rrweb mutation stream · Lighthouse · TLS/DNS · screens  │
   └───────────────────────────────────────────────────────────────────────┘

   ┌───────────────────────────────────────────────────────────────────────┐
   │  INTEGRITY — append-only Merkle transparency log (spans all tiers)    │
   │  per-cycle roots · inclusion proofs · consistency proofs              │
   └───────────────────────────────────────────────────────────────────────┘
```

**Key design rules:**

- WARC/WACZ compatibility is an **output format**, not the storage format.
  Standards-compliant export preserves interoperability (pywb replay,
  institutional ingest) without forcing snapshot-shaped storage.
- The **hot** and **analytical** tiers hold the same facts in two shapes,
  because the query patterns genuinely diverge (§8.4). This is an ordinary
  OLTP/OLAP split, not duplication by accident.
- The **integrity** layer is orthogonal to the tiers: everything written is
  committed to an append-only log (§10).

---

## 4. Capture Layer

### 4.1 Three capture intensities

Browser-based capture is 10–100× the cost of a raw HTTP fetch. No amount of
cleverness makes 155k sites × full behavioral traces × high frequency cheap.
The scheduler (§11) allocates across three tiers:

| Tier | Method | Cost | Applied to |
|---|---|---|---|
| **T0 — Probe** | Conditional GET (`ETag`/`If-Modified-Since`), sitemap `lastmod`, feeds, DNS/CT watch | ~free | Everything, frequently |
| **T1 — Render** | Playwright: full network log, DOM at lifecycle points, screenshot, Lighthouse, posture | moderate | Where T0 or the change model signals surprise |
| **T2 — Behavioral** | Scripted interaction: focus payment fields, tab through forms, dismiss consent, scroll-trigger lazy load; full trace retained | expensive | High-risk / high-value pages; escalation from triage |

### 4.2 Playwright as the instrument

One scripted pass emits every modality simultaneously:

- **Network log** → cold store (WARC records on export)
- **DOM at named lifecycle stages** → warm tier (see §4.3)
- **Screenshots** → vision-tier evidence (defacement, phishing look-alikes,
  CSS-hidden content — invisible to DOM-text diffing)
- **Console errors, performance metrics, Lighthouse (user-flows API)**

**Determinism at capture time is upstream of canonicalization and cheaper.**
Pin viewport, locale, timezone; freeze the clock; seed randomness; block ad
networks. Churn that is never captured never needs cleaning.

### 4.3 Lifecycle stages, not one arbitrary "rendered DOM"

Capture DOM at defined stages rather than one moment:

```
raw          — server response, pre-JS
domready     — parsed, pre-hydration
hydrated     — framework mounted, network idle
consented    — after consent-banner dismissal
interacted   — after scripted interaction (T2 only)
```

Each stage diffs across cycles **independently**. This yields a triage
primitive available nowhere else:

> A change present in `hydrated` but absent in `raw` means **runtime
> injection** — the attack vector is identified by the diff's location in the
> lifecycle, before anyone reads the payload.

### 4.4 rrweb: capture that already speaks deltas

An rrweb-style mutation recorder injected during capture records DOM changes as
a **timestamped mutation stream** at millisecond granularity. This makes the
capture format and the storage format agree: a page load *arrives* as a stream
of deltas rather than being diffed into deltas afterward. Delta-native capture →
delta-native storage → delta-native index, with no snapshot-shaped seam.

### 4.5 What the trace is (and is not)

Playwright traces are **debugging artifacts**: version-unstable, uncompacted,
governed by an external release cadence. No archival institution will accept
one as a preservation format.

**Rule:** Playwright captures; the tiers preserve. Retain the raw trace only as
a forensic **evidence blob** for flagged pages ("a replayable recording of the
skimmer firing"), discard for the boring ~98%.

---

## 5. Canonicalization and the Delta Model

### 5.1 The core tension

Clean diffs require suppressing volatile DOM. But **the noisy parts of the DOM
are exactly where attacks live** — hashed bundle names, inline scripts,
dynamically injected tags. Strip them for readability and you strip the skimmer
with them.

**Principle: canonicalize, don't discard.**

### 5.2 Canonical form

Stable pretty-printing (consistent indentation, sorted attributes, normalized
whitespace/entities) with volatile values replaced by **typed placeholders**,
never removed:

```
app.3f2a1b.js          →  app.[hash].js
?v=1721984400          →  (stripped)
<meta name="csrf" …>   →  [token]
nonce="a8f3…"          →  [nonce]
```

Placeholder substitution is **origin-scoped**: a hash changing within the same
first-party path is churn; `cdn.acme.fi/app.[hash].js` → `cdn.evil.example/app.[hash].js`
leaves the origin outside the placeholder, so the diff lights up.

### 5.3 Learned churn masks (self-calibrating cleanup)

Rather than hand-maintaining global cleanup heuristics:

1. Render the page **twice in the same capture session**.
2. Diff render A against render B.
3. Anything differing is **intra-render noise by definition** (ad slots,
   rotators, timestamps, session junk).
4. Record those DOM paths as a **per-site volatility mask**; placeholder them.

The mask is itself data: a site whose volatile-region count jumps changed its
stack. **Adversarial caveat:** an attacker who mutates *inside* a masked region
inherits a blind spot — mitigate by randomly re-baselining masked regions.

### 5.4 Canonicalization is lossy — and that is a governed risk

> A bug in the canonicalizer silently corrupts what "changed" means forever
> after. Therefore: canonicalizer version is recorded per delta (§13), the raw
> tier must always permit re-derivation, and round-trip reconstruction is
> tested in CI.

---

## 6. What Gets Recorded: The Recoverability Criterion

The single rule that decides archive scope, and settles all future
"should we also capture X?" arguments before they become scope creep:

> **If I do not record this at capture time, can I re-derive it from the
> archived bytes in ten years?**
> **No → it belongs in the record. Yes → it is a derived surface.**

| Signal | Re-derivable later? | Home |
|---|---|---|
| Text, links, structure, semantics, embeddings, entity extraction | **Yes** — and future models will do it better | Derived surface (recompute freely) |
| TLS certificate chain, DNS records, HTTP headers, redirect chains, response timing, third-party origins actually contacted | **No** — exists only at the moment of observation | **The record** |
| Verdicts: "vulnerable", "compromised", "low quality" | Interpretations, oracle-dependent | **Explicitly not the record** (§7.5) |

### 6.1 Why this is an archival argument, not a product argument

Archives have always recorded the physical characteristics of a document —
paper stock, watermark, binding — not merely its text. **The medium and the
circumstances of delivery are part of the object.** Web archives have never
treated serving infrastructure as bibliographic description, though it plainly
is. WARC captures headers incidentally; nothing derives, indexes, or preserves
them as queryable facts.

### 6.2 The authenticity dividend

Recording cert chain, headers, and serving infrastructure strengthens the
**evidentiary value** of every capture: not just *what* was served, but *by
whom, over what, and under what security context*. A capture with full serving
context is a stronger record for the same reason a signed and witnessed
document beats an unsigned photocopy.

This is only half of authenticity, though. Rich context proves what was
*observed*; it does not prove the archive hasn't been *altered since*. §10
closes that gap.

### 6.3 The self-improving archive

Store **observations**, not conclusions, and the archive gets better with time:
improved fingerprint signatures, a matured CVE corpus, or a 2031 model re-run
over 2026 observations yields better answers than were possible at capture.
Bake verdicts into the record and you freeze 2026's judgment quality into a
permanent artifact.

---

## 7. Fact Layers

All layers below are captured in the **same pass**, on the **same clock**, for
the **same objects**. Marginal capture cost is near zero — these are
derivations over data the browser already produced.

### 7.1 Content

- Canonical DOM per lifecycle stage (§4.3) + typed deltas
- Extracted main text (distilled, for FTS + embeddings)
- Screenshots (vision tier)
- Raw payload bytes (cold, content-addressed)
- **SimHash / MinHash sketches** per canonical DOM — a few bytes giving cheap
  change-magnitude estimates and cross-site similarity without full diffing
  (feeds §8.2 and §11)

### 7.2 Composition — what the object is made of

Wappalyzer-class fingerprinting, derived from signals already captured (script
URLs, headers, meta tags, cookies, DOM markers). **Bind to the open-source
signature set; do not author signatures.**

```json
{
  "detections": [
    { "tech": "wordpress",  "version": "6.4.2", "confidence": 0.95,
      "method": "meta-generator", "categories": ["cms"] },
    { "tech": "woocommerce","version": "8.1",   "confidence": 0.80,
      "method": "asset-path", "categories": ["ecommerce"] },
    { "tech": "cloudflare", "version": null,    "confidence": 0.99,
      "method": "response-header", "categories": ["cdn"] }
  ],
  "detector": { "name": "wappalyzer-oss", "version": "6.10.72" }
}
```

**Store confidence and method, never booleans.** Fingerprinting is
regex-and-heuristics: it false-positives (leftover `/wp-content/` on a migrated
site) and false-negatives (version hidden by a hardening plugin — ironically
the *safest* sites are hardest to fingerprint, which biases risk data).
`version: unknown` is its own state, **not** "safe".

This is the FBTG+ "infrastructure signal" modality — and longitudinally it is
novel: Wappalyzer and BuiltWith sell current-state fingerprints; **nobody sells
the derivative over time across a complete national domain.**

Composition also feeds storage directly: template identity is what makes
spatial reference–variant encoding possible (§8.2).

### 7.3 Posture — how the object was served and defended

Capture-time-only, cheap, remarkably stable across cycles (so it diffs
beautifully and compresses to near-nothing columnar), permanently lost if not
captured.

```json
{
  "tls": {
    "version": "TLSv1.3", "cipher": "TLS_AES_256_GCM_SHA384",
    "cert": { "issuer": "…", "subject": "…", "sans": ["acme.fi","www.acme.fi"],
              "not_before": "…", "not_after": "…", "sha256": "…",
              "chain_sha256": ["…","…"] },
    "ocsp_stapled": true, "hsts": { "present": true, "max_age": 63072000,
                                    "preload": false }
  },
  "headers": {
    "csp": "default-src 'self' …", "x_frame_options": "SAMEORIGIN",
    "referrer_policy": "strict-origin-when-cross-origin",
    "permissions_policy": "…", "server": "nginx"
  },
  "cookies": [{ "name": "sess", "secure": true, "httponly": true,
                "samesite": "Lax", "third_party": false }],
  "dns": { "a": ["…"], "aaaa": ["…"], "ns": ["…"], "mx": ["…"],
           "spf": "v=spf1 …", "dmarc": "v=DMARC1; p=quarantine",
           "dkim_selectors": ["default"], "caa": ["…"] },
  "subresource_integrity": [{ "url": "…", "sri": "sha384-…", "present": true }],
  "mixed_content": [], "redirect_chain": ["http://…","https://…"],
  "third_party_origins": [
    { "origin": "https://cdn.example", "requests": 4,
      "blocking_ms": 120, "types": ["script","font"] }
  ]
}
```

### 7.4 Quality — full Lighthouse audit results

**Store the complete LHR JSON.** It is a few hundred KB, highly repetitive
across cycles and across sites, and compresses hard in both the cold store and
the columnar mirror. Extract typed facts into the graph; drill to the full
report for receipts.

The LHR is three different kinds of data wearing one JSON coat, and each needs
different temporal semantics:

| LHR component | Nature | Temporal handling |
|---|---|---|
| **Categorical audits** (~150: HTTPS, mixed content, CSP present, viewport meta, alt text, crawlable links, hreflang) | Stable, binary/enumerable | **Diff directly.** Audit flips are typed change events; ghost-able facts ("this site *used to* pass contrast checks") |
| **Continuous metrics** (LCP, TBT, CLS, speed index) | Stochastic — vary run to run under simulated throttling | **Time series, not diffs.** Median-of-N or trend-break detection; promote to a change event only when statistically real |
| **Network / third-party details** | Independent second witness to §7.3 | **Graph edges.** Where DOM-parsed and Lighthouse-observed origins disagree, something interesting is happening (dynamic injection) |

#### 7.4.1 Agentic Browsing (Lighthouse 13.3, May 2026)

New experimental category, scored **N/4 checks passed** rather than 0–100.
Current checks: **llms.txt** presence/validity, **WebMCP** tool registration,
**accessibility tree** quality, **CLS** stability.

This is a high-value longitudinal signal precisely *because* it is new: capture
it from the start and the archive owns the definitive record of **when and how
the agentic web was adopted across a national domain** — llms.txt diffusion
curves, WebMCP registration by sector, which industries went agent-ready first.
That dataset cannot be reconstructed retroactively by anyone who did not
capture it contemporaneously.

**Caveat:** experimental and explicitly "under development" — the check set
will change. Version-pin ruthlessly (§13), and store the raw LHR so
re-derivation survives redefinition.

### 7.5 Derived verdicts — NOT part of the record

Risk verdicts are produced by joining recorded observations against an
**external oracle** whose contents change independently. They live in a
recomputable layer with their own clock.

#### Bitemporality: valid time vs. transaction time

This is the standard bitemporal model, and naming it correctly connects the
design to decades of existing query semantics rather than presenting it as an
ad-hoc trick:

| Dimension | Meaning here | Changes when |
|---|---|---|
| **Valid time** | When the fact was true of the world (site ran WP 6.4.2 from March to June) | The site changes — the **crawl clock** |
| **Transaction time** | When the archive learned/asserted it (CVE-2026-XXXX known to affect 6.4.2 as of 12 May) | The oracle changes — the **disclosure clock** |

> A WordPress 6.4.2 install that was "clean" in January becomes "vulnerable to
> CVE-2026-XXXX" in March **with zero bytes changed on the site.**

Recording both dimensions enables a metric no one currently produces:
**mean time-to-patch across a national web**, and *exposure windows*
("how long was site X exposed to a known CVE before patching") — plus
retroactively-correct historical queries ("what did we *know* on 1 June?"
versus "what was *true* on 1 June?").

**Bind to external vulnerability oracles — do not build one.** wp-safety.org
(55k+ plugin CVE corpus), WPScan, OSV, national CVE feeds are maintained by
teams whose full-time job that is. Treat the vuln DB as a pluggable oracle with
recorded version + timestamp. A risk verdict is meaningful **only** when paired
with the oracle snapshot that produced it. Curating a CVE corpus is a tar pit
orthogonal to the novel contribution.

---

## 8. Storage Design: Three Axes of Redundancy

A national web corpus is redundant along three independent axes. Existing
archives attack **none** of them properly; WARC's `revisit` record is a partial
attack on the first. Each axis has a matched technique, and they compose.

```
                    TEMPORAL  (same page, over time)
                        ↑
                        │        ~ most pages barely change
                        │
   SPATIAL ────────────►┼◄──────────── STRUCTURAL
   (different sites,    │             (facts across rows)
    same template)      │
   ~ 50 themes cover    │        ~ tiny-cardinality columns
     a large share      ▼           repeated 155k times
```

### 8.1 Temporal axis — delta chains

Covered in §5. Canonical baseline plus typed deltas, with periodic keyframes
(video-codec style) bounding reconstruction cost. Raw bytes stay in the cold
tier under content-defined chunking (FastCDC-class), so exact replay is always
possible and canonicalization remains re-derivable.

### 8.2 Spatial axis — reference and variant encoding

**Borrowed from genomics.** Bioinformatics faced a structurally identical
problem — millions of near-identical sequences — and solved it with a
*reference genome plus per-sample variant calls* (VCF), not by storing each
sequence in full.

The pilot corpus has exactly this shape: a large fraction of 155k Finnish SMB
sites run a small number of WordPress themes and page builders. So:

1. Cluster sites by template identity, using composition fingerprints (§7.2)
   and SimHash/MinHash sketches (§7.1) — cheap, no full pairwise diffing.
2. Derive a **reference skeleton** per cluster (the shared theme DOM).
3. Store each site as a **variant** against its reference.
4. Version references; a site whose reference changes is re-based, and the
   re-basing event is itself a signal (theme upgrade, migration).

This is **spatial deduplication** — precisely the capability the IIPC documents
that WARC lacks. It is orthogonal to temporal deltas and multiplies with them:
a page is stored as `reference → site variant → temporal delta chain`.

> **Novel contribution.** Temporal delta storage for archives has prior art.
> Cross-site template-relative encoding at national scale, driven by
> fingerprint-based clustering, does not — and the homogeneity of an SMB
> population is exactly what makes it pay.

### 8.3 Structural axis — columnar fact storage (Parquet)

The fact layers (§7.2–7.4) are pathologically columnar: wide, sparse, and
absurdly repetitive across 155k sites × N cycles. Most sites share TLS
versions, header configurations, CMS platforms, and audit pass/fail patterns.
Dictionary encoding plus RLE eats that alive.

**Materialize facts to Parquet, cycle-partitioned, alongside the graph.**

Four distinct benefits:

**(a) Preservation.** A Parquet file is *self-describing* — the schema travels
inside the file, in an open, broadly implemented standard. A 2026 capture is
readable in 2040 by anything that speaks Parquet, with no dependency on our
code, our SQLite version, or our schema documentation surviving. §13.1 commits
to a stable versioned schema precisely because old captures must stay readable;
Parquet enforces that structurally and supports additive schema evolution.
This is a materially better preservation choice for structured facts than JSON
blobs in a database column.

**(b) Compression.** Estimated 10–50× over equivalent JSON on the fact layers,
turning them from a meaningful storage line item into a rounding error against
content. **To be measured, not assumed.**

**(c) A better CDX.** Wayback's index is a 20 TB sorted text file
binary-searched on `(url, date, pointer)`. A Parquet index over the same tuples
plus content hash, sorted with row-group statistics, is far smaller and
supports predicate pushdown that CDX structurally cannot — filter on hash,
content type, or posture facts, not just seek by URL. Common Crawl already
moved its index to columnar, so this is a proven direction.

**(d) Distribution.** Nobody will install BraneDB to use the NeurIPS dataset
(§16, Paper 2). Parquet is the lingua franca — pandas, polars, DuckDB, Spark,
Arrow, all zero-copy. This is what makes the corpus get *used*.

### 8.4 Why two shapes of the same facts

The hot (§9) and analytical tiers hold the same facts because query patterns
genuinely diverge:

| Question | Access pattern | Tier |
|---|---|---|
| "What does acme.fi look like now, and what links to it?" | Point lookup + graph traversal | **BraneDB** |
| "What fraction of TOL 62 sites had DMARC in each month of 2026?" | Full scan of one column across all cycles | **Parquet** |

**DuckDB is what makes this fit the sovereignty constraint.** It reads Parquet
in place with no load step and can attach SQLite — so BraneDB's graph tables
join against Parquet fact tables in a single query, on a laptop, offline.
HTTP Archive's analytical power comes from BigQuery, precisely the cloud
dependency this design forbids. DuckDB + Parquet delivers comparable capability
with zero infrastructure: a differentiator, not an imitation.

### 8.5 Supporting techniques

- **Trained compression dictionaries.** Zstd dictionaries trained on the corpus
  dramatically improve small-payload compression (deltas, manifests, facts).
  Cheap, boring, compounds with everything else.
- **Progressive fidelity** (borrowed from video bitrate ladders). Retain all
  captures at base fidelity; retain high fidelity (full traces, screenshots,
  every lifecycle stage) only where earned by appraisal. Lets old captures
  degrade *gracefully* rather than forcing a binary retain/delete decision.
- **Table-format evolution.** Parquet files are immutable — correct for an
  append-only cycle-partitioned archive, and aligned with the integrity log
  (§10). Late-arriving corrections (canonicalizer bugfix, re-derived facts)
  mean rewriting a partition. If that becomes routine, adopt an Iceberg-class
  table format, whose snapshot isolation and time travel are the same primitive
  as branes and strings. **Defer until the pain is real** — premature Iceberg
  is a lot of machinery.
- **Avoid small files.** Batch Parquet by cycle and fact type, sorted on the
  common filter key. Per-site files would produce millions of tiny objects and
  destroy the performance the format was chosen for.

### 8.6 Honest expectation setting

Content dominates raw bytes. **Temporal and spatial delta encoding move the
headline storage number; columnar storage does not.** Parquet's contribution is
query capability, fact-layer compression, distribution, and format longevity.
Keep these claims separate in Paper 1 — folding columnar gains into the
compression-frontier figure would be misleading.

---

## 9. The Temporal Graph (BraneDB)

### 9.1 Entity model

```
company:1234567-8          PRH business ID — registry facts
domain:acme.fi             registration, DNS, TLS, posture
page:acme.fi/palvelut      per-URL content, lifecycle DOMs, LHR
tol:62010                  industry classification
tech:wordpress@6.4.2       versioned technology node
template:astra@4.1         reference skeleton (§8.2)
cve:CVE-2026-XXXX          vulnerability node
org:ncsc-fi                actors, registrars, hosts
```

### 9.2 Edges (auto-extracted from document arrays)

```
company  -owns->                domain      (confidence-scored, §9.3)
company  -classified_as->       tol
domain   -hosted_on->           asn / provider
domain   -serves->              page
page     -links_to->            page | domain
page     -loads_script_from->   domain
page     -posts_form_to->       domain
page     -variant_of->          template    (§8.2)
domain   -uses->                tech
tech     -affected_by->         cve
```

### 9.3 The join is the hard part

`company -owns-> domain` is where most proprietary value concentrates, and it
is imperfect: Traficom's `.fi` registry gives holders, PRH gives the company
registry, but holder names ≠ registered names, agencies register on behalf of
clients, and parked domains abound. Corroborate with TLS cert SANs, DNS
records, and site content; **store a confidence score on the edge**; treat
resolution as its own pipeline stage with its own evaluation.

### 9.4 Temporal semantics

- **Snapshot** per crawl cycle → a *brane*
- **Delta** between snapshots → a *string* (the change event stream)
- **Bitemporal facts** (§7.5) — valid time and transaction time both recorded
- **Ghost nodes** = disappearance, soft-deleted but queryable — the sleeper
  feature: vanished sites, removed product pages, lapsed domains are precisely
  the distress/bankruptcy/acquisition signals FBTG+ needs ground truth for
- **PageRank** over the inter-domain link graph → a national B2B authority
  ranking that does not currently exist
- **Facets** on TOL / region / tech / posture for landscape queries

### 9.5 Queries the design unlocks

```
Which of the 155k sites gained a new external script origin this cycle?
Which companies in TOL 62010 added AI messaging this quarter?
Which sites dropped Google Analytics after the Schrems rulings?
Show every .fi site loading from <newly-shady-origin>, and when it appeared.
What did Finnish SaaS companies claim about AI in Q3 2026?
Which sectors adopted llms.txt first, and how fast did it diffuse?
What was the mean time-to-patch for CVE-2026-XXXX across .fi?
What did we know about site X on 1 June, versus what was true on 1 June?
```

The workflow: **BraneDB delta flags the anomaly → warm tier shows the exact
line → cold tier proves the bytes → transparency log proves nobody edited them.**

### 9.6 Scale constraints (engineering reality)

155k sites × 30–50 pages ≈ **5–8M page documents**.

- **HNSW currently rebuilds from embeddings on load** (`hnsw.rs`,
  `load_and_rebuild`, documented "for simplicity"). Fine at 155k site-level
  vectors; painful at millions. Either keep vectors coarse or build persisted
  HNSW graphs — this corpus is a good forcing function.
- **Mitigation:** EmbeddingGemma's Matryoshka dimensions (768 → 256/128)
  directly shrink the problem. 155k × 256-dim is a non-issue.
- **Granularity decision:** company- and domain-level documents are first-class
  with embeddings; page-level documents carry FTS text + pointers with
  *selective* embeddings. Deepen on demand ("embed everything in TOL 62").
- **Benchmark before committing:** snapshot-delta cost on a synthetic 1M-doc
  collection.

### 9.7 Is git still in the picture?

Git's marginal value over BraneDB's temporal layer is **line-level text diffs**
plus a battle-tested, human-inspectable format. Keep it, shaped as a few
sharded mono-repos (by TOL section or domain prefix) with one commit per crawl
cycle — **not** 155k repos, which is an operational tarpit. BraneDB page
documents store `(commit_sha, path)`; "show me the exact prose diff" resolves to
`git diff`, while "what changed semantically" stays a BraneDB delta query.

Git is the layer that can be dropped with the least loss if maintenance
outweighs value. Build caches and generated assets must be excluded from the
committed representation — canonical form only.

---

## 10. Integrity and Verifiability

§6.2 establishes that rich capture context proves what was *observed*. It does
not prove the archive has not been *altered since*. Every existing web archive
has the same gap: their integrity guarantee is institutional reputation.

**Borrowed from Certificate Transparency.** CT is an append-only Merkle log
that makes tampering publicly detectable *without anyone trusting the log
operator*. The same construction applies directly to an archive — and note the
irony that this design already consumes CT as a signal source (§11) while
ignoring its architecture.

### 10.1 Construction

- Every stored object (raw payload chunk, canonical baseline, delta, fact row
  group, appraisal verdict) is hashed and appended as a leaf.
- Each cycle produces a **Merkle root**, published where it is widely witnessed
  and cheap to check (RFC 3161 timestamping, cross-signing with partner
  institutions, or a public append-only log — no blockchain required).
- **Inclusion proofs** let a third party verify that a specific capture was in
  the archive at a specific time, given only the root.
- **Consistency proofs** between cycle roots prove the log is append-only —
  nothing was retroactively edited or removed.

### 10.2 What it buys

| Property | Consequence |
|---|---|
| Tamper-evidence | Retroactive alteration is detectable by anyone, including against us |
| Evidentiary use | Compliance timelines, exposure windows, and "this site served a skimmer on this date" become defensible claims rather than assertions |
| Deletion accountability | Legitimate takedowns (GDPR, legal deposit rules) remain possible, but leave a **visible hole** rather than an invisible edit |
| Institutional trust | A partner library can verify our archive without auditing our code or infrastructure |
| Self-defense | Protects the operator too: we can *prove* we did not fabricate a finding |

### 10.3 Design notes

- The log commits to **hashes**, not content — so it is compatible with tiered
  access (§14). Publishing a root leaks nothing about confidential records.
- Right-to-erasure and append-only integrity are in genuine tension. Resolve by
  logging *commitments to* content rather than content, and treating erasure as
  a recorded, provable event. This needs legal review before Phase 4.
- Overhead is small (hashes plus a tree), but proof-serving is an API surface
  with its own performance characteristics — measure it (§15.1).

> This is the property no incumbent archive offers, it is cheap relative to
> everything else here, and it is what turns "our archive says so" into
> "verify it yourself."

---

## 11. Change-Driven Scheduling

The scheduler is the budget allocator across capture tiers (§4.1) and the
system's central novel mechanism.

```
for each page:
    cheap_signal      = T0 probe (ETag / Last-Modified / feed / sitemap lastmod)
                        ∪ external events (CT log, DNS delta)
    sketch_delta      = hamming(simhash_now, simhash_last)      # §7.1, near-free
    predicted_change  = f(change-event history,
                          churn-mask volatility,
                          sector / platform / template priors,
                          cheap_signal, sketch_delta)

    if cheap_signal or predicted_change > θ_render:   → T1 render
    if risk_profile   > θ_behavioral:                 → T2 behavioral probe
    else:                                             → probe only
```

Properties:

- **Adaptive temporal grain** — fine exactly where history is being made
- **Polite by construction** — expensive fetches only where change is real
- **Self-improving** — every cycle refines the per-page change model
- **Cheap magnitude estimation** — SimHash distance approximates "how much
  changed" without reconstructing or diffing full documents

Random re-baselining (a small fraction of pages force-rendered regardless of
prediction) guards against model drift, adversarial exploitation of predicted
stability, and churn-mask blind spots.

---

## 12. The AI Layer: Machine-Assisted Appraisal

**Everything runs locally.** Cloud dependence would disqualify the system as
preservation infrastructure and break the offline-corpus requirement.

### 12.1 Model stack

| Role | Model | Notes |
|---|---|---|
| Triage / appraisal / analysis | **Gemma 4 26B-A4B** (MoE, ~4B active) | 16–18 GB VRAM @ Q4_K_M — single 3090/4090. 256K context. Thinking mode **off** for bulk classification, **on** for escalated cases. Native structured JSON → labels flow straight into BraneDB delta tags |
| Embeddings | **EmbeddingGemma** (308M) | 100+ languages, <200 MB RAM quantized, Matryoshka 768→256/128, OpenAI-compatible endpoint BraneDB already speaks. 2K context → embed summaries/chunks, not whole pages |
| Vision | Gemma 4 (multimodal) | Screenshot diffing: defacement, phishing look-alikes, CSS-hidden content |
| Agent access | Gemma 4 + BraneDB MCP tools | Fully air-gapped "LLM-enabled search" over the offline corpus |

**Open risk:** no published Finnish-specific evals for either model. Before
committing, build a Finnish eval set from the corpus itself (a few hundred
labeled pages/diffs/queries) and score Gemma 4 + EmbeddingGemma against
multilingual-e5 and alternatives **on our data**. Finnish morphology is brutal
and "140 languages" claims hide wide per-language spread.

### 12.2 The four archival functions

Framing the AI contribution in archival science's own vocabulary — this is the
paper-worthy framing, because **appraisal** is *the* loaded term of art in the
field:

| Function | Machine assistance |
|---|---|
| **Selection** | The learned change model decides what to crawl next (§11) |
| **Appraisal** | Judge whether a change is *meaningful* — the exact capability IIPC researchers are asking for |
| **Description** | Generated summaries, entity graphs, manifests as first-class archival metadata |
| **Access** | RAG over the temporal graph instead of a URL box |

Appraisal also drives **retention fidelity** (§8.5): what the model judges
significant is what stays at full fidelity.

### 12.3 Triage taxonomy

Every delta is classified and the label stored as a tag on the BraneDB delta:

```
content-update      routine copy/news/product changes
structural          redesign, template change, CMS migration
stack-change        platform/library/CDN/hosting change
posture-change      TLS, headers, DNS, CSP movement
regression          quality/metric trend break
suspicious          → escalate to T2 + thinking mode + human review
disappearance       → ghost node
```

At 155k sites, even a 2% per-cycle change rate is thousands of diffs — machine
triage before human eyes is not optional, it is the only way the archive is
legible. Classified deltas power the per-cycle "notable changes" surface.

### 12.4 Context assembly

BraneDB graph expansion assembles the triage prompt: company node + domain
edges + prior cycle summary + prior incident tags + before/after canonical DOM +
manifest diff + template reference (so the model sees *site-specific* change
rather than boilerplate). With 256K context this fits **without pre-chunking** —
the archive's own graph is what makes the model's judgment well-informed.

---

## 13. Reproducibility and Provenance

Every derived fact records the tool that produced it. Non-negotiable, because
**every oracle in this system is versioned software whose behavior changes.**

```json
{
  "observed_at": "2026-07-26T04:12:33Z",
  "producers": {
    "crawler":        { "name": "seismograph", "version": "0.4.1" },
    "browser":        { "name": "chromium", "version": "141.0.7390.54" },
    "canonicalizer":  { "name": "domcanon", "version": "0.3.0" },
    "lighthouse":     { "version": "13.3.0" },
    "fingerprinter":  { "name": "wappalyzer-oss", "version": "6.10.72" },
    "vuln_oracle":    { "name": "wp-safety", "snapshot": "2026-07-25" },
    "appraiser":      { "name": "gemma-4-26b-a4b", "quant": "Q4_K_M",
                        "prompt_version": "appraise-v7" },
    "reference":      { "template": "astra@4.1", "ref_version": 3 }
  },
  "capture_context": {
    "viewport": "1366x768", "locale": "fi-FI", "tz": "Europe/Helsinki",
    "user_agent": "…(+contact URL)", "robots_posture": "allowed",
    "consent_state": "dismissed"
  },
  "integrity": { "leaf_hash": "…", "cycle_root": "…" }
}
```

**Why this is load-bearing:**

- A Lighthouse upgrade otherwise looks like a **national simultaneous
  regression of 155k websites**.
- A canonicalizer bug otherwise silently redefines "changed" for all history.
- A CVE verdict without its oracle snapshot is unfalsifiable.
- A reference-skeleton version change otherwise looks like every site in the
  cluster changed at once.

**Consequence:** cross-version comparisons are suspect by default. Either pin
versions per cycle-era, or model version transitions explicitly as events.

### 13.1 Schema commitment

Posture facts in the record mean committing to a **stable, versioned,
documented schema** — unlike derived layers, it cannot be silently redesigned,
because old captures must stay readable. Budget for a spec document and a
migration policy. Parquet's self-describing files and additive schema evolution
(§8.3a) are the mechanism that makes this commitment enforceable rather than
merely promised.

### 13.2 WARC placement

Standards give legitimate homes for this, so posture can travel inside
compliant exports rather than a parallel format nobody can read:

- `warcinfo` → capture context, tool versions
- `metadata` records associated to a response → derived-at-capture facts
- WACZ → signing, packaging, portable replay

This matters if an institution (e.g. Kansalliskirjasto) is ever to ingest the
output.

### 13.3 Fair-trade provenance

Consent ledger, robots posture at capture time, license signals, and signed
WACZ exports make this the antithesis of the Common Crawl mess: a corpus whose
**right-to-use is recorded per document**, at exactly the moment the
training-data world is desperate for one. The transparency log (§10) makes
those consent records themselves tamper-evident.

---

## 14. Access Tiers, Ethics, and Disclosure

The version+CVE join is a defender's dream **and** an attacker's shopping list.
This is the most sensitive layer in the system and needs first-class access
rules, not a footnote.

| Tier | Contents | Audience |
|---|---|---|
| **Public** | Aggregated, cohort-level statistics ("34% of TOL 62 sites run EOL PHP"); adoption curves; the research dataset with per-company vulnerability records removed; **transparency-log roots and proofs** | Open |
| **Restricted** | Per-company posture, fingerprints, quality trajectories | Contracted / institutional |
| **Confidential** | Per-company vulnerability records, exposure windows, active compromise evidence | Internal + coordinated disclosure only |

**Rules:**

- Per-company vulnerability records are **never** published, in any research
  output. Aggregate to sector/cohort.
- Findings of active compromise (skimmers, defacement, injected redirects) go to
  affected parties via **NCSC-FI coordinated-disclosure** channels.
- Crawling stays polite by design: robots.txt honored, rate-limited, real
  user-agent with contact URL. The change-driven scheduler makes this cheap —
  monthly-equivalent coverage with a fraction of the requests.
- The archive preserves **observations**, not verdicts (§6, §7.5) — so what is
  preserved is a record, not a targeting database.
- The transparency log commits to hashes only, so integrity is publicly
  verifiable at every tier without leaking restricted content (§10.3).

> "We detected your site serving a skimmer before you did" is a compelling B2B
> door-opener. It is also the exact capability that must never be published as
> a list.

---

## 15. Evaluation Plan

The claims are empirical. Each has a measurable comparison against a named
incumbent.

### 15.1 Headline metrics

| Metric | Definition | Why it matters |
|---|---|---|
| **Bytes per observation** | Mean stored bytes per page-observation | Direct test of Inversion 1 |
| **Temporal resolution at fixed budget** | Observations/page/year per TB | The headline: resolution bought by delta storage |
| **Redundancy attribution** | Storage saved by temporal vs. spatial vs. structural encoding, measured independently and combined | Tests whether the three-axis framing (§8) is real or double-counting |
| **Fetch-to-novelty ratio** | Bytes fetched ÷ bits of semantic novelty captured | Information-theoretic efficiency of the scheduler; also the politeness metric |
| **Change recall vs. cadence** | Fraction of true semantic changes a monthly/annual snapshot regime **misses** | Quantifies what the current field cannot see |
| **SimHash fidelity** | Correlation of sketch distance with appraised change magnitude | Validates the cheap scheduler signal |
| **Appraisal precision/recall** | Machine vs. human archivist labels on meaningful-change judgments | Core AI claim; skimmer/defacement subset reported separately |
| **Replay fidelity** | Reconstructed (reference+variant+deltas) vs. stored raw; and vs. Wayback replay of the same URL/date | Proves layered encoding is lossless where it claims to be |
| **Proof overhead** | Log growth, proof size, verification latency | Integrity must be cheap to be adopted |
| **Join accuracy** | `company -owns-> domain` precision/recall against manually verified sample | Gates every business-facing claim |

### 15.2 Head-to-head comparisons

| Dimension | Wayback / IA | Common Crawl | HTTP Archive | Kansalliskirjasto FWA | **Seismograph** |
|---|---|---|---|---|---|
| Content preserved & replayable | ✅ | partial (truncated) | ❌ (HAR only) | ✅ | ✅ |
| JS-rendered capture | partial | ❌ | ✅ | partial | ✅ (+ lifecycle stages) |
| Population completeness (`.fi` LLCs) | opportunistic | opportunistic | top-sites sample | ✅ national | ✅ complete + registry-joined |
| Temporal resolution | irregular | per-crawl, discontinuous | monthly | ~annual | **adaptive, up to daily** |
| Per-page temporal continuity | weak | ❌ | ✅ | ✅ | ✅ |
| Temporal dedup | revisit records only | ❌ | n/a | revisit records only | ✅ delta chains |
| **Spatial (cross-site) dedup** | ❌ | ❌ | n/a | ❌ | ✅ reference–variant |
| Semantic change detection | ❌ | ❌ | ❌ | ❌ | ✅ |
| Queryable beyond URL lookup | ❌ | ❌ | ✅ (SQL, cloud) | ❌ | ✅ (graph + semantic + temporal, offline) |
| Disappearance modeled | ❌ | ❌ | ❌ | ❌ | ✅ (ghosts) |
| Posture/TLS/DNS recorded as facts | incidental | ❌ | partial (headers) | incidental | ✅ first-class |
| Tech fingerprints, longitudinal | ❌ | ❌ | ✅ | ❌ | ✅ + versioned + CVE-joined |
| Lighthouse incl. agentic | ❌ | ❌ | ✅ | ❌ | ✅ (full LHR, delta'd) |
| Bitemporal (knew vs. was true) | ❌ | ❌ | ❌ | ❌ | ✅ |
| **Cryptographic tamper-evidence** | ❌ | ❌ | ❌ | ❌ | ✅ transparency log |
| Per-document provenance/consent | ❌ | ❌ | ❌ | legal deposit | ✅ ledger |
| Offline / sovereign operation | ❌ | ❌ | ❌ | ✅ | ✅ |

### 15.3 Concrete experiments

1. **Compression frontier.** Re-encode N months of the pilot corpus as
   (a) full snapshots, (b) WARC + revisit dedup, (c) CDC dedup,
   (d) temporal deltas, (e) temporal + spatial reference–variant,
   (f) + trained dictionaries. Plot storage vs. temporal resolution.
   *The crossover curve is the systems paper's headline figure.*
2. **Redundancy ablation.** Each axis alone and in combination, to attribute
   savings honestly and detect overlap between spatial and temporal encoding.
3. **Missed-change study.** Run daily capture on a stratified sample; subsample
   to monthly and annual. Measure what fraction of appraised-meaningful changes
   each coarser cadence loses. *Directly quantifies the national-archive gap.*
4. **Scheduler ablation.** Fixed-cadence vs. probe-driven vs. learned-model
   scheduling at equal request budget; measure change recall and requests per
   captured change; with and without SimHash input.
5. **Appraisal agreement.** 1–2k human-labeled diffs (multi-annotator, κ
   reported); Gemma 4 with/without thinking mode, with/without graph context,
   with/without template reference in the prompt.
6. **Query capability battery.** ~30 real analyst questions (§9.5); score
   answerable / partially / not for each incumbent system. *Qualitative but
   devastating.*
7. **Replay round-trip.** Reconstruct k random historical versions from
   reference + variant + delta chains; byte-compare against cold-tier raw;
   report exact-match rate and failure taxonomy.
8. **Integrity cost.** Log growth per cycle, inclusion/consistency proof sizes,
   verification latency; adversarial test — attempt an undetected retroactive
   edit and confirm detection.
9. **Analytical benchmark.** A battery of corpus-wide aggregate queries on
   DuckDB+Parquet, reported as wall-clock on a single machine, against the
   BigQuery-shaped alternative HTTP Archive requires.
10. **Security-detection case study.** Retrospective: known Finnish incidents in
    the window — would the pipeline have caught them, and how early?
11. **Finnish NLP eval.** Embedding and appraisal quality on Finnish B2B content
    vs. English baseline; report the gap honestly.

---

## 16. Research Program

Papers grounded in **documented** gaps, each with a measurable contribution.

### Paper 1 — Systems
**Venue:** VLDB / JCDL / WebSci
**Title (working):** *Event-Sourced Web Archiving: Three Axes of Redundancy in a National Web Corpus*

Architecture + the compression/resolution frontier, measured on 155k `.fi`
sites. Delta compression, CDC, and columnar storage are individually mature;
**they have never been composed into an archive with semantic canonicalization
above them and a temporal graph on top.** Two specific novelties: cross-site
reference–variant encoding driven by fingerprint clustering (the "spatial
duplicates" gap the IIPC documents), and the first measurement of a national
web's semantic change rate.

### Paper 2 — Dataset & Benchmark
**Venue:** NeurIPS Datasets & Benchmarks
**Title (working):** *FBTG+ / FIN-WEB-Δ: A Fine-Grained Temporal Web Change Corpus with Appraisal Labels*

The gold-standard dataset the semantic-change community says it lacks:
fine temporal resolution, human-verified meaningful-change labels, multi-modal
(content + posture + quality + composition), complete national population, with
ground-truth business events (bankruptcies, acquisitions, status transitions)
from PRH. Distributed as Parquet for immediate usability. Upgrades the existing
FBTG+ draft with the change-event layer.

### Paper 3 — IR / Digital Libraries
**Venue:** SIGIR / TPDL / IIPC WAC
**Title (working):** *Machine-Assisted Archival Appraisal: Can a Local Model Decide What the Web Should Remember?*

Can a consumer-GPU local model match human archivists on meaningful-change
judgments? Precision/recall against labeled diffs, with the
skimmer/defacement subset as the high-stakes tail. Framed in archival science's
own vocabulary (selection/appraisal/description/access), which is where it will
land hardest.

### Paper 4 — Security / Digital Preservation
**Venue:** IIPC WAC / iPRES / a security venue
**Title (working):** *Verifiable Web Archives: Transparency Logs for Tamper-Evident Preservation*

Applying CT-style append-only Merkle logs to archival storage: construction,
overhead, the erasure/append-only tension, and what it enables (evidentiary
use, third-party verification, institutional federation). Small, self-contained,
and addresses a gap **every** existing web archive shares.

### Spin-offs

- **Security:** national mean-time-to-patch and CVE exposure windows —
  a metric no CERT currently produces
- **Web measurement:** the agentic-web adoption curve (llms.txt, WebMCP) across
  a complete national domain, captured contemporaneously
- **Economics/IS:** does web-quality trajectory predict business distress?
  (testable against PRH ground truth)

---

## 17. Risks and Open Questions

| Risk | Mitigation |
|---|---|
| **Canonicalization is lossy and version-fragile** | Raw tier always permits re-derivation; canonicalizer version per delta; round-trip tests in CI |
| **Replay fidelity for JS-heavy sites** | Field-wide hard problem; lifecycle-stage capture improves on the status quo but does not solve it — scope honestly |
| **Reference-variant adds a reconstruction dependency** | A corrupted reference damages every variant — replicate references aggressively, hash-verify, and treat reference versions as first-class provenance |
| **Churn masks are adversarially gameable** | Random re-baselining of masked regions; mask-volatility itself monitored as a signal |
| **Anti-bot blocking of archival crawlers** | Politeness by construction, contactable UA, institutional partnership as legitimacy signal |
| **Fingerprint bias** (hardened sites unfingerprintable) | Confidence scores; `unknown ≠ safe`; report coverage explicitly in any statistic |
| **Lighthouse/oracle version drift** | Full producer versioning (§13); pin per cycle-era; model transitions as events |
| **Agentic Browsing category is experimental** | Expect check-set churn; store the raw LHR so re-derivation survives redefinition |
| **HNSW rebuild cost at scale** | Coarse-first embedding strategy + Matryoshka dims; persisted HNSW as an engine roadmap item |
| **Append-only log vs. right to erasure** | Log commitments, not content; erasure as a recorded, provable event; legal review before Phase 4 |
| **Parquet immutability vs. corrections** | Cycle partitioning makes rewrites bounded; adopt an Iceberg-class format only when rewrites become routine |
| **Vulnerability data is dual-use** | Access tiers (§14); coordinated disclosure; aggregate-only publication |
| **Scope creep** | The recoverability criterion (§6) is the arbiter — it either survives the test or it is a derived surface |
| **Sustainability** (IIPC's own top concern) | Commercial monitoring products fund the archive; the archive is the product's moat |

### Open questions

1. Optimal embedding granularity — site-level first, but where exactly does
   page-level embedding start paying for itself?
2. Does lifecycle-stage diffing earn its complexity, or is `hydrated` alone
   ~as good for 95% of pages?
3. Is git worth keeping once BraneDB deltas mature?
4. What is the right keyframe interval for delta chains, and does it interact
   with reference-version churn?
5. How much do spatial and temporal redundancy overlap? (If templates are
   stable, spatial encoding may capture savings temporal encoding already had.)
6. Can appraisal labels be bootstrapped semi-supervised from cheap signals
   (SimHash distance, structural distance) to cut human labeling cost?
7. Legal footing for behavioral (T2) probing of checkout flows — where exactly
   is the line between security research and unauthorized testing?
8. Where should transparency-log roots be published for maximum witness value
   without operational dependency on a third party?

---

## 18. Roadmap

**Phase 0 — Prototype (1 site, then 100)**
Playwright lifecycle capture + rrweb stream + canonicalizer + BraneDB temporal
index. Deliverable: **the real temporal compression ratio**, and whether
lifecycle-stage diffing earns its complexity. Everything else is gated on these
numbers.

**Phase 1 — Fact layers + storage**
Posture, fingerprints, full LHR (incl. agentic), schema v1 frozen and
documented, Parquet fact mirror, provenance envelope end to end. First spatial
clustering experiment on the 100-site sample.

**Phase 2 — Pilot corpus (155k)**
Registry join (PRH + Traficom), full graph, snapshot cadence, PageRank, facets,
reference–variant encoding at scale. Storage frontier measured for real.

**Phase 3 — Scheduler + appraisal**
Change model, SimHash sketches, tiered capture, Gemma 4 triage, cycle reports.
Scheduler and redundancy ablations run here.

**Phase 4 — Integrity + institutional**
Transparency log, proof-serving API, WACZ export path, legal review of the
erasure/append-only tension, Kansalliskirjasto conversation, NCSC-FI disclosure
channel.

**Phase 5 — Research + products**
Labeled dataset, four papers. Continuous vulnerability-exposure monitoring,
accessibility-compliance monitoring (EAA has applied since June 2025 — temporal
evidence of *when* a site fell out of compliance is uniquely ours), competitive
intelligence, offline sovereign corpus.

---

## Appendix A — One-line pitches

**For a grant application:**
> Today we photograph the web once a year. This system gives it a seismograph —
> a continuous, appraised, verifiable record of every meaningful tremor, at a
> fraction of the cost, built so the archived can consent and the archive can
> answer questions.

**For an academic abstract:**
> We show that web archiving cost scales with *semantic change rate* rather
> than corpus size × frequency, that a national web is redundant along three
> independent axes, and that a local model can perform archival appraisal at
> national scale.

**For a customer:**
> We know what every Finnish company's website said, ran, and exposed — every
> day, not every year. And we can prove we didn't change the record.

**For an institution:**
> The same capture that preserves the page also records how it was served,
> what it was built from, and how well it worked — none of that is recoverable
> if you don't record it today — and every byte of it is tamper-evident.

---

## Appendix B — Related work anchors

- **WARC / ISO 28500**, IIPC deduplication spec (documented `revisit`
  limitations for spatial duplicates)
- **Wayback architecture** — CDX two-level index, range-requested WARC payloads
- **Common Crawl** — 2026 legitimacy disputes; fetch truncation thresholds;
  columnar index migration
- **HTTP Archive / Web Almanac** — monthly 15M+ sites, Lighthouse + Wappalyzer +
  WebPageTest → HAR in BigQuery (closest prior art; measurement, not preservation)
- **Kansalliskirjasto Finnish Web Archive** — 300+ TB, annual domain harvest,
  legal-deposit-workstation access
- **FastCDC** and delta-compression literature (Ddelta, Edelta, chunk-context
  resemblance detection)
- **Apache Parquet / Arrow / DuckDB**; Iceberg-class table formats (snapshot
  isolation, time travel)
- **VCF / reference-genome variant calling** — the spatial encoding analogue
- **SimHash / MinHash** — near-duplicate detection at scale
- **Certificate Transparency (RFC 6962)** — append-only Merkle logs, inclusion
  and consistency proofs; RFC 3161 timestamping
- **Bitemporal data modeling** — valid time vs. transaction time
- **InterPlanetary Wayback (ipwb)** — IPFS-based dedup for WARC records
- **Memento** — temporal access standardization
- **rrweb** — DOM mutation stream capture
- **Semantic change detection** — UK Web Archive work; documented lack of
  fine-resolution gold-standard datasets
- **IIPC WAC 2026** — anti-bot collateral damage, sustainability, AI-assisted
  discovery
- **Lighthouse 13.3** — Agentic Browsing category (llms.txt, WebMCP,
  accessibility tree, CLS)
- **Wappalyzer**, **wp-safety.org**, **WPScan**, **OSV** — fingerprint and
  vulnerability oracles

---

## Appendix C — Design method: cross-domain import

Most of this document's non-obvious content came from the same move: **take a
problem web archiving treats as open, and find the field that already solved
it.** Recorded here because the method outperformed domain-internal
brainstorming, and the remaining neighbors are not yet mined.

| Imported from | Idea | Section |
|---|---|---|
| Application architecture | Event sourcing — the archive as an append-only change log | §2 |
| Backup systems | Content-defined chunking (FastCDC) | §8.1 |
| Video codecs | Keyframes bounding delta-chain reconstruction | §8.1 |
| Video codecs | Bitrate ladders → progressive retention fidelity | §8.5 |
| Session replay | rrweb mutation streams — delta-native *capture* | §4.4 |
| Genomics | Reference genome + variant calls → cross-site template encoding | §8.2 |
| Analytics / data lakes | Columnar storage, self-describing schemas, embedded OLAP | §8.3–8.4 |
| Certificate Transparency | Append-only Merkle log → tamper-evident archive | §10 |
| Temporal databases | Bitemporality — valid time vs. transaction time | §7.5 |
| Search / near-dup detection | SimHash sketches → cheap change magnitude | §7.1, §11 |
| Archival science | Selection / appraisal / description / access as the AI framing | §12.2 |

**Not yet mined:** distributed-systems consensus (federated multi-operator
archives), IR index-compression literature (posting-list techniques for the
fact index), digital forensics (chain-of-custody practice for the evidence
tier), and epidemiology (sampling design for the change-rate estimate).

---

*Related internal documents:* `temporal-graph-rag.md` (BraneDB temporal model),
`../papers/04-arxiv-fbtg-dataset.md` (FBTG+ dataset draft),
`../papers/08-arxiv-temporal-web-graphs.md` (Temporal Web Graphs draft).
