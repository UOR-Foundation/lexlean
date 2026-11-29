# DOD-10b AFTER cohort: collection procedure and monitoring cadence

This procedure collects the first 50 ordinary merged PRs after activation, and their exact-final-head CI, so they can be compared with the frozen BEFORE cohort scope by scope.
- It is **passive observation**: it never opens, merges, re-runs or dispatches anything, and it never blocks development.
- #637 CI-08 tracks it.

## Frozen definitions (unchanged)

| Item | Definition |
| --- | --- |
| Activation | `c9e05139` (#624), merged into `release/v0.5` at **2026-11-28T08:07:48Z**. Other bases record their own configuration at each PR's merge. |
| Cohort | The first **50 ordinary PRs merged strictly after activation**, in merge order. Ties at the same instant need an authoritative order, or they are held. |
| "Ordinary" | **Proposed rule, which needs owner approval before the first comparison** (#643). An ordinary PR is a contributor PR merged into `main` or a `release/*` line. Excluded, with the reason recorded: release cuts (`cut/v*`), forward merges (`forward/*`), regeneration-only deliveries (`regenerate/*`), and #603's own evidence or advisory PRs. Exclusions are never inferred from cost or outcome. |
| Inclusion | BEFORE's rule: every workflow run on the PR's **exact final head**, with **all attempts**, and postmerge recorded separately |
| Scopes (never compared across) | 1. exact-final-head allocation; 2. strictly premerge (each execution clipped at the merge instant); 3. obligation-complete (owed postmerge exact-tree and native validation, mapped per configuration); 4. full lifecycle (earlier revisions, recovery, regeneration) |
| Strata | Base line; configuration blob hashes at merge; whether the PR changes CI itself. A PR under a different configuration forms its own stratum. |
| Metrics | Allocated compute by SKU; modeled billable-equivalent minutes; modeled private-repository cost (dated rates); actual billed usage (**$0 by policy** for public standard runners, otherwise unknown). Also: the observed unallocated-wait proxy, critical path, first actionable failure, time to green, retries and failures, and assurance parity. Report p50/p90/p95 with denominators, plus censored and non-green runs. |

## Procedure

Run each step read-only, from `.github/metrics/closure-603`. The tools from advisory #643 live in its branch's `.github/metrics/closure-603/tools/independent/` directory (`research/603-independent-cohort-preflight`, read here at `94d45329`).

1. **Enumerate merges** after activation through a cursor-linked listing of merged PRs. Keep the raw pages, then validate membership with #643's `after_cohort.select`.
   - Pages must be complete, with an unbroken cursor chain, unique positive PR numbers, zoned timestamps inside the window and full source identities.
   - Every candidate needs a recorded ordinary or excluded classification; an unclassified PR is held.
   - Any previously published cohort prefix must not change.
   - The result stays `PROVISIONAL` until 50 PRs are selected.
2. **Acquire each selected PR's runs** with #643's `acquire_jobs.capture(run, head, out)`.
   - It reads terminal run metadata before and after, and all `filter=all` job pages at two page sizes.
   - It requires identical inventories across page sizes and writes a SHA-256 manifest last, into a new directory.
   - It refuses live, drifting, foreign-head or foreign-attempt data.
3. **Compact and replay fail-closed** with `tools/replay_compact.py`, against the cohort's own frozen inventory and fetch index, pinned by `--expect`. The same 42-plant self-test must pass on the cohort extract.
4. **Split scopes** with `tools/temporal_scope.py` (premerge versus post-merge, with conservation), and map scope 3's obligations per configuration.
5. **Compare like with like.** Compare BEFORE and AFTER per scope, per stratum and per SKU. Record confounders: corpus growth (IDs and bootstrap cases), runner image changes, #644 or later CI changes. No percentage is drawn across unmatched workloads.
6. **Watch thresholds.** Feed native-lane receipts to #643's `native_watch.evaluate`, using the CI-04 warnings (≥ 80% timeout, ≤ 1 GiB available, ≥ 3 GiB swap; reopen on a hard failure or two comparable warnings).

## Cadence

| When | Action |
| --- | --- |
| **Weekly**, and on request | Re-enumerate (step 1). Append a dated preflight receipt (`dod10/after-preflight-<date>.json`) and post the count to #637 CI-08. |
| Within **30 days** of each selected PR's merge | Run step 2 for its runs. Provider logs and artifacts expire, so capture early. |
| At **50/50** | Steps 3–5, the case-study supplement (10c) and the 10b disposition |
| Any CI-04 warning | Step 6, and an entry in #637 |

## Current state

**Receipt:** `dod10/after-preflight-20261129.json`.
- **Search** `repo:UOR-Foundation/lexlean is:pr is:merged merged:>2026-11-28T08:07:48Z` returned **0 results**, with `incomplete_results` false.
- **#643 preflight:** `PROVISIONAL`, 0 enumerated, **50 remaining**.
- **Validation of the tools:** #643's 81 unit tests pass locally, and the review lane exercised its acquisition checks against real runs (#603 7245990261). The search index is not a cursor-linked listing, so the first real enumeration must confirm the count.

## Limits

- Receipt provenance is caller-supplied and not authenticated. Digests bind bytes, not acquisition.
- The ordinary-PR rule and the tie policy need owner approval.
- No AFTER result is claimed until 50/50, and none is fabricated.
