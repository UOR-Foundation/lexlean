# CI optimization case study: LexLean #603 (DOD-8, DOD-9, DOD-10 closure evidence)

Draft for independent technical and owner review (DOD-10c). Prepared 2026-11-28 on the isolated branch `research/603-dod8-10-closure`, stacked on advisory #606 (`c477ee1c`). This draft changes no production workflow and starts no hosted run. It moves no budget and records no merge.

All numbers below come from files in this directory or from the pinned receipts it cites. "Allocated" means runner time the provider assigned to a job: `completed_at − started_at` for a job with a runner. "Billed minutes" means that duration rounded up to a whole minute per job. Dollar figures are **hypothetical private-repository equivalents**. LexLean is public, and its standard runners cost it nothing.

---

## 1. Original problem and frozen baseline

LexLean's acceptance gate is a mandatory, complete proof gate. It runs Lean-verified conformance, native-host workspace tests on five platforms, independent reproducibility and release custody, and it allows no test selection that omits an acceptance obligation. In November 2026 a single PR's final-head gate was costing a median of about 30 runner-hours. Merges were queuing behind it, and the cost was dominated by work the gate is not allowed to skip.

**Frozen BEFORE cohort.** The last 50 merged PRs before the Phase-B cutover, 128 exact-final-head workflow runs (`ci-before-pr50-runs.json`, blob `6978133b`). It was reconstructed independently here from raw provider pages of every attempt (`before/`).

| Quantity | Value |
| --- | ---: |
| Runs (frozen inventory) | 128; job pages read for all 128 (0 unavailable). Run metadata answered 404 for 52 runs, which is distinct from job pages being unavailable. |
| Attempts | 135 enumerated in the frozen inventory (7 runs with `run_attempt = 2`); 123 run/attempt pairs have job rows; 11 runs have zero rows; 1 nonempty run has an empty attempt (run 43806860849, PR #553, attempt 1: its explicit attempt-1 job listing is `total_count 0`). Rows come from `jobs?filter=all` (every attempt in one listing), not from separately authenticated per-attempt pages. |
| Job rows (all attempts) | 4,389 |
| Distinct executions after deduplicating carried rows by execution identity | 3,631 (416 carried rows, 342 never-allocated rows) |
| Allocated runner time | **87,770.683 min** (5,266,241 s) |
| Modeled billable-equivalent minutes (per-job ceiling; not observed billed usage) | 89,561 (rounding +1,790.3, +2.0%) |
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
- The failure parameter was then set to two **whole-cohort PR outcome proxies** from the BEFORE cohort: 12% (6/50 final-head gates retried) and 36% (18/50 not green at the first attempt). They are not attributed failure probabilities of eligible batch members; nobody has measured those. The model `q = 1 − (1 − f)^k` also assumes members fail independently, with no correlated infrastructure or identity-change failure. So the table is a sensitivity, not a measured break-even.

| Scenario | No failures | f = 0.12, one extra gate | f = 0.36, one extra gate | f = 0.36, requalify each member | Break-even f (requalify) | Staging wait median / p95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2 / 6 h | −26.81% | −19.34% | −7.25% | **+8.96%** | 0.2534 | 161.85 (170.27 interp.) / 360 min |
| 2 / 24 h | −36.94% | −26.72% | −10.19% | **+12.00%** | 0.2554 | 1.75 (37.85) / 1,440 min |
| 3 / 6 h | −30.97% | −23.53% | −12.44% | **+8.58%** | 0.2591 | 360 / 360 min |
| 4 / 24 h | −54.83% | −43.80% | −30.21% | **+12.95%** | 0.2535 | 603.15 / 1,440 min |

All nine scenarios are in `dod8/`.

- **Finding:** within this model, the sign of batching's compute effect depends on how a failed composite is resolved. The two cohort proxies fall on either side of the model's ≈0.25 requalification break-even. This is a conditional model result, **not a universal admission rule**. The model is also favourable to batching: it charges no time for isolation, review or the second staging round.
- **This corrects the previous summary.** Its "~6.3% worse" was the stress case in which every composite needs a second gate. It was not an observed loss.
- **Extended model, v3** (`tools/batch_model_v3.py`, `dod8/batch-model-v3.json`): a bounded cost sensitivity, not a provider simulation.
  - It runs 400 matched trials per cell over the same 22 arrivals. Each trial draws one exogenous scenario (member defects, infrastructure, conflict, invalidation, urgency), and every strategy is priced against that same scenario.
  - Every probability is a swept parameter. The postmerge default is the measured postmerge Intel run (507.3 min).
  - **v2 is superseded:** its independent draws for direct and treatment made "wins" partly sampling noise (#642 review 7243202100).
  - v3 carries eight exact controls, and the script fails if any of them is violated:
    - an identical policy is exactly zero;
    - urgent-all and conflict-all batching equal direct exactly;
    - the no-failure and invalidation arithmetic are exact;
    - postmerge coalescing is exact;
    - full correlation shares one outcome per line;
    - speculation with no failures equals direct.
- **Results relative to direct** (mean of trial ratios; matched win fraction):
  - **Member failure rate** (others at base): batch(2,6h) moves from −27.3% at 0, to −12.2% at 0.12 (wins 88%; p05/p95 −26.7% / +3.1%), to −0.8% at 0.25 (52%), to +2.5% at 0.30, to +4.7% at 0.36 (30%). Its modeled crossover lies between 0.25 and 0.30 under these assumptions, and is not a measured threshold.
  - **Correlation** among member failures *helps* batching (−21.5% at full correlation).
  - **Invalidation during staging** at 0.5 turns batch(2,6h) to +2.3%. Conflicts at 0.5 cut the saving to −6.6%.
  - **Urgent bypass** at 50% cuts it to −4.1%.
  - **Landing a composite as one push** adds about 5.5 points (−15.1% against −9.6%).
  - **Speculation: v3's figure is withdrawn** (#642 reviews 7243724610 and 7243753016). v3 decided overlap by adding a gate's *aggregate runner-minutes* to its arrival. That is compute, not elapsed time, because a CI matrix runs its jobs concurrently. Across the 22 pairs, compute plus preflight is a median 6.2× the elapsed span (range 2.2× to 12.9×).
  - **v4** (`tools/batch_model_v4.py`, `dod8/batch-model-v4.json`) keeps compute (what a rerun costs) and elapsed windows (when a gate was in flight) as **separate inputs**. The windows come from the committed BEFORE extract: the first allocated start to the last allocated completion over each PR's CI and reproduction runs.
  - **Edges flagged** among the 38 same-line next-two relationships:

    | Overlap definition | Edges | Successors | With two predecessors |
    | --- | --- | --- | --- |
    | v3 aggregate-runner proxy (history) | 31 | 17 | 14 |
    | arrival plus elapsed-span proxy | 12 | 10 | 2 |
    | intersecting historical allocated envelopes | 10 | 10 | 0 |

    Individual allocated job intervals (half-open) flag the same 10 edges.
  - **Charging** is a separate assumption: per edge, or one charge per affected successor (coalesced).
  - **Analytic ratio-of-means increments** at p = 0.12 / 0.36. These reproduce the review lane's independent figures exactly, and Monte Carlo agrees within noise.

    | Overlap definition | Per edge | Coalesced |
    | --- | --- | --- |
    | aggregate proxy | +15.154% / +37.440% | +14.330% / +31.328% |
    | elapsed-span proxy | +5.754% / +14.216% | +5.642% / +13.385% |
    | historical intervals | +4.819% / +11.907% | +4.819% / +11.907% |
  - **What none of these is:** a measured queue outcome, a physical bound, speculative eligibility or invalidation causality. Two selected reproduction workflows predate the CI arrival proxy, and three pairs include a retry. Under every definition, speculation in this model costs exactly what direct gating costs when nothing fails, and adds reruns otherwise. It models no capacity, latency, prefix identity, cancellation timing or partial work.
  - **All 23 controls pass:** v3's 8, plus 13 synthetic temporal controls and 2 integration checks. The temporal controls cover:
    - the old predicate's false positive;
    - true overlap, and touching and zero-length windows;
    - cross-release, and the cost-independence of the edges;
    - two failed predecessors charged twice per edge but once coalesced;
    - equivalent time-zone offsets;
    - refusal of naive, duplicate, nonpositive, missing and negative inputs.

    The integration checks: v3's speculation equals the aggregate proxy charged per edge, and the envelopes and individual job intervals flag the same edges.
  - The batch cells are byte-identical to v3's.
  - **Staging wait over all members:** batch(2,6h) 185 min (p95 360); batch(3,12h) 453.5 min (p95 720). With urgent bypass at 50%, all-member and batched-only waits are 120 and 239 min for batch(2,6h).
  - **Noise:** the same base parameters under different seeds vary by about ±1 point.

**8b: govern and falsify.**
- A merge group, or any composite, is a new tree, so exact-tree custody requires a new full gate per composite, at about 126,877 runner-s and 2.9 h wall. That is the binding custody fact.
- Of **22 selected PRs**, the admission review approved **zero hypothetical multi-member batches in any of the nine scenarios**, because the required eligibility evidence was absent. These are 22 PRs, not 22 pairs.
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

**8d: status. DOD-8 stays open** for the owner-directed deeper comparison (#603 7242850441). This is not a final no-adoption acceptance.
- **Operationally, unchanged:** the direct full-gate default and the urgent direct lane stay in force while research continues.
- Any composite remains an explicitly authorized, immediately available, compatible two-member exception, with no required wait.
- #631: **adopted through #624** (byte-identical `host_lanes.py`, 26/26 tests present, qualified by real native joins) and closed as superseded.
- #628: **DEFERRED**, not rejected. Its acceptance requires a natural attempt-2 sample, and the final gate produced none (91/91 green at attempt 1). No failure is to be manufactured.

**What a repository must supply before batching could be evaluated for adoption** (conditional, not a threshold):
- an **attributed** per-member failure record, separating deterministic defects, infrastructure interruptions and correlated base or identity breakage;
- a staging invalidation rate;
- a dependency-conflict rate between compatible candidates;
- a measured Ready backlog, i.e. queue age;
- whether a composite lands as one push.

The model above then says which side of the conditional break-even the repository is on. No universal failure-rate rule is proposed.

**#628:** revisit on an ordinary Intel lane failure on a release line.

## 5. DOD-9: external evidence challenge

**Deliverables:** `dod9/dod9-external-challenge.md` and `dod9/dod9-sources.json`.
- 52 source records, with 21 logged queries and 15 exclusions.
- **Admissibility, by owner decision (#603 7242850441):**

| Admissibility | Records | Meaning |
| --- | ---: | --- |
| `EXCLUDED_SCOPE` | 23 | Acquired through a scope workaround. Incident metadata is kept; the content is not admissible. |
| `DISCOVERY_ONLY` | 27 | Search summaries, which cannot support a claim. |
| `EXCLUDED_UNAVAILABLE` | 2 | Not retrieved. |

- **No record in this register is, by itself, admissible evidence.** External claims below rest on the review lane's independent, authorized retrievals of 2026-11-28 (#603 7242776678), cited as that lane's findings. Claim-level replacement records remain to be written.

**The ten groups:**

| Disposition | Groups |
| --- | --- |
| QUALIFIED ADOPTION | DAG; concurrency/draft (without `queue: max`); native lane partition; observability (with a residual Windows per-case gap); artifact custody (attestations are not proof) |
| NO-ADOPTION DECISION | merge queue/composites (section 4); automatic retry/quarantine; cache across source changes; larger runners |
| CONTRADICTED HYPOTHESIS | imported nextest and thread speedups for the measured bottleneck |
| UNRESOLVED | #628 |

**New measured finding (verified twice, independently).** The Intel `lower` lane, job 140920397691 at 12,216 s and 85% of its 240-minute bound, is serialized by one process-wide memory mutex (`HEAVY`, `bootstrap.rs` blob `eac5c718`).

| Case | Intel `lower` (inferred serialized completion interval) | Share of 12,139.33 s harness | Hosted Linux x64 normative, own BDD row (harness-reported, measured) |
| --- | ---: | ---: | ---: |
| BS-36 | 6,144.3 s | 50.6% | 2,990.87 s |
| BS-07 | 3,437.6 s | 28.3% | 1,529.80 s |
| BS-39 | 1,640.3 s | 13.5% | 1,021.97 s |

- **Measurement types differ.** The Intel figures are intervals between successive completion lines of serialized cases. They approximate each case's wall time; they are not direct CPU, lock-held or start-time measurements. The Linux figures are `finished in` times of single-case harness runs.
- The Intel host is platform-bound: it skips the evaluator, seeded runs and planted defects that the Linux normative host also runs. It still takes about twice as long. So the shared work (lowering, the rustc differential, the export check) is where the time goes.
- **What this does and does not show.** A partition cannot be shorter than its longest case. But the case's *internal* work is not yet profiled, and it may itself parallelize: its rustc differential builds a workspace with a hard-coded `--jobs 2`. Nor is it shown that a different runner or more cores cannot change its runtime.
- The remaining opportunity is **local profiling of BS-36, then BS-07 and BS-39**, on tree `95f216a2` (section 5a). Any change must:
  - keep the inventory and outputs byte-identical;
  - refuse the planted defects;
  - not grow RSS (the Linux ARM `moves` lane already swaps 3 GiB);
  - be qualified only by an ordinary Ready gate.

**9a–9d:**

| Criterion | Status | Gap |
| --- | --- | --- |
| 9a | Partially met | The historic Nov 25/26 query and exclusion logs are incomplete; papers were read as summaries |
| 9b | Partially met | Not met automatically by covering ten groups. Needs claim-level replacement records from admissible retrievals, stronger independent and negative empirical sources, a self-hosted assessment and separation of Lean versus Rust time |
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

**Provenance:**
- `docs.github.com` is not reachable from this session.
- The review lane independently re-verified these rates and the per-job ceiling on 2026-11-28 at https://docs.github.com/en/billing/reference/actions-runner-pricing and https://docs.github.com/en/billing/concepts/product-billing/github-actions (#603 7242776678).
- Applying the Nov 28 rates to Nov 14–23 runs assumes no price change in between; that is not verified.

**Terminology:**
- Dollar figures are **policy-derived standard private compute equivalents**, computed from **modeled billable-equivalent minutes** (per-job ceiling). They are not observed billed usage and not an invoice.
- The 4-core column is a **nominal** 4-core rate model, not proven hardware or capacity parity.
- Storage and included allowance are distinct and are excluded.

**BEFORE (128 runs), by OS:**

| OS (label) | Executions | Allocated min (share) | Modeled billable-equivalent min | Standard private eq. (share) | Nominal 4-core eq. |
| --- | ---: | ---: | ---: | ---: | ---: |
| Linux x64 (`ubuntu-24.04`) | 3,065 | 64,274.9 (73.23%) | 65,781 | $394.686 (32.00%) | $789.372 |
| Windows (`windows-2022`) | 253 | 7,182.7 (8.18%) | 7,305 | $73.050 (5.92%) | $160.710 |
| macOS Intel (`macos-15-intel`) | 142 | 5,970.3 (6.80%) | 6,039 | $374.418 (30.35%) | $374.418 |
| macOS ARM (`macos-15`) | 115 | 5,890.8 (6.71%) | 5,951 | $368.962 (29.91%) | $368.962 |
| Linux arm64 (`ubuntu-24.04-arm`) | 56 | 4,452.0 (5.07%) | 4,485 | $22.425 (1.82%) | $35.880 |
| **Total** | **3,631** | **87,770.7** | **89,561** | **$1,233.541** | **$1,729.342** |

**The four models:**
- **Public (policy):** standard hosted compute is free for public repositories by policy. That is not an invoice: no invoice, credit, storage or allowance evidence is accessible, and that is recorded as unavailable. Larger runners are chargeable even on public repositories.
- **Standard private equivalent:** $1,233.541. This replaces the historical pooled unrounded proxy of $1,249.193, which stays in the ledger as history.
- **Nominal 4-core equivalent:** $1,729.342 (+40.2%).
  - Public standard runners have 4 cores and 16 GiB; private standard runners have 2 cores and 8 GiB.
  - The 4-core rate is a *nominal* capacity mapping, not proven hardware parity.
  - It assumes the same durations: a sensitivity, not a forecast.
  - Break-even speedups for equal job cost are 2× on Linux x64, 1.6× on ARM and 2.2× on Windows.
- **Self-hosted:** the fleet would have to serve, by OS:
  - 64,275 Linux x64 minutes;
  - 4,452 Linux arm64 minutes;
  - 7,183 Windows minutes;
  - 11,861 macOS minutes, which requires Apple hardware.

  **GitHub platform compute for self-hosted runners is currently free by policy.** The review lane independently verified this on 2026-11-28 at the two provider pages above (#603 7242776678). So cost = Σ minutes(OS) × infrastructure cost per minute(OS), plus the fixed costs.
  - **Total cost of ownership is unknown and not measured:** hardware or cloud capacity, Apple hardware for macOS, operators, security and isolation, storage and network.
  - **No self-hosted dollar figure is claimed.**
  - Self-hosting also moves custody and isolation obligations onto the operator.

**Concentration:** macOS is 13.5% of runner time but **60.3%** of the standard-private cost. Native macOS coverage is mandatory (SPEC §8.3), so this informs a private adopter's budgeting, not a reason to drop obligations.

## 7. Independent replay (DOD-10a)

All six committed replay scripts were run standalone from `/tmp` with Node 22.23.5, from the advisory checkout `c477ee1c`. Outputs are in `replay/`, and the 13 input blob pins were each verified independently with `git hash-object` (13/13 match).

| Script | Result | Negative controls |
| --- | --- | --- |
| `replay-b1-production` | exit 0 | 13 refused |
| `replay-final-recovery-cost` | exit 0 | 8 refused |
| `replay-portable-cost` | exit 0 | 8 refused |
| `replay-retry-lineage` | exit 0 | 8 refused |
| `replay-frozen-receipts` | exit 0 | **none implemented.** Disposition: the script is committed on #606, which this lane does not modify. For the BEFORE inputs it is superseded by `tools/replay_compact.py` (below). |
| `replay-624-ready` | `--self-test` exit 0; real early check 46046642636 **accepted**; real failed Ready 46053363443 **held** (`terminal success`) | 17 normalized + 7 raw refused |

**Fail-closed offline replay of the compact extracts** (`tools/replay_compact.py`; no network; Python stdlib):
- **Checks:**
  - strict JSON (duplicate keys refused) and an exact command-line mode;
  - with `--expect`, the SHA-256 of each input file must equal the digest pinned in `expected.json`;
  - exact frozen run membership, and page and job counts against the fetch index;
  - head identity, and positive integer attempts (frozen and per row) within the frozen count;
  - terminal status, positive-integer and unique job and run IDs, a valid runner ID, and zoned timestamps compared as canonical UTC instants;
  - exactly one rated SKU label, and nonnegative allocated duration;
  - never-allocated jobs only skipped or cancelled;
  - carried successes counted once.
- **Execution identity:** an execution is one (lane, canonical UTC start, canonical UTC completion) within a run.
  - The lane is a row's explicit `lane` field when present, else the job name.
  - The name is a *candidate* lane, valid for these fixed extracts only. In both corpora, independently re-derived here, there are:
    - zero runner conflicts at an identical window;
    - zero mixed allocated/unallocated identities;
    - zero overlapping distinct windows within any (run, name);
    - zero invalid or duplicate job IDs.

    BEFORE has 4,047 allocated rows in 3,625 (run, name) groups and 3,631 windows; lifecycle has 229, 229 and 229.
  - The runner is **not** part of the identity: it is mutable metadata, checked against the origin.
- **Carry rule:** a later copy is valid only if:
  - it comes from an attempt that does not already hold that execution;
  - its runner equals the origin's;
  - its sorted label set equals the origin's;
  - both rows succeeded.
- **Further refusals:**
  - an unallocated row with an allocated execution's exact identity;
  - two distinct allocated windows that intersect on one lane (half-open).
  - Sequential retries on a lane, and parallel jobs on distinct explicit lanes, are accepted. Parallel same-name jobs without an explicit lane are held at `overlap` rather than guessed apart.
- **Pinned totals:** checked when `--expect` is given.
- **What this does not establish:** consistency between the index and the extract does not show how each provider page was acquired. Binding fixes which bytes are replayed, not where they came from.
- **Never-allocated rows:**
  - their timestamps are reported, not trusted: 130 BEFORE rows and 168 lifecycle rows have a completion *before* their start, down to −8,423 s;
  - a cancelled row's positive interval is reported as an **observed unallocated-wait proxy** (102,824 s in BEFORE). It is not proven runner queue time, because dependencies, approvals and provider timestamps can confound it;
  - an allocated row's negative duration is refused.
- **Results:** both datasets replay to the totals in section 1 and section 3, and both pass `--expect` with input binding against `before/expected.json` and `lifecycle-624/expected.json`.
- **Self-test:** 39 planted defects, each refused **at its intended boundary**:
  - missing, extra and duplicate run;
  - missing row, wrong page count and an unread run;
  - duplicate job and wrong head;
  - zero, foreign and boolean attempt, and boolean and negative *frozen* attempt;
  - a nonterminal job;
  - negative, boolean and string runner ID;
  - naive and invalid timestamp;
  - unknown and doubly rated SKU, and negative duration;
  - unallocated success;
  - carried failure, carried conflicting labels, a later-attempt duplicate of a carry, and a same-attempt repeat;
  - a carry with a changed runner, on the review lane's actual carried record (job 132576017459, run 43582153525);
  - zero, negative, string, float and boolean job ID;
  - an unallocated row carrying an allocated execution's identity, and an overlapping distinct window on one lane;
  - duplicate JSON key and invalid mode;
  - altered input bytes and an altered total.

  **Five positive controls must be accepted:**
  - rows in reverse order;
  - a carried row with reordered labels;
  - the actual carried record spelling its instants `+00:00` instead of `Z`.

  Those three leave every total unchanged. The remaining two move exactly one execution:
  - parallel same-name jobs on distinct explicit lanes;
  - a sequential retry on one lane with touching windows.

  The lifecycle dataset has no carried execution, so its four carry plants and two carry positives are not applicable: 35 of 39 refused, 3 positives accepted.
- **Defects the controls found, both fixed:**
  - The first version keyed carries on the outcome, so a carried row with a changed outcome counted as a second execution.
  - The second version tracked only the origin attempt. The review lane's counterexample was a distinct-ID copy of BEFORE job 132576017459 (run 43582153525, attempt 2). That version **accepted** it, counting 417 carries; the current version refuses it at `carry`.
  - The third version (`a16290a9`) keyed executions on the runner and on the raw timestamp strings. On the same actual record (runner 1000133155, 10:02:59Z–10:03:44Z), **both** review counterexamples were accepted *as an extra execution* (3,632 executions, 415 carries, +45 s):
    - changing the carry's runner to 1000133156;
    - spelling its instants `+00:00`.

    The current version **refuses** the first at `carry` and **preserves** the second as one carried execution: 3,631 executions, 416 carries, totals unchanged.
- **`tools/analyze_before.py` is superseded:** it skips unknown SKUs and sums incomplete runs. It is kept only because it produced `before/ledger.json`.
- **Baselines:** the original frozen baseline (blob `eac10747`, 88,298.354 min) and the corrected derived one (87,770.683 min) are both recorded in `before/baselines.json`.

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
7. **Treat every skipped, held or approval-required state as not success.** In repair and dispatch, stop at the first red job and make no unauthorized retries. This is a control on what the operator does next, not a global cancel of collect-all matrices that are designed to report every failure.

## 11. Regression monitoring and maintenance playbook

| Signal | Threshold | Action |
| --- | --- | --- |
| Any native lane | **Warning at ≥ 80% of `timeout-minutes`** (owner-approved, #637 CI-04). Intel `lower` is at 85%, so this warning **is active**. | Profile the dominant case (section 5a). Reopen on a correctness, timeout or OOM failure, or on two comparable runs crossing a warning. |
| Lane memory | **Warning at ≤ 1 GiB minimum available, or ≥ 3 GiB peak swap** (owner-approved, #637 CI-04). Linux ARM `moves` is at 1.01 GiB / 3.00 GiB, so the **swap warning is met**. | Same reopen rule; investigate RSS growth before adding cases. |
| Ready gate allocation | Above the comparable cohort's p90 for 3 consecutive ordinary PRs | Investigate against the same cohort; never weaken the gate |
| Missing, duplicate or foreign obligation | Any | HOLD immediately |
| Identity-moving regeneration | Any | Rewrite Atlas records (CI-07f) and check the BLAKE3 link (#637) |

The two warning rows restore the owner-approved #637 CI-04 thresholds. The earlier draft's ">90%", "<1 GiB" and ">3 GiB" weakened binding policy and are withdrawn. The other rows are proposals pending owner acceptance.

## 12. Remaining uncertainties and triggers

- **No natural AFTER cohort and no billing evidence.** The rates are a dated policy snapshot that the review lane re-verified on 2026-11-28. Whether they applied unchanged to the November 14–23 runs is not verified.
- **Self-hosted TCO** is unknown.
- **Windows per-case timing** is unavailable, because its log timestamps are buffered.
- **macOS memory** was not sampled.
- **#628** has no natural sample.
- **Batching's sign** depends on unattributed failure causes.
- **BS-36 profiling** is the one open opportunity.
- **The historic DOD-9 search logs** are incomplete.

## 13. Criterion-by-criterion closure evidence

| Criterion | Evidence here | Status (recommendation; owner decides) |
| --- | --- | --- |
| 8a classify/simulate | Exact replay of 9 scenarios; cohort-proxy sensitivities; matched Monte Carlo (v3) with correlated, infrastructure, conflict, invalidation, urgency and postmerge mechanisms; v4 speculation with separate elapsed and compute inputs (31 / 12 / 10 edges; per-edge and coalesced charging; analytic and Monte Carlo agree) | Substantially met. Attributed member failure data and real speculative eligibility do not exist. |
| 8b govern/falsify | Exact-tree custody fact; 22 selected PRs, 0 approved multi-member batches; receipt validator refusals | Met |
| 8c pilot/measure | #607/#609 receipts re-verified; full #624 lifecycle | Met (observational, no counterfactual) |
| 8d decide/deliver | **Open** by owner direction; direct default retained; #631 adopted; #628 deferred | Open: comparative research continues (`dod8/`) |
| 9a–9d | Section 5 | **Open.** 9a–9d each partially met; the admissible claim register is still to be built |
| 10a evidence freeze/replay | 128/128 runs, 17/17 tranche, 14/14 slice, 13/13 pins, 6/6 committed scripts; fail-closed, input-bound `replay_compact.py` with 39/39 BEFORE refusals and 5 positive controls | Met. The `replay-frozen-receipts` controls gap is superseded for BEFORE by `replay_compact.py`. |
| 10b sustained outcomes | Protocol and activation identity only; 0 AFTER PRs | **Open** (no fabricated cohort) |
| 10c case study | This document | Draft; independent technical review pending |
| 10d transfer and close | Section 10, plus anonymized lessons (`CI-GUARD-LESSONS.md`) | Draft; upstream posting held for owner direction |
