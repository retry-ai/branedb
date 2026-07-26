# Change-Relative Storage and Adaptive Observation for Web Archives

### The Web Seismograph — thesis summary

**Version 0.7 · July 2026 · ~15 minute read**

> Companion to [`DESIGN-web-seismograph.md`](./DESIGN-web-seismograph.md), the
> full architecture and delivery spec. **This document is the argument.** It
> states what is claimed, what is deliberately not claimed, and what would prove
> it wrong.

> **What this is, and what Finland is.** The contribution is a **method** —
> an archival architecture and a measurement protocol for adaptive web
> preservation. The Finnish business web is the **control**, not the product: a
> bounded population with a complete registry denominator and an existing
> legal-deposit archive to compare against. You cannot measure how much a web
> changes without a population to measure it in, and "the web" has no
> denominator. Finland supplies the first parameter set; §7 states what a second
> cohort would need to reproduce it.

> **On the framing.** Earlier versions titled this *"Preservation Cost as a
> Function of Semantic Change"* and stated a design *theorem*. Both were wrong.
> The quantity is not semantic, it is canonical; it is not a property of the web
> but of the web **as observed under a policy**; and nothing here is proved, so
> nothing here is a theorem. What remains is a measurement-and-systems study with
> a falsifiable hypothesis — narrower, and considerably more defensible.

---

## 1. The gap

**No web archive can tell you how long it might have been since it last looked
at a given page.** That is the gap, and it is not about frequency — it is about
*guarantees*.

Existing archives allocate capture two ways, and neither yields a bound:

- **By popularity and seeding** (Internet Archive). Capture frequency varies
  enormously per site: prominent sites can be captured many times a day, while
  obscure pages may sit months or years between captures, depending on which
  crawl lists, partner crawls or user submissions happen to reach them. Coverage
  is often excellent — but it is *emergent*, unstated, and unbounded for any
  particular page. Nobody, including the archive, can say what the maximum gap
  for a given URL is or was.
- **By uniform domain sweep** (national legal deposit). Every site in the domain,
  on a coarse cycle — Finland runs an annual domain harvest. Bounded in
  principle, but the bound is a year, and it is the same bound for a dormant
  brochure page and an active commerce site.

So the long tail — where essentially every SMB lives — gets sparse, irregular
coverage from the first and coarse coverage from the second. **Neither offers a
stated, auditable per-page bound, and neither allocates by change.**

Four systems hold the world's memory of the web. Stated precisely, because
overclaiming here has been a recurring failure of earlier drafts:

- The **Internet Archive** indexes `(url, date) → bytes`, at enormous scale and
  with genuinely adaptive, popularity-driven cadence. Two limits matter here: it
  cannot answer questions that aren't addressed by URL, and per-page observation
  gaps are neither bounded nor stated.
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

**None of this is a Finnish problem.** It is the standing architecture of web
preservation worldwide. The alternative — allocate capture by *observed change*
rather than by popularity or uniform sweep, over a *defined population*, with a
*stated bound* on every page's observation gap — has never been built or
measured, because measuring it requires a controlled population with a
denominator that global crawls cannot provide.

## 2. The hypothesis

> **(A) Scheduling — fixed-budget form.** Subject to **identical maximum-gap
> constraints and the same resource-budget vector**, an adaptive observation
> policy detects **greater risk-weighted transition utility** than the best
> nonadaptive policy.
>
> *Dual (fixed-utility) form:* subject to identical gap constraints and a
> pre-specified detection-utility target, an adaptive policy requires less render
> work than the best nonadaptive policy reaching the same target.

> **(B) Encoding.** On the resulting capture stream, change-relative canonical
> encoding yields **lower total physical storage** than strong snapshot
> baselines — conditional on measured transition properties, and counting
> keyframes, indexes, dictionaries, manifests and fragmentation.

> **Excluded from both.** Raw-evidence storage, probe traffic and metadata are
> governed by raw-byte novelty and observation count. They are measured, not
> bounded by change.

### Why (A) had to be restated

Earlier drafts claimed adaptive scheduling *reduces render work* relative to the
best nonadaptive policy with the same coverage guarantees. **That is false by
construction.** If the only service constraint is a maximum render gap, the
cheapest valid nonadaptive policy is *render each page exactly when its floor
expires* — which is render-minimal by definition. Any policy that also honours
the floors and additionally reacts to signals can only perform **more** renders,
never fewer.

The claim was refutable from its own definitions, without running anything.

The corrected framing makes the actual mechanism visible. Both policies must
satisfy the floors, so floor cost is common. The real question is how to allocate
the **surplus budget above that floor minimum**:

| Policy | Allocation of surplus |
|---|---|
| Floor-only | None — surplus unspent, detection limited to floor cadence |
| Nonadaptive with surplus | Uniform or fixed-prior extra renders |
| **Adaptive** | Extra renders steered by change-indicating signals |

So adaptivity is a claim about **allocative efficiency of surplus budget**, not
about doing less work. That is exactly what the randomized trial measures, and it
is falsifiable: if cheap signals carry no predictive information, adaptive
allocation performs no better than uniform allocation of the same surplus.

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

**This is why the evaluation needs a randomized observation design.** But
randomization plus inverse-probability weighting is **necessary and not
sufficient**, and earlier drafts implied otherwise. IPW corrects unequal
*selection* when the outcome is observable once selected. It cannot reconstruct
an event that occurred and reverted between observations, and it does not by
itself handle interval censoring, merged transitions, duration-dependent
detection, panel discovery and survivorship, or failed and blocked captures.

There is also a hard technical limit: **floor renders are deterministic**, so
their selection probability is 0 or 1. Positivity fails, and design-based
weighting is simply invalid for floor-driven observations. Only the randomized
exploration fraction and the sentinel panel support design-based inference at
all.

Estimands must therefore be separated by what the observation process can
actually support:

| Tier | Examples | Method | Status |
|---|---|---|---|
| **Design-estimable** | Outcomes on the randomized sentinel panel; exploration-fraction quantities | Design-based weighting | Defensible as population estimates |
| **Model-assisted latent** | Transient-event incidence; true transition count behind merged observations | Interval-censored duration models, calibrated by canaries | Model-dependent; report sensitivity, never as fact |
| **Policy-relative descriptive** | `V_{v,π}(T)` itself | Direct measurement | **Not a corpus property.** Comparable only across identical `π` |

A daily reference panel is **not ground truth** — it is a daily-observed
reference. "Monthly crawling misses X%" can only mean "X% of transitions observed
by the daily reference," and absolute statements require the model-assisted tier
with its uncertainty attached.

**Related limit:** a change invisible to cheap signals, or shorter-lived than
the render gap, may never be observed at all — and the archive cannot know it
occurred. The guarantee offered is **expected detection bounded by the maximum
observation gap**, never complete detection. This is a property of discrete
sampling, not of our implementation.

## 4. What follows

**Adaptive observation under coverage floors.** Every page has a bounded interval
between full renders, by risk class; the scheduler may make observation *more*
frequent, never less. Without that constraint the system is a cache-refresh
optimizer rather than an archive — it would stop observing exactly the profile
that matters most: a site compromised once, then quiet.

**But "guarantee" is too strong, and three different gaps must not be conflated:**

| Gap | Controlled by | Guaranteed? |
|---|---|---|
| **Scheduled-attempt gap** | The policy alone | **Yes** — this is the only hard bound |
| **Successful-observation gap** | Capture success, target accessibility, blocks, timeouts | No — bounded only under stated assumptions |
| **Detection delay** | The above, plus transition persistence and probe visibility | No — unbounded for transient or probe-invisible transitions |

A persistent, visible transition has a bounded detection delay *conditional on
successful capture*. A transient one has no such bound at all.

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

## 6. Why Finland is the control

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

What the cohort buys is what a controlled experiment needs: a **real
denominator**, a **join to registry ground-truth events** (bankruptcies,
acquisitions, status changes), and an **existing annual legal-deposit archive of
the same domain** to compare observation regimes against. No global crawl offers
any of the three.

### What generalizes, and what is a Finnish parameter

Claiming a general method obliges us to say which findings transfer.

| Universal — the method | Finland-specific — the parameters |
|---|---|
| The estimand is observation-policy-dependent (§3) | The measured transition volume and persistence distributions |
| The recording rule and four provenance classes | Template homogeneity, which sets how much spatial dedup pays |
| Coverage floors and the three-gap taxonomy | Probe recall, which depends on the hosting and CMS mix |
| The adaptive-observation formulation | Registry join quality — Finnish open company data is unusually good |
| The sentinel-referee measurement design | The legal regime, and the robots-exclusion rate |
| The storage tier design (Appendix B) | Language, affecting only the NLP components |

**A second cohort needs:** a registry or equivalent population frame, a
domain-level denominator, capture consent or legal basis, and one high-frequency
sentinel panel. Nothing else in the method is Finland-shaped. Roughly 190
national libraries have the first two already.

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

**A method other archives can run, and one cohort that proves it.** Concretely:
an archive with **auditable bounds on scheduled observation gaps**, detecting
materially more risk-weighted change than an equivalent-budget nonadaptive
policy — queryable as a temporal graph, tamper-evident, and running offline on
hardware in the order of a single rack *under an explicitly stated capture
policy*.

The transferable output is not the Finnish archive. It is the **measurement
protocol** — how to establish an archive's observation-gap guarantees and its
change parameters — plus the architecture that acts on them. Any national
library facing the same storage-versus-frequency wall can run it on its own
domain and get its own numbers.

And a second output that may outlast the system: a dataset measuring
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
