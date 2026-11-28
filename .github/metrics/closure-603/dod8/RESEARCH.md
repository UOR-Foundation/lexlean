# DOD-8 comparative research and extended model (#603, Workstream C)

DOD-8 stays **open**. This file does not accept or reject batching. It records what other systems do, what the extended model says under stated conditions, and what a repository must measure before any of it becomes a decision.

## 1. Evidence classes

Every external statement below is tagged with its evidence class.

| Tag | Meaning | Admissible for a claim? |
| --- | --- | --- |
| **P** | Primary source, fully retrieved by the independent review lane on 2026-11-28 (#603 comments 7242776678 and 7243205567; claim records K-01..K-21 in `dod9/CLAIM-REGISTER.md`) | Yes, at the level that comment states |
| **D** | Discovery only: a search-engine summary read in this session on 2026-11-28. The primary page was not retrievable here (proxy 403 on external fetch). | **No.** It is a lead to retrieve, not evidence. |
| **M** | Output of `tools/batch_model_v3.py` (matched batch scenarios) and `tools/batch_model_v4.py` (speculation with elapsed-time overlap; v3 speculation and v2 superseded) | Model output only: conditional, never a measurement |
| **O** | Observed in this repository's own runs | Yes, for this repository only |

No external effect percentage is imported anywhere in this file.

## 2. Mechanisms in other systems, and how each maps to the model

| System | Mechanism (class) | Model parameter it informs | Transfer caveat |
| --- | --- | --- | --- |
| GitHub merge queue | Groups queued PRs and builds each group on the merged tree. Current primary docs distinguish *merging a group* from *combining builds*: a group's members are not built once as one combined build by default. (**P**) GitHub's engineering account of using the queue at scale. (**P**) | `speculative`; `p_inval` | The engineering account describes GitHub's workload; its throughput is not a forecast for a gate that takes hours. |
| Rust compiler rollups | Maintainers combine several approved, low-risk PRs into one rollup that runs the **full test suite on the merged tree**; a failure is bisected or the rollup is dropped. (**P**: a positive contextual example) | `batch(k,h)` with split-and-requalify; `rho` (rollups are selected as low risk) | The selection is human risk triage. That is a policy input the model does not have, and it lowers the effective `p_det`. |
| Uber SubmitQueue (2023) | A speculation tree over pending changes; a dependency conflict analyzer; large diffs bypass only after every path has been verified. (**P**) | `speculative`; `p_conf`; `urgent` | The tree is built to keep the mainline green at very high change volume, where a speculation miss is cheap relative to the queue. |
| Uber CI cost work (2025) | Speculative scheduling with explicit mitigation of resource waste. (**P**) | Speculative waste (reruns after a failure) | It confirms that speculation has a compute cost that has to be managed, which matches the model's sign for `speculative`. |
| Shopify test budget (2022) | Risk-budgeted test selection under a time limit. (**P**) | None | **Not permissible** for a complete proof gate. Prioritization (fail fast) may transfer; selection does not. |
| GitLab pipeline efficiency | Critical path, capacity and failure patterns. (**P**) | Section 5 of the case study (critical path) | Guidance, not a queueing policy. |
| GitLab merge trains | Prefix merged-result pipelines may run concurrently. A failure or removal invalidates later prefixes and restarts their pipelines, and a failed train pipeline is not retriable on its obsolete merged result; a job-level retry is different. The parallel limit is configurable (default 20, from 19.0; enforcement GA in 19.3). (**P**, K-16) | `speculative`; `p_inval`; `p_conf` | Model actual prefix identity, partial work before cancellation, re-entry, and the product version. A train is never one combined build. |
| Azure Pipelines push batching | Waits for the active run to finish, then one run covers every pending push. Not supported for repository-resource triggers. Approvals and deployment stages can block later CI, so the provider advises separate CI and CD pipelines where needed. (**P**, K-17) | Postmerge coalescing (`post_per = batch`), separate from premerge admission | It coalesces *after* merge. It never erases a per-tree release obligation. |
| Jenkins | Options can queue nonconcurrent builds or abort the previous one. Milestones enforce build-number ordering, so older work cannot overtake newer work; explicit stable ordinals matter when scripts change mid-flight. (**P**, K-18) | Cancellation of superseded work; ordering | A cancellation is not a retained successful receipt. Preserve release authority and verify plugin versions. Under exact-tree custody, a superseded qualification is still owed for the tree that lands. |
| Buildkite | Concurrency groups are shared across an organization's pipelines. `ordered` respects scheduling time; `eager` admits ready work by priority. A retry keeps its original scheduling time but releases its slot between attempts. Queued jobs keep their old limits, mixed limits can break FIFO and strand jobs, and asynchronous cancellation does not guarantee the latest job runs. (**P**, K-19) | Resource-scheduling analogue of this repository's memory admission | A portable scheduler must model scope, admission version, ownership and fairness. A per-run semaphore is not global capacity. |
| CircleCI auto-cancel | The default branch, scheduled workflows and reruns are exempt. The provider cautions about the impact on non-default-branch deployments. The stop-new-work switch leaves in-flight workflows untouched. (**P**, K-20) | Cancellation of superseded work | Transfer only where the superseded result is not still owed. |
| CircleCI test splitting | A static partition uses prior timings; dynamic splitting gives late-arriving nodes differing batch sizes to cut the tail. Paid credits beyond the allowance apply to these features. (**P**, K-21) | Lane splitting (case study section 6), not batching | Measure the split skew, duplicated startup and setup, credits, memory, and the exact obligation join. No vendor optimality or ROI claim transfers. |

These are vendor specifications, not independent performance measurements. Deeper empirical comparison and model validation remain open.

## 3. Extended model (class M), v3: matched scenarios

**v2 is superseded.** `tools/batch_model_v2.py` drew independent random histories for direct gating and for each strategy, so its "beats direct" fraction mixed strategy effect with sampling noise. An identical policy would "win" in about 10.6% of one-PR trials at p_det = 0.12 (#642 review 7243202100). Its output `dod8/batch-model-v2.json` is kept as history and is not cited.

**Inputs (class O):**
- 22 selected arrivals, totalling 33,998.731 gate-plus-reproduction minutes;
- a postmerge default of 507.3 minutes, the allocated time of the measured postmerge Intel run of the qualified production merge.

**Method:** each trial draws **one exogenous scenario**, and every strategy is priced against it:
- each member's defect (with correlation `rho` as inheritance from the same-line predecessor; the marginal rate stays `p_det`);
- each named gate's infrastructure draw (a member's own k-th gate has one draw, whether direct gating or a split requalification runs it);
- conflict and invalidation per composite, and urgency per member.

There are 400 trials per cell, with seeds keyed by cell. Base parameters:

| p_det | rho | p_infra | r_infra | p_conf | p_inval | urgent | post |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0.12 | 0 | 0.05 | 0.3 | 0 | 0 | 0 | 0 |

**Exact controls** (200 trials each, all pass; the script exits 1 otherwise):
- an identical policy is exactly zero in every trial;
- urgent-all and conflict-all batching cost exactly what direct costs;
- with no failures and no infrastructure, batching equals the composite arithmetic;
- `p_inval = 1` adds exactly one composite gate per composite;
- with no failures, one postmerge per composite saves exactly (members − composites) × post, here 3,551.1 min;
- `rho = 1` gives each line one shared outcome;
- speculation with no failures equals direct.

**Monte Carlo noise:** the base parameters appear in six cells with different seeds, and batch(2,6h)'s mean ranged from −12.2% to −13.4%. Differences under about **±1 point** are not distinguishable.

**Columns:** mean of trial ratios / ratio of mean costs, against direct gating; p05 to p95 of the trial ratio; the matched win fraction.

| Sweep | batch(2,6h) | batch(3,12h) | speculative (v3; **withdrawn**: aggregate-minutes overlap proxy, see 3a) |
| --- | --- | --- | --- |
| p_det = 0 | −27.3 / −27.3% [−29.1, −24.9] 1.00 | −40.9 / −40.9% [−42.6, −38.5] 1.00 | 0.0% (tie in every trial) |
| p_det = 0.05 | −20.8 / −20.5% [−28.2, −6.2] 0.99 | −30.7 / −30.2% 0.99 | +6.5 / +6.8% (never wins) |
| p_det = 0.12 | −12.2 / −11.8% [−26.7, +3.1] 0.88 | −18.1 / −17.4% [−40.4, +3.0] 0.91 | +14.7 / +15.3% (never wins) |
| p_det = 0.20 | −5.6 / −5.1% [−24.5, +10.4] 0.68 | −9.0 / −8.2% 0.72 | +21.5 / +22.1% |
| p_det = 0.25 | −0.8 / −0.2% [−17.7, +14.1] 0.52 | −1.8 / −1.1% 0.53 | +27.8 / +28.5% |
| p_det = 0.30 | +2.5 / +3.0% [−14.0, +17.8] 0.36 | +2.2 / +2.8% 0.38 | +32.1 / +32.7% |
| p_det = 0.36 | +4.7 / +5.3% [−11.6, +18.5] 0.30 | +5.0 / +5.7% 0.30 | +36.5 / +37.3% |
| rho = 1.0 | −21.5 / −18.7% 0.89 | −33.4 / −29.7% 0.89 | +9.5 / +13.8% |
| p_conf = 0.5 | −6.6 / −6.3% 0.84 | −9.0 / −8.7% 0.77 | ignored by speculative |
| p_inval = 0.5 | +2.3 / +2.6% 0.42 | −4.2 / −3.7% 0.60 | ignored by speculative |
| urgent = 0.5 | −4.1 / −3.9% 0.75 | −6.9 / −6.6% 0.78 | ignored by speculative |
| post = 507.3, one per member | −9.6 / −9.3% 0.89 | −14.4 / −13.9% 0.92 | +11.2 / +11.5% |
| post = 507.3, one per composite | −15.1 / −14.8% 0.96 | −21.7 / −21.2% 0.97 | +11.3 / +11.6% |

The speculative column is kept as history only. Its overlap test is the v3 aggregate-runner-minutes proxy that section 3a withdraws.

**Staging wait** (minutes, mean / p95):

| Strategy | Base, all members | urgent = 0.5, all members (bypass = 0) | urgent = 0.5, batched members only |
| --- | --- | --- | --- |
| batch(2,6h) | 185.0 / 360.0 | 120.2 | 239.4 |
| batch(3,12h) | 453.5 / 720.0 | 264.4 | 526.6 |
| speculative | none | none | none |

**What the model shows, conditionally:**
1. **There is no universal break-even.**
   - Under these matched assumptions, the batch(2,6h) crossover lies between p_det 0.25 and 0.30. The analytic root near 0.25 (0.2475–0.2669, reproduced by the review lane) assumes independent failures, no invalidation and no postmerge term.
   - Correlation moves the crossover in batching's favour; invalidation and conflicts move it against.
   - **Do not adopt either as a policy threshold.** Neither is measured, and no attributed member failure probability exists.
2. **The spread is wide even when the mean favours batching.** At p_det = 0.12, batch(2,6h) loses to direct on the same workload in about 12% of trials (p95 +3.1%). The v2 figure of "22%" overstated the losses through unmatched draws.
3. **Within this model, speculation never saves compute.** It ties direct exactly when nothing fails, and each defect adds reruns of the overlapping entries behind it. This agrees in sign with the Uber 2025 source (class P). **Its size depends on how overlap is measured** (section 3a): it is about a third as large on elapsed windows as on v3's aggregate-minutes proxy. The model has no capacity, conflicts, invalidation, urgency or queue latency for speculation, so **no provider latency or throughput claim follows**.
4. **Postmerge obligations favour batching only when a composite lands as one push.** That is a property of the repository's release automation, not of the queue.
5. **Batching's compute saving is bought with staging wait.** It is about 3 hours for pairs and 7.5 hours for triples on average, before any failure.

**Limits of the model:**
- no runner contention, capacity limit or wall-clock scheduler;
- infrastructure recovery reruns a fixed fraction of a gate;
- one regate fixes a defect;
- failures are drawn per member, never per job;
- arrival times are a proxy (the committed sensitivity's `arrival_proxy`);
- speculation ignores `p_conf`, `p_inval` and `urgent` by construction;
- **zero real composites were evidence-eligible**, and that stays binding;
- the 12% and 36% values are whole-cohort PR outcome proxies, and every probability above is a swept parameter.

## 3a. Speculation with elapsed-time overlap (v4)

**Correction** (#642 reviews 7243724610 and 7243753016; #603 7243722874 and 7243754769):
- v3's `speculative()` set a gate's finish to arrival + `solo(r)`, where `solo(r)` is its **aggregate allocated runner-minutes** plus preflight. That is compute, not elapsed time: a CI matrix runs jobs concurrently.
- Per pair, compute plus preflight is a median **6.2×** the elapsed span (range 2.2× to 12.9×).
- v4 keeps **compute** (what a rerun costs) and **elapsed windows** (when a gate was in flight) as separate inputs, and no edge depends on compute (a control).
- v4's batch cells are byte-identical to v3's.

**Elapsed windows (class O):** for each selected PR, the first allocated start to the last allocated completion over its CI and reproduction runs. They come from the committed BEFORE extract (runner_id > 0; carried duplicates do not move the extrema), compared as canonical UTC instants.

**Edges** over the 38 same-line next-two relationships, ordered by (arrival, PR):

| Definition | Rule | Edges | Successors | With 2 predecessors |
| --- | --- | --- | --- | --- |
| aggregate-runner proxy (v3, history) | arrival(v) < arrival(u) + solo(u) | 31 | 17 | 14 |
| elapsed-span proxy | arrival(v) < arrival(u) + span(u) | 12 | 10 | 2 |
| historical allocated envelopes | half-open intersection of the two envelopes | 10 | 10 | 0 |
| historical job intervals (corroboration) | some allocated job interval of u intersects one of v | 10 | 10 | 0 |

**Charging, two separate assumptions:**
- **per edge:** every failed predecessor charges one full successor gate;
- **coalesced:** one charge per affected successor, if it did not restart between invalidations.

**Analytic ratio-of-means increment.** Assumptions: independent marginal defect p, one repair per failed member, zero postmerge, equal proportional infrastructure expectation, B = 34,218.731 min.
- per edge: Σ c(v)·n(v)·p / ((1+p)·B)
- coalesced: Σ c(v)·(1 − (1−p)^n(v)) / ((1+p)·B)

| Definition | p = 0.12, per edge / coalesced | p = 0.36, per edge / coalesced | Monte Carlo at 0.12, per edge / coalesced |
| --- | --- | --- | --- |
| aggregate proxy | +15.154 / +14.330% | +37.440 / +31.328% | +15.29 / +14.50% |
| elapsed-span proxy | +5.754 / +5.642% | +14.216 / +13.385% | +5.67 / +5.58% |
| historical intervals | +4.819 / +4.819% | +11.907 / +11.907% | +4.69 / +4.74% |

Every analytic figure equals the review lane's independent reconstruction. Monte Carlo (400 matched trials) agrees within noise. Its per-edge and coalesced historical cells differ slightly only because they draw infrastructure under different gate keys.

**Controls:** all 25 pass. Two were added at this head: a selected run with no allocated interval is refused (a missing reproduction leg can no longer silently shorten a window), and inputs differing from the pinned digests are refused.
- v3's 8.
- 13 synthetic temporal controls:
  - the aggregate proxy's false positive (1,000 compute-minutes, 10 elapsed minutes, successor at minute 20);
  - true overlap;
  - touching intervals and a zero-length window (no overlap);
  - different release lines;
  - edges independent of compute;
  - two failed predecessors (per edge 2 gates, coalesced 1);
  - equivalent time-zone offsets;
  - refusal of a naive arrival, a duplicate PR, a nonpositive PR, a missing window and a negative window.
- 2 integration checks:
  - v3's speculation equals aggregate × per edge;
  - envelopes and job intervals flag the same edges. This is a **fixed-corpus invariant** of these inputs, not a general requirement.

**Fixed evidence only.** v4 refuses any input whose SHA-256 differs from the pinned sensitivity (`f4e50cab…3714`) or extract (`49cc7d68…0cca`), both verified independently by the review lane (#603 7244218966). All 44 selected CI and reproduction runs contribute allocated intervals. v4 is not a generic ingestion tool.

**Coverage of v3:** v4 repeats **18 of v3's 52 batching cells** (the p_det sweep and rho 0 and 1), byte-identical. The other 34 (rho 0.25 and 0.5, p_conf, p_inval, urgent, post, post_per) are preserved only in `batch-model-v3.json`, which stays current for them.

**Limits (binding):**
- Historical overlap is **not** speculative eligibility, prefix identity or invalidation causality.
- Two selected reproduction workflows (#535 and #540) predate the CI arrival proxy, and three selected pairs include a retry.
- No capacity, queue latency, cancellation timing or partial-work cost is modeled.
- Per edge and coalesced are assumptions, not bounds.
- A real merge-queue model needs arrival eligibility, capacity, prefix identity, and cancellation and restart progression.

## 4. Conditional recommendations

These are conditions for reopening, not a decision. **Direct gating stays the default while research continues.**

| Strategy | Consider only when all of these hold | Do not use when |
| --- | --- | --- |
| Direct (current) | The default | Never ruled out |
| Batch pairs, split and requalify | Attributed deterministic member failure is measured well below the modeled crossover *for this repository's own resolution policy*; failures are mostly correlated or infrastructure-caused; invalidation during staging is rare; a 3 to 6 hour wait is acceptable to authors; composites land as one push | Under exact-tree custody where a composite's gate is not a complete gate; when urgent work is common; when the failure attribution is a proxy |
| Batch triples or larger | As for pairs, plus a willingness to accept waits of 7.5 to 12 hours | Low arrival rate (batches flush on age, not size) |
| Rollup by human risk triage (Rust-style) | Maintainers can identify low-risk changes, and the full gate runs on the merged tree | Proof-bearing changes that move a language identity: those already land one at a time by policy |
| Speculative queue or merge train (GitHub, GitLab, Uber style) | Mainline-green latency matters more than compute; spare capacity exists; the provider's prefix invalidation and restart semantics (K-16) are modeled | Compute is the constraint |
| Coalescing after merge (Azure-style) | Postmerge obligations are idempotent per tree | Each landed tree owes its own postmerge receipt |
| Cancel superseded runs (Jenkins or CircleCI style) | The superseded run's result is not an obligation | The qualified-tree receipt is owed: never cancel it |
| Ordered resource groups (Buildkite-style) | A shared resource needs FIFO admission across pipelines | Limits change while jobs are queued (K-19) |

## 5. What the repository must supply to close DOD-8

1. Attributed failure causes for gated PRs (deterministic, infrastructure, conflict, invalidation), from receipts rather than PR outcomes.
2. The actual arrival process: timestamps when a PR became eligible, not the proxy.
3. The postmerge landing model (one push per composite, or one per member).
4. Author tolerance for staging wait.
5. Deeper empirical comparison: the provider sources above are specifications, not measurements.

## 6. Reproduce

```
cd .github/metrics/closure-603
python3 -I tools/batch_model_v3.py ../ci-batching-sensitivity-dod8-20261124.json 400 > dod8/batch-model-v3.json   # byte-identical on rerun; exit 1 if a control fails
python3 -I tools/batch_model_v4.py ../ci-batching-sensitivity-dod8-20261124.json before/jobs.jsonl 400 > dod8/batch-model-v4.json   # byte-identical on rerun; exit 1 if a control fails
```

Inputs: the sensitivity is git blob `d26efe4ccf2c92ac697c867639d17333603f4022`, and the BEFORE extract is git blob `3bf58ea58d2584e47c2d21a405eace605f382680` (sha256 `49cc7d68…0cca`).

| File | SHA-256 |
| --- | --- |
| `tools/batch_model_v4.py` | `6c303f32bfba266bb330505929f8459a6deb748fad3915a41f7cae445d098af2` |
| `dod8/batch-model-v4.json` | `bb143470f5c99bcb6a2b7f56f549828f94db506640245b50f3c8420cc5e3b970` |
| `tools/batch_model_v3.py` (batch cells current; speculation withdrawn) | `c186268dd762ffd0427f6cdca01463894c03635a88c5e8a7e22a198726eb128e` |
| `dod8/batch-model-v3.json` | `96ea1706fe70e0d54321aa6923abb04627fbee0793344c5b67b1ee588c6b3f35` |
| `tools/batch_model_v2.py` (superseded) | `1cde1616cf65e122d401c416e4656b9148edc9250aa48f97af2307d14174ab91` |
| `dod8/batch-model-v2.json` (superseded) | `1c4a223f9a049b1f13dde38099ac8d47085758b0e40d3b441073c8ff99e43d1f` |

## Discovery leads from this session (class D; superseded by K-16..K-21)

This session's search summaries for Azure, Jenkins, Buildkite and GitLab merge trains were discovery only; the review lane's primary retrievals above replace them. CircleCI returned no usable result here.
