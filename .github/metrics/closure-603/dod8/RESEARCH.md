# DOD-8 comparative research and extended model (#603, Workstream C)

DOD-8 stays **open**. This file does not accept or reject batching. It records what other systems do, what the extended model says under stated conditions, and what a repository must measure before any of it becomes a decision.

## 1. Evidence classes

Every external statement below is tagged with its evidence class.

| Tag | Meaning | Admissible for a claim? |
| --- | --- | --- |
| **P** | Primary source, fully retrieved by the independent review lane on 2026-11-28 (#603 comment 7242776678) | Yes, at the level that comment states |
| **D** | Discovery only: a search-engine summary read in this session on 2026-11-28. The primary page was not retrievable here (proxy 403 on external fetch). | **No.** It is a lead to retrieve, not evidence. |
| **M** | Output of `tools/batch_model_v2.py` | Model output only: conditional, never a measurement |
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
| GitLab merge trains | Each queued merge request runs a merged-results pipeline against the requests ahead of it; redundant pipelines are cancelled; on conflict, a standard pipeline runs instead. (**D**) | `speculative`; `p_conf` | Restart-on-failure semantics were not established from the search summary. |
| Azure Pipelines `batch: true` | While a run is in progress, later pushes are coalesced into one run covering every change not yet built. (**D**) | Pending-change coalescing: a postmerge batch (`post_per = batch`) | It coalesces *after* merge. A failing coalesced run implicates several changes, with no per-change gate. |
| Jenkins | `disableConcurrentBuilds(abortPrevious: true)` cancels superseded builds; the `milestone` step aborts an older build that a newer build has already passed. (**D**, mostly community and issue-tracker sources) | Cancellation of superseded work | Cancellation saves compute only when the superseded result is not an obligation. Under exact-tree custody, a superseded qualification is still owed for the tree that lands. |
| Buildkite | Concurrency groups with `ordered` (oldest first) or `eager` (any eligible job up to the limit) scheduling. (**D**) | Resource-scheduling analogue of this repository's memory semaphore | `eager` must not be used where order is an obligation (release sequences). |
| CircleCI | Resource classes and auto-cancel of redundant workflows: **no usable result** in this session. | None | Not researched. Recorded as a gap, not as an absence. |

## 3. Extended model (class M)

**Inputs (class O):**
- 22 selected arrivals, totalling 33,998.731 gate-plus-reproduction minutes;
- a postmerge default of 507.3 minutes, the allocated time of the measured postmerge Intel run of the qualified production merge.

**Method:** 400 seeded trials per cell (`seed = 0x603`). Base parameters:

| p_det | rho | p_infra | r_infra | p_conf | p_inval | urgent | post |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0.12 | 0 | 0.05 | 0.3 | 0 | 0 | 0 | 0 |

**Monte Carlo noise:** the base cell occurs in five sweeps with different seeds, and its batch(2,6h) mean ranged from −11.0% to −12.5%. Differences smaller than about **±1 percentage point** are therefore not distinguishable.

**Columns:** each cell is the mean change in expected runner-minutes against direct gating, then p05 to p95, then the fraction of trials in which the strategy beat direct.

| Sweep | batch(2,6h) | batch(3,12h) | speculative (window 2) |
| --- | --- | --- | --- |
| p_det = 0 | −27.2% [−29.8, −24.4] 1.00 | −40.9% [−43.0, −38.3] 1.00 | −0.1% [−3.3, +3.5] 0.49 |
| p_det = 0.12 | −11.6% [−35.4, +16.1] 0.78 | −17.3% [−45.7, +15.3] 0.82 | +17.4% [−10.9, +49.6] 0.18 |
| p_det = 0.25 | +0.8% [−28.0, +29.0] 0.48 | −0.9% [−32.4, +30.1] 0.55 | +34.6% 0.04 |
| p_det = 0.36 | +8.6% [−20.0, +37.0] 0.32 | +7.6% [−25.0, +40.8] 0.37 | +45.8% 0.03 |
| rho = 1.0 (fully correlated) | −17.5% 0.87 | −29.1% 0.93 | +21.5% 0.15 |
| p_conf = 0.5 | −4.9% 0.65 | −9.3% 0.75 | +16.8% 0.15 |
| p_inval = 0.5 | +3.9% 0.45 | −1.6% 0.54 | +18.6% 0.18 |
| urgent = 0.5 | −4.4% 0.67 | −6.3% 0.69 | +17.5% 0.20 |
| post = 507.3, one per member | −9.4% 0.80 | −13.2% 0.84 | +14.2% 0.18 |
| post = 507.3, one per batch | −13.9% 0.86 | −20.4% 0.89 | +14.0% 0.17 |

**Added staging wait** (minutes, mean / p95):

| Strategy | Base | urgent = 0.5 |
| --- | --- | --- |
| batch(2,6h) | 185.0 / 360.0 | 237.6 / 360.0 |
| batch(3,12h) | 453.5 / 720.0 | 523.9 / 720.0 |
| speculative | none | none |

**What the model shows, conditionally:**
1. **There is no universal break-even.**
   - The independent-failure root near 25% (reproduced by the review lane at 0.2475–0.2669) exists only under split-and-requalify, independent failures, no invalidation and no postmerge term.
   - Correlation moves it in batching's favour; invalidation moves it against.
   - **Do not adopt it as a policy threshold.**
2. **The spread is wide even when the mean favours batching.** At p_det = 0.12, batch(2,6h) loses in about 22% of trials, with a p95 of +16%. A repository with a small arrival count should expect individual months to go either way.
3. **Speculation is a latency tool, not a compute saver.** At p_det = 0 it costs nothing and saves nothing. Every failure adds reruns of the in-flight entries behind it. This agrees in sign with the Uber 2025 source (class P).
4. **Postmerge obligations favour batching only when a composite lands as one push.** That is a property of the repository's release automation, not of the queue.
5. **Batching's compute saving is bought with staging wait.** A mean of about 3 hours applies to pairs and about 7.5 hours to triples, before any failure.

**Limits of the model:**
- There is no queueing contention between lanes, and no runner-capacity limit.
- Infrastructure recovery is costed identically for every strategy, which is a simplification.
- Failures are drawn per member or per composite, never per job.
- A fix takes exactly one regate.
- Arrival times are a proxy (the committed sensitivity's `arrival_proxy`).
- **No attributed per-member failure probability exists for this repository.** The 12% and 36% values are whole-cohort PR outcome proxies, and every probability above is a swept parameter.

## 4. Conditional recommendations

These are conditions for reopening, not a decision. **Direct gating stays the default while research continues.**

| Strategy | Consider only when all of these hold | Do not use when |
| --- | --- | --- |
| Direct (current) | The default | Never ruled out |
| Batch pairs, split and requalify | Attributed deterministic member failure is measured well below the modeled crossover *for this repository's own resolution policy*; failures are mostly correlated or infrastructure-caused; invalidation during staging is rare; a 3 to 6 hour wait is acceptable to authors; composites land as one push | Under exact-tree custody where a composite's gate is not a complete gate; when urgent work is common; when the failure attribution is a proxy |
| Batch triples or larger | As for pairs, plus a willingness to accept waits of 7.5 to 12 hours | Low arrival rate (batches flush on age, not size) |
| Rollup by human risk triage (Rust-style) | Maintainers can identify low-risk changes, and the full gate runs on the merged tree | Proof-bearing changes that move a language identity: those already land one at a time by policy |
| Speculative queue | Mainline-green latency matters more than compute, and spare capacity exists | Compute is the constraint |
| Coalescing after merge (Azure-style) | Postmerge obligations are idempotent per tree | Each landed tree owes its own postmerge receipt |
| Cancel superseded runs (Jenkins-style) | The superseded run's result is not an obligation | The qualified-tree receipt is owed: never cancel it |

## 5. What the repository must supply to close DOD-8

1. Attributed failure causes for gated PRs (deterministic, infrastructure, conflict, invalidation), from receipts rather than PR outcomes.
2. The actual arrival process: timestamps when a PR became eligible, not the proxy.
3. The postmerge landing model (one push per composite, or one per member).
4. Author tolerance for staging wait.
5. Primary retrieval of every class-D source above before any of it is cited as fact.

## 6. Reproduce

```
cd .github/metrics/closure-603
python3 -I tools/batch_model_v2.py ../ci-batching-sensitivity-dod8-20261124.json 400 > dod8/batch-model-v2.json   # verified byte-identical on rerun
```

| File | SHA-256 |
| --- | --- |
| `tools/batch_model_v2.py` | `1cde1616cf65e122d401c416e4656b9148edc9250aa48f97af2307d14174ab91` |
| `dod8/batch-model-v2.json` | `1c4a223f9a049b1f13dde38099ac8d47085758b0e40d3b441073c8ff99e43d1f` |

## Discovery leads (class D; to be retrieved)

- https://learn.microsoft.com/en-us/azure/devops/pipelines/yaml-schema/trigger
- https://plugins.jenkins.io/pipeline-milestone-step
- https://docs.cloudbees.com/d/kb-360034881371
- https://buildkite.com/docs/pipelines/controlling-concurrency
- https://buildkite.com/changelog/134-eager-concurrency
- https://docs.gitlab.com/ci/pipelines/merge_trains/
- https://docs.gitlab.com/ci/pipelines/merged_results_pipelines/
