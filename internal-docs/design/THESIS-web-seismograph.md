# Change-Relative Storage and Adaptive Observation for Web Archives

### The Web Seismograph — thesis summary

**Version 0.3 · July 2026 · ~15 minute read**

> Companion to [`DESIGN-web-seismograph.md`](./DESIGN-web-seismograph.md), the
> full architecture and delivery spec. **This document is the argument.** It
> states what is claimed, what is deliberately not claimed, and what would prove
> it wrong.

> **On the framing.** Earlier versions titled this *"Preservation Cost as a
> Function of Semantic Change"* and stated a design *theorem*. Both were wrong.
> The quantity is not semantic, it is canonical; it is not a property of the web
> but of the web **as observed under a policy**; and nothing here is proved, so
> nothing here is a theorem. What remains is a measurement-and-systems study with
> a falsifiable hypothesis — narrower, and considerably more defensible.

---

## 1. The gap

Four systems hold the world's memory of the web. Stated precisely, because
overclaiming here has been a recurring failure of earlier drafts:

- The **Internet Archive** indexes `(url, date) → bytes`. Excellent at replay;
  it cannot answer questions that aren't addressed by URL.
- **Common Crawl** samples broadly, but successive crawls are discontinuous —
  there is little per-page history to speak of.
- **HTTP Archive** *does* retain response bodies and execution traces alongside
  its monthly Lighthouse and technology data. The honest distinction is not
  "measures without preserving" but that it is **not designed or operated as a
  provenance-complete, preservation-grade replay archive** with per-page
  continuity and bounded capture gaps.
- **National legal deposit** — Finland's archive holds 300+ TB covering roughly
  600,000 websites in an annual domain harvest, accessible only from
  legal-deposit workstations. *Whether storage cost is the binding reason for
  annual cadence is our hypothesis to investigate, not an established fact.*

None offers cryptographic tamper-evidence as a routine property, though this is
not untouched ground either: WACZ supports package digests and optional signing,
and archival-fixity work such as ARCHANGEL predates us.

**The shared assumption worth testing** is that an archive is a sequence of
snapshots, so cost scales with cohort size × capture frequency. Under it, annual
harvesting is not a choice but arithmetic.

## 2. The hypothesis

Two claims, deliberately separable so that one can fail without the other.

> **(A) Scheduling.** For a defined cohort, canonicalizer, resource-budget
> vector and maximum-render-gap policy, an observation policy using
> change-indicating signals can reduce **expected render work** relative to *the
> best nonadaptive policy satisfying the same coverage constraints* — when those
> signals carry predictive information and the floors leave allocative slack.

> **(B) Encoding.** On the resulting capture stream, change-relative canonical
> encoding can reduce **canonical storage** relative to independently compressed
> full canonical captures — when observed canonical transitions are sufficiently
> sparse, *net of keyframe, index, manifest and dictionary overhead*.

> **Excluded from both.** Raw-evidence storage, probe traffic and metadata remain
> governed by raw-byte novelty and observation count. They are measured, not
> bounded by change.

Note what changed. The comparator in (A) is no longer "daily full snapshots" —
that is dramatic but does not hold service constant. It is the **best
nonadaptive policy offering the same maximum-gap guarantees**. The resulting
factor is smaller and defensible.

## 3. The quantity is policy-dependent — and that is the hardest problem here

An archive does not observe a continuous state trajectory. It sees a page only
at times its own scheduler chose. Therefore:

- A page going `A → B → A` between two renders records **no transition**.
- A page going `A → B → C` between two renders records **one** transition, not two.
- Observed transition *count* and *volume* both depend on when we looked.
- And because the scheduler looks more often where it predicts change,
  **the measurement process is endogenous to the thing being measured.**

So there is no such thing as "the canonical change rate of the corpus" that we
could go and measure. There is only `V_{v,π}(T)` — observed canonical transition
volume under canonicalizer `C_v` and observation policy `π`. Every quantity in
this program carries both subscripts, and any claim to have measured a corpus
property without them is false.

**This is why the evaluation needs a randomized observation design, not merely a
careful one.** A stratified **sentinel panel** rendered on a fixed high-frequency
schedule *independent of predictions*, a known random exploration fraction, and
recorded selection probabilities for every action, so population estimates can be
recovered by inverse-probability weighting rather than assumed. A dense subpanel
estimates how long changes persist; synthetic canaries with known onset and
duration measure detection directly.

And a daily reference panel is **not ground truth** — it is a daily-observed
reference. "Monthly crawling misses X%" can only ever mean "X% of transitions
observed by the daily reference," unless persistence is independently estimated.

**Related limit:** a change invisible to cheap signals, or shorter-lived than
the render gap, may never be observed at all — and the archive cannot know it
occurred. The guarantee offered is **expected detection bounded by the maximum
observation gap**, never complete detection. This is a property of discrete
sampling, not of our implementation.

## 4. What follows

**Adaptive observation under hard coverage floors.** Every page has a guaranteed
maximum interval between full renders, by risk class. The scheduler may make
observation *more* frequent, never less. Without that constraint the system is a
cache-refresh optimizer rather than an archive — and it would systematically
stop observing exactly the profile that matters most: a site compromised once,
then quiet.

**Change-relative canonical encoding**, with canonicalization producing two
channels rather than one: a *stable-analysis* channel where known churn is
normalized so diffs are legible, and an *evidence* channel where all raw
differences, origins and resource hashes remain visible. Treating render
nondeterminism purely as noise would discard evidence and hand attackers a blind
region.

**A four-class provenance taxonomy**, replacing an earlier binary that strained
at the edges:

| Class | Examples | Preservation consequence |
|---|---|---|
| Received source evidence | HTTP bodies, headers, DNS, TLS | Capture-time only; preserve |
| Environment-bound representations | Screenshots, hydrated DOM, traces, runtime timings | Not reproducible without the producing environment; preserve as evidence |
| Deterministic derivatives | Text extraction, canonical forms, hashes, sketches | Recomputable given preserved code and inputs |
| Interpretations | Fingerprints, CVE matches, model labels, appraisal | Regenerable; never evidence |

The operating rule — *if it cannot be re-derived later, record it* — remains
useful, and is best sold as a clear **operationalization** rather than a new
archival principle.

**Coverage violations and policy decisions are archival facts.** When budget
cannot satisfy the floors, the system degrades in a stated order and *records the
violation*. An archive that documents its own gaps is worth more than one that
hides them.

## 5. Novelty, bounded honestly

Adaptive refresh scheduling has substantial prior art; change-centric storage of
web and XML versions goes back at least to the Xyleme work; resemblance-based
delta encoding has been evaluated across web collections; two-tier
raw-plus-browser crawling predates this; and cryptographic integrity for archives
exists in WACZ signing and fixity research.

What appears genuinely unmeasured is the **specific combination**:

- canonical **transition volume and persistence** — not byte checksums or
  page-change frequency — for a registry-defined national business-web cohort;
- an archival scheduling objective combining adaptive observation with
  **explicit maximum-gap constraints**;
- an end-to-end system recording **policy decisions and coverage violations as
  archival facts**;
- raw novelty and canonical deltas evaluated on **the same capture stream**;
- a labelled temporal-change dataset tied to **registry events**.

That is sufficient. The absolute claims — "nobody," "first," "never measured" —
are unnecessary and vulnerable.

## 6. The cohort

There were **309,714 Finnish limited liability companies** in the Trade Register
on 9 January 2026. A ~155,000-site cohort is therefore roughly half the company
population, and the shortfall is **selection to be modelled, not a caveat to be
mentioned**: probability of having a findable domain, join accuracy, probability
of a functioning site, capture availability, and the sector and size biases in
all of the above.

Per site we track a bounded panel of pages — a sample, not the complete website.
The panel is also **time-varying**: pages appear and disappear, so `N` is not a
fixed set and page-level rates conditioned on initial discovery would carry
survivorship bias. Admission and retirement rules, and a rediscovery cadence, are
part of the design.

What the cohort buys is a real denominator and a join to registry ground-truth
events — bankruptcies, acquisitions, status changes — which is what turns a web
corpus into a labelled longitudinal dataset.

## 7. Evidence plan

Phase 0 is **theorem-revision, not implementation validation**, and is five
workstreams rather than a site count:

1. **Cohort and coverage audit** — sample from the PRH company population and
   estimate each stage of the funnel, producing a population-flow diagram and
   inclusion weights.
2. **Dense sentinel study** — a stratified panel observed independently of
   predictions, with a high-frequency subpanel, measuring transition persistence,
   `A→B→A` reversions, probe recall by change class, conditional-GET body-return
   rates, mask failures, and cost distributions at p50/p95/p99. **Sample size by
   power analysis**, not convenience.
3. **Randomized policy trial** — site-level randomization across floor-only,
   classical change-rate refresh, a modern noisy-signal policy, our heuristic,
   and learned-plus-floors, at constant resource vector and identical maximum-gap
   guarantees.
4. **Storage frontier on one common capture stream** — compressed snapshots,
   WARC revisit, chunk dedup, temporal deltas, cross-object resemblance deltas,
   and combinations, *including* keyframe, index, manifest and dictionary
   overhead, reconstruction latency and corruption blast radius. Testing all
   encodings on identical observations separates storage effects from scheduler
   effects.
5. **Governance and integrity from the start** — legal and ethics review before
   behavioural probing or vulnerability inference, and append-only commitments
   beginning during the sentinel study, since integrity cannot be added
   retroactively to early captures.

## 8. If it holds

A registry-defined national business-web archive with **auditable bounds on
observation gaps**, at materially lower render and canonical-storage cost than
the equivalent-guarantee nonadaptive policy — queryable as a temporal graph,
tamper-evident, running offline on a single rack.

And a second output that may outlast the system: the first dataset measuring
**canonical transition volume and persistence** across a national business-web
cohort, joined to registry events.

> **What this is not.** It is not proof that preservation cost generally scales
> with semantic change. It is a measurement and systems study of how much
> adaptive observation and change-relative encoding can reduce the cost of
> preserving a defined web cohort while maintaining explicit, auditable bounds on
> observation gaps.

---

*Full architecture, cost model, threat model, failure analysis and delivery plan:
[`DESIGN-web-seismograph.md`](./DESIGN-web-seismograph.md).*
