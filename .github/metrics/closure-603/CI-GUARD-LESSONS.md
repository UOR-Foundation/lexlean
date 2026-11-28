# Transferable CI lessons (anonymized draft for CI Guard; not posted)

This draft has no repository, run, PR or person identifiers. It is held for owner direction before any upstream posting (DOD-10d). Each lesson states the evidence it rests on and where it stops applying.

1. **Allocation is not the interval a job existed.**
   - A job cancelled while waiting for a runner has a start→cancel interval but no runner.
   - Count allocation only for jobs that were assigned a runner, and report the waiting interval as queue time.
   - In one case this was 0.6% of a cohort's runner time, with one job contributing about 5 hours.
   - *Applies to:* any provider that reports job timestamps for unassigned jobs.

2. **Deduplicate re-runs by execution identity, not job ID.**
   - A re-run lists rows for the jobs it carried over from the previous attempt.
   - Key each row on (name, start, completion, runner, outcome), so a carried success counts once, in the attempt that executed it.
   - *Applies to:* any re-run or carry-forward model.

3. **Batching's compute sign depends on how a failed batch is resolved.**
   - If a failure costs one extra run, batching saves compute across a wide range of failure rates.
   - If every member must be requalified separately, break-even sat near a 25% per-member failure rate. That is inside the range the measured history spanned (12–36%).
   - Before adopting a merge queue or batching, measure the failure rate *and its attribution* (deterministic versus infrastructure). Do not import another team's savings percentage.
   - *Does not apply* where per-change gates are cheap or failures are rare and attributable.

4. **A composite is a new tree.**
   - Under exact-tree custody, every batch or merge group needs its own complete gate.
   - Any saving must survive that cost, plus the staging wait. A median of about 2.7 h and a p95 of 6 h were modeled for pairs.

5. **Find the longest indivisible unit before buying capacity.**
   - In one gate, three serialized test cases were 92% of the slowest native lane, and one case was 43% of its timeout.
   - More lanes, cores or a different test runner cannot shorten that path; profiling the case can.
   - *Applies* wherever a shared resource lock (such as memory) serializes the heaviest tests.

6. **Split a native host into lanes with an exact-inventory join.**
   - Replacing a timed-out single job with five lanes worked because the join requires:
     - one receipt per lane at an exact artifact path;
     - positive attempts;
     - each lane executing exactly its assigned tests;
     - the union equal to the host's whole listing.
   - An aggregate-count check alone accepted swapped tests between lanes and zero attempts.

7. **Price per SKU with per-job rounding, and keep four models apart.**
   - The four models are public actual, private standard, capacity-comparable larger runner, and self-hosted.
   - In one cohort, macOS was 13.5% of runner time and 60% of the private-equivalent cost.
   - Equal-duration sensitivities are not performance forecasts. Public and private standard runners differ in cores and memory.

8. **Treat skipped, held, approval-required and budget-exhausted states as not success.**
   - Stop at the first red job.
   - Verify the merged tree equals the qualified tree.
   - Check that postmerge automation (tagging, forwarding) behaves as expected rather than assuming it.

**Counterexamples / where not to apply.**
- Teams whose acceptance gate permits risk-budgeted test selection can trade coverage for latency; a complete proof gate cannot.
- Teams with cheap, fast gates gain little from any of this.
- Self-hosting moves isolation and custody obligations onto the operator. Its platform charge and infrastructure cost must be measured, not assumed.
