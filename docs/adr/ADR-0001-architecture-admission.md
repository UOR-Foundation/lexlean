# ADR-0001: Portable architecture admission

Status: Proposed. This record is not an accepted decision or authorization.

## Context and alternatives

The existing specification and qualification establish implementation
correctness, not independent authorization to change architecture. Guidance
alone cannot prevent unauthorized changes. Requiring a Qortara client would
exclude ordinary contributors and introduce a service dependency. Prefer a
repository-native offline validator compatible with Qortara.

## Proposed decision

An RFC proposes scope, alternatives, risk and value; an accepted ADR records
the authorized decision and constraints; implementation follows existing
specification, scenario, test and qualification requirements. Routine fixes
within accepted contracts require no new ADR. Architectural domains, public
interfaces, identity, proof semantics, trust and policy changes need review.

Use the [owner register](../README.md) as the sole architecture scope index.
Recover prior decision evidence before asserting acceptance. Do not duplicate
normative behavior. The initial coverage report is not an admission check:
it reports all changed paths and owner/review gaps against an explicit index
revision. It never trusts a self-asserted acceptance state.

The eventual required check must use a protected validator/policy, authenticate
owner approval and bind the decision revision and exact base/head. The
approval carries the base and the head: an entry in the policy is read from
the base commit, so it cannot name that commit, and it binds the decision
revision only. No
candidate-controlled status, label or text establishes approval. Do not
execute untrusted candidate code with credentials. Existing qualification
and reproducibility are mandatory. No ruleset, owner or security policy change
is activated by this proposal.

## Proposed WIP ratchet and intake control

The direct open PR inventory on 2026-12-07 contains 56 PRs, 44 drafts;
repository metadata reports 164 combined open items and the issue-only
inventory contains 108 issues. Search and the mixed issue listing omit
eight PRs; use complete direct PR pagination and reconcile counts, not search
counts as admission evidence. The proposed exact-ID baseline is
[the intake baseline](../../.github/architecture-intake-baseline.json).

All contributors are subject to the same downward-only intake policy. Existing
work remains eligible for completion. No discretionary new implementation PR
or dependent architectural stack is promoted without explicit reviewed
scope and a bounded exception or consolidation plan. New defect, security and
safety reports remain welcome and create a recovery obligation, not permission
to grow discretionary scope. Prioritize one coherent delivery candidate per
campaign; do not silently discard independent acceptance criteria.

The report-only evaluator flags new IDs even when another PR has closed,
reopened retired IDs, and issue-ceiling drift. Only confirmed provider closure
and an approved protected baseline update retire IDs; absence alone does not.
Never automatically close or restrict a contributor. The proposed ceiling
cannot increase because work closed. Emergency remediation and needed
consolidation require explicitly scoped approval, recorded before promotion.
The trusted provider adapter must distinguish incomplete or contradictory
reads, authenticated exceptions and ordinary observations. GitHub branch
protection can govern admission, not prevent all draft PR creation. This
proposal does not activate a ruleset or authorize its own exceptions.

## Acceptance and rollout

1. Confirm scoped owners, decision revisions and existing governance authority.
2. Reconcile the documentation classifier so architecture records cannot
   silently use the reduced descriptive-documentation route.
3. Qualify report-only exact-tree coverage against positive and negative
   fixtures and existing PRs; measure review burden and missed changes.
4. Add trusted provider approval checks; reject stale, forged, self-approved,
   superseded and unknown decisions, tampered validators and incomplete diffs.
5. Obtain maintainer approval for required-check activation; demonstrate an
   actual violating PR is refused and a legitimate PR is admitted with all
   existing gates. Roll back only through reviewed policy changes.

Upstream capability: [Qortara Logic #565](https://github.com/MythologIQ-Labs-LLC/qortara-logic/issues/565).
Existing delivery register: [LexLean #637](https://github.com/UOR-Foundation/lexlean/issues/637).
