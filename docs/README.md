# Architecture owner register

This repository's architecture-owner map. Link accepted decisions and
revision-bound contracts here, never grant approvals through index prose.

## Architecture owner register

These are proposed scopes recovered from the current source tree, not accepted
owner assignments. CODEOWNERS identifies @afflom for review visibility but does
not establish scoped decision authority. Coverage is NOT_ESTABLISHED pending
owner confirmation. SPEC.md remains the normative implementation contract.

| Domain | Owner | Status | Paths | Record |
| --- | --- | --- | --- | --- |
| compiler | NOT_ESTABLISHED | proposed | crates/lexlean/, compiler/, crates/model/ | [proposal](adr/ADR-0001-architecture-admission.md) |
| verification | NOT_ESTABLISHED | proposed | kernel/, lean/, language/preservation-1.2/, language/runtime-1.2/ | [proposal](adr/ADR-0001-architecture-admission.md) |
| language-contract | NOT_ESTABLISHED | proposed | spec/, model/, language/, schemas/, api/, tooling/, SPEC.md, CONFORMANCE.md, ERRORS.md | [proposal](adr/ADR-0001-architecture-admission.md) |
| bootstrap | NOT_ESTABLISHED | proposed | bootstrap/, kappa/, stdlib/, std-models/, std-reasoning/ | [proposal](adr/ADR-0001-architecture-admission.md) |
| qualification | NOT_ESTABLISHED | proposed | .github/, xtask/, crates/conformance/, features/, tests/, oracle/, examples/, VERIFICATION.md | [proposal](adr/ADR-0001-architecture-admission.md) |
| governance | NOT_ESTABLISHED | proposed | ARCHITECTURE_INDEX.md, GOVERNANCE.md, SECURITY.md, AGENTS.md, MAINTAINERS.md, CONTRIBUTING.md, CODE_OF_CONDUCT.md, LICENSE, LICENSE-APACHE, LICENSE-MIT, docs/, README.md | [proposal](adr/ADR-0001-architecture-admission.md) |

## Architecture campaign reconciliation

[Recovered campaign inventory and consolidation plan](architecture/campaign-reconciliation.md) records the historical 41-contributor-PR snapshot to proposed domains, binds their exact heads and identifies unresolved decision evidence. This inventory is not an accepted owner assignment.

## Recovered decisions and conflicts

[Decision reconciliation](architecture/decision-reconciliation.md) records
effective contracts, explicit but undelivered decisions, historical proposals
and unresolved contradictions. The following recovered ADRs cite their
authority; none appoints an owner or creates a new approval.

- [Content identity and external digest boundaries](adr/ADR-0002-content-identity.md)
- [Release-line Lean pin and import compatibility](adr/ADR-0003-lean-toolchain.md)
- [Pinned Lean imports and proof trust boundary](adr/ADR-0004-proof-import-boundary.md)

- [Proof blocks and reusable certificates](adr/ADR-0005-proof-blocks.md) (proposed reconciliation)

[Repository-wide outstanding work](architecture/outstanding-work.md) records the historical 108-issue and 15-PR snapshot, complementing the 41-PR campaign record. These are historical inventories, not live counts.
[Foundation governance alignment](architecture/foundation-governance-alignment.md) binds the active organizational policy and identifies local discrepancies through #530.

## Existing decision evidence to reconcile

- [CI architecture decision](../.github/CI-ARCHITECTURE-DECISION-603.md)
- [Imperative core design and amendments](https://github.com/UOR-Foundation/lexlean/issues/682)
- [Self-hosting scope and batching](https://github.com/UOR-Foundation/lexlean/issues/269)
- [Proof semantics decision request](https://github.com/UOR-Foundation/lexlean/issues/699)
- [Audit and governance findings](https://github.com/UOR-Foundation/lexlean/issues/555)

Report overlapping scopes and unmapped paths; do not choose an owner by
ordering. Proposed rows confer no authority.

## Active RFCs (proposed; not architecture authority)

- [#718: WebAssembly production target and certification architecture ](https://github.com/UOR-Foundation/lexlean/issues/718)
- [#719: JavaScript production target and certification architecture ](https://github.com/UOR-Foundation/lexlean/issues/719)
- [#720: Production array realization for console-model projections ](https://github.com/UOR-Foundation/lexlean/issues/720)
- [#721: Stable preservation certificate identities and safe process reuse ](https://github.com/UOR-Foundation/lexlean/issues/721)

Review findings and authorized dispositions belong to their respective RFCs. First-pass review is non-terminal; independent challenge and reconciliation precede any authorized disposition. See [Qortara Logic #565](https://github.com/MythologIQ-Labs-LLC/qortara-logic/issues/565) for the reusable profile and [#637](https://github.com/UOR-Foundation/lexlean/issues/637) for consumer remediation. No new local governance schema is established.
