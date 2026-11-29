# #603 DOD-8, DOD-9 and DOD-10 closure packets (advisory recommendations)

These packets recommend a disposition for each criterion of #603's DOD-8, DOD-9 and DOD-10, using the criterion text of #603 comment 7169827990 and the DOD-8 checklist in the issue body. **The owner decides; nothing here is an acceptance.**

**Status vocabulary per criterion:**
- **Impl:** implementation complete.
- **Local:** locally qualified (executed here, with positive and negative controls).
- **Review:** independently reviewed by the review lane.
- **Prod:** production qualified (a hosted Ready gate on a production head).
- **Accepted:** formally accepted by the owner.

**Boundaries throughout:**
- Direct qualification stays the operational default.
- No hosted CI was dispatched for this work, and no production, release-policy, workflow or custody change was made.
- Diagnostic profiling (`profile/`) is not normative qualification.

---

## DOD-8: governed staging and batch acceptance

**Recommended disposition: owner-approved, evidence-backed NO-ADOPTION** of staging lanes, batch carriers, rollups and native merge queues for now. Direct exact-tree qualification is retained, and **explicit reopen triggers** are recorded below. This is not a finding that batching cannot help. It is a finding that the evidence needed to adopt it safely does not exist, and that the parts of it that can be modeled do not justify it.

| Criterion | Evidence | Impl | Local | Review | Prod | Recommended |
| --- | --- | --- | --- | --- | --- | --- |
| **8a classify and simulate** | Exact replay of 9 committed scenarios (`dod8/batch-*.json`). Matched Monte Carlo v3: batch sizes 2 and 3, age limits of 6 and 12 h, conflicts, invalidation, correlated failures, urgent bypass, postmerge coalescing; 8 exact controls. v4: elapsed-time speculation, with 31 / 12 / 10 overlap edges, per-edge and coalesced charging, and 25/25 controls (`dod8/RESEARCH.md` 3a). Direct-lane contention: historical runner concurrency (`dod9/concurrency.json`). | yes | yes | yes (arithmetic PASS; 38 edges and 16 analytic values reproduced independently) | n/a | **met, with a recorded limit:** no attributed per-member failure probability exists (below) |
| **8b govern and falsify** | Exact-tree custody: 22 selected PRs and **0 evidence-approved hypothetical multi-member composites**; the receipt validator's refusals; stale, missing and skipped evidence refused; no fast-path routing exists. | yes | yes | yes | n/a | **met** (as a no-adoption control: nothing to route) |
| **8c pilot and measure** | #607 and #609 receipts re-verified; the full #624 lifecycle (41 runs) replayed fail-closed; the 22.16% post-merge share and the four scopes (section 8a of the case study). No duplicate expensive runs were made for measurement. | yes (observational) | yes | yes | yes (the #624 lifecycle was production) | **met, observational:** no counterfactual pilot, by design |
| **8d decide and deliver** | This packet. Conditional recommendations per strategy (`dod8/RESEARCH.md` section 4). Provider semantics K-03 and K-16..K-21. Anonymized lessons 3 and 4, and FR-10/FR-12/FR-17. | yes | n/a | partial | n/a | **record approved no-adoption** with the reopen triggers below |

**Why no-adoption, and not "insufficient data, keep researching":**
1. **No admissible composite exists.** Zero of the 22 selected PRs could form an evidence-approved multi-member batch under exact-tree custody.
2. **Failure attribution is unavailable.** The cohort's only retries are #553 (a zero-job approval state), #554 (atlas orbit failed; log `BlobNotFound`; cause UNKNOWN) and #405 (`conformance_ne_01` failed and was then cancelled; cause UNKNOWN). See #603 7246779960 and lesson K-22: PR outcomes are not member defects. **No attributed probability is fabricated.**
3. **The model outcome is conditional and narrow.**
   - batch(2,6h) saves 12% on mean compute at p = 0.12, but loses in 12% of matched trials.
   - The crossover lies between 0.25 and 0.30, and invalidation or conflicts erase the saving.
   - The staging wait is about 3 h for pairs.
   - Speculation never saves compute in the model. Its incremental cost is 4.8–15% at p = 0.12, depending on the overlap definition.
4. **Assurance cost.** Each composite is a new tree that owes a complete normative gate, so batching saves nothing unless failures are rare, attributable and mostly correlated.

**Reopen triggers (any one):**
- attributed failure causes from receipts (not PR outcomes) for at least the next natural 50-PR cohort;
- a measured arrival rate at which two or more eligible PRs routinely wait together;
- a release-automation change that lands a composite as one push;
- an owner policy change that permits risk-budgeted selection.

---

## DOD-9: external evidence, comparative challenge and qualified refinements

**Recommended disposition: met with recorded limitations, subject to owner approval of the no-adoption and deferral decisions below.** The criterion forbids "endless research" and requires a qualified disposition for every material candidate, not a count of links.

| Criterion | Evidence | Impl | Local | Review | Prod | Recommended |
| --- | --- | --- | --- | --- | --- | --- |
| **9a freeze evidence and protocol** | Frozen internal evidence: BEFORE, lifecycle, replay and profiles, all digest-bound. Source register `dod9-sources.json` with admissibility: 23 EXCLUDED_SCOPE (incident disclosed), 27 DISCOVERY_ONLY, 2 EXCLUDED_UNAVAILABLE. Platform documentation is distinguished from practitioner, vendor and peer-reviewed sources. | yes | n/a | yes | n/a | **met with limit:** the historic Nov 25/26 query and exclusion logs are incomplete. The gap is recorded and not reconstructed. |
| **9b claim-to-reality matrix** | `dod9/CLAIM-REGISTER.md` **K-01..K-24**. Each has a type (vendor-doc, vendor-eng, project-doc, tool-doc, peer-reviewed, repo-code, repo-run), a basis, a match or contradiction against LexLean, and limits. It covers pricing and self-hosting (K-01, K-02, K-23, K-24), merge queues and batching (K-03, K-09..K-12, K-16..K-21), rollups (K-04), caches and attestations (K-05), test runners and process isolation (K-06..K-08, K-14), the profiled bottleneck (K-15), and an independent empirical study (K-22). | yes | n/a | yes (claims rest on the review lane's authorized retrievals) | n/a | **met** |
| **9c adversarial comparison and prioritization** | The measured bottleneck ranks first: BS-36 is 86% one compiled differential, capped at 2 of 4 cores (section 5a). Matched controls and treatments: B2 and B3 on a byte-exact snapshot, 3 interleaved repetitions, per-chunk stdout equivalence 15/15, accepted by #643's independent comparator (`profile/experiments/matrix-acceptance-643.json`). B1 has unit tests, planted defects and a matched micro-measurement. No external percentage is imported. | yes | yes | yes (matrix replayed independently; B1 source PASS) | n/a | **met** |
| **9d deliver and reconcile** | Dispositions below. Failed experiments (B2, B3) and rejected advice (nextest as a speed-up, larger runners, persistent self-hosted runners, batching) are recorded with their reasons. | partial | yes | partial | **B1 and B4 not yet** (they need an owner-authorized hosted gate) | **met when the owner approves the dispositions below.** B1 and B4 go to ordinary contributor development. |

**Material candidates and recommended dispositions:**

| Candidate | Evidence | Disposition |
| --- | --- | --- |
| B1: stack-bound check once per subject | Branch `perf/603-bs36-candidates` (`693756145a`, plus the strengthened test `1bf020b556`), **draft PR #644**. 9 tests, 2 planted defects caught, clippy and fmt clean, source reviewed (#603 7246747320). Matched micro-measurement: 17.13 → 0.011 s for BS-36's 3,659 checks (`profile/experiments/b1-micro.json`). | **Deliver through ordinary contributor development:** a normal PR on its own candidate, with `just vv` and an owner-authorized Ready gate. Small but correct (about 0.3% of BS-36). |
| **B4: bounded parallel harness execution** | Same branch (`9c88d8726f`), **draft PR #644** into `release/v0.5`. Measured: BS-39's 322 binaries run 512 → 123 s at 4 at once (−75.5 to −76.5% in every shuffled pair), 322/322 outputs identical ×3, 36 MiB per process (`profile/experiments/b4-exec.json`). 4 unit tests; a planted order defect caught. Case-level BS-39 run with B1 + B4 against 2 baselines (case study 5b). | **Deliver through ordinary contributor development**, on its own candidate with `just vv` and an owner-authorized Ready gate on every native host. This is the largest measured, behavior-preserving improvement: about a quarter of BS-39 locally (estimated). It does not touch the `--jobs 2` compilation safeguard. |
| B2: `debug = "none"` | About −2% build time, −65% disk, stack need unchanged on 7 recorded chunks; loses backtrace file:line | **No-adoption.** Trigger: runner disk becomes binding. |
| B3: bounded multi-chunk binaries | No consistent gain at 4, 16 or 64 per binary; peak rustc memory 1.5–5.8× | **Rejected.** |
| Raise `--jobs 2` | Two of four cores idle for about 72 min of BS-36. It is a memory safeguard (`3bee0bbe`); BS-07's harness rustc reached 4 GB locally. | **Deferred** to an owner decision with per-host memory evidence. Not proposed. |
| nextest | Every bootstrap memory safeguard is process-local (K-14); groups do not carry fixtures (K-08) | **No-adoption for the bottleneck.** Not disproven. Preconditions recorded. |
| Larger or self-hosted runners | Public standard compute is $0 by policy (K-02); provider security guidance against persistent public-PR runners (K-23); 9.9% fleet occupancy at SKU peaks (K-24) | **No-adoption.** Trigger: private repository, or measured queue latency. |
| Batching or merge queue | DOD-8 | **No-adoption** (DOD-8) |

---

## DOD-10: reproducibility, durability and transferable case study

**Recommended disposition: 10a met; 10c and 10d complete as drafts awaiting owner review and acceptance; 10b OPEN.** The natural AFTER cohort is 0/50, and nothing has been manufactured.

| Criterion | Evidence | Impl | Local | Review | Prod | Recommended |
| --- | --- | --- | --- | --- | --- | --- |
| **10a evidence freeze and independent replay** | Both frozen datasets: 128 runs / 4,389 rows and 41 runs / 556 rows. They are replayed fail-closed by `replay_compact.py`, with 42 refusals, 5 positives and digest binding, and match every review-lane figure. The historical ledger is kept beside its correction. Raw pages are digest-listed (`raw-page-sha256.json`; not committed). | yes | yes | yes (fixed corpus PASS; input digests 6/6 verified independently) | n/a | **met.** Limit: digests authenticate bytes, not acquisition. |
| **10b final validation and sustained outcomes** | AFTER protocol and activation identity (`c9e05139`); the four non-interchangeable scopes and BEFORE's 22.16% post-merge share; owner-approved CI-04 thresholds and #637; #643's cohort preflight and acquisition tools (advisory). | protocol yes | scope tools yes | yes | no | **OPEN.** 0/50 natural AFTER PRs; no fabricated cohort. Closes on the first 50 ordinary merged PRs after activation. |
| **10c comprehensive case study** | `CASE-STUDY.md`: problem and baseline, methodology, phases, failure and recovery, external cross-check, assurance, economics, profiling, candidates, limitations, and a per-criterion status matrix. Reproducibility package: `README.md` commands, all byte-identical on rerun. | yes (draft) | yes | partial | n/a | **ready for independent review and owner acceptance.** Publication is held. |
| **10d transfer and close** | `CI-GUARD-LESSONS.md` (12 anonymized lessons, with counterexamples and negative findings) and `CI-GUARD-REQUIREMENTS.md` (18 functional requirements, 23 acceptance scenarios). This packet records the disposition of every DOD. | yes (draft) | n/a | partial | n/a | **ready for owner review.** Upstream posting is held for owner direction. #603 cannot close until 10b closes or the owner adjusts scope. |

---

## What "done" means here

If the owner approves the DOD-8 no-adoption and the DOD-9 dispositions, and accepts 10a, 10c and 10d, the formal count becomes **9/10**. Only **10b** stays open, and it closes **by itself** when the natural cohort arrives.

Nothing in that window needs research or hosted budget, so **ordinary contributor development resumes now**. B4 and then B1 are the first ordinary changes, each on its own candidate.

---

## Residual register handoff (#637)

Optional performance work moves to #637 with evidence, priority and acceptance criteria. **None of it blocks #603 or contributor development.**

| Proposed #637 ID | Item | Evidence | Priority | Acceptance criterion |
| --- | --- | --- | --- | --- |
| CI-11 | B4: bounded parallel harness execution (#644) | BS-39 execution 499/489 s → 141 s at case level; snapshot −76%, outputs identical | **P1** (largest measured, behavior-preserving) | `just vv`, then an owner-authorized Ready gate on every native host; lane times compared with the pre-change lane receipts; no new memory or swap warning (CI-04 thresholds) |
| CI-12 | B1: stack-bound check once per subject (#644) | 17.13 → 0.011 s for BS-36's 3,659 checks | P3 (small) | Qualifies with CI-11 on the same candidate |
| CI-13 | Build concurrency (`--jobs 2`) of the compiled differential | Two of four cores idle for about 72 min of BS-36; but BS-07 harness rustc peaks at 4.4 GiB, and local minimum available memory was 1.59 GiB | P2, **owner decision** | Per-host memory evidence showing three or more concurrent harness compilations stay above the CI-04 memory and swap warnings on every native host, including Linux ARM. Otherwise retained. |
| CI-14 | B2: `debug = "none"` for harness crates | About −2% time, −65% disk; loses backtrace file:line | P4 | Reopen only if runner disk becomes binding |
| CI-15 | B3: multi-chunk harness binaries | No consistent gain at 4/16/64 per binary; memory 1.5–5.8× | — | **REJECTED** (`ACCEPTED_NO_ADOPTION` proposed) |
| CI-16 | Local reproduction of export validation | CI takes the export through custody (≤ about 90 s hosted); a local in-process export exceeded a 16 GiB container | P4 | Measure only within a CI run's own custody; never with a fabricated CI identity |

Existing entries this closure updates:
- **CI-04b** (Intel `lower` at 85%): CI-11 is the first measured candidate expected to reduce bootstrap lanes. It must be remeasured after qualification.
- **CI-06** (batching): proposed `ACCEPTED_NO_ADOPTION`, with the DOD-8 reopen triggers.
- **CI-08** (longitudinal outcomes): it becomes the tracked DOD-10b natural-cohort observation.
- **CI-09** (transferability): partially addressed by the anonymized lessons and requirements.

**Separate backlog, not #603 prerequisites:**
- #548: changelog fragments, which remove CHANGELOG conflicts that restart the gate.
- #559: staged-certificate release on `release/v0.5`, reported to cut lexlean RSS during Lean from 9.06 to 1.9 GiB.

Both are to be reviewed when native execution capacity is available, as ordinary contributor PRs.
