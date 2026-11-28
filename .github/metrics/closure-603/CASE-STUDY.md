# CI optimization case study: LexLean #603 (DOD-8, DOD-9, DOD-10 closure evidence)

Draft for independent technical and owner review (DOD-10c). Prepared 2026-11-28 on the isolated branch `research/603-dod8-10-closure`, stacked on advisory #606 (`c477ee1c`). This draft changes no production workflow and starts no hosted run. It moves no budget and records no merge.

All numbers below come from files in this directory or from the pinned receipts it cites. "Allocated" means runner time the provider assigned to a job: `completed_at − started_at` for a job with a runner. "Billed minutes" means that duration rounded up to a whole minute per job. Dollar figures are **hypothetical private-repository equivalents**. LexLean is public, and its standard runners cost it nothing.

---

## 1. Original problem and frozen baseline

LexLean's acceptance gate is a mandatory, complete proof gate. It runs Lean-verified conformance, native-host workspace tests on five platforms, independent reproducibility and release custody, and it allows no test selection that omits an acceptance obligation. In November 2026 a single PR's final-head gate was costing a median of about 30 runner-hours. Merges were queuing behind it, and the cost was dominated by work the gate is not allowed to skip.

**Frozen BEFORE cohort.** The last 50 merged PRs before the Phase-B cutover, 128 exact-final-head workflow runs (`ci-before-pr50-runs.json`, blob `6978133b`). It was reconstructed independently here from raw provider pages of every attempt (`before/`).

| Quantity | Value |
| --- | ---: |
| Runs / attempts read | 128 / 134 (6 runs with two attempts; 0 unavailable) |
| Job rows (all attempts) | 4,389 |
| Distinct executions after deduplicating carried rows by execution identity | 3,631 (416 carried rows, 342 never-allocated rows) |
| Allocated runner time | **87,770.683 min** (5,266,241 s) |
| Billed minutes (per-job ceiling) | 89,561 (rounding +1,790.3, +2.0%) |
| Per PR, runner-minutes: median / p90 / p95 / max | 1,776.35 / 2,615.01 / 3,040.98 / 4,816.22 |
| Standard-private equivalent (per-job rounded, per SKU) | **$1,233.541** (per PR median $26.38, p90 $40.38, p95 $45.55) |
| Final-head gates green on the first attempt | 32 / 50; 6 needed a retry; 14 ended not-success |

**Correction to the frozen figure (not a rewrite of it).** The frozen corrected ledger says 88,298.354 min. Four runs counted jobs that were *cancelled while still waiting for a runner*: they have a start→cancel interval but no runner was ever assigned. The largest is a 297.68-minute macOS Intel lane waiting for capacity. Under the committed replays' own allocation rule (`runner == null` means not allocated), those intervals are queue time, not allocation. The difference is 527.671 min (0.598%). The frozen file is unchanged, and this correction is recorded beside it (`before/ledger.json`, `delta_minutes_vs_frozen`).

**Independent agreement.** All 17 runs previously verified in the four tranche receipts match this reconstruction exactly on seconds and cost (17/17). That includes the 5 two-attempt runs whose 276 carried rows were deduplicated. The two retries that timed out during that collection (43709771141, 43582153525) were read in full here.

## 2. Architecture before and after

| Aspect | BEFORE (A) | AFTER (`c9e05139`, activation of this configuration) |
| --- | --- | --- |
| Event plan | Push and PR runs computed the whole gate repeatedly | `ci-plan.sh`: drafts allocate zero runners; an explicit early check (plan, honesty, `rest`); Ready runs the full gate; a merge whose tree equals the qualified head reuses that gate and runs only the Intel jobs |
| Scheduling | Monolithic legs | A DAG of 56 `just vv` legs (42 bootstrap, 14 other) plus `honesty`, Atlas as 14 shard jobs, native hosts as lanes |
| Native hosts | Single `cargo test` per host | Windows, macOS ARM and (new) **Linux ARM** as 5 lanes each, joined by an exact-inventory validator (#631's: exact artifact paths, positive attempts, per-lane assignment); Intel as construction plus 4 lanes, deferred to postmerge on release-line PRs |
| Reuse | None | Exact-tree reuse only, with no cache across source changes (the SPEC forbids build cache) |
| Recovery | Ad hoc reruns | No automatic retries; same-source provider-retained recovery only when lineage reconciles; #628 unqualified |
| Custody | Implicit | Patch-set regeneration with checksums, a predicted delivered tree, fail-closed receipts, full-SHA action pins |

Activation configuration blobs at `c9e05139`, independently verified:

| File | Blob |
| --- | --- |
| `ci.yml` | `7b1933ec` |
| `ci-plan.sh` | `8036447f` |
| `reproducibility.yml` | `f1ca0057` |
| `regenerate.yml` | `e3ba1ba7` |
| `vv-rows.json` | `f35167d5` |
| `intel-host-lanes.json` | `8f848b1f` |
| `SPEC.md` | `b1aad305` |
| `host_lanes.py` | `5b903992` (new pin) |
| `bdd-parts.json` | `7a47de5d` (new pin) |
| `release-gate.sh` | `08bad3e3` (new pin) |

## 3. Phase-separated results and attribution

The attribution boundary is the owner's, from the 2026-11-24 rule in #603. A→B is generic methodology, B→C is language-specific tuning, and nothing is double-counted.

| Phase | Outcome | Evidence |
| --- | --- | --- |
| B1: generic scheduling/recovery (DOD-6) | **NO_MEASURED_WIN** (owner-closed). Elapsed time fell 39.5% and summed queue time 89.3%, while allocation rose 0.53%; the change is confounded. | 7204215732, `replay-b1-production` (13 controls refused) |
| B2: generic batching (DOD-8) | **No demonstrable benefit** (section 4) | `dod8/`, `ci-b2-*` receipts |
| C: Rust-specific tuning (DOD-7) | Qualified adoption: rendering 321.3→14.2 s byte-identical locally; two-thread cap measured negative; Linux ARM lane partition. | Ready 46111078866 |
| Production qualification | Ready 94 jobs: 91 success + 3 planned Intel skips, inventory identical to the derived roster; repro green; postmerge Intel 8/8 | `lifecycle-624/`, 7242149867 |

**What is not claimed.** No BEFORE/AFTER saving is claimed. The final Ready gate used 126,877 s against a BEFORE median of about 106,581 s per PR, but the workload grew between them, from 203 to 244+ IDs with the bootstrap register at BS-55, and no natural AFTER cohort exists (section 8).

**#624 full hosted lifecycle**, 2026-11-24 23:01 → 2026-11-28 postmerge. Every run on its branches and the merge commit is counted, failures and cancellations included:

| Phase | Runs | Executions | Allocated | Std-private eq. |
| --- | ---: | ---: | ---: | ---: |
| Regenerations (5) | 5 | 27 | 45,615 s (12.67 h) | $4.644 |
| Earlier checks, gates and recoveries | 29 | 96 | 138,915 s (38.59 h) | $34.627 |
| Final qualification at `6fd9eb2e` | 3 | 95 | 130,637 s (36.29 h) | $31.048 |
| Postmerge (CI with Intel, repro, tag, forward) | 4 | 11 | 30,874 s (8.58 h) | $31.394 |
| **Total** | **41** | **229** | **346,041 s (96.12 h)** | **$101.713** |

Of that time, 326,041 s ended in success, 14,415 s was cancelled (the Linux ARM monolith at its bound) and 5,585 s failed. The selected 14-run recovery slice reconciles to the committed receipts exactly: 14/14 runs, 328,011 s, $99.871. The other 27 runs add 18,030 s: the three failed regenerations before #634's patch-set transport, and the early runs.

## 4. DOD-8: staging and batch acceptance

**8a: classify and simulate.**
- The committed 22-arrival sensitivity was replayed independently from its own rows (`tools/batch_replay.py`). All nine scenarios reproduce exactly in gate invocations and modeled minutes.
- That reproduction exposed two definitional facts. Preflight is charged to every batch, singletons included. The committed median wait is the *lower* median; interpolated, size-2/6 h is 170.27 min, not 161.85.
- The failure model was then replaced with **measured** member rates from the BEFORE cohort: 12% retry-only (6/50) and 36% not green at the first attempt (18/50).

| Scenario | No failures | f = 0.12, one extra gate | f = 0.36, one extra gate | f = 0.36, requalify each member | Break-even f (requalify) | Staging wait median / p95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2 / 6 h | −26.81% | −19.34% | −7.25% | **+8.96%** | 0.2534 | 161.85 (170.27 interp.) / 360 min |
| 2 / 24 h | −36.94% | −26.72% | −10.19% | **+12.00%** | 0.2554 | 1.75 (37.85) / 1,440 min |
| 3 / 6 h | −30.97% | −23.53% | −12.44% | **+8.58%** | 0.2591 | 360 / 360 min |
| 4 / 24 h | −54.83% | −43.80% | −30.21% | **+12.95%** | 0.2535 | 603.15 / 1,440 min |

All nine scenarios are in `dod8/`.

- **Finding:** the sign of batching's compute effect depends on how a failed composite is resolved, and the measured member failure rate sits on both sides of the ≈0.25 break-even. The compute model is also favourable to batching: it charges no time for isolation, review or the second staging round.
- **This corrects the previous summary.** Its "~6.3% worse" was the stress case in which every composite needs a second gate. It was not a measured loss.

**8b: govern and falsify.**
- A merge group, or any composite, is a new tree, so exact-tree custody requires a new full gate per composite, at about 126,877 runner-s and 2.9 h wall. That is the binding custody fact.
- The admission review approved **0 of 22** candidate pairs, because the required eligibility evidence was absent.
- The receipt validator adopted through #624 refuses, on real and planted receipts:
  - missing, duplicated and foreign receipts, and foreign artifact directories;
  - failed lanes, a test swapped between lanes, and zero attempts.
- Failed members, selective recovery, requalification and rollback stay governed by the existing manual rules (`dod8/closure-decision.md` §3). No unauthorized fast path exists.

**8c: pilot and measure.**
- **#607/#609 composite:** 1,866.2 premerge plus 372.367 immediate-postmerge allocated minutes, including a cancelled CI and a failed forward. The figures were re-verified by `replay-frozen-receipts` against blobs `b5bf3aa3` and `a0058c1f`. There is no causal saving.
- **#624, the forward merge, is itself a composite of v0.4 work.** Its measured lifecycle (96.12 h, 41 runs, 81.1 h wall from opening to merge) shows the real risk profile of a composite.
  - Defects surfaced in sequence: six `rest` failures, then a masked GN-09, then Atlas R10 and a Linux ARM capacity failure that only the full gate could see.
  - Each discovery cost a full or partial cycle.
  - This is observational evidence, not a counterfactual.

**8d: decision (recommended for owner acceptance).** **ACCEPTED_NO_ADOPTION** of mandatory batching and automatic merge queues:
- Keep the direct full-gate default and the urgent direct lane.
- Allow at most an explicitly authorized, immediately available, compatible two-member composite, with no required wait.
- #631: **adopted through #624** (byte-identical `host_lanes.py`, 26/26 tests present, qualified by real native joins) and closed as superseded.
- #628: **DEFERRED**, not rejected. Its acceptance requires a natural attempt-2 sample, and the final gate produced none (91/91 green at attempt 1). No failure is to be manufactured.

**Residual triggers:**

| Item | Reopen when |
| --- | --- |
| Batching | A sustained, attributed member failure rate below 0.20, with deterministic and infrastructure failures separated; plus a measured Ready backlog in which queue age exceeds one gate's wall time (about 2.9 h) on at least 3 occasions in a month. |
| #628 | An ordinary Intel lane failure on a release line. |

## 5. DOD-9: external evidence challenge

**Deliverables:** `dod9/dod9-external-challenge.md` and `dod9/dod9-sources.json`.
- 52 source records, with 21 logged queries and 15 exclusions.
- Each record carries its evidence class, dates, applicability, quality and limitations.
- 23 records carry a scope disclosure, explained in that file.

**The ten groups:**

| Disposition | Groups |
| --- | --- |
| QUALIFIED ADOPTION | DAG; concurrency/draft (without `queue: max`); native lane partition; observability (with a residual Windows per-case gap); artifact custody (attestations are not proof) |
| NO-ADOPTION DECISION | merge queue/composites (section 4); automatic retry/quarantine; cache across source changes; larger runners |
| CONTRADICTED HYPOTHESIS | imported nextest and thread speedups for the measured bottleneck |
| UNRESOLVED | #628 |

**New measured finding (verified twice, independently).** The Intel `lower` lane, job 140920397691 at 12,216 s and 85% of its 240-minute bound, is serialized by one process-wide memory mutex. Three cases are 92.4% of the lane:

| Case | Time | Share of lane |
| --- | ---: | ---: |
| BS-36 | 6,144.3 s | 50.6% |
| BS-07 | 3,437.6 s | 28.3% |
| BS-39 | 1,640.3 s | 13.5% |

A partition cannot be shorter than its longest case, so more lanes, cores or a different test runner cannot shorten this path. This is the **only material remaining opportunity**: local profiling of BS-36, then BS-07 and BS-39, on tree `95f216a2`.
- It must keep the inventory and outputs byte-identical, refuse planted defects, and not grow RSS (the Linux ARM `moves` lane already swaps 3 GiB).
- It would be qualified only by an ordinary Ready gate.
- It needs no hosted experiment to start.

**9a–9d:**

| Criterion | Status | Gap |
| --- | --- | --- |
| 9a | Partially met | The historic Nov 25/26 query and exclusion logs are incomplete; papers were read as summaries |
| 9b | Met for the ten groups | Self-hosted runners not assessed separately; Lean versus Rust time not separated |
| 9c | Partially met | No controlled cross-stack experiment; the final configuration's percentiles rest on one run |
| 9d | Partially met | Needs owner disposition of the bounded no-adoption decision and of the profiling opportunity |

## 6. DOD-10: economics

The rate snapshot is the one recorded in the tranche receipts and in #603 7242112317, accessed 2026-11-28:

| Runner | Standard private | Nominal 4-core larger runner |
| --- | ---: | ---: |
| Linux x64 | $0.006/min | $0.012/min |
| Linux arm64 | $0.005/min | $0.008/min |
| Windows | $0.010/min | $0.022/min |
| macOS | $0.062/min | $0.062/min |

`docs.github.com` is not reachable from this session, so the rates were **not re-retrieved here**. Applying the Nov 28 snapshot to Nov 14–23 runs assumes no price change in between; that assumption is not verified.

**BEFORE (128 runs), by OS:**

| OS (label) | Executions | Allocated min (share) | Billed min | Standard private (share) | Nominal 4-core |
| --- | ---: | ---: | ---: | ---: | ---: |
| Linux x64 (`ubuntu-24.04`) | 3,065 | 64,274.9 (73.23%) | 65,781 | $394.686 (32.00%) | $789.372 |
| Windows (`windows-2022`) | 253 | 7,182.7 (8.18%) | 7,305 | $73.050 (5.92%) | $160.710 |
| macOS Intel (`macos-15-intel`) | 142 | 5,970.3 (6.80%) | 6,039 | $374.418 (30.35%) | $374.418 |
| macOS ARM (`macos-15`) | 115 | 5,890.8 (6.71%) | 5,951 | $368.962 (29.91%) | $368.962 |
| Linux arm64 (`ubuntu-24.04-arm`) | 56 | 4,452.0 (5.07%) | 4,485 | $22.425 (1.82%) | $35.880 |
| **Total** | **3,631** | **87,770.7** | **89,561** | **$1,233.541** | **$1,729.342** |

**The four models:**
- **Public (actual):** $0 for standard runners. No invoice, credit, storage or allowance evidence is accessible; that is recorded as unavailable.
- **Standard private:** $1,233.541. This replaces the historical pooled unrounded proxy of $1,249.193, which stays in the ledger as history.
- **Comparable-capacity larger runner:** $1,729.342 (+40.2%).
  - Public standard runners have 4 cores and 16 GiB; private standard runners have 2 cores and 8 GiB. The 4-core rate is the *capacity-comparable* model.
  - It assumes the same durations, which is a sensitivity, not a forecast.
  - Break-even speedups for equal job cost are 2× on Linux x64, 1.6× on ARM and 2.2× on Windows.
- **Self-hosted:** the fleet would have to serve, by OS:
  - 64,275 Linux x64 minutes;
  - 4,452 Linux arm64 minutes;
  - 7,183 Windows minutes;
  - 11,861 macOS minutes, which requires Apple hardware.

  Cost = Σ minutes(OS) × (provider platform charge + infrastructure cost per minute(OS)). Neither term was retrieved or measured here, so **no self-hosted dollar figure is claimed**. Self-hosting also moves custody and isolation obligations onto the operator.

**Concentration:** macOS is 13.5% of runner time but **60.3%** of the standard-private cost. Native macOS coverage is mandatory (SPEC §8.3), so this informs a private adopter's budgeting, not a reason to drop obligations.

## 7. Independent replay (DOD-10a)

All six committed replay scripts were run standalone from `/tmp` with Node 22.23.5, from the advisory checkout `c477ee1c`. Outputs are in `replay/`, and the 13 input blob pins were each verified independently with `git hash-object` (13/13 match).

| Script | Result | Negative controls |
| --- | --- | --- |
| `replay-b1-production` | exit 0 | 13 refused |
| `replay-final-recovery-cost` | exit 0 | 8 refused |
| `replay-portable-cost` | exit 0 | 8 refused |
| `replay-retry-lineage` | exit 0 | 8 refused |
| `replay-frozen-receipts` | exit 0 | **none implemented** (a gap, recorded) |
| `replay-624-ready` | `--self-test` exit 0; real early check 46046642636 **accepted**; real failed Ready 46053363443 **held** (`terminal success`) | 17 normalized + 7 raw refused |

**Limit:** `replay-624-ready` pins head `eeeb37bf`, so it cannot check the final head. The final Ready inventory was checked instead by an exact name-and-conclusion diff against the derived expected inventory (94 = 91 + 3, no duplicates) and by the independent roster in 7242149867.

Reproduce:

```
python3 -I tools/fetch_before.py <adv>/.github/metrics/ci-before-pr50-runs.json raw/     # read-only gh api
python3 -I tools/analyze_before.py raw/ <adv>/.github/metrics/ci-before-pr50-job-costs-corrected.json <adv>/.github/metrics/dod10/before-sku-*.json
python3 -I tools/batch_replay.py <adv>/.github/metrics/ci-batching-sensitivity-dod8-20261124.json 0.36
(cd /tmp && node <adv>/.github/metrics/dod10/<script>.mjs)                                # each of the six
```

Raw provider pages are not committed (305 files); their SHA-256 digests are in `raw-page-sha256.json`. Compact per-job extracts with the fields the formulas use are committed: `before/jobs.jsonl` (4,389 rows) and `lifecycle-624/jobs.jsonl` (556 rows).

## 8. Prospective AFTER measurement (DOD-10b)

- **Activation identity:** `c9e05139`, release/v0.5, merged 2026-11-28T08:07:48Z, with the configuration blobs in section 2. Other bases record their own actual configurations.
- **Live check (2026-11-28T16:46Z):** `release/v0.5` is unchanged since activation, and the search `repo:UOR-Foundation/lexlean is:pr is:merged merged:>2026-11-28T08:07:48Z` returns `total_count 0` (`incomplete_results false`). **No AFTER cohort exists.** None is fabricated, and DOD-10b stays open.
- **Protocol:**
  - The cohort is the first 50 ordinary merged PRs after activation, with BEFORE's inclusion rule: exact-final-head runs, all attempts, and postmerge recorded separately.
  - Three scopes are recorded separately: comparable exact-final-head, obligation-complete, and full lifecycle.
  - The same fetcher and analyzer are used (`tools/`), with deduplication by execution identity and never-allocated waits treated as queue, not allocation.
  - Each PR records its configuration-blob hash. PRs under a different configuration form their own stratum.
  - Report p50, p90 and p95 with denominators, plus missing and censored runs, retries, failures and cancellations, queue time, critical path, time to first actionable failure and time to green.
  - Draw no causal percentage across unmatched workloads. State the corpus growth (IDs and bootstrap cases) as a confounder.
  - Keep CI metrics distinct from DORA production metrics.

## 9. Assurance, security and release integrity

- **Gate:** the complete normative gate, with no omitting test selection. Exact-tree reuse only, no build cache, full-SHA action pins, workflow-level `contents: read`, and drafts allocating zero runners.
- **Fail-closed custody:**
  - receipts must sit at exact paths with positive attempts and exact lane assignment;
  - regeneration delivers a patch set with checksums to a predicted tree, and `4cc081e1` was confirmed byte for byte across hosts;
  - the merge tree must equal the qualified head tree (`95f216a2`, verified);
  - `tag` publishes only on a version change, which the merge did not have.
- **Never success:** a skipped, `action_required`, held or budget-exhausted status is never treated as success.

## 10. Methodology (repository-agnostic)

1. **Measure first.** Reconstruct allocation from raw provider pages of every attempt, and deduplicate by execution identity, never by job ID. A job cancelled before a runner was assigned is queue time, not allocation.
2. **Separate the phases** (generic scheduling, batching, stack-specific tuning). Freeze each before the next, and never double-count.
3. **Prefer exact-tree custody to speculative reuse.** Any composite is a new tree and needs a new full gate.
4. **Before admitting batching, measure the failure rate and how failures are attributed.** The answer flips around break-even (≈0.25 here).
5. **Find the longest indivisible unit** (here, one serialized test case). No partitioning, larger runner or test runner beats it.
6. **Price per SKU with per-job rounding,** and keep public-actual, private-standard, capacity-comparable and self-hosted models apart. OS skew such as macOS dominates private cost.
7. **Treat every skipped, held or approval-required state as not success,** and stop at the first red job with no automatic retries.

## 11. Regression monitoring and maintenance playbook

| Signal | Threshold | Action |
| --- | --- | --- |
| Any native lane | Above 90% of `timeout-minutes` (Intel `lower` is at 85%) | Profile its dominant case before raising the bound; a lane split is the fallback |
| Lane `min available memory` | Below 1 GiB, or swap above 3 GiB (Linux ARM `moves` is at 1.01 / 3.00) | Investigate RSS growth before adding cases |
| Ready gate allocation | Above the comparable cohort's p90 for 3 consecutive ordinary PRs | Investigate against the same cohort; never weaken the gate |
| Missing, duplicate or foreign obligation | Any | HOLD immediately |
| Identity-moving regeneration | Any | Rewrite Atlas records (CI-07f) and check the BLAKE3 link (#637) |

Ownership and thresholds are pending owner acceptance (#637).

## 12. Remaining uncertainties and triggers

- **No natural AFTER cohort and no billing evidence.** The prices are snapshots that were not re-retrieved here.
- **Windows per-case timing** is unavailable, because its log timestamps are buffered.
- **macOS memory** was not sampled.
- **#628** has no natural sample.
- **Batching's sign** depends on unattributed failure causes.
- **BS-36 profiling** is the one open opportunity.
- **The historic DOD-9 search logs** are incomplete.

## 13. Criterion-by-criterion closure evidence

| Criterion | Evidence here | Status (recommendation; owner decides) |
| --- | --- | --- |
| 8a classify/simulate | Exact replay of 9 scenarios, measured failure rates, break-even | Met |
| 8b govern/falsify | Exact-tree custody fact; 0/22 eligible; receipt validator refusals | Met |
| 8c pilot/measure | #607/#609 receipts re-verified; full #624 lifecycle | Met (observational, no counterfactual) |
| 8d decide/deliver | ACCEPTED_NO_ADOPTION with triggers; #631 adopted; #628 deferred | Ready for owner acceptance |
| 9a–9d | Section 5 | 9b met; 9a, 9c, 9d partially met: owner disposition needed |
| 10a evidence freeze/replay | 128/128 runs, 17/17 tranche, 14/14 slice, 13/13 pins, 6/6 scripts | Met, with one gap: `replay-frozen-receipts` has no controls |
| 10b sustained outcomes | Protocol and activation identity only; 0 AFTER PRs | **Open** (no fabricated cohort) |
| 10c case study | This document | Draft; independent technical review pending |
| 10d transfer and close | Section 10, plus anonymized lessons (`CI-GUARD-LESSONS.md`) | Draft; upstream posting held for owner direction |
