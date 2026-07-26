# Preservation Cost as a Function of Semantic Change

### The Web Seismograph — thesis summary

**Version 0.1 · July 2026 · ~15 minute read**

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

> **Design theorem (proposed).** The cost of preserving a web corpus at temporal
> resolution `R` is bounded by its **semantic change rate**, not by
> `|corpus| × R`, provided observation is adaptive, storage is delta-native, and
> derived state is recomputable.
>
> **Corollary.** At fixed budget, temporal resolution becomes a *policy choice*
> rather than a storage constraint.

Precisely, with `N` pages, `Λ_v` the corpus semantic change rate, `s_c` bytes per
full capture, `δ_c ≪ s_c` bytes per delta, `c_p ≪ c_r` compute per probe versus
render, and `R_f` the guaranteed coverage-floor rate:

```
Cost_snapshot(R)  =  Θ( N · R · T · s_c )

Cost_eventsourced =  Θ( N · s_c )  +  Θ( Λ_v · T · δ_c )
                  +  Θ( N · R_f · T · c_r )  +  Θ( N · R · T · c_p )
```

The `R` dependence does not disappear. **It survives only in the two cheap
terms** — probes, and coverage floors at `R_f ≪ R`. We do not escape scaling
with resolution; we move the resolution-scaled work onto operations that cost
orders of magnitude less.

The theorem therefore holds **iff both**:

1. `Λ_v · δ_c ≪ N · R · s_c` — most pages are semantically stable at resolution `R`
2. `R_f ≪ R` — coverage floors can stay loose enough to be cheap

## 3. Why this is falsifiable, and what would kill it

Both conditions are empirical, and **neither has ever been measured** — because
measuring `Λ_v` requires continuously observing a complete population at fine
resolution, which requires an archive built on this assumption. The measurement
is the first deliverable, not a byproduct.

| Condition | Fails if | Consequence |
|---|---|---|
| 1 | Finnish business sites change far more often than expected | The economic argument weakens sharply; the archive still works, but is no cheaper than a snapshot regime |
| 2 | Security or completeness requirements force floors close to `R` | The design degenerates toward a snapshot regime with extra machinery |

Our own cost modelling already suggests **condition 2 is the tighter
constraint**: at plausible parameters, coverage floors generate more renders than
change prediction does. That is the honest headline risk.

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
restless bandits, but distinguished by those constraints — a bandit may starve
an unpromising arm forever, whereas an archive that starves a page has destroyed
the record irreversibly. The constraints exist for a concrete adversarial reason:
a site compromised once and then quiet is exactly the profile a pure
change-predictor stops observing.

*This is the novel algorithm, and probably what the work will be remembered for.*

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
committed to an append-only Merkle log, third parties can verify the record has
not been altered without trusting the operator.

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

**~155,000 Finnish limited-company websites.** Large enough that the economics
are real and the result generalizes; small enough for one team to run completely.
Uniquely, it can be joined against a national business registry, which supplies
ground-truth events — bankruptcies, acquisitions, status changes — that turn a
web corpus into a labelled longitudinal dataset.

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

A national web archive at daily resolution for roughly the storage of one annual
harvest — queryable as a temporal graph, verifiable by third parties, running
offline on a single rack. Roughly 190 national libraries share the architecture
and the budget constraint this addresses.

And a second output that may outlast the system: **FIN-WEB-Δ**, the first
fine-grained temporal web-change corpus with appraisal labels and registry ground
truth — the dataset the semantic-change research community has said it lacks.

---

*Full architecture, cost model, threat model, failure analysis, and delivery
plan: [`DESIGN-web-seismograph.md`](./DESIGN-web-seismograph.md).*
