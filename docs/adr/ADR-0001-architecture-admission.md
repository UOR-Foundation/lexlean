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
owner approval and bind the decision revision and exact base/head. No
candidate-controlled status, label or text establishes approval. Do not
execute untrusted candidate code with credentials. Existing qualification
and reproducibility are mandatory. No ruleset, owner or security policy change
is activated by this proposal.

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
