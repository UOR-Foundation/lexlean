# Transferable CI lessons (anonymized draft for CI Guard; not posted)

This draft is held for owner direction before any upstream posting (DOD-10d). It carries no repository, run, PR or person identifiers, and no distinctive measured numbers: a figure specific to one consumer would identify that consumer and would not transfer anyway. Each lesson states the kind of evidence behind it and where it stops applying.

The executable form of these lessons is `CI-GUARD-REQUIREMENTS.md`.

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
