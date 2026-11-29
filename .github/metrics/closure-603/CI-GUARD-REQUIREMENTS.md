# CI Guard functional requirements and acceptance scenarios (draft; not posted)

These are repository-agnostic. They are derived from `CI-GUARD-LESSONS.md`. They carry no consumer identifiers, and every numeric example is illustrative only.

- Each requirement is testable offline from supplied evidence.
- Each scenario is a Given/When/Then statement, and comes with a positive control (it must be accepted) and a negative control (a planted defect it must refuse).
- `tools/replay_compact.py --self-test` is a reference implementation of FR-1 to FR-4 and FR-16. It has 42 plants, each refused at its own boundary, and 5 positive controls that must be accepted, each moving only the totals it names.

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
