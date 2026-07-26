# Preservation Cost as a Function of Semantic Change

### The Web Seismograph — thesis summary

**Version 0.2 · July 2026 · ~15 minute read**

> Companion to [`DESIGN-web-seismograph.md`](./DESIGN-web-seismograph.md), which
> is the full architecture and delivery spec. **This document is the argument.**
> It states one claim, what follows from it, and what would prove it wrong.
> Everything here is expanded in the spec; nothing here depends on reading it.

---

## 1. The gap

Four systems hold the world's memory of the web, and each is missing something
structural.

- The **Internet Archive** preserves the web without measuring it. Its index maps
  `(url, date) → bytes`. It cannot answer a question that isn't "what was at this
  address?"
- **Common Crawl** samples the web without connecting the samples. Each crawl is
  discontinuous with the last, so there is no per-page history to speak of.
- **HTTP Archive** measures the web without preserving it. Monthly Lighthouse and
  technology data for 15M+ sites — but no replayable content.
- **National legal deposit archives** preserve completely, but roughly *once a
  year*, because storage is the binding constraint on frequency.

And none of them can prove their holdings have not been altered since they were
written; the guarantee is institutional reputation.

**The common cause is an assumption nobody has revisited:** that an archive is a
sequence of snapshots, so cost scales with corpus size × capture frequency.
Under that assumption, annual harvesting isn't a choice — it's arithmetic.

## 2. The claim

> **Hypothesis.** For a cohort whose semantic changes are **sparse, sufficiently
> persistent, and partly predictable from low-cost signals**, adaptive full
> capture combined with delta-native canonical storage reduces the **dominant
> render and canonical-storage costs** relative to fixed-cadence capture — while
> hard revisit floors provide a **measurable bound on observation gaps**.

The instinct behind it is that an archive should pay for *change*, not for
*looking*. But stated that simply the claim is wrong in three ways, and the
corrections are what make it defensible.

**First, resources don't sum.** Bytes and CPU-seconds cannot go in one equation.
Each is accounted separately, with `V_v(T)` the encoded canonical change volume,
`U(T)` the retained raw-byte novelty, and `P/F/A` the probe, floor-render and
adaptive-render counts:

```
Canonical storage = B_c + Θ(V_v(T))      Render compute = Θ(F+A)
Raw storage       = B_r + Θ(U(T))        Probe compute  = Θ(P)
Metadata storage  = Θ(P + F + A)         Fixed cadence  = Θ(N·R·T) renders
```

**Second, rate is not volume.** A corrected typo and a full redesign are both one
"semantic change." Storage follows `V_v(T)` — change *volume* — so a low change
rate proves nothing if each change is large.

**Third, and most importantly: only the canonical layer obeys the bound.** Raw
evidence storage follows raw-byte novelty, which is a different quantity — a page
with rotating nonces and churning third-party payloads can have *zero* semantic
change while accumulating novel bytes at every capture. Since we retain raw bytes
at every render (they are what keeps the change rate re-measurable under a future
canonicalizer), **raw storage scales with render count, and therefore with the
coverage floors.**

So the claim is narrower than "preservation cost is bounded by semantic change."
It holds under three empirical conditions:

| | Condition | Fails if |
|---|---|---|
| **1** | **Sparsity** — `V_v(T) ≪ N·R·T·s_c` | Finnish sites change more, or more voluminously, than expected |
| **2** | **Floor affordability** — `F ≪ N·R·T` | Coverage requirements force floors near fixed cadence, and the design degenerates into a snapshot regime with extra machinery |
| **3** | **Observability** — cheap signals detect changes at usable recall, and changes persist long enough to be seen | See below; this one is information-theoretic |

## 3. Why this is falsifiable, and what would kill it

All three conditions are empirical, and **none has ever been measured** — because
measuring `Λ_v` requires continuously observing a full cohort at fine
resolution, which requires an archive built on this assumption. The measurement
is the first deliverable, not a byproduct — and Phase 0 is explicitly a
**theorem-revision phase**, not implementation validation. The equations above
are expected to change once the numbers arrive.

Our own cost modelling already suggests **condition 2 is the tighter
constraint**: at plausible parameters, coverage floors generate more renders than
change prediction does — and because raw retention follows render count, floors
govern both the compute *and* the storage budget. That is the honest headline
risk.

**Condition 3 deserves its own note, because no engineering fixes it.** A page can
change semantically without altering any cheap signal — no `ETag` shift, no
sitemap update, no certificate event. A change can also appear and revert
entirely between two renders. No scheduler recovers an unobserved past event.
What the system can therefore offer is **expected detection bounded by the
maximum observation gap**, never complete detection. Changes shorter-lived than
that gap may never be observed at all, and the archive cannot know they occurred.

This is also why we refuse the phrase "daily archive." A page receiving daily
*probes* and 90-day *renders* is not observed daily in any archival sense.
Resolution is reported as a tuple — probe cadence, render cadence, behavioural
cadence, maximum guaranteed gap, and expected detection delay per change class —
and headline claims use the guaranteed quantity. The defensible summary is
*daily corpus-wide monitoring with adaptively selected full-fidelity captures and
a bounded maximum render interval.*

**One definitional guard matters.** `Λ_v` is defined by canonicalization —
deterministic, versioned code — so it is measurable *without any model*. A
separate, narrower notion of "meaningful change" is human-labelled and is what
the machine-appraisal work estimates. Had the theorem been stated over
*meaningful* change, its central quantity would have been defined by a component
under test, and the claim would have been unfalsifiable. It is not: the storage
and scheduling results stand or fall on a quantity no model touches. (`Λ_v`
remains relative to canonicalizer version `v`, which is why raw bytes are never
discarded — it keeps the quantity re-measurable rather than frozen.)

## 4. What follows from the claim

Three commitments, each corresponding to a condition of the theorem.

**(a) Adaptive observation — the scheduler.** Formally: maximize expected
information gain under a resource budget, subject to **hard coverage
constraints**. This is a budgeted active-sensing problem, closest in shape to
restless bandits and age-of-information scheduling, and distinguished by those
constraints being hard rather than penalties — a bandit may starve an
unpromising arm forever, whereas an archive that starves a page has destroyed
the record irreversibly. The constraints exist for a concrete adversarial reason:
a site compromised once and then quiet is exactly the profile a pure
change-predictor stops observing.

*This is the novel mechanism, and probably what the work will be remembered for
— though the novelty is claimed at the application-and-objective level: adjacent
formulations exist in age-of-information scheduling, persistent monitoring and
minimum-service bandits, and a proper literature review may well find the right
solution already published.*

**(b) Delta-native storage.** The unit of storage is the change, not the
snapshot. Canonicalization makes deltas meaningful — volatile values become typed
placeholders rather than deletions, so churn is suppressed without suppressing
the injected-script changes that matter.

**(c) Recomputable derived state — the recording rule.**

> **If it cannot be re-derived in ten years, record it. Otherwise, don't.**

TLS chains, DNS records, headers, and the origins a page actually contacted exist
only at the moment of observation; text, embeddings, entity links and risk
verdicts can always be regenerated. This single rule determines what is
preserved, settles scope disputes, and makes the archive *self-improving* —
better instruments later produce better answers over the same immutable
observations.

**One consequence worth stating:** the archive becomes queryable and verifiable
almost incidentally. Observations are typed facts, so the index is part of the
archive rather than a bolted-on afterthought; and because everything written is
committed to an append-only Merkle log, third parties can verify **that we
committed to particular bytes by a witnessed time, and that the log has not been
rewritten** — without trusting the operator. Note the boundary: that is not proof
the site served those bytes, nor that our timestamp is truthful, nor that the
crawler was uncompromised. Stronger evidentiary claims need capture attestation,
trusted timestamping and independent vantage points, which are roadmap items
rather than current properties.

## 5. What is new, and what is borrowed

Stated plainly, because claiming novelty for engineering choices would undermine
the claims that are genuinely new.

| | |
|---|---|
| **The contribution** | Preservation cost as a function of semantic change — the theorem, and the first measurement of `Λ_v` for a national web |
| **Novel mechanisms** | The recording rule · adaptive observation with hard coverage constraints |
| **Novel application of proven constructions** | Transparency logs for archives (Certificate Transparency invented the construction) · bitemporal provenance · cross-site reference–variant encoding, borrowed from reference-genome variant calling *(gated — may not survive its own experiment)* |
| **Integration, not contribution** | Parquet · DuckDB · content-defined chunking · Merkle trees · Playwright · Wappalyzer · Lighthouse |

## 6. Why this corpus, and why now

**~155,000 Finnish limited-company websites** — precisely, a *registry-defined
national business-web cohort*: companies whose domains can be identified through
an imperfect, confidence-scored join, whose page sets can be discovered, and
whose sites permit capture, tracked at a bounded sample of ~30–50 pages each.
Coverage is measured and reported, not assumed. Large enough that the economics
are real and the result generalizes; small enough for one team to run. Uniquely,
it joins to a national business registry supplying ground-truth events —
bankruptcies, acquisitions, status changes — that turn a web corpus into a
labelled longitudinal dataset.

Three things make the timing right. Local models now perform useful triage on
consumer GPUs, so the entire pipeline runs offline — a requirement, not a
preference, for infrastructure claiming to be preservation. Anti-bot systems
increasingly block archival crawlers as collateral damage of commercial
scraping, which makes *change-driven, therefore polite* crawling a survival trait
rather than an optimization. And the training-data legitimacy crisis has created
demand for corpora whose right-to-use is recorded per document.

## 7. Evidence plan

Three experiments gate the theorem. Everything else supports or exploits it.

1. **Measure `Λ_v`** — daily capture of a stratified sample, subsampled to
   monthly and annual, establishing the theorem's central quantity and how much
   coarser cadences miss. *The single most important experiment.*
2. **Compression frontier** — re-encode the same period under snapshot,
   WARC+revisit, chunk-dedup, and delta regimes. Tests condition (b).
3. **Scheduler ablation** — fixed vs. probe-driven vs. learned vs.
   learned-plus-floors at equal budget, reporting change recall, coverage, and
   the price of the floors. Tests condition (a).

Phase 0 runs these on 1 → 100 sites before any commitment to national scale. If
`Λ_v` comes back high, the program stops and says so.

## 8. If it holds

A national business-web archive providing daily corpus-wide monitoring and
adaptive full-fidelity capture with bounded observation gaps, at storage volume
comparable to a single annual harvest — queryable as a temporal graph,
tamper-evident, running offline on a single rack. Roughly 190 national libraries
share the architecture and the budget constraint this addresses.

And a second output that may outlast the system: **FIN-WEB-Δ**, the first
fine-grained temporal web-change corpus with appraisal labels and registry ground
truth — the dataset the semantic-change research community has said it lacks.

---

*Full architecture, cost model, threat model, failure analysis, and delivery
plan: [`DESIGN-web-seismograph.md`](./DESIGN-web-seismograph.md).*
