# The Web Seismograph

## Design Document v0.1

**Date:** July 2026
**Status:** Draft / Proposal
**Classification:** Internal — architecture + research program
**Pilot corpus:** ~155,000 Finnish limited-company (`Oy`/`Oyj`) websites

---

> **Thesis.** Snapshot archiving costs `O(web size × frequency)`.
> Change-native archiving costs `O(semantic change rate)`.
> The semantic change rate of a national web is small — and nobody has
> measured it, because nobody has built an archive that can.

Today we photograph the web once a year. This design gives it a
**seismograph**: a continuous, appraised, queryable record of every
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
8. [The Temporal Graph (BraneDB)](#8-the-temporal-graph-branedb)
9. [Change-Driven Scheduling](#9-change-driven-scheduling)
10. [The AI Layer: Machine-Assisted Appraisal](#10-the-ai-layer-machine-assisted-appraisal)
11. [Reproducibility and Provenance](#11-reproducibility-and-provenance)
12. [Access Tiers, Ethics, and Disclosure](#12-access-tiers-ethics-and-disclosure)
13. [Evaluation Plan](#13-evaluation-plan)
14. [Research Program](#14-research-program)
15. [Risks and Open Questions](#15-risks-and-open-questions)
16. [Roadmap](#16-roadmap)

---

## 1. Problem Statement

### 1.1 The state of the art is broken in four independent ways

| System | What it is | What it cannot do |
|---|---|---|
| **Internet Archive / Wayback** | ~WARC files + a 20 TB sorted CDX index of `(url, date, pointer)` tuples | Answer any question that isn't "what was at this URL?" Dedup is exact-byte `revisit` records only; the IIPC itself documents that WARC "does not adequately address spatial duplicates." |
| **Common Crawl** | Periodic broad crawl, published for reuse | No JS rendering, truncated fetches (1 MiB → 5 MiB in 2025), no per-page temporal continuity — each crawl is an unrelated sample, not a history. Now also in a legitimacy crisis (June 2026 cease-and-desist; documented misrepresentation of paywall/removal handling). |
| **HTTP Archive** | Monthly crawl of 15M+ sites: Lighthouse + Wappalyzer + WebPageTest → HAR in BigQuery | **Measures** the web without **preserving** it. No replayable content, top-sites sample rather than complete population, fixed monthly cadence, warehouse rows rather than a traversable graph. |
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
> Nobody does both, on the same objects, for a complete population.**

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
   │  snapshots = crawl cycles, deltas = change events                     │
   └───────────────────────────────────┬───────────────────────────────────┘
                                       │ references
   ┌───────────────────────────────────▼───────────────────────────────────┐
   │  WARM — Canonical baselines + typed deltas                            │
   │  canonical DOM · security manifest · LHR · posture · fingerprints     │
   │  keyframe + delta chain (video-style reconstruction)                  │
   └───────────────────────────────────┬───────────────────────────────────┘
                                       │ references
   ┌───────────────────────────────────▼───────────────────────────────────┐
   │  COLD — Content-addressed raw store                                   │
   │  exact payload bytes · CDC dedup (FastCDC-class)                      │
   │  WARC/WACZ materialized ON EXPORT, not as storage format              │
   └───────────────────────────────────▲───────────────────────────────────┘
                                       │ writes
   ┌───────────────────────────────────┴───────────────────────────────────┐
   │  CAPTURE — tiered: probe → render → behavioral                        │
   │  Playwright · rrweb mutation stream · Lighthouse · TLS/DNS · screens  │
   └───────────────────────────────────────────────────────────────────────┘
```

**Key design rule:** WARC/WACZ compatibility is an **output format**, not the
storage format. Standards-compliant export preserves interoperability (pywb
replay, institutional ingest) without forcing snapshot-shaped storage.

---

## 4. Capture Layer

### 4.1 Three capture intensities

Browser-based capture is 10–100× the cost of a raw HTTP fetch. No amount of
cleverness makes 155k sites × full behavioral traces × high frequency cheap.
The scheduler (§9) allocates across three tiers:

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

### 5.4 Storage: keyframes and delta chains

Any historical version reconstructs as `baseline + delta chain`, with periodic
checkpoints (video-keyframe style) bounding reconstruction cost. Raw bytes
remain in the cold tier under content-defined chunking, so **exact replay is
always possible** and canonicalization remains re-derivable.

> **Canonicalization is a lossy editorial act.** A bug in it silently corrupts
> what "changed" means forever after. Therefore: canonicalizer version is
> recorded per delta, and the raw tier must always permit re-derivation.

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
document beats an unsigned photocopy. This is the web-native form of fixity and
authenticity — concerns archival science already treats as central.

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

### 7.3 Posture — how the object was served and defended

Capture-time-only, cheap, remarkably stable across cycles (so it diffs
beautifully and costs almost nothing in a delta-native store), permanently lost
if not captured.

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
  "mixed_content": [], "redirect_chain": ["http://…","https://…"],
  "third_party_origins": [
    { "origin": "https://cdn.example", "requests": 4,
      "blocking_ms": 120, "types": ["script","font"] }
  ]
}
```

### 7.4 Quality — full Lighthouse audit results

**Store the complete LHR JSON**, not just the headline scores. It is a few
hundred KB, highly repetitive across cycles, and dedups naturally in the
content-addressed cold store. Extract typed facts into the graph; drill to the
full report for receipts.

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
will change. Version-pin ruthlessly (§11).

### 7.5 Derived verdicts — NOT part of the record

Risk verdicts are produced by joining recorded observations against an
**external oracle** whose contents change independently. They live in a
recomputable layer with their own clock.

#### The two-clock model

| Fact | Clock | Changes when |
|---|---|---|
| Version fingerprint | **Crawl clock** | The site changes |
| CVE-match verdict | **Disclosure clock** | The vulnerability database changes |

> A WordPress 6.4.2 install that was "clean" in January becomes "vulnerable to
> CVE-2026-XXXX" in March **with zero bytes changed on the site.**

The archive records both clocks, enabling a metric no one currently produces:
**mean time-to-patch across a national web**, and *exposure windows*
("how long was site X exposed to a known CVE before patching").

**Bind to external vulnerability oracles — do not build one.** wp-safety.org
(55k+ plugin CVE corpus), WPScan, OSV, national CVE feeds are maintained by
teams whose full-time job that is. Treat the vuln DB as a pluggable oracle with
recorded version + timestamp. A risk verdict is meaningful **only** when paired
with the oracle snapshot that produced it. Curating a CVE corpus is a tar pit
orthogonal to the novel contribution.

---

## 8. The Temporal Graph (BraneDB)

### 8.1 Entity model

```
company:1234567-8          PRH business ID — registry facts
domain:acme.fi             registration, DNS, TLS, posture
page:acme.fi/palvelut      per-URL content, lifecycle DOMs, LHR
tol:62010                  industry classification
tech:wordpress@6.4.2       versioned technology node
cve:CVE-2026-XXXX          vulnerability node
org:ncsc-fi                actors, registrars, hosts
```

### 8.2 Edges (auto-extracted from document arrays)

```
company  -owns->                domain      (confidence-scored, §8.3)
company  -classified_as->       tol
domain   -hosted_on->           asn / provider
domain   -serves->              page
page     -links_to->            page | domain
page     -loads_script_from->   domain
page     -posts_form_to->       domain
domain   -uses->                tech
tech     -affected_by->         cve
```

### 8.3 The join is the hard part

`company -owns-> domain` is where most proprietary value concentrates, and it
is imperfect: Traficom's `.fi` registry gives holders, PRH gives the company
registry, but holder names ≠ registered names, agencies register on behalf of
clients, and parked domains abound. Corroborate with TLS cert SANs, DNS
records, and site content; **store a confidence score on the edge**; treat
resolution as its own pipeline stage with its own evaluation.

### 8.4 Temporal semantics

- **Snapshot** per crawl cycle → a *brane*
- **Delta** between snapshots → a *string* (the change event stream)
- **Ghost nodes** = disappearance, soft-deleted but queryable — the sleeper
  feature: vanished sites, removed product pages, lapsed domains are precisely
  the distress/bankruptcy/acquisition signals FBTG+ needs ground truth for
- **PageRank** over the inter-domain link graph → a national B2B authority
  ranking that does not currently exist
- **Facets** on TOL / region / tech / posture for landscape queries

### 8.5 Queries the design unlocks

```
Which of the 155k sites gained a new external script origin this cycle?
Which companies in TOL 62010 added AI messaging this quarter?
Which sites dropped Google Analytics after the Schrems rulings?
Show every .fi site loading from <newly-shady-origin>, and when it appeared.
What did Finnish SaaS companies claim about AI in Q3 2026?
Which sectors adopted llms.txt first, and how fast did it diffuse?
What was the mean time-to-patch for CVE-2026-XXXX across .fi?
```

The workflow: **BraneDB delta flags the anomaly → warm tier shows the exact
line → cold tier proves the bytes.**

### 8.6 Scale constraints (engineering reality)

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

### 8.7 Is git still in the picture?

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

## 9. Change-Driven Scheduling

The scheduler is the budget allocator across capture tiers (§4.1) and the
system's central novel mechanism.

```
for each page:
    predicted_change  = f(history of change events,
                          churn mask volatility,
                          sector/platform priors,
                          external signals: CT log, DNS, feed, sitemap)
    observed_signal   = T0 probe result (ETag / Last-Modified / feed / lastmod)

    if observed_signal or predicted_change > θ_render:   → T1 render
    if risk_profile > θ_behavioral:                      → T2 behavioral probe
    else:                                                → probe only
```

Properties:

- **Adaptive temporal grain** — fine exactly where history is being made
- **Polite by construction** — expensive fetches only where change is real
- **Self-improving** — every cycle refines the per-page change model

Random re-baselining (a small fraction of pages force-rendered regardless of
prediction) guards against both model drift and adversarial exploitation of
predicted stability.

---

## 10. The AI Layer: Machine-Assisted Appraisal

**Everything runs locally.** Cloud dependence would disqualify the system as
preservation infrastructure and break the offline-corpus requirement.

### 10.1 Model stack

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

### 10.2 The four archival functions

Framing the AI contribution in archival science's own vocabulary — this is the
paper-worthy framing, because **appraisal** is *the* loaded term of art in the
field:

| Function | Machine assistance |
|---|---|
| **Selection** | The learned change model decides what to crawl next (§9) |
| **Appraisal** | Judge whether a change is *meaningful* — the exact capability IIPC researchers are asking for |
| **Description** | Generated summaries, entity graphs, manifests as first-class archival metadata |
| **Access** | RAG over the temporal graph instead of a URL box |

### 10.3 Triage taxonomy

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

### 10.4 Context assembly

BraneDB graph expansion assembles the triage prompt: company node + domain
edges + prior cycle summary + prior incident tags + before/after canonical DOM +
manifest diff. With 256K context this fits **without pre-chunking** — the
archive's own graph is what makes the model's judgment well-informed.

---

## 11. Reproducibility and Provenance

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
                        "prompt_version": "appraise-v7" }
  },
  "capture_context": {
    "viewport": "1366x768", "locale": "fi-FI", "tz": "Europe/Helsinki",
    "user_agent": "…(+contact URL)", "robots_posture": "allowed",
    "consent_state": "dismissed"
  }
}
```

**Why this is load-bearing:**

- A Lighthouse upgrade otherwise looks like a **national simultaneous
  regression of 155k websites**.
- A canonicalizer bug otherwise silently redefines "changed" for all history.
- A CVE verdict without its oracle snapshot is unfalsifiable.

**Consequence:** cross-version comparisons are suspect by default. Either pin
versions per cycle-era, or model version transitions explicitly as events.

### 11.1 Schema commitment

Posture facts in the record mean committing to a **stable, versioned,
documented schema** — unlike derived layers, it cannot be silently redesigned,
because old captures must stay readable. Budget for a spec document and a
migration policy.

### 11.2 WARC placement

Standards give legitimate homes for this, so posture can travel inside
compliant exports rather than a parallel format nobody can read:

- `warcinfo` → capture context, tool versions
- `metadata` records associated to a response → derived-at-capture facts
- WACZ → signing, packaging, portable replay

This matters if an institution (e.g. Kansalliskirjasto) is ever to ingest the
output.

### 11.3 Fair-trade provenance

Consent ledger, robots posture at capture time, license signals, and signed
WACZ exports make this the antithesis of the Common Crawl mess: a corpus whose
**right-to-use is recorded per document**, at exactly the moment the
training-data world is desperate for one.

---

## 12. Access Tiers, Ethics, and Disclosure

The version+CVE join is a defender's dream **and** an attacker's shopping list.
This is the most sensitive layer in the system and needs first-class access
rules, not a footnote.

| Tier | Contents | Audience |
|---|---|---|
| **Public** | Aggregated, cohort-level statistics ("34% of TOL 62 sites run EOL PHP"); adoption curves; the research dataset with per-company vulnerability records removed | Open |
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

> "We detected your site serving a skimmer before you did" is a compelling B2B
> door-opener. It is also the exact capability that must never be published as
> a list.

---

## 13. Evaluation Plan

The claims are empirical. Each has a measurable comparison against a named
incumbent.

### 13.1 Headline metrics

| Metric | Definition | Why it matters |
|---|---|---|
| **Bytes per observation** | Mean stored bytes per page-observation | Direct test of Inversion 1 |
| **Temporal resolution at fixed budget** | Observations/page/year per TB | The headline: resolution bought by delta storage |
| **Fetch-to-novelty ratio** | Bytes fetched ÷ bits of semantic novelty captured | Information-theoretic efficiency of the scheduler; also the politeness metric |
| **Change recall vs. cadence** | Fraction of true semantic changes a monthly/annual snapshot regime **misses** | Quantifies what the current field cannot see |
| **Appraisal precision/recall** | Machine vs. human archivist labels on meaningful-change judgments | Core AI claim; skimmer/defacement subset reported separately |
| **Replay fidelity** | Reconstructed (baseline+deltas) vs. stored raw; and vs. Wayback replay of the same URL/date | Proves delta storage is lossless where it claims to be |
| **Join accuracy** | `company -owns-> domain` precision/recall against manually verified sample | Gates every business-facing claim |

### 13.2 Head-to-head comparisons

| Dimension | Wayback / IA | Common Crawl | HTTP Archive | Kansalliskirjasto FWA | **Seismograph** |
|---|---|---|---|---|---|
| Content preserved & replayable | ✅ | partial (truncated) | ❌ (HAR only) | ✅ | ✅ |
| JS-rendered capture | partial | ❌ | ✅ | partial | ✅ (+ lifecycle stages) |
| Population completeness (`.fi` LLCs) | opportunistic | opportunistic | top-sites sample | ✅ national | ✅ complete + registry-joined |
| Temporal resolution | irregular | per-crawl, discontinuous | monthly | ~annual | **adaptive, up to daily** |
| Per-page temporal continuity | weak | ❌ | ✅ | ✅ | ✅ |
| Semantic change detection | ❌ | ❌ | ❌ | ❌ | ✅ |
| Queryable beyond URL lookup | ❌ | ❌ | ✅ (SQL) | ❌ | ✅ (graph + semantic + temporal) |
| Disappearance modeled | ❌ | ❌ | ❌ | ❌ | ✅ (ghosts) |
| Posture/TLS/DNS recorded as facts | incidental | ❌ | partial (headers) | incidental | ✅ first-class |
| Tech fingerprints, longitudinal | ❌ | ❌ | ✅ | ❌ | ✅ + versioned + CVE-joined |
| Lighthouse incl. agentic | ❌ | ❌ | ✅ | ❌ | ✅ (full LHR, delta'd) |
| Per-document provenance/consent | ❌ | ❌ | ❌ | legal deposit | ✅ ledger |
| Offline / sovereign operation | ❌ | ❌ | ❌ | ✅ | ✅ |

### 13.3 Concrete experiments

1. **Compression frontier.** Re-encode N months of the pilot corpus as
   (a) full snapshots, (b) WARC + revisit dedup, (c) CDC dedup,
   (d) canonical + typed deltas. Plot storage vs. temporal resolution.
   *The crossover curve is the systems paper's headline figure.*
2. **Missed-change study.** Run daily capture on a stratified sample; subsample
   to monthly and annual. Measure what fraction of appraised-meaningful changes
   each coarser cadence loses. *Directly quantifies the national-archive gap.*
3. **Scheduler ablation.** Fixed-cadence vs. probe-driven vs. learned-model
   scheduling at equal request budget; measure change recall and requests per
   captured change.
4. **Appraisal agreement.** 1–2k human-labeled diffs (multi-annotator, κ
   reported); Gemma 4 with/without thinking mode, with/without graph context.
5. **Query capability battery.** ~30 real analyst questions (§8.5); score
   answerable / partially / not for each incumbent system. *Qualitative but
   devastating.*
6. **Replay round-trip.** Reconstruct k random historical versions from delta
   chains; byte-compare against cold-tier raw; report exact-match rate and
   failure taxonomy.
7. **Security-detection case study.** Retrospective: known Finnish incidents in
   the window — would the pipeline have caught them, and how early?
8. **Finnish NLP eval.** Embedding and appraisal quality on Finnish B2B content
   vs. English baseline; report the gap honestly.

---

## 14. Research Program

Three papers, one pipeline, each landing on a **documented** gap.

### Paper 1 — Systems
**Venue:** VLDB / JCDL / WebSci
**Title (working):** *Event-Sourced Web Archiving: Trading Snapshot Redundancy for Temporal Resolution*

Architecture + the compression/resolution frontier, measured on 155k `.fi`
sites. Delta compression and CDC are mature in storage research; **they have
never been composed into an archive with semantic canonicalization above them
and a temporal graph on top.** Contribution: the composition, and the first
measurement of a national web's semantic change rate.

### Paper 2 — Dataset & Benchmark
**Venue:** NeurIPS Datasets & Benchmarks
**Title (working):** *FBTG+ / FIN-WEB-Δ: A Fine-Grained Temporal Web Change Corpus with Appraisal Labels*

The gold-standard dataset the semantic-change community says it lacks:
fine temporal resolution, human-verified meaningful-change labels, multi-modal
(content + posture + quality + composition), complete national population, with
ground-truth business events (bankruptcies, acquisitions, status transitions)
from PRH. Upgrades the existing FBTG+ draft with the change-event layer.

### Paper 3 — IR / Digital Libraries
**Venue:** SIGIR / TPDL / IIPC WAC
**Title (working):** *Machine-Assisted Archival Appraisal: Can a Local Model Decide What the Web Should Remember?*

Can a consumer-GPU local model match human archivists on meaningful-change
judgments? Precision/recall against labeled diffs, with the
skimmer/defacement subset as the high-stakes tail. Framed in archival science's
own vocabulary (selection/appraisal/description/access), which is where it will
land hardest.

### Spin-offs

- **Security:** national mean-time-to-patch and CVE exposure windows —
  a metric no CERT currently produces
- **Web measurement:** the agentic-web adoption curve (llms.txt, WebMCP) across
  a complete national domain, captured contemporaneously
- **Economics/IS:** does web-quality trajectory predict business distress?
  (testable against PRH ground truth)

---

## 15. Risks and Open Questions

| Risk | Mitigation |
|---|---|
| **Canonicalization is lossy and version-fragile** | Raw tier always permits re-derivation; canonicalizer version per delta; round-trip tests in CI |
| **Replay fidelity for JS-heavy sites** | Field-wide hard problem; lifecycle-stage capture improves on the status quo but does not solve it — scope honestly |
| **Churn masks are adversarially gameable** | Random re-baselining of masked regions; mask-volatility itself monitored as a signal |
| **Anti-bot blocking of archival crawlers** | Politeness by construction, contactable UA, institutional partnership as legitimacy signal |
| **Fingerprint bias** (hardened sites unfingerprintable) | Confidence scores; `unknown ≠ safe`; report coverage explicitly in any statistic |
| **Lighthouse/oracle version drift** | Full producer versioning (§11); pin per cycle-era; model transitions as events |
| **Agentic Browsing category is experimental** | Expect check-set churn; store the raw LHR so re-derivation survives redefinition |
| **HNSW rebuild cost at scale** | Coarse-first embedding strategy + Matryoshka dims; persisted HNSW as an engine roadmap item |
| **Vulnerability data is dual-use** | Access tiers (§12); coordinated disclosure; aggregate-only publication |
| **Scope creep** | The recoverability criterion (§6) is the arbiter — it either survives the test or it is a derived surface |
| **Sustainability** (IIPC's own top concern) | Commercial monitoring products fund the archive; the archive is the product's moat |

### Open questions

1. Optimal embedding granularity — site-level first, but where exactly does
   page-level embedding start paying for itself?
2. Does lifecycle-stage diffing earn its complexity, or is `hydrated` alone
   ~as good for 95% of pages?
3. Is git worth keeping once BraneDB deltas mature?
4. What is the right keyframe interval for delta chains?
5. Can appraisal labels be bootstrapped semi-supervised from cheap signals
   (edit distance, structural distance) to cut human labeling cost?
6. Legal footing for behavioral (T2) probing of checkout flows — where exactly
   is the line between security research and unauthorized testing?

---

## 16. Roadmap

**Phase 0 — Prototype (1 site, then 100)**
Playwright lifecycle capture + rrweb stream + canonicalizer + BraneDB temporal
index. Deliverable: **the real compression ratio**, and whether lifecycle-stage
diffing earns its complexity. Everything else is gated on these numbers.

**Phase 1 — Fact layers**
Posture, fingerprints, full LHR (incl. agentic), schema v1 frozen and
documented. Provenance envelope implemented end to end.

**Phase 2 — Pilot corpus (155k)**
Registry join (PRH + Traficom), full graph, snapshot cadence, PageRank,
facets. Storage frontier measured for real.

**Phase 3 — Scheduler + appraisal**
Change model, tiered capture, Gemma 4 triage, cycle reports. Scheduler ablation
runs here.

**Phase 4 — Research + institutional**
Labeled dataset, three papers, Kansalliskirjasto conversation, NCSC-FI
disclosure channel, WACZ export path.

**Phase 5 — Products**
Continuous vulnerability-exposure monitoring, accessibility-compliance
monitoring (EAA has applied since June 2025 — temporal evidence of *when*
a site fell out of compliance is uniquely ours), competitive intelligence,
offline sovereign corpus.

---

## Appendix A — One-line pitches

**For a grant application:**
> Today we photograph the web once a year. This system gives it a seismograph —
> a continuous, appraised, queryable record of every meaningful tremor, at a
> fraction of the cost, built so the archived can consent and the archive can
> answer questions.

**For an academic abstract:**
> We show that web archiving cost scales with *semantic change rate* rather
> than corpus size × frequency, and that a local model can perform archival
> appraisal at national scale.

**For a customer:**
> We know what every Finnish company's website said, ran, and exposed — every
> day, not every year.

**For an institution:**
> The same capture that preserves the page also records how it was served,
> what it was built from, and how well it worked — and none of that is
> recoverable if you don't record it today.

---

## Appendix B — Related work anchors

- **WARC / ISO 28500**, IIPC deduplication spec (documented `revisit`
  limitations for spatial duplicates)
- **Wayback architecture** — CDX two-level index, range-requested WARC payloads
- **Common Crawl** — 2026 legitimacy disputes; fetch truncation thresholds
- **HTTP Archive / Web Almanac** — monthly 15M+ sites, Lighthouse + Wappalyzer +
  WebPageTest → HAR in BigQuery (closest prior art; measurement, not preservation)
- **Kansalliskirjasto Finnish Web Archive** — 300+ TB, annual domain harvest,
  legal-deposit-workstation access
- **FastCDC** and delta-compression literature (Ddelta, Edelta, chunk-context
  resemblance detection)
- **InterPlanetary Wayback (ipwb)** — IPFS-based dedup for WARC records
- **Memento** — temporal access standardization
- **Semantic change detection** — UK Web Archive work; documented lack of
  fine-resolution gold-standard datasets
- **IIPC WAC 2026** — anti-bot collateral damage, sustainability, AI-assisted
  discovery
- **Lighthouse 13.3** — Agentic Browsing category (llms.txt, WebMCP,
  accessibility tree, CLS)
- **Wappalyzer**, **wp-safety.org**, **WPScan**, **OSV** — fingerprint and
  vulnerability oracles

---

*Related internal documents:* `temporal-graph-rag.md` (BraneDB temporal model),
`../papers/04-arxiv-fbtg-dataset.md` (FBTG+ dataset draft),
`../papers/08-arxiv-temporal-web-graphs.md` (Temporal Web Graphs draft).
