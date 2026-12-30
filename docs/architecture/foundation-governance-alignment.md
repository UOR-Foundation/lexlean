# Foundation and repository governance alignment

Status: Recovered active Foundation policy and proposed local reconciliation.
No appointments, exceptions, or branch-setting changes are made here.

## Governing sources

The active Foundation governance framework v2.2 is
[governance/GOVERNANCE.md](https://github.com/UOR-Foundation/.github/blob/8319c3fc2e4572e84b074003bf5104c65407d2e5/governance/GOVERNANCE.md)
(blob `cfac812c5f80fbbd85f78613038b0d0dc8c7f284`), not the old root path
named by #530. [STANDARDS.md](https://github.com/UOR-Foundation/.github/blob/8319c3fc2e4572e84b074003bf5104c65407d2e5/STANDARDS.md)
and [OPERATING_MODEL.md](https://github.com/UOR-Foundation/.github/blob/8319c3fc2e4572e84b074003bf5104c65407d2e5/governance/OPERATING_MODEL.md)
distinguish organizational authority, accepted local policy, Qortara evaluation,
effective provider enforcement, and reporting. The latter is explanatory, not
a policy amendment. The repository carries tier-1-core and active topics.
Apply existing Foundation authority before proposing stricter local controls.

## Verified discrepancies

| Control | Active Foundation baseline | Observed LexLean state |
| --- | --- | --- |
| Tier | Tier 1 strong review and verification | tier-1-core present |
| Required files (§6.1) | README, LICENSE, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, CODEOWNERS and CI | README/CI and two license files on all three lines; no root LICENSE, CONTRIBUTING, CODE_OF_CONDUCT or SECURITY; CODEOWNERS on v0.5 only |
| PR required | Yes | main and release rules active |
| Approving reviews (§6.2) | Zero minimum | zero on all observed rulesets |
| Status checks | Required | main ruleset has an empty required-check list; release rules require qualification and repro from integration 15368 |
| Force push | No | non_fast_forward active on main and release rules |
| Scoped local authority | Accepted local owner decisions, not inferred from tooling | maintainer directory on main only; scope and amendment authority unestablished |

The file inventory is a Git-tree read of main 8d3ab0a5, v0.4 1c941150 and
v0.5 c4050685, not a statement about GitHub community-health defaults.
Organization defaults may be available separately; verify applicability and
exceptions with organization owners. Rulesets 27250410 (governance-6.2-t1),
24654881 (main), and 28351997 (release-lines) were read directly; the tier
ruleset has an OrganizationAdmin always-bypass entry, while the other two
have no listed bypass actors. Effective interaction of rules must be verified
before enforcement claims. Do not delete bypasses or alter settings without
authority.

## Reconciliation with #530

The old [#530](https://github.com/UOR-Foundation/lexlean/issues/530) proposal
calls for two approving reviews and a tier label. The tier tag is already
present; the current Foundation minimum is zero reviews, not two. Treat two
reviews as a proposed stricter local rule, not an existing Foundation mandate.
Confirm the current accepted local review requirement before changing it.
Record completed requirements separately from outstanding file/status-check
gaps and any accepted exceptions; do not create a duplicate remediation issue.

The pilot's architecture decision gate can impose scoped human decision
authorization independent of the generic PR review count if accepted by the
appropriate owner. Keep technical qualification and main/release admission
distinct. First reconcile the actual governing documents; then obtain
revision-bound approvals and qualify a protected implementation. The
proposed WIP ratchet follows architecture canonicalization, not the reverse.

## Local authority and missing files

Root governance, security and architecture entry point in this pilot remain
proposed. The historical main-only maintainer directory does not appoint
owners. Recover the organizational reporting channel and local response role,
confirm scope and amendments with the accountable owner, and align local
records with the current Foundation policy. Preserve dual licensing and
document any Foundation-approved license-file exception, rather than
inventing a new license. Establish required contribution/conduct links or
files through #530. The current pilot does not claim Tier 1 conformance.

## Candidate alignment increment

The proposed root files now link the existing Foundation governance, security,
contribution and conduct policies without claiming new authority. The root
LICENSE indexes the unchanged dual license texts. This is candidate work,
not evidence that protected branches satisfy §6.1. The private Foundation
reporting channel is established; local incident ownership and supported
versions remain unconfirmed. The generic main/squash contribution workflow
and LexLean's release-line merge workflow require explicit reconciliation;
no release workflow or rule is changed here.
