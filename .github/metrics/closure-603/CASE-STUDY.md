# CI optimization case study: LexLean #603 (DOD-8, DOD-9, DOD-10 closure evidence)

**Status (2026-11-29):** the final case study (DOD-10c), submitted for independent technical review and owner acceptance; publication is held. It sits on the isolated evidence branch `research/603-dod8-10-closure` (#642, an advisory draft). It changes no production workflow, starts no hosted run, moves no budget and records no merge. Canonical progress lives in the #603 issue body; this document is its evidence.

**Four cost terms that are never interchanged:**

| Term | Meaning | Source |
| --- | --- | --- |
| **Allocated compute** | Runner time the provider assigned: `completed_at − started_at` for a job with a runner | measured, from provider job records |
| **Modeled billable-equivalent minutes** | Each execution's allocated time rounded up to a whole minute (the provider's per-job rule) | computed; **not observed billed usage** |
| **Modeled private-repository cost** | Modeled billable-equivalent minutes × the dated standard (or nominal 4-core) private rate per runner SKU | computed; a **policy-derived equivalent**, not an invoice |
| **Actual billed usage** | What the provider actually charged | **$0 for standard hosted runners on this public repository, by policy**; no invoice, credit or allowance evidence is accessible, so anything beyond the policy is **unknown** |

All numbers come from files in this directory or from the pinned receipts it cites. The figures are rendered from those receipts by `tools/make_charts.py`; every plotted value is in `charts/data.json`.

## Executive summary

**Problem.** LexLean's gate is a complete, mandatory proof gate: Lean-verified conformance, native-host tests on five platforms, independent reproducibility and release custody, with no test selection. In November 2026 a PR's final-head gate cost a median of **1,776 runner-minutes**, and a single native lane was within 15% of its 240-minute timeout.

**What shipped (DOD-1..7, owner-accepted):**
- zero-runner draft checks;
- independent work before the shared bootstrap export;
- targeted same-head recovery;
- qualified native lane partitions.

Direct exact-tree qualification stayed the operational default. DOD-6 closed as **no measured win** on joint compute and latency: elapsed time −39.5%, compute +0.53%, confounded.

**What this closure work established (DOD-8, DOD-9, DOD-10):**
1. **Batching and merge queues: no adoption** (DOD-8). There were zero admissible composites among 22 selected PRs and no attributable member failure probability; matched models show no robust advantage (Figure 6). Direct qualification is retained, with reopen triggers.
2. **Where the time actually goes** (Figure 3).
   - The three dominant bootstrap cases spend **86–87% of their Rust time compiling thousands of generated harness crates**, at two compilations at a time.
   - That cap is a real memory safeguard, since one harness compilation reached 4.5 GiB, so it is kept.
   - One case (BS-39) spends **32%** of its time running small harness binaries one after another.
3. **One large, behavior-preserving improvement found: B4,** bounded parallel execution of harness binaries.
   - BS-39's 322 binaries ran in 512 → **123 s**, with identical outputs (Figure 4), and the whole BS-39 case's execution phase went from 499 → **141 s**.
   - It is on draft PR #644, locally qualified and source-reviewed, awaiting native qualification.
   - A small companion (B1) removes 3,657 redundant stack-bound checks per BS-36 run.
4. **Two candidates rejected on measurement** (Figure 5): fewer, larger harness binaries (no consistent gain, compiler memory up to 5.8×), and dropping debug line tables (about −2% time at the cost of failure diagnostics).
5. **Cost scope matters as much as cost** (Figures 1 and 2). macOS is under 14% of allocated time but 60% of the modeled private-repository cost. And **22.16% of the frozen BEFORE exact-final-head allocation ran after merge**, so comparing a premerge AFTER with an exact-head BEFORE would manufacture a saving from the scope alone.
6. **Evidence is reproducible.** Fail-closed offline replay of both frozen datasets (42 planted defects refused, 5 positive controls), with input digests verified independently, and byte-identical reruns of every model and receipt.

**What remains (none of it blocks development):**
- **DOD-10b**, the natural cohort of the first 50 ordinary merges after activation (passive; 0/50 at last check);
- independent review and acceptance of this document;
- the anonymized upstream transfer (DOD-10d);
- qualification of #644.

**Negative and inconclusive findings are kept on purpose:**
- no measured joint win in DOD-6;
- no batching adoption;
- B2 not adopted and B3 rejected;
- no sustained AFTER saving claimed;
- no billing evidence beyond policy;
- the export phase not measured locally.

**Figures:**
1. Figure 1: allocation versus modeled private cost by SKU (section 6).
2. Figure 2: BEFORE allocation split at merge (section 8a).
3. Figure 3: local phase profiles (section 5a).
4. Figure 4: B4 execution by concurrency (section 5b).
5. Figure 5: B2/B3 paired changes (section 5b).
6. Figure 6: DOD-8 batching model (section 4).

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

**Correction to the frozen figure (not a rewrite of it).** The frozen corrected ledger says 88,298.354 min. Four runs counted jobs that were *cancelled while still waiting for a runner*: they have a start→cancel interval but no runner was ever assigned. The largest is a 297.68-minute macOS Intel lane waiting for capacity. Under the committed replays' own allocation rule (`runner == null` means not allocated), those intervals are not allocation. They are reported as an **observed unallocated-wait proxy**, which is not verified runner queue time. The difference is 527.671 min (0.598%). The frozen file is unchanged, and this correction is recorded beside it (`before/ledger.json`, `delta_minutes_vs_frozen`).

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
| B1: generic scheduling/recovery (DOD-6) | **NO_MEASURED_WIN** (owner-closed). Elapsed time fell 39.5% and the summed observed unallocated-wait proxy 89.3%, while allocation rose 0.53%; the change is confounded. | 7204215732, `replay-b1-production` (13 controls refused) |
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
- Failed members, selective recovery, requalification and rollback stay governed by the existing manual rules (SPEC §9.4 release-line rules and the #603 DOD-5 admission record). No unauthorized fast path exists.

**8c: pilot and measure.**
- **#607/#609 composite:** 1,866.2 premerge plus 372.367 immediate-postmerge allocated minutes, including a cancelled CI and a failed forward. The figures were re-verified by `replay-frozen-receipts` against blobs `b5bf3aa3` and `a0058c1f`. There is no causal saving.
- **#624, the forward merge, is itself a composite of v0.4 work.** Its measured lifecycle (96.12 h, 41 runs, 81.1 h wall from opening to merge) shows the real risk profile of a composite.
  - Defects surfaced in sequence: six `rest` failures, then a masked GN-09, then Atlas R10 and a Linux ARM capacity failure that only the full gate could see.
  - Each discovery cost a full or partial cycle.
  - This is observational evidence, not a counterfactual.

**8d: disposition: NO_ADOPTION** (tracker reconciliation of 2026-11-29). The deeper comparison the owner asked for (#603 7242850441) is complete: provider semantics K-16..K-21, the v3/v4 models and the retry-attribution audit (#603 7246779960). It found no attributable member failure probability and no robust modeled advantage, so staging, rollups and merge queues are not adopted.
- **Operationally, unchanged:** the direct full-gate default and the urgent direct lane stay in force. The reopen triggers are in #637 CI-06 and `CLOSURE-PACKETS.md`.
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

![Figure 6: DOD-8 model, compute change of batching vs direct gating](charts/fig6-batching.svg)

*Figure 6.* This is model output, not measurement: p_det is swept, not attributed. Data:

| p_det | pairs, 6 h | triples, 12 h |
| ---: | ---: | ---: |
| 0.0 | -27.31% | -40.93% |
| 0.05 | -20.79% | -30.65% |
| 0.12 | -12.22% | -18.06% |
| 0.2 | -5.61% | -8.96% |
| 0.25 | -0.78% | -1.82% |
| 0.3 | +2.46% | +2.20% |
| 0.36 | +4.71% | +5.01% |

## 5. DOD-9: external evidence challenge

**Deliverables:** `dod9/dod9-external-challenge.md` and `dod9/dod9-sources.json`.
- 52 source records, with 21 logged queries and 15 exclusions.
- **Admissibility, by owner decision (#603 7242850441):**

| Admissibility | Records | Meaning |
| --- | ---: | --- |
| `EXCLUDED_SCOPE` | 23 | Acquired through a scope workaround. Incident metadata is kept; the content is not admissible. |
| `DISCOVERY_ONLY` | 27 | Search summaries, which cannot support a claim. |
| `EXCLUDED_UNAVAILABLE` | 2 | Not retrieved. |

- **No record in this register is, by itself, admissible evidence.** External claims below rest on the review lane's independent, authorized retrievals of 2026-11-28 (#603 7242776678), cited as that lane's findings. Claim-level replacement records are **partially written**: K-01..K-23 in `dod9/CLAIM-REGISTER.md`. The register is not complete, and has no owner acceptance.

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
- The Intel host is platform-bound: it skips the evaluator, seeded runs and planted defects that the Linux normative host also runs. It still takes about twice as long. That makes it a **hypothesis** that the shared work (lowering, the rustc differential, the export check) is where the time goes. Section 5a's local phase measurements test it.
- **What this does and does not show.** A partition cannot be shorter than its longest case. But the case's *internal* work is not yet profiled, and it may itself parallelize: its rustc differential builds a workspace with a hard-coded `--jobs 2`. Nor is it shown that a different runner or more cores cannot change its runtime.
- The remaining opportunity is **local profiling of BS-36, then BS-07 and BS-39**, on tree `95f216a2` (section 5a). Any change must:
  - keep the inventory and outputs byte-identical;
  - refuse the planted defects;
  - not grow RSS (the Linux ARM `moves` lane already swaps 3 GiB);
  - be qualified only by an ordinary Ready gate.

**9a–9d:**

| Criterion | Status | Gap |
| --- | --- | --- |
| 9a | Met with limit | The historic Nov 25/26 query and exclusion logs are incomplete (recorded, not reconstructed); claims rest only on admissible retrievals |
| 9b | Met | Claim-level register K-01..K-24, including an independent peer-reviewed study (K-22), the self-hosted security guidance (K-23) and historical concurrency (K-24) |
| 9c | Met | Measured bottleneck ranking (sections 5a–5a-iii) and matched controls and treatments with independent comparator acceptance (5b). No controlled cross-stack experiment was run, by design: nextest's preconditions are recorded (`dod9/CLAIM-REGISTER.md` section 3). |
| 9d | Dispositioned | B4/B1 to ordinary qualification (#644); B2 not adopted; B3 rejected; `--jobs 2` retained; residuals in #637 |

## 5a. BS-36 local phase profile (Workstream A)

![Figure 3: local phase profiles of BS-36, BS-07 and BS-39](charts/fig3-phases.svg)

*Figure 3.* Phase seconds computed from each run's receipts (`profile/*/analysis.json` and `processes.jsonl.gz`):
- compilation is `cargo` lifetime;
- execution runs from each build marker to its oracle-agreement marker;
- planted defects are the first-to-last plant span plus one mean gap;
- "everything else" is the rest up to the last Rust marker.

The export is excluded everywhere: BS-36 run 2 lacked Lean, run 3's in-process export was killed by this container's memory limit, and BS-07 and BS-39 were gated by design.

| Run | Compilation | Execution | Planted defects | Everything else | Rust phases total |
| --- | ---: | ---: | ---: | ---: | ---: |
| BS-36 run 2 | 4,362 s | 208 s | 210 s | 262 s | 5,042 s |
| BS-36 run 3 | 4,244 s | 93 s | 288 s | 286 s | 4,911 s |
| BS-07 | 1,992 s | 35 s | 135 s | 120 s | 2,282 s |
| BS-39 run 1 | 710 s | 499 s | 203 s | 129 s | 1,540 s |
| BS-39 run 2 | 732 s | 489 s | 204 s | 125 s | 1,549 s |
| BS-39 B1+B4 | 843 s | 141 s | 210 s | 138 s | 1,332 s |


**Identity:**
- source `c9e05139`, tree `95f216a2`, `semantic_print.rs` blob `f7905cef`, `rust_validate.rs` `9e6adf5c`, `stack_bounds.rs` `be32d197`;
- the qualified test binary `conformance-29863b151ec1d5a7`, the **same binary hash as the hosted lane's**;
- rustc 1.97.1 (`8bab26f4f`), with the default rust-lld linker observed;
- Lean 4.32.2 (`f3b06c70`) at `~/.elan`.

**Host:** this session's container: 4 processors, 16 GiB, no swap configured. The environment is the hosted lane's (`CARGO_INCREMENTAL=0`) plus case telemetry.

**Method:** `prof-tools/profile_case.py` runs `<binary> --exact conformance_bs_36 --nocapture --test-threads=1`. It samples `/proc` every 0.5 s for the process tree (CPU, RSS and each child's crate name), host memory, swap and disk, and timestamps every phase line monotonically. The lock wait is zero, because the case runs alone; the HEAVY mutex and memory admission are uncontended.

**Runs:**
- **Run 1 is invalid and excluded.** It inherited incremental compilation, which the hosted lane disables, and it exhausted the disk.
- **Run 2 is valid up to the export.** Its production export did not run: the pinned Lean toolchain had been removed from this container by this lane's own cleanup (a symlink into a deleted scratch directory). The case **correctly refused** to pass vacuously on the normative host. The toolchain was then restored from the official release, matching the archive SHA-256 recorded at first download (`5f2069e6…72aa`).
- **Run 3** repeats the whole case with Lean present.

**Run 2 phases.** Boundaries come from the case's own markers, the subprocess observations and the sampler.

| Phase | Wall | Evidence |
| --- | ---: | --- |
| corpus construction (320 vectors, 531 modules, 12,699 declarations, 1,000 seeded edits) | 55.2 s | marker |
| project check, lowering of both roots, evaluator agreement (977 + 205 runs) | 17.9 s | markers |
| 29 planted defects, each detected | ≈210 s | markers (≈7.2 s each) |
| harness rendering and filesystem writes (3,659 crates, 1.5 GB of source) | ≈146 s | differential start (285.5 s) to the first `cargo` (431.5 s) |
| **`cargo build --jobs 2` of 2 packages and 3,659 harness binaries** | **4,362 s (86.3%)** | `cargo` life; marker at 4,794.0 s |
| serial execution and oracle comparison of 3,659 binaries | 207.5 s | marker; harness processes |
| stack-bound observation (ordinary mode, 3,659 calls) | ≈21 s | the test process at 1.0 core, no children |
| deletion of the temporary workspace (≈23 GB) | ≈17 s | disk-free samples |
| production export validation | not reached in run 2 | see run 3 |
| **total** | **5,052.8 s** | |

**Repetition (run 3, same binary and environment):**

| Phase | Run 2 | Run 3 |
| --- | ---: | ---: |
| corpus construction | 55.2 s | 62.0 s (overlapped by this lane's 40 s model run; logged in `profile/overlaps.txt`) |
| check, lower, evaluate | 17.9 s | 20.4 s |
| 29 planted defects | ≈210 s | ≈278 s |
| rendering and writes | ≈146 s | ≈166 s |
| **cargo build** | **4,362 s** | **4,244 s (−2.7%)** |
| harness rustc CPU | 7,590 s | 7,383 s |
| mean busy cores | 1.75 | 1.74 |
| harness rustc p50 / p90 | 1.68 / 2.51 s | 1.51 / 2.20 s |
| peak harness rustc RSS | 682 MiB | 686 MiB |
| execution and comparison | 207.5 s | 92.5 s |
| stack observation | ≈21 s | ≈16 s |
| workspace deletion | ≈17 s | ≈16 s |

- The build share and its concurrency cap reproduce within 3%.
- Execution varied by 2.2× between runs. It is under 5% of the case either way and is not a lever.

**Production export: not the hosted workload locally.** In CI the bootstrap project is exported **once** by a separate job (`cargo xtask export-bootstrap`, SPEC §9.4) and handed to the BS-36 leg through `LEXLEAN_BOOTSTRAP_EXPORT` (`production_export::exported` → `export_custody::take`). The leg only takes and validates it: hosted, the time between the workspace deletion (07:03–07:04) and the pass (07:04:41) was under about 90 s, with "used" memory around 2.6 GB.
- Without the variable, run 3's case ran the **whole Lean export inside the test process**: 143 `lake`, 83 `lean` and 56 `leanchecker` processes over ≈630 s. The test process grew from 6.4 GB to 13.9 GB of anonymous memory.
- The **container's memory cgroup then OOM-killed it** (kernel log: `constraint=CONSTRAINT_MEMCG`, `anon-rss:13895644kB`).
- That is a **local-environment divergence, not a BS-36 regression and not a hosted risk observed**. Hosted, the export runs in its own job, so the leg never holds both workloads.
- **Run 3's export portion is excluded.** A faithful export-validation measurement needs the bundle produced first by `cargo xtask export-bootstrap` and passed through `LEXLEAN_BOOTSTRAP_EXPORT`, exactly as the leg receives it.

**Build anatomy (run 2):**
- **rustc:** 3,659 harness rustc processes plus the 2 package crates.
  - Harness rustc CPU totals 7,590 s, against a build wall of 4,352 s.
  - Mean busy cores are 1.75 of 4 (43.6% host utilization). Two rustc processes were live in 99.6% of samples: **the `--jobs 2` cap, not rustc, set the build's concurrency.**
  - Harness rustc observed life: p50 1.7 s, p90 2.5 s. The peak harness rustc RSS is 682 MiB.
  - The two package crates took 0.5 s each.
- **Linking:** linker processes (rust-lld via cc/collect2) were mostly shorter than the sampling interval, so their share is not separable here (B2 and B3 below measure it directly).
- **Execution:** each harness ran in about 57 ms.
- **Resources:**
  - peak test-process RSS 5.4 GiB; peak tree RSS 6.6 GiB;
  - minimum available memory 8.27 GiB; swap 0;
  - peak disk use about 26 GB (hosted: +26 GB, measured by the hosted sampler).

**Why so many binaries:** every rustc run carries the committed schema (`RUSTC_EVERY`: "each run carries the schema, so the corpus is sampled to stay within the memory of a host"). Each run therefore fills a 60,000-weight chunk on its own, giving **3,659 runs → 3,659 chunks → 3,659 binaries**.

**History of `--jobs 2`:** it was introduced in `3bee0bbe` (2026-10-18, "Spread the compiled differential over harness binaries of one package"), together with the chunking, because one harness holding the whole corpus was killed for memory. **It is a memory safeguard, not a tuning default.** Raising it is outside B1–B3. It would need its own memory evidence on every native host, including the 16 GiB Linux ARM host whose `moves` lane already reaches the swap warning, and owner approval.

**What this establishes:**
- The section 5 hypothesis is confirmed for this case: the shared compiled differential dominates.
- Rust compilation and linking of the harnesses is **≈86%** of BS-36's wall time here. Execution is about 4%, and stack observation and corpus phases together are under 10%.
- **Rust-specific:** harness compilation (rustc), linking and debug information.
- **Harness-specific:** one binary per run, serial execution, the per-binary stack check and the job cap.
- **Provider:** core count, memory and disk.

## 5a-ii. BS-07 local phase profile (`rust_lower::case`)

**Setup:** the same binary, source, host and environment as BS-36. For BS-07 and BS-39, `HOME` points at an empty directory (with `CARGO_HOME` and `RUSTUP_HOME` pinned; `profile/bs07-run1/env.json`), so the case's own Lean detection reports the toolchain absent.
- The case therefore **refuses at its export gate**, as the normative host requires, after every Rust phase has completed.
- This is deliberate. Locally the in-process export is not the hosted workload, and it exhausted this container's memory in BS-36 run 3.
- **Diagnostic only:** the run makes no qualification claim, and the export phase is not measured.

| Phase | Wall | Evidence |
| --- | ---: | --- |
| corpus construction (446 vectors) | 40.5 s | marker |
| differential 1 (vectors): rendering and writes | ≈61 s | to the first `cargo` (101.1 s) |
| differential 1: **build of 4 packages and 260 harness binaries** | **1,836 s** | marker at 1,937.0 s |
| differential 1: execution and oracle comparison (1,784 runs) | 31.8 s | marker |
| stack observation, workspace deletion, 150 + 1,500 mutants, evaluator agreement for 4 roots | ≈12 s | markers (the evaluator itself is under 2 s) |
| differential 2 (seeded): build of 49 harness binaries | ≈150 s | marker (161.2 s on the differential's clock) |
| differential 2: execution (6,000 runs) | ≈3 s | marker |
| 20 planted defects, each detected | 128 s | markers |
| export validation | not measured (gated, by design) | |
| **total** | **2,286.8 s** (hosted normative: 1,529.8 s) | |

- **Build:** about 87% of the case. Harness rustc CPU is 3,859 s, with **1.89 of 4 cores** busy, so the two-job cap again sets concurrency.
- **Harness rustc:** p50 8.6 s, p90 26 s, and the largest **110 s**.
- **Memory:** **peak harness rustc RSS 4.4–4.5 GiB**, and 21 of 308 harness compilations exceeded 2 GiB. The outliers are each root's oversized chunk 9, which the chunker keeps intact by design. Test-process RSS peaked at 8.3 GiB, the tree at 12.9 GiB, and **minimum available memory was 1.59 GiB**. Swap was 0.
- **This is direct evidence for keeping `--jobs 2`:** a third concurrent harness rustc at about 4.4 GiB would exhaust a 16 GiB host.
- **Rendering and execution** are each under 3%. Stack observation for about 309 binaries is about 2 s, so B1 is negligible for BS-07.
- **No shared literal construction:** the 260 vector binaries are 4 roots × 65 chunks over the same inputs, but each root's package defines its own ADT types, so the literals are typed per package and cannot be compiled once and shared.

## 5a-iii. BS-39 local phase profile (`core_print::case`), 2 runs

**Setup:** the same identity and environment as BS-07, with the export gated by design (diagnostic only).

| Phase | Run 1 | Run 2 | Evidence |
| --- | ---: | ---: | --- |
| corpus (39 vectors, 535 core modules, 25 + 500 seeded edits) | 52.9 s | ≈53 s | marker |
| evaluator agreement (65 runs) | 10.1 s | 9.0 s | marker |
| 29 planted defects | ≈200 s | ≈200 s | markers |
| rendering and writes | ≈62 s | ≈62 s | differential start to first `cargo` |
| **build of 322 harness binaries** | **709 s** | **731 s** | marker; 1.87 / 1.86 busy cores |
| **serial execution and oracle comparison (1,074 runs)** | **499 s (32%)** | **489 s (32%)** | marker; a harness process live in 99.8% of samples |
| stack observation and deletion | ≈4 s | ≈2 s | markers |
| **total** | **1,541.6 s** | **1,550.2 s** | hosted normative: 1,022 s |

- **Execution is BS-39's second bottleneck,** and the two-job cap does not bound it: the binaries run strictly one at a time.
- **Workload:** each binary is single-threaded, CPU-bound for about 1 s, and peaks at only **36 MiB** RSS. Across the three cases, harness execution peaks at 7–37 MiB per process, against 0.7–4.5 GiB per harness *compilation*.
- **Candidate B4,** bounded parallel execution with each binary still in its own fresh process, was measured on a byte-exact snapshot of run 2's 322 built binaries (section 5b).
- **Memory:** peak harness rustc RSS is lower than BS-07's, peak tree RSS is 6.5 GiB, and minimum available memory is 8.4 GiB.

## 5b. BS-36 optimization candidates (Workstream B, isolated; nothing proposed for production)

**Method:**
- Every candidate is measured against a matched baseline on a **byte-exact hardlinked snapshot** of the workspace that `rustc_differential` generated in run 2 (git-independent; `Cargo.toml` sha256 `b8c98b3b…`, `Cargo.lock` `b98b3891…`).
- **Subset:** a fixed 208 chunks (`print_at` 0–159, `print_semantic_module` 0–47).
- **Environment:** the case's own (`RUST_MIN_STACK` 64 MiB, `RUSTFLAGS` removed, `CARGO_INCREMENTAL=0`, `--offline --workspace --jobs 2`).
- **Runs:** each from a fresh target directory, 3 repetitions, variants interleaved within each repetition so that host drift is paired out.
- **Checks:** every chunk's stdout and exit status is compared, by SHA-256, with the same chunk under that repetition's base.
- **Tools:** `profile/tools/exp_group.py` and `exp_stack.py`; results in `profile/experiments/`.

| Variant | Build wall (r1 / r2 / r3) | Paired change vs base | Build CPU change | Peak rustc RSS | Target disk | Output equivalence |
| --- | --- | --- | --- | ---: | ---: | --- |
| base (one binary per chunk; today) | 242.6 / 244.1 / 272.4 s | — | — | 620 MiB | 2.63 GB | — |
| **B2** `debug = "none"` | 235.5 / 245.5 / 262.9 s | −2.9 / +0.6 / −3.5% (**mean −1.9%**) | −2.9 / +0.4 / −3.8% | 600 MiB | **0.92 GB (−65%)** | 208/208 identical ×3 |
| **B3** 4 chunks per binary | 237.1 / 276.2 / 294.6 s | −2.3 / +13.1 / +8.1% (mean +6.3%) | −2.2 / +12.6 / +8.0% | 934 MiB | 1.03 GB | 208/208 identical ×3 |
| **B3** 16 per binary | 224.2 / 262.7 / 270.4 s | −7.6 / +7.6 / −0.7% (mean −0.2%) | −8.0 / +6.8 / −1.1% | 1,703 MiB | 0.63 GB | 208/208 identical ×3 |
| **B3** 64 per binary | 240.8 / 259.8 / 250.0 s | −0.8 / +6.4 / −8.2% (mean −0.9%) | −5.9 / +1.3 / −8.6% | **3,569 MiB** | 0.53 GB | 208/208 identical ×3 |

![Figure 5: B2 and B3 paired change in build plus execute time](charts/fig5-b2-b3.svg)

*Figure 5.* Dots are the three paired repetitions and the tick is the median, computed by PR #643's independent comparator (`profile/experiments/matrix-acceptance-643.json`). No variant was faster in all three pairs. Build plus execute is used here, while the table above shows build alone.

Swap was 0 in every run. Minimum available memory was 13.6 GiB for base and 8.2 GiB at 64 chunks per binary.

**Evidence custody** (`profile/experiments/`):
- `inventory.json`: the independent 208-chunk inventory (SHA-256 of every chunk's `main.rs` and `Cargo.toml`; inventory digest `2e3bf94f…f4be`), the snapshot identity, the package-file digests, rustc and cargo 1.97.1, the environment and the host.
- All **15 per-chunk output digest maps** (`outputs-*.json`), the scalar receipts (`results.jsonl`) and `summary.json`.
- `stack.json`: 7 of the 8 bisected rows. The first row was cut off by the console and was not saved; the experiment was not re-run only to reconstruct it.

**Independent comparator.** PR #643's `matrix_acceptance.review` (sha256 in the receipt) was run unmodified over all 15 cells and maps (`matrix-acceptance-643.json`).
- It accepts the matrix: complete cells, `jobs=2`, zero exits, and per-chunk digests identical to each repetition's base and stable across repetitions.
- Its paired build-plus-execute medians are −2.848% (`debug:none`), +8.156% (4 per binary), −0.624% (16) and −0.806% (64). No variant is faster in all three pairs. These match the review lane's replay (#603 7246747320).
- Its resource limits were set to the host's physical bounds **after** the runs; they were not predeclared thresholds.

**Confound:** the variants ran in a fixed order within each repetition (`exp_matrix.sh`). An order or time effect therefore cannot be excluded for differences this small. That strengthens, rather than weakens, the conclusion that neither B2 nor B3 has a measurable time benefit.

**B3, bounded multi-chunk binaries:**
- **Construction:** each original chunk stays verbatim as its own module. An explicit `argv` selector runs exactly one chunk, in a fresh process, on the same 64 MiB thread and with the same `work` line. A missing, out-of-range or malformed selector exits 2 with no output: **0 failures across all grouped binaries**.
- **Result: rejected on measurement.** No grouping size gave a consistent wall-time or CPU gain; the paired spread (−8% to +13%) exceeds any mean effect. Peak rustc memory, meanwhile, grew **1.5×, 2.7× and 5.8×**.
- **Why:** the build is dominated by compiling each chunk's literal-heavy code, not by per-binary fixed costs such as linking or crate metadata. The theoretical saving from fewer link steps does not appear.
- The existing one-binary-per-chunk design is kept. It is also the one with the lowest memory per compiler process, which is the safeguard `3bee0bbe` introduced it for.

**B2, `debug = "none"` instead of `"line-tables-only"`:**
- **Time:** about 2% (paired mean), within run-to-run noise in one of three repetitions.
- **Disk:** −65% per harness target. Scaled to the full case, roughly 26 GB → about 9 GB on the hosted runner; this is an estimate, not measured on the full case.
- **Stack:** the least finishing stack is identical across base, `debug:none` and 4-per-binary for all 8 sampled chunks: 448 KiB each, in 64 KiB granules, always with the base output (`profile/experiments/stack.json`). This is sample evidence, not a proof for every chunk.
- **Diagnostic cost:** harness panic backtraces lose file and line. The repository's own `Cargo.toml` keeps line tables precisely because "backtraces keep their file and line, which is all a failing gate needs."
- **Recommendation: not adopted.** The time gain is negligible and costs failure diagnostics. Keep it as a documented option if runner disk becomes the binding constraint, which it is not today (the hosted case peaks at 64% of the disk).

**B1, ordinary-mode stack-bound check once per distinct subject.** Implemented on the isolated local branch `perf/603-bs36-candidates`: commit `693756145afba8580e418e49164a3f84939716cd`, tree `68b2f75a`, parent `c9e05139`.
- **Files:** `stack_bounds.rs` blob `fb94fc7d`, `rust_validate.rs` blob `82b2db48`. Review copy: `profile/candidates/perf-603-bs36-candidates.patch` (the B1 and B4 series as of `9c88d872`, sha256 `eb7c0948…`). The current head is on draft PR #644 (`7d07186a`, which adds the spawn-ordering repair).
- **Branch:** not pushed. No pull request is opened, because a pull request would dispatch hosted `reproducibility.yml`.
- **Change:**
  - `stack_bounds::observe_all(corpus, built)` replaces the per-binary loop in the shared `rustc_differential`.
  - In ordinary mode it checks each distinct subject once, at its first binary, and fails exactly where the per-binary check first would.
  - In measurement mode (`LEXLEAN_MEASURE_STACK`) every binary is still bisected, and `retain_largest` keeps the maximum.
  - The other `observe` call sites (`bootstrap.rs`, `stdlib_json_read.rs`) are unchanged.
- **Local qualification:**
  - 9 new unit tests pass:
    - first-occurrence order;
    - per-binary bisection in measurement mode;
    - an empty corpus;
    - failure at a subject's first binary;
    - an unknown subject refused by the real check;
    - a missing row;
    - a malformed record;
    - both BS-36 subjects present in the committed record;
    - maximum-bound retention.
  - `cargo clippy -p repo-conformance --all-targets -- -D warnings` is clean, and `cargo fmt --check` is clean.
  - **Two planted defects are each caught by exactly the intended test:** ignoring measurement mode fails the measurement test; never deduplicating fails the ordinary-mode test.
- **Measured ceiling:** about 16–21 s per BS-36 run (0.3–0.4%), which is below whole-case run-to-run noise (about ±120 s in the build). It is therefore to be measured on its own separable phase, not claimed as a case-level speed-up.
- **Not yet:** the full gate (`just vv`), a hosted Ready gate, or owner approval.

**B1 measured on its own phase** (`profile/experiments/b1-micro.json`; harness `profile/tools/b1bench`):
- **Method:** in one process, 5 interleaved repetitions, ordinary mode, BS-36's measured shape (3,225 + 434 entries).
- **Result:** the qualified per-binary loop takes **17.13 ± 1.04 s** (4.68 ms per call); `observe_all` takes **0.011 ± 0.002 s**, a 99.9% reduction of this phase.
- **Agreement with the case:** this matches the 16–21 s observed inside BS-36 runs 2 and 3.
- **Effect per case:**
  - BS-36 about 17 s (0.3–0.4% of the case);
  - BS-07 about 305 redundant checks, about 1.4 s;
  - BS-39 about 320 redundant checks, about 1.5 s.

**Aggregate B1 opportunity:** the shared differential has **51 call sites in 43 bootstrap case files**. Only BS-36, BS-07 and BS-39 have **measured** binary counts (3,659; 309; 322). For the others, any figure would be an extrapolation of per-call cost × an unmeasured binary count; none is claimed.

**B4: bounded parallel execution of harness binaries** (new candidate, from BS-39's measured execution bottleneck).
- **Experiment:** a byte-exact hardlinked snapshot of BS-39 run 2's 322 built binaries (`profile/tools/snapshot_on_build.sh`, taken at the build marker). Each binary runs alone in its own fresh process with the case's inherited environment (default 64 MiB harness stack). Concurrency is 1 (today), 2 or 4. There are 3 repetitions, with **variant order shuffled per repetition** (seed `0x603B4`, recorded), which removes the fixed-order confound of the B2/B3 matrix. Every binary's stdout SHA-256 and exit status are compared with that repetition's serial run (`profile/experiments/b4-exec.json`, which records each binary's SHA-256).

| Concurrency | Wall (r1 / r2 / r3) | Paired change vs serial | Outputs vs serial | Min available memory |
| --- | --- | --- | --- | ---: |
| 1 (today) | 500.0 / 513.1 / 523.4 s | — | serial stable across repetitions | 14.92 GiB |
| 2 | 261.9 / 257.6 / 251.7 s | −47.6 / −49.8 / −51.9% | 322/322 identical ×3 | 14.91 GiB |
| **4** | **122.3 / 123.5 / 123.1 s** | **−75.5 / −75.9 / −76.5%** | 322/322 identical ×3 | 14.86 GiB |

![Figure 4: B4, executing BS-39's 322 harness binaries by concurrency](charts/fig4-b4-execution.svg)

*Figure 4.* Mean of three shuffled repetitions (`profile/experiments/b4-exec.json`). Every binary's stdout and exit status were identical to serial in every repetition.

- **Result: faster in every pair, with identical outputs and negligible memory.** The whole harness-output volume is 77.8 MiB for BS-39 (max 0.6 MiB per binary).
- **Implementation:** on the isolated branch, commit `9c88d8726f5110081cf5bbadb4e189ad89f37cdb` (tree `635c0f2c`; `rust_validate.rs` blob `ecfff9d6`).
  - Binaries run in batches of 32, at most min(processors, 4) at once, each in its own fresh process.
  - The existing assertion body is unchanged and applied in the original order per batch, so the first failure reported is the serial one and at most one batch of outputs is held.
  - Compilation and `--jobs 2` are untouched.
- **Tests:** 4 new unit tests:
  - output order for 1, 2, 4 and 16 workers, using scripts that finish out of order;
  - a failing binary returned in place, so the first failure in order is the planted one;
  - an empty batch;
  - the worker bound.

  A planted defect (outputs reversed) **fails both order-sensitive tests**. Clippy `-D warnings` and fmt are clean.
- **Estimated case-level effect** (extrapolated from the measured execution phases, not measured): BS-39 about −380 s locally (about 25% of the case); BS-36 about −70 to −150 s; BS-07 about −25 s.
- **Case-level verification** (`profile/bs39-cand1/`): the conformance test binary was rebuilt from the candidate branch (sha256 in `binary.txt`) and run on BS-39, with the same environment and gate as baseline runs 1 and 2.
  - **Correctness:** all 1,074 runs agree with the oracle, the 29 planted defects are detected, and the run reaches the same export gate.
  - **Execution phase:** **141.1 s**, against **499 and 489 s** in the baselines (−71%). That is a little short of the snapshot's −76%, because batches of 32 leave a tail at each boundary.
  - **Stack observation and deletion:** 2.0 s, against 2–4 s.
  - **Whole case:** 1,333 s against 1,541 and 1,550 s, even though the candidate's *unchanged* build ran about 180 s slower from host drift (909 s against 709 and 731 s). The matched comparison is the execution phase.
  - This is one candidate run, diagnostic and with the export gated. It is not normative qualification.

**What would actually move BS-36.** The measured lever is the build's concurrency: two of four cores sat idle for about 72 minutes. The cap exists as a memory safeguard, so changing it is an owner decision that needs per-host memory evidence. It is **not** among the candidates evaluated here.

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

![Figure 1: BEFORE share of allocated time vs share of modeled private-repository cost](charts/fig1-sku-share.svg)

*Figure 1.* Shares of the 3,631 BEFORE executions (`charts/data.json` → `fig1_sku_share`). Cost here is the **modeled private-repository cost** (modeled billable-equivalent minutes × dated standard private rate), not billed usage. Actual billed usage for this public repository's standard runners is $0 by policy.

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

## 6b. Historical runner concurrency and self-hosted capacity (DOD-9/10)

`tools/concurrency.py` → `dod9/concurrency.json` (input bound to sha256 `49cc7d68…0cca`).
- **Inputs:** the 3,631 BEFORE executions, carried duplicates removed, as half-open intervals.
- **Span:** 2026-11-14T10:02:59Z to 2026-11-23T02:11:27Z, which is 208.1411 h, idle included.
- **Agreement:** the review lane (#603 7243810509) computed the same values independently.

| SKU | Job-hours | Mean concurrent | p95 | p99 | Peak | Fixed peak-fleet occupancy |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ubuntu-24.04 | 1,071.249 | 5.147 | 34 | 40 | 48 | 10.72% |
| ubuntu-24.04-arm | 74.200 | 0.356 | 2 | 2 | 3 | 11.88% |
| windows-2022 | 119.712 | 0.575 | 4 | 6 | 10 | 5.75% |
| macos-15 | 98.180 | 0.472 | 2 | 3 | 5 | 9.43% |
| macos-15-intel | 99.505 | 0.478 | 3 | 4 | 5 | 9.56% |

- **Peaks:** the SKU peaks sum to 71 slots, but the simultaneous all-SKU peak is 56. A hypothetical fixed fleet sized to each SKU's peak would be **9.90%** occupied.
- **Above p95:** caps at each SKU's p95 sum to 45 slots. Occupancy above them integrates to **65.301 slot-hours**. That is observed overflow if historical start times were kept, **not** queue delay.
- **What this is not:** queue delay, capacity demand, physical core equivalence, future load or a peak guarantee. It covers only the selected exact-final-head workload; other CI activity is omitted.
- **Economics:** standard hosted compute for this public repository is **$0 by policy** (K-02), so self-hosting cannot lower that charge. A self-hosted case would have to rest on latency, capacity or control, measured separately, and on a TCO that includes hardware, depreciation, operator time, isolation, logs, network and storage. **No TCO is estimated and no saving is claimed.**
- **Security (K-23):** the provider discourages self-hosted runners for public repositories, because untrusted pull requests can compromise persistent runners. JIT runners still need clean infrastructure, and unmatched jobs can queue for up to 24 h. **Recommendation:**
  - no persistent public-PR runner pilot;
  - hosted direct qualification stays the default;
  - isolated, trusted local profiling stays within the existing bounds.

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
- **Self-test:** 42 planted defects, each refused **at its intended boundary**:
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
  - a carry relabelled to a fabricated lane with no lane inventory, an explicit lane contradicting the inventory, and an inventory naming a job the extract lacks;
  - duplicate JSON key and invalid mode;
  - altered input bytes and an altered total.

  **Five positive controls must be accepted:**
  - rows in reverse order;
  - a carried row with reordered labels;
  - the actual carried record spelling its instants `+00:00` instead of `Z`.

  Those three leave every total unchanged. The remaining two move exactly one execution:
  - parallel same-name jobs on distinct explicit lanes, **accepted only because a lane inventory assigns them**;
  - a sequential retry on one lane with touching windows.

  The lifecycle dataset has no carried execution, so its six carry plants and two carry positives are not applicable: 36 of 42 refused, 3 positives accepted.
- **Lane binding (#642 7244090966):** an explicit `lane` is accepted only from an independent lane inventory (`--lanes`, digest-bound under `--expect`, which then must pin it). The fixed frozen evidence uses no lane field: the name is the lane, valid for these extracts only.
- **Defects the controls found, both fixed:**
  - The first version keyed carries on the outcome, so a carried row with a changed outcome counted as a second execution.
  - The second version tracked only the origin attempt. The review lane's counterexample was a distinct-ID copy of BEFORE job 132576017459 (run 43582153525, attempt 2). That version **accepted** it, counting 417 carries; the current version refuses it at `carry`.
  - The third version (`a16290a9`) keyed executions on the runner and on the raw timestamp strings. On the same actual record (runner 1000133155, 10:02:59Z–10:03:44Z), **both** review counterexamples were accepted *as an extra execution* (3,632 executions, 415 carries, +45 s):
    - changing the carry's runner to 1000133156;
    - spelling its instants `+00:00`.

    The current version **refuses** the first at `carry` and **preserves** the second as one carried execution: 3,631 executions, 416 carries, totals unchanged.
- **Terminology correction (2026-11-29):** the replay receipts' key `billed_minutes` was renamed `modeled_billable_minutes`, in `replay_compact.py`, both `expected.json` files and the receipts. Every value is unchanged (BEFORE 89,561; lifecycle 5,885). These are modeled per-job-ceiling minutes, never observed billed usage. The historical `before/ledger.json` and `lifecycle-624/ledger.json`, written by the superseded analyzer, keep their original key as history.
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
- **Live check (2026-11-28T16:46Z):** `release/v0.5` is unchanged since activation, and the search `repo:UOR-Foundation/lexlean is:pr is:merged merged:>2026-11-28T08:07:48Z` returned `total_count 0` (`incomplete_results false`), and later review-lane checks also returned zero (search-index limits apply). **No AFTER cohort existed at writing.** None is fabricated. DOD-10b is passive observation under the collection procedure in `dod10/AFTER-COLLECTION.md`.
- **Protocol:**
  - The cohort is the first 50 ordinary merged PRs after activation, with BEFORE's inclusion rule: exact-final-head runs, all attempts, and postmerge recorded separately.
  - **Four non-interchangeable scopes** are recorded separately (section 8a):
    1. exact-final-head allocation;
    2. strictly premerge allocation;
    3. obligation-complete qualification;
    4. full development lifecycle.

    Event type, commit identity, obligation mapping and temporal boundary are separate fields. No AFTER figure in one scope is ever compared with a BEFORE figure in another.
  - Acquisition uses the same read-only fetcher (`tools/fetch_before.py`), and accounting uses the **corrected fail-closed replay** (`tools/replay_compact.py`), not the superseded `analyze_before.py`.
  - Deduplication is by canonical execution identity. Never-allocated intervals are reported as an observed unallocated-wait proxy, never as allocation and never as verified queue time.
  - Obligations are accounted per configuration.
  - Each PR records its configuration-blob hash. PRs under a different configuration form their own stratum.
  - Report p50, p90 and p95 with denominators, plus missing and censored runs, retries, failures and cancellations, the observed unallocated-wait proxy, critical path, time to first actionable failure and time to green.
  - Draw no causal percentage across unmatched workloads. State the corpus growth (IDs and bootstrap cases) as a confounder.
  - Keep CI metrics distinct from DORA production metrics.

## 8a. Four measurement scopes and the post-merge share of BEFORE (DOD-10b)

**Finding (#603 7243871168, reproduced exactly here).** Exact-final-head attribution is not premerge execution.
- **Method** (`tools/temporal_scope.py` → `dod10/temporal-scope.json`): every BEFORE execution [a, b) is split at its PR's `merged_at` into a premerge part, max(0, min(b, m) − a), and a post-merge part, max(0, b − max(a, m)).
- **Inputs:** bound to sha256 `10e98355…b420` (frozen inventory, git blob `6978133b`) and `49cc7d68…0cca` (extract).
- **Conservation:** holds per PR and in aggregate.

| Portion | Jobs | Seconds |
| --- | ---: | ---: |
| completed at or before merge | 2,892 | 4,065,753 |
| crossed merge | 109 | 280,402 (33,428 pre, 246,974 post) |
| started at or after merge | 630 | 920,086 |
| **exact-final-head total (frozen)** | **3,631** | **5,266,241** |
| strictly premerge portion | — | 4,099,181 |
| post-merge portion | — | **1,167,060 (22.16%)** |

![Figure 2: BEFORE exact-final-head allocation split at each PR's merge](charts/fig2-temporal-scope.svg)

*Figure 2.* Hours by base branch (`charts/data.json` → `fig2_temporal_scope`): release/v0.4 10.86% after merge (5 of 25 PRs), main 37.42% (9 of 16), release/v0.5 17.03% (1 of 7). The scopes are never compared across.

- **Spread:** 15 of the 50 PRs have post-merge allocation within this scope.
- **Per-PR median:** exact-final-head 1,776.35 min; strictly premerge 1,441.642 min, which is 18.84% lower **purely from the scope**.
- **By base:**
  - release/v0.4: 10.86% post-merge (5 of 25 PRs);
  - release/v0.5: 17.03% (1 of 7);
  - main: 37.42% (9 of 16).
- **By workflow** (post-merge seconds):
  - `pull_request:ci` 1,143,409;
  - `push:regenerate` 19,897;
  - `workflow_dispatch:regenerate` 2,722;
  - `pull_request:reproducibility` 1,032.
- **Run coverage:** 117 of the 128 frozen runs have job rows; 11 have none.
- **Controls (12/12 pass):** before, after and crossing; both exact merge boundaries; zero duration; refusal of negative duration, missing timestamps and naive timestamps; per-PR conservation; reconciliation with the frozen total; inventory membership.

**The four scopes stay separate and are never compared across:**

| Scope | BEFORE value | Status |
| --- | --- | --- |
| 1. exact-final-head allocation | 5,266,241 s (frozen; unchanged) | computed |
| 2. strictly premerge allocation | 4,099,181 s | computed (a separate view) |
| 3. obligation-complete qualification | — | **not computed.** Owed postmerge exact-tree and native validation is not derivable from timestamps, and post-merge allocation is not automatically an obligation. |
| 4. full development lifecycle | — | **not computed.** Earlier revisions, recovery and regeneration fall outside this extract. |

**Rules for comparison:**
- A run's event type is not a temporal boundary. Two `pull_request` CI runs were created at or after their merge, re-verified here: #584's run 44534653426 two seconds after, and #587's run 44544723678 in the same second (14:31:46Z).
- Minute-ceiling cost applies to whole executions, so any time-proportional split of a crossing job is a modeled allocation, not a second bill.
- **No AFTER figure in one scope may be compared with a BEFORE figure in another.** Above all, never compare premerge AFTER against full exact-head BEFORE: that would manufacture an 18–22% saving from the scope alone. The frozen baseline is not rewritten.

## 9. Assurance, security and release integrity

- **Gate:** the complete normative gate, with no omitting test selection. Exact-tree reuse only, no build cache, full-SHA action pins, workflow-level `contents: read`, and drafts allocating zero runners.
- **Fail-closed custody:**
  - receipts must sit at exact paths with positive attempts and exact lane assignment;
  - regeneration delivers a patch set with checksums to a predicted tree, and `4cc081e1` was confirmed byte for byte across hosts;
  - the merge tree must equal the qualified head tree (`95f216a2`, verified);
  - `tag` publishes only on a version change, which the merge did not have.
- **Never success:** a skipped, `action_required`, held or budget-exhausted status is never treated as success.

## 10. Methodology (repository-agnostic)

1. **Measure first.** Reconstruct allocation from raw provider pages of every attempt, and deduplicate by a canonical execution identity, never by job ID or mutable runner metadata. A job cancelled before a runner was assigned is not allocation. Its interval is an observed unallocated-wait proxy, not verified queue time.
2. **Separate the phases** (generic scheduling, batching, stack-specific tuning). Freeze each before the next, and never double-count.
3. **Prefer exact-tree custody to speculative reuse.** Any composite is a new tree and needs a new full gate.
4. **Before admitting batching, measure the failure rate and how failures are attributed.** The answer flips around break-even (≈0.25 here).
5. **Find the longest serialized unit** (here, one test case held by a memory lock). With its within-case runtime unchanged, it is a **lower bound on the current schedule**: no lane partition beats it. It is not shown to be indivisible. Its internal work (for example its compiler subprocesses) may parallelize or shrink, and a different runner may change it. Profile it before buying capacity.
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
- **Optimization:** B4 and B1 await native qualification (#644). Further optional work is in #637 (CI-11..CI-16).
- **The historic DOD-9 search logs** are incomplete.

## 13. Criterion-by-criterion closure status

This section mirrors the canonical #603 tracker as reconciled on 2026-11-29: **9/10 primary milestones reconciled**.
- DOD-1..7 were owner-accepted.
- DOD-8 and DOD-9 are dispositioned through a delegated tracker reconciliation based on the closure packet, the final recommendation (#603 7248603579) and its independent review (7248632029). This is not a claim of separately recorded explicit owner approval of each recommendation.
- DOD-10 is open.

| Criterion | Evidence | Status |
| --- | --- | --- |
| 8a classify/simulate | Nine-scenario exact replay; matched v3 Monte Carlo (8 controls); v4 elapsed-time speculation (31 / 12 / 10 edges, 25 controls; analytic and Monte Carlo agree) | **met** (no attributed member failure probability exists; none fabricated) |
| 8b govern/falsify | Exact-tree custody; 22 selected PRs, 0 evidence-approved composites; receipt-validator refusals | **met** |
| 8c pilot/measure | #607/#609 receipts; full #624 41-run lifecycle; four measurement scopes | **met (observational;** no counterfactual hosted pilot) |
| 8d decide/deliver | **NO_ADOPTION** of staging, rollups and merge queues; direct exact-tree qualification retained; reopen triggers in #637 CI-06 | **dispositioned** |
| 9a protocol | Frozen evidence; admissibility-classified register (23 records out of scope, 27 discovery-only, 2 unavailable); historic query logs incomplete (recorded) | **met with limit** |
| 9b claim matrix | `dod9/CLAIM-REGISTER.md` K-01..K-24, including the peer-reviewed K-22 | **met** |
| 9c adversarial comparison | Measured bottleneck ranking (sections 5a–5a-iii); matched controls and treatments; independent comparator acceptance | **met** |
| 9d deliver/reconcile | B1 and B4 to ordinary qualification (#644; **not production-qualified**); B2 not adopted; B3 rejected; `--jobs 2` retained; nextest, larger and persistent self-hosted runners not adopted for this bottleneck; residuals #637 CI-11..CI-16 | **dispositioned** |
| 10a evidence freeze/replay | 128 BEFORE and 41 lifecycle runs replayed fail-closed (42 refusals, 5 positives); input digests verified independently 6/6; original ledger kept beside its correction | **met** |
| 10b sustained outcomes | Protocol, activation identity `c9e05139`, four scopes, collection procedure (`dod10/AFTER-COLLECTION.md`) | **open: 0/50** natural PRs (#637 CI-08); passive observation |
| 10c case study | This document, with executive summary, figures and reconciled status | **open: submitted** for independent review and owner acceptance; publication held |
| 10d transfer and close | `CI-GUARD-LESSONS.md` and `CI-GUARD-REQUIREMENTS.md`; upstream delivery receipt in #603 | **open** until the transfer receipt is recorded and accepted |

### 13a. Status by stage (2026-11-29)

| Item | Committed | Tested locally | Independently reviewed | Production qualified | Merged / accepted |
| --- | --- | --- | --- | --- | --- |
| DOD-1..7 | yes | yes | yes | yes | owner-accepted |
| DOD-8 (8a–8d) | yes | yes | yes | n/a (no adoption) | dispositioned in tracker reconciliation |
| DOD-9 (9a–9d) | yes | yes | yes | candidates: #644 pending | dispositioned in tracker reconciliation |
| 10a replay | yes | yes | yes | n/a | checked in tracker |
| 10b cohort | protocol yes | scope tools yes | yes | — | open (0/50) |
| 10c case study | yes (this commit) | figures regenerate byte-identically from receipts | pending | n/a | open |
| 10d transfer | drafts yes | n/a | partial | n/a | open |
| B4 + B1 (#644) | yes (`7d07186a`) | yes (15 tests, planted defects caught, clippy and fmt clean) | source PASS (#644 7248705262) | **no:** native `just vv` and a hosted Ready gate pending | no (draft) |
| B2 `debug = "none"` | experiment | measured | yes (7246747320) | not proposed | no adoption |
| B3 multi-chunk binaries | experiment | measured | yes (7246747320) | rejected | rejected |
