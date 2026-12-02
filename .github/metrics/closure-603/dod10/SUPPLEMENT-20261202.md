# DOD-10c review supplement, 2026-12-02

**Scope.** This supplement records an independent technical and evidence review of the frozen case study, and the corrections it requires. CASE-STUDY.md stays frozen at blob `50a110cf2fba933702e78279f17034ec0f7333af`. RECONCILIATION-20261201.md (blob `b5a6d129`) stays as written; where events have overtaken it, the change is recorded here. The case study and this archive are advisory research and are not merged to a release line, so nothing in them counts as delivered by merge.

**Reviewer.** A separate assistant agent with fresh context, which had no part in writing the case study. This is not a human approval. Publication acceptance remains the owner's decision.

## What was recomputed

Every recomputed figure reproduces exactly. The tools were Python 3 and Node 22, run at `555b7bc0`.

- **`replay_compact.py`, BEFORE, with `--expect`:** exit 0, JSON-equal to `replay/replay-before.json`. Totals: 3,631 executions, 5,266,241 s, 89,561 modeled minutes, $1,233.541 / $1,729.342, 416 carried rows.
- **Self-tests:** BEFORE gives 42 refused and 5 accepted. Lifecycle gives 36 refused, 6 not applicable and 3 accepted. Both are byte-identical to the committed outputs.
- **Lifecycle replay:** 41 runs, 229 executions, 346,041 s, $101.713. JSON-equal to the committed output.
- **`temporal_scope.py`, `concurrency.py`, `batch_model_v3.py`, `batch_model_v4.py`:** exit 0, byte-identical. v4 holds **25** controls (8 + 15 + 2), all ok.
- **`make_charts.py`:** leaves the tree unchanged.
- **The six Node scripts:** exit 0, byte-identical to `replay/*.out`. Refusal counts are 13, 8, 8, 8 and 0, plus the 624 self-test.
- **By hand:**
  - post-merge share: 22.16%
  - scope-only median difference: 18.84%
  - frozen correction: 0.5976%
  - macOS share: 13.51% of time, 60.26% of modeled cost
  - 4-core premium: +40.19%
  - B4 means: 512.2 → 123.0 s
  - B3 peak memory: 1.51×, 2.75×, 5.76×
- **Run IDs:** eight sampled run IDs match their stated conclusions and SHAs. Run 46573314471 has 9 runner-assigned jobs totalling 38,065 s, with `lower` cancelled at 14,520 s, as stated.

## Honesty levels: pass

- NO_MEASURED_WIN and NO_ADOPTION are kept.
- No BEFORE/AFTER saving or hosted B4 speedup is claimed.
- Post-merge figures are presented as a matter of scope, not as savings.
- Dollar figures are labelled as policy-derived equivalents.
- B4's case-level effects are labelled as extrapolations.
- AFTER evidence is labelled provisional.

## Corrections to the frozen CASE-STUDY.md

| Line | Frozen text | Correction | Severity |
|---|---|---|---|
| 31, executive summary | "three dominant cases spend 86–87% … compiling" | True for BS-36 (86.5%) and BS-07 (87.3%). For BS-39 it is 709.6 / 1,540.5 = **46.1%** (`charts/data.json`, run 1; run 2 is 731.6 / 1,549.3 = 47.2%). Read: "two of the three dominant cases spend 86–87%; BS-39 spends about 46%". | should-fix |
| 194 | "All 23 controls pass … 13 synthetic temporal" | **25** controls: 8 inherited, 15 temporal or refusal, and 2 integration. Line 875 is correct. | should-fix |
| 82 | "32 / 50 … 6 retry … 14 not-success" | The categories overlap and sum to 52, so they are not a partition. The 18 not green at first attempt (line 144) is the partition figure. | should-fix |
| 565 | "about 180 s slower (909 vs 709/731)" | This compares the harness marker with cargo lifetimes. Like for like: markers give 909 vs 771/793, and cargo lifetimes give 843 vs 710/732. Read "about +111 to +138 s". | nit |
| 332 | `prof-tools/profile_case.py` | The path is `profile/tools/profile_case.py`. | nit |
| 40, 883 vs 653 | "6/6" vs "13/13" input digests | These are two different digest sets: the six frozen replay inputs and the thirteen profile inputs. | nit |
| 793, 797 | by-base split over 48 PRs | Two PRs on `claude/*` bases (2,658 s and 444 s, no post-merge time) are omitted from the split. | nit |
| README.md:3 | "DOD-8, DOD-9 and DOD-10 stay open" | DOD-8 and DOD-9 are dispositioned (CASE-STUDY.md:868, #603 closeout 7317715572). | nit |

## Events since the 2026-12-01 reconciliation

- **Line 21 is superseded.** Its text was "postmerge Intel obligation remains failed; #657 is the recovery candidate".
  - #657 merged as `de7ee1af`, after gate 46715384579 attempt 3 and repro 46715384690.
  - Post-merge CI 46809447481 on `de7ee1af` succeeded, with every Intel lane green.
  - Lane walls: `lower` 11,568 s, `validate` 7,827 s, `print` 7,204 s, `moves` 5,259 s, `core` 2,563 s.
  - `lower` is 80.3% of the 240-minute bound, 48 s over the 192-minute warning. Its follow-up is #637 CI-26, carried in #661.
- **Line 22 is superseded.** Its text was "#656 awaits valid Intel baseline".
  - #656 merged as `2ad347ab` through the documentation route: PR CI 46905635377 ran plan, documentation, honesty and qualification only, and repro 46905635168 passed.
  - The landing push run CI 46910185252 ran only plan and qualification (DOCS_TREE_REUSE). This is recorded on #598 (comment 7350556438).
- **#628** is an open draft at `642f5f1a`. An independent review was recorded (#628 comment 7335359306). Natural provider-recovery acceptance is still pending under #637 CI-05.
- **#660** merged on release/v0.4 as `700e8d3d`, carrying the #583 provenance and #552 integrity work. **#658** merged as `d4aec7d0`.

## Verdict

**Technically and evidentially acceptable with the corrections above.** No figure fails recomputation, and no honesty level is blurred. The corrections are wording and internal-count errors, plus the status updates of the last section. They do not change any decision recorded in #603: DOD-6 NO_MEASURED_WIN, DOD-7 closure, DOD-8 NO_ADOPTION, DOD-9 dispositions. Publication acceptance of the case study, with this supplement attached, is the owner's decision. The natural 50-PR AFTER cohort remains ongoing observation under #637 CI-08.
