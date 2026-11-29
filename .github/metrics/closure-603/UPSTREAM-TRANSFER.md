# CI Guard: anonymized transfer of lessons, requirements and acceptance scenarios

**Source:** an independent consumer's complete-proof-gate CI program (multi-platform native hosts, proof verification, independent reproducibility, exact-tree custody), evaluated through a phased, evidence-first process. Identifiers, repository names, run and PR numbers and distinctive figures are deliberately omitted; each lesson states its *kind* of evidence instead. Nothing here is a performance promise for another repository.

**How to use it:**
- the lessons explain *why*;
- the functional requirements (FR) state what a CI Guard evaluator or reporter should enforce;
- each acceptance scenario (AS) is an executable Given/When/Then check with an accept and a refuse control.

**Applicability boundaries:**
- The lessons assume a gate that may not omit acceptance obligations.
- Teams that permit risk-budgeted test selection, or whose gates are cheap and fast, gain less.
- Self-hosting is a security decision before a cost decision.

---

## Part 1. Lessons

1. **Allocation is not the interval a job existed.**
   - *Evidence: measured, one consumer.*
   - A job cancelled while it waited for a runner has a start-to-cancel interval but no runner.
   - Count allocation only for jobs that were assigned a runner, and report a cancelled job's positive waiting interval as queue time.
   - Never-allocated rows can also report a completion *before* their start. Count those as a provider inconsistency; never use them as a duration.
   - *Applies to:* any provider that reports timestamps for unassigned jobs.

2. **Deduplicate re-runs by execution identity, not job ID or outcome.**
   - *Evidence: measured, one consumer; the defect was found by a planted control.*
   - A re-run lists rows for the jobs it carried over from an earlier attempt.
   - Key each row on what executed: name, runner, start and completion. Check the outcome and the sorted label set against the origin instead of keying on them, because an altered outcome or label on a carried row must be *refused*, not counted as a second execution.
   - Track every attempt that holds an execution, not only the first. Otherwise a second copy inside a later attempt passes as another carry.
   - Do not key on mutable metadata such as the runner, or on raw timestamp strings. A changed runner, or the same instant spelled with a different offset, then silently becomes a new execution. Key on a stable lane and canonical instants, and check the metadata against the origin.
   - A carried row is valid only from an earlier attempt, and only when both rows are successes.
   - *Applies to:* any re-run or carry-forward model.

3. **Batching's compute sign is conditional; there is no portable threshold.**
   - *Evidence: modeled, conditioned on one consumer's arrivals.*
   - The result depends on:
     - how a failed composite is resolved (one rerun, or requalifying each member);
     - whether failures are independent or correlated;
     - how often composites are invalidated or conflict while staged;
     - how much urgent work bypasses the queue;
     - whether postmerge obligations run once per composite or once per member.
   - A whole-cohort PR failure rate is a *proxy*, not the attributed per-member failure probability the model needs.
   - In the model, a speculative queue costs exactly what direct gating costs when nothing fails, and each failure adds reruns of the overlapping entries behind it. It is a latency tool there, not a compute saver; the model has no capacity or provider queue behaviour.
   - Decide overlap from **elapsed** windows, not compute minutes. A matrix's summed runner-minutes can be several times its wall span, and using them as a duration multiplies the apparent speculative waste. Keep per-edge and coalesced invalidation charging apart.
   - Compare strategies over **matched** scenarios (the same member outcomes and incidents for every strategy). Independent random histories make a strategy appear to "win" by sampling noise: an identical policy then wins against itself in a material fraction of trials.
   - Measure attributed failure causes (deterministic, infrastructure, conflict) before adopting batching. Do not import another team's break-even rate or savings percentage.

4. **A composite is a new tree.**
   - *Evidence: a custody rule, plus a model.*
   - Under exact-tree custody, every batch or merge group needs its own complete gate.
   - A saving must survive that cost and the staging wait. Report the wait distribution (mean and tail) beside any compute result.

5. **Profile the longest serialized unit before buying capacity.**
   - *Evidence: measured lane timings; the per-case intervals were inferred from completion times, not timed directly.*
   - When a shared resource lock (memory, a global mutex) serializes the heaviest tests, those tests form the critical path.
   - More lanes do not shorten a path the lock serializes. More cores or a different test runner can shorten work *nested inside* a case (for example, its own compiler subprocesses) only if that work is parallel and is not pinned to a fixed job count.
   - Measure that before deciding.
   - A test-runner change that isolates each test in its own process also changes shared-fixture and memory behaviour; it must be evaluated, not assumed.

6. **Split a native host into lanes with an exact-inventory join.**
   - *Evidence: measured, with planted defects.*
   - The join requires:
     - one receipt per lane at an exact artifact path;
     - positive attempts;
     - each lane executing exactly its assigned tests;
     - the union equal to the host's whole listing, including doctests.
   - An aggregate-count check alone accepted tests swapped between lanes, and zero attempts.

7. **Price per SKU with per-job rounding, and keep the models and their words apart.**
   - *Evidence: provider policy, retrieved and dated.*
   - Rounded per-job minutes are *modeled billable-equivalent* minutes, not observed billed usage. A dollar figure from published rates is a *policy-derived compute equivalent*, not an invoice.
   - Keep four models apart:
     - public standard (free by policy, which is not an invoice);
     - private standard;
     - a *nominal* larger-runner mapping (not proven hardware parity);
     - self-hosted (provider platform charge per current policy, plus infrastructure TCO, which must be measured).
   - A low-volume, high-rate SKU can dominate cost while being a small share of time.
   - Equal-duration sensitivities are not performance forecasts. Date every rate, and say when it is applied to runs from another date.

8. **Treat skipped, held, approval-required and budget-exhausted states as not success.**
   - *Evidence: lifecycle observation.*
   - In repair and dispatch, stop at the first red job and make no unauthorized retries. This controls the operator's next action; it is not a global cancel of collect-all matrices designed to report every failure.
   - Verify the merged tree equals the qualified tree.
   - Check that postmerge automation (tagging, forwarding) behaves as expected rather than assuming it.

9. **Set warnings below hard limits, and reopen on evidence.**
   - *Evidence: owner policy.*
   - Warn before a lane reaches its timeout and before memory headroom or swap reaches a level that risks an OOM kill.
   - Reopen on a correctness, timeout or OOM failure, or when two comparable runs cross a warning. A single near-miss is a signal to profile, not to raise the bound.

10. **Keep measurement scopes apart; attribution by commit is not attribution by time.**
    - *Evidence: measured, one consumer; reproduced by two independent lanes.*
    - Work attributed to a PR's final head can run after the merge, and in one cohort a material share of it did. Clip each execution at the merge instant, with conservation per PR, as a separate view. Never rewrite the frozen total.
    - Report four scopes separately: exact-final-head, strictly premerge, obligation-complete, and full lifecycle. Comparing a premerge AFTER with an exact-head BEFORE manufactures a saving from the scope alone.
    - Event type is not a temporal boundary, and post-merge allocation is not automatically an obligation.

11. **Self-hosting a public repository is a security decision before it is a cost decision.**
    - *Evidence: provider guidance; historical occupancy.*
    - Where hosted standard compute is free by policy, self-hosting cannot lower that charge. Any case for it rests on latency, capacity or control, measured separately, and on a total cost of ownership that must itself be measured.
    - The provider discourages persistent self-hosted runners for public repositories, because untrusted pull requests can compromise them.
    - Historical occupancy of a selected workload is not demand. A fleet sized to each runner type's peak can sit mostly idle, while one sized to a percentile overflows: that overflow is not queue delay.

12. **Profile the critical case into phases before changing it.**
    - *Evidence: measured, one consumer.*
    - In one consumer, one test case was dominated by compiling thousands of tiny generated binaries under a fixed build job cap. Rendering, execution, validation and corpus work were each a small fraction.
    - A fixed job cap is often a memory safeguard. Raising it is a resource decision that needs its own memory evidence; it is not a free speed-up.

**Negative and inconclusive findings (kept on purpose).**
- No natural post-change cohort existed when this was written, so no sustained saving is claimed.
- No billing evidence was accessible.
- The batching recommendation stays *direct gating by default*. That is a conditional model result, not an acceptance of "no adoption" for every repository.
- One test runner was examined, not disproven.

**Counterexamples / where not to apply.**
- Teams whose acceptance gate permits risk-budgeted test selection can trade coverage for latency; a complete proof gate cannot.
- Teams with cheap, fast gates gain little from any of this.
- Self-hosting moves isolation and custody obligations onto the operator.

---

## Part 2. Functional requirements and acceptance scenarios

## Evidence replay

**FR-1 Exact membership.** Replay refuses unless the runs present are exactly the frozen run set, with every page read and every page's job count matching its index. This shows the supplied files are consistent with each other. It does not show how each provider page was acquired; FR-16 fixes which bytes are replayed, not their provenance.
- *Accept:* every frozen run and page is present.
- *Refuse:* a missing run, an extra run, a duplicated run, a missing row, an altered page count, or a run never read.

**FR-2 Row validity.** Replay refuses:
- a nonterminal job;
- a duplicate job ID;
- a foreign source identity (run or head);
- an attempt that is zero, negative, boolean, or greater than the run's attempt count;
- an allocated job with a negative duration;
- a runner SKU without a dated rate.

Unknown evidence is never counted as zero.

**FR-3 Allocation.** A job is allocated only when it has a runner.
- A never-allocated job must be skipped or cancelled; a never-allocated success is refused.
- A cancelled job's positive interval is reported as an observed unallocated-wait proxy, not as proven runner queue time (dependencies, approvals and provider timestamps can confound it).
- A never-allocated job's negative interval is counted as a provider inconsistency and never used as a duration.

**FR-4 Carried executions.** Rows with the same execution identity count once. The identity is (stable lane, canonical UTC start, canonical UTC completion) within one run. The runner is mutable metadata and is checked, not keyed on. Timestamps are compared as instants, never as strings.
- A lane is an explicit stable identifier, **bound to an independently established lane inventory** whose digest is pinned with the evidence. A row that claims a lane without an inventory entry, or against the one the inventory gives, is held, so relabelling cannot create executions. A job name is acceptable only as a candidate lane that has been shown collision-free for the supplied corpus; that is not a general provider identity.
- A carried copy's runner must equal the origin's.
- Each attempt may hold a given execution at most once, so the set of attempts holding it is tracked, not only the first.
- A carried copy's canonical (sorted) label set must equal the origin's.
- Both rows must be successes.
- *Refuse:*
  - a carried row whose outcome or labels differ;
  - a second copy in any attempt that already holds the execution, including a later attempt;
  - an unallocated row with an allocated execution's identity;
  - two distinct allocated windows that intersect on one lane (half-open); parallel same-name jobs need distinct explicit lanes, or they are held.
- *Accept:*
  - reordered labels, reordered rows, and equivalent timestamp offsets (`Z` and `+00:00`), with no total moved;
  - sequential retries on one lane;
  - parallel jobs on distinct explicit lanes.

**FR-5 Attempt reporting.** Report three counts separately: enumerated attempts, attempts represented by at least one job row, and runs with no job rows. Never infer one from another.

**FR-16 Input integrity.** Inputs are parsed strictly: duplicate JSON keys, a malformed mode, a job or run ID that is not a positive integer (zero, negative, string, float, boolean), a boolean or negative attempt or runner ID, and timestamps without a zone are all refused. A fixed-evidence replay binds the SHA-256 of every input file to the pinned expected totals.

**FR-6 Baselines.** A corrected figure is published *beside* the frozen figure it corrects, never in place of it. Each correction states its delta and its cause.

## Cost models

**FR-7 Terminology.** Output labels distinguish:
- allocated time;
- modeled billable-equivalent minutes (per-job rounding);
- policy-derived compute equivalents;
- observed billed usage, which is reported only from billing evidence, otherwise as "unavailable".

**FR-8 Dated rates.** Every rate carries its source and retrieval date. When it is applied to runs from another period, the report states that assumption.

**FR-9 Self-hosted.** The self-hosted model reports the provider platform charge per current policy separately from infrastructure TCO. If TCO is not supplied, it is "unknown", never zero.

## Batching decisions

**FR-10 Conditional result.** A batching assessment prices every strategy against the same exogenous scenario in each trial (common random inputs). It reports, for each strategy:
- the change in expected compute against direct gating, with its spread;
- the matched fraction of trials in which the strategy wins, ties and loses;
- both the mean of trial ratios and the ratio of mean costs;
- the staging wait (mean and tail), over all members and over batched members only;
- the parameters it assumed.

It never emits a single universal threshold.

**FR-17 Temporal units.** Overlap and invalidation are decided from **elapsed windows**, never from compute minutes. A matrix's aggregate runner-minutes are not its duration. Compute is a separate input (what a rerun costs). The edge set must be invariant to compute.
- Report the definition used: a proxy (arrival plus span) or historical intervals (half-open).
- Keep per-edge and coalesced invalidation charging as separate, labelled assumptions.

**FR-18 Measurement scopes.** Allocation is reported in four non-interchangeable scopes:
1. exact-final-head;
2. strictly premerge (each execution clipped at the merge instant, with per-PR conservation);
3. obligation-complete;
4. full lifecycle.

Event type, commit identity, obligation mapping and temporal boundary are separate fields. A comparison across scopes is refused, and post-merge allocation is never assumed to be an obligation.

**FR-11 Attributed inputs.** If per-member failure probabilities are cohort proxies rather than attributed causes, the assessment says so and does not recommend adoption on that basis alone.

**FR-12 Composite custody.** Under exact-tree custody, every composite is charged a complete gate, and a failed composite is charged its resolution policy.

## Lane health

**FR-13 Warnings.** Warn when:
- a lane's duration reaches the configured fraction of its timeout (each consumer's own policy, for example 80%);
- minimum available memory falls to the configured floor;
- peak swap reaches the configured ceiling.

Recommend reopening the lane's design on a correctness, timeout or OOM failure, or on two comparable runs crossing a warning.

**FR-14 Inventory join.** A split host is accepted only when:
- each lane's receipt is present at its exact path;
- each lane executed exactly its assigned tests;
- the union equals the host listing, doctests included.

**FR-15 Measured versus inferred.** A timing derived from completion intervals or serialization is labelled *inferred*, and is never presented as a direct per-case measurement.

## Acceptance scenarios

| ID | Given | When | Then |
| --- | --- | --- | --- |
| AS-1 | A frozen set of N runs and their compact job extract | the extract omits one run | replay fails at `membership` and prints no totals |
| AS-2 | The same extract | one row's attempt is `true` | replay fails at `attempt` |
| AS-3 | A cancelled job with no runner and a positive interval | replay runs | its interval is in the unallocated-wait proxy, not allocation |
| AS-4 | A never-allocated job with a negative interval | replay runs | it is counted as an inconsistency, and allocation is unchanged |
| AS-5 | A success carried from attempt 1 to attempt 2 | replay runs | it counts once |
| AS-6 | The carried row's outcome is changed to failure | replay runs | replay fails at `carry` |
| AS-7 | A row whose SKU has no dated rate | replay runs | replay fails at `sku`, and the cost is not computed with that SKU as zero |
| AS-8 | No TCO is supplied | the self-hosted model runs | TCO is reported as unknown |
| AS-9 | The failure probabilities are cohort proxies | the batching assessment runs | the output carries the proxy caveat and a conditional recommendation |
| AS-10 | A lane whose duration exceeds its configured timeout-warning fraction | the health check runs | a warning is emitted with "profile the dominant case" |
| AS-11 | Two lanes swap one test each, so the aggregate count is unchanged | the inventory join runs | the join fails |
| AS-12 | A per-case interval from completion times | the report renders | it is labelled inferred |
| AS-13 | A carried success already present in attempt 2, plus a distinct-ID copy in attempt 2 | replay runs | replay fails at `carry` |
| AS-14 | The same policy priced as both baseline and treatment over a matched scenario | the batching assessment runs | the change is exactly zero in every trial |
| AS-15 | An input file one byte different from the pinned digest | replay runs with `--expect` | replay fails at `binding` |
| AS-16 | A carried success whose runner differs from its origin's | replay runs | replay fails at `carry` |
| AS-17 | The same carried success spelled `+00:00` instead of `Z` | replay runs | one execution and one carry, with totals unchanged |
| AS-18 | A gate with 1,000 compute-minutes and a 10-minute elapsed window, and a successor arriving at minute 20 | overlap is evaluated | no edge |
| AS-19 | Windows [0, 10) and [10, 20) | overlap is evaluated | no edge |
| AS-20 | Two failed predecessors of one successor | invalidation is charged | per edge charges 2 gates, coalesced charges 1 |
| AS-21 | A carried row relabelled onto a fabricated lane, with no lane inventory | replay runs | replay fails at `lane` |
| AS-22 | An execution crossing the merge instant | the scope split runs | its pre and post parts sum to its duration exactly |
| AS-23 | A premerge AFTER figure and an exact-final-head BEFORE figure | a comparison is requested | it is refused as cross-scope |
