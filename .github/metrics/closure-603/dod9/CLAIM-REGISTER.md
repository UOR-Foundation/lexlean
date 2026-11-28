# DOD-9 admissible claim register (#603, Workstream D)

DOD-9 stays **open**. This register replaces source-level citation with claim-level records.

**Admissibility policy** (`dod9-sources.json` → `admissibility_policy`):
- The 23 records obtained through the disclosed scope workaround are **EXCLUDED_SCOPE**. Their incident disclosure is kept for audit, but nothing rests on them.
- Search-summary records are **DISCOVERY_ONLY**.
- Two records are **EXCLUDED_UNAVAILABLE**.
- No record from this lane's own acquisition is admissible on its own.

An admissible claim below rests on an **independent retrieval by the review lane** on 2026-11-28 (#603 comment 7242776678), which states it was a new, authorized retrieval and not a retroactive approval of the prior acquisition. This lane did not re-open those pages (external fetch is blocked here) and did not circumvent that block.

## 1. Evidence types

| Type | Meaning |
| --- | --- |
| **vendor-doc** | A provider's own current documentation of its own product's behaviour or policy |
| **vendor-eng** | A provider's engineering account of its own practice: an existence proof, not a forecast |
| **project-doc** | An open-source project's own documentation of its process |
| **tool-doc** | A tool author's documentation of the tool's design or measurements |
| **repo-code** | This repository's code at the qualified commit `c9e05139` |
| **repo-run** | A measured run of this repository |

## 2. Claims

| ID | Claim | Type | Basis | Limits / counterexamples |
| --- | --- | --- | --- | --- |
| K-01 | Hosted runner rates for the five standard SKUs, and per-job rounding up to the minute | vendor-doc | Review-lane retrieval: actions-runner-pricing and product-billing pages (2026-11-28); replaces S11 | A dated policy, not an invoice. Applying it to earlier runs assumes no change. |
| K-02 | GitHub platform compute for self-hosted runners is currently free; standard hosted compute is free for public repositories; larger runners are chargeable even on public ones; storage and allowance are separate | vendor-doc | Same retrieval | Says nothing about self-hosted infrastructure TCO, which remains unknown |
| K-03 | Merge queue limits do not combine `merge_group` builds: a group is merged together, but its members are not built once as one combined build by default | vendor-doc | Review-lane retrieval; replaces S04 | Whether a combined composite is gated depends on the consumer's workflow |
| K-04 | The Rust compiler's rollups run the full test suite on the merged tree | project-doc | Review-lane retrieval; replaces S38 | A positive contextual example only. Rollup selection is human risk triage. |
| K-05 | Secure-cache and artifact-attestation documentation does not establish that a complete test inventory executed | vendor-doc | Review-lane retrieval; replaces S07 and S09 | Absence of a guarantee, not evidence of a defect |
| K-06 | nextest's published benchmarks exclude build time and doctests, and report a warm minimum on a 32-thread, 64 GB Linux host | tool-doc | Review-lane retrieval; replaces S31 | Its speedups are not a forecast for a lock-serialized, memory-bound suite. They are not refuted either. |
| K-07 | nextest's process-per-test design explicitly recognizes the cost of losing shared in-memory state and of rate limiting | tool-doc | Review-lane retrieval; replaces S32 | Design trade-off, stated by the author |
| K-08 | nextest test groups can serialize tests within the runner, but do not carry process-local fixtures across tests | tool-doc | Review-lane retrieval; replaces S33 | Groups are a valid substitute for a lock; they are not a substitute for shared state |
| K-09 | GitHub uses its merge queue at scale | vendor-eng | Review-lane retrieval of S12 | An existence proof at GitHub's workload |
| K-10 | Uber's SubmitQueue uses a speculation tree and a dependency conflict analyzer, and lets large diffs bypass only after every path is verified | vendor-eng | Review-lane retrieval of S15 | Very high change volume |
| K-11 | Uber's speculative scheduling has a resource-waste cost that it mitigates explicitly | vendor-eng | Review-lane retrieval of S16 | No effect percentage imported |
| K-12 | Shopify uses risk-budgeted test selection under a time budget | vendor-eng | Review-lane retrieval of S17 | **Not permissible** for a complete proof gate. Prioritization may transfer. |
| K-13 | Pipeline efficiency is governed by the critical path, capacity and failure patterns | vendor-doc | Review-lane retrieval of S44 | Guidance only |
| K-14 | Every bootstrap memory safeguard is process-local state | repo-code | Section 3 below | It holds for this repository at `c9e05139` |
| K-15 | BS-36, BS-07 and BS-39 dominate the Intel bootstrap lane | repo-run | Inferred serialized completion intervals of 6,144.3 s, 3,437.6 s and 1,640.3 s, about 92% of the lane's reported harness time (review-lane check of job 140920397691) | **Inferred**, not timed per case. Direct timing is in progress locally (Workstream A). |

### Provider-gap claims

The review lane retrieved these directly on 2026-11-28 (#603 comment 7243205567). It excluded locale duplicates, community anecdotes and vendor promotional claims as normative evidence, and used no access workaround. They are vendor specifications, not independent performance measurements.

| ID | Claim | Type | Basis | Limits / counterexamples |
| --- | --- | --- | --- | --- |
| K-16 | GitLab merge trains run prefix merged-result pipelines concurrently. A failure or removal invalidates later prefixes and restarts their pipelines; a failed train pipeline is not retriable on its obsolete merged result, while job-level retry differs. The parallel limit is configurable: default 20, introduced in 19.0, enforcement GA in 19.3. | vendor-doc | https://docs.gitlab.com/ci/pipelines/merge_trains/ (workflow, cancellation, retry, limits) | Version-dependent. A train is never one combined build. |
| K-17 | Azure Pipelines push batching waits for the active run to reach a terminal state, then covers every pending push in one run. It is unsupported for repository-resource triggers, and approvals or deployment stages can block later CI. | vendor-doc | https://learn.microsoft.com/en-us/azure/devops/pipelines/repos/github?view=azure-devops (Batching CI runs) | Postmerge coalescing only. It does not replace per-tree obligations. |
| K-18 | Jenkins can queue nonconcurrent builds or abort the previous one. Milestones enforce build-number ordering so older work cannot overtake newer work, and explicit stable ordinals matter when scripts change mid-flight. | vendor-doc | https://www.jenkins.io/doc/book/pipeline/syntax/ (options); https://www.jenkins.io/doc/pipeline/steps/pipeline-milestone-step/ | A cancellation is not a retained successful receipt. Plugin versions must be verified. |
| K-19 | Buildkite concurrency groups are shared across an organization's pipelines. `ordered` respects scheduling time, and `eager` admits ready work by priority. A retry keeps its original scheduling time but releases its slot between attempts. Queued jobs keep their old limits, mixed limits can break FIFO and strand jobs when limits increase, and asynchronous cancellation does not guarantee the latest job runs. | vendor-doc | https://buildkite.com/docs/pipelines/configure/workflows/controlling-concurrency | A per-run semaphore is not global capacity. |
| K-20 | CircleCI auto-cancel exempts the default branch, scheduled workflows and reruns, and the provider cautions about non-default-branch deployments. The stop-new-work switch leaves in-flight workflows unaffected. | vendor-doc | https://circleci.com/docs/guides/orchestrate/skip-build/ (Auto-cancel scope) | Transfer only where the superseded result is not owed. |
| K-21 | CircleCI static test splitting uses prior timings; dynamic splitting assigns differing batch sizes to late-arriving nodes to cut the tail. Paid credits beyond the allowance apply to these features. | vendor-doc | https://circleci.com/docs/guides/optimize/parallelism-faster-jobs/; https://circleci.com/docs/guides/test/use-dynamic-test-splitting/ | No vendor optimality or ROI claim transfers. Measure skew, duplicated setup, credits, memory and the exact obligation join. |

### Empirical study, self-hosted security and capacity (#603 7243810509)

These were retrieved by the review lane through authorized public web access on 2026-11-28. No clone-scope workaround was used.

| ID | Claim | Type | Basis | Limits / counterexamples |
| --- | --- | --- | --- | --- |
| K-22 | Across 3.7M Travis CI job records from 1,276 open-source projects: 12% of passing builds contained an actively ignored failure; on average 9% of outcomes were misleading or incorrect; and at least 44% of broken builds contained passing jobs. The study supplemented incomplete log-derived outcomes with provider metadata. | **independent peer-reviewed empirical study** | Gallaba, Macho, Pinzger, McIntosh, ASE 2018, DOI 10.1145/3238147.3238171 (full paper; methodology inspected) | Historical Travis data. It supports obligation-level inventory, failure attribution and explicit censoring, and argues against treating PR conclusion proxies as member defects. **No failure rate, GitHub effect or saving is imported for LexLean.** |
| K-23 | The provider discourages self-hosted runners for public repositories, because untrusted contributions can persistently compromise them. Runner groups scope exposure. JIT registration handles at most one job, but reused infrastructure still needs clean environments. Unmatched jobs can stay queued for up to 24 h. Ephemeral autoscaling still needs cleanup, external log retention and infrastructure operations. | vendor-doc | https://docs.github.com/en/actions/reference/security/secure-use#hardening-for-self-hosted-runners; https://docs.github.com/en/actions/reference/runners/self-hosted-runners | Not proof that any installation is compromised. It supports **non-adoption of persistent public-PR self-hosted runners**. Isolated, trusted local profiling stays permitted within the existing owner bounds. |
| K-24 | The historical concurrency of the 3,631 BEFORE executions over a 208.1411 h span (`dod9/concurrency.json`, reproduced independently here) is: Linux x64 mean 5.147, p95 34, peak 48; a simultaneous all-SKU peak of 56 against a sum of SKU peaks of 71; a hypothetical fixed SKU-peak fleet at 9.90% occupancy; and 65.301 slot-hours above per-SKU p95 caps. | repo-run (historical) | Compact blob `3bf58ea5`; both lanes computed the same values | Observed occupancy of the selected workload only. **Not** queue delay, capacity demand or a peak guarantee. Public standard hosted compute is $0 by policy, so self-hosting cannot lower that charge; its latency, capacity or control benefits would need separate evidence, and TCO is unknown. |

Every other source in `dod9-sources.json` stays DISCOVERY_ONLY until a primary retrieval is recorded as a claim here.

## 3. nextest against this suite's shared state (characteristics, not a verdict)

**No claim is made that nextest is disproven.** This section compares the two models on the safeguards this suite actually has.

| Safeguard (at `c9e05139`) | Where | What it does in one process (libtest, threads) | Under process-per-test |
| --- | --- | --- | --- |
| Heavy admission (`heavy::admit`) | `crates/conformance/src/cases/mod.rs` | Admits at most ⌊MemTotal / 10 GiB⌋ (at least 1) of the nine heavy cases (BS-05..08, BS-36..40) at once | `RUNNING` is per process, so each process sees 0 and admits. **The bound is lost** unless it is replaced, for example by a test group with a fixed `max-threads` per host profile. |
| `HEAVY` mutex in `bootstrap::run` | `crates/conformance/src/cases/bootstrap.rs` | Serializes the bootstrap cases, which peak at 5 to 10 GiB each | Per process, so it serializes nothing. A test group is a replacement (K-08). |
| Evaluator permit budget (`helpers::BUDGET`) | `crates/conformance/src/cases/bootstrap.rs` | Shares `available_parallelism()` permits among every concurrent evaluator | One budget per process, so total helper threads can reach the concurrency multiplied by the core count. **Oversubscription.** |
| Shared fixtures (`OnceLock`) | `preservation.rs` (`REPORTS`, `LIMITS`), `certification.rs` (`FIXTURES`, `REQUESTS`), `production_export.rs` (`OFFLINE`), `models.rs` (`FIXTURE`), `gnaf.rs` (`ERRORS`) | Built once per binary and reused by every case | Rebuilt in every test process that touches them, which adds cost. Groups do not transfer them (K-07, K-08). |
| Case wall telemetry (`Timed`) | `cases/mod.rs` | Appends per-case timing to `cases-telemetry.jsonl` | Still works: it is an append per process. Concurrent appends would need checking. |

**What could favour nextest:**
- Process isolation contains a crash or OOM kill to one test instead of the whole binary.
- Its retries and partitioning are explicit.
- Its scheduling of the many light cases could shorten the non-heavy part of a lane.

**What it would not change:**
- A memory-bound critical path that has to stay serialized, because the safeguards above exist to keep it serialized.

## 4. Preconditions for any nextest experiment (none run)

1. A securely pinned distribution: exact version, checksum or signature verified, from the project's own release channel.
2. An advisory review of that version (RustSec and the project's own advisories).
3. The complete inventory preserved: the union of executed tests must equal `--list` exactly, with doctests run separately by `cargo test --doc` (nextest does not run doctests), so the inventory join still covers them.
4. Every safeguard in section 3 replaced by an equivalent that is shown to hold. For example:
   - a test group for the nine heavy cases, with a per-host `max-threads` derived the same way as `heavy::capacity`;
   - an evaluator budget that survives process boundaries.

   Each replacement is falsified by a planted overlap.
5. Local only. No hosted CI for exploration.
6. Comparison by measured wall, CPU, peak RSS and swap against the same commit's libtest run, with repetitions.
