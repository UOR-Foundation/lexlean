# Architecture owner register

This repository's architecture-owner map. Link accepted decisions and
revision-bound contracts here, never grant approvals through index prose.

## Architecture owner register

Repository-local ownership: primary @afflom; secondary @Knapp-Kevin, per
[owner direction](https://github.com/UOR-Foundation/lexlean/issues/530#issuecomment-7737006291). See [governance](../GOVERNANCE.md)
for amendment and independent-review routing. These are proposed technical
scopes recovered from the current source tree, not separate scoped domain
appointments. Coverage remains NOT_ESTABLISHED pending domain confirmation.
SPEC.md remains the normative implementation contract.

| Domain | Owner | Status | Paths | Record |
| --- | --- | --- | --- | --- |
| compiler | NOT_ESTABLISHED | proposed | crates/lexlean/, compiler/, crates/model/ | [proposal](adr/ADR-0001-architecture-admission.md) |
| verification | NOT_ESTABLISHED | proposed | kernel/, lean/, language/preservation-1.2/, language/runtime-1.2/ | [proposal](adr/ADR-0001-architecture-admission.md) |
| language-contract | NOT_ESTABLISHED | proposed | spec/, model/, language/, schemas/, api/, tooling/, SPEC.md, CONFORMANCE.md, ERRORS.md | [proposal](adr/ADR-0001-architecture-admission.md) |
| bootstrap | NOT_ESTABLISHED | proposed | bootstrap/, kappa/, stdlib/, std-models/, std-reasoning/ | [proposal](adr/ADR-0001-architecture-admission.md) |
| qualification | NOT_ESTABLISHED | proposed | .github/, xtask/, crates/conformance/, features/, tests/, oracle/, examples/, VERIFICATION.md | [proposal](adr/ADR-0001-architecture-admission.md) |
| governance | NOT_ESTABLISHED | proposed | ARCHITECTURE_INDEX.md, GOVERNANCE.md, SECURITY.md, AGENTS.md, MAINTAINERS.md, CONTRIBUTING.md, CODE_OF_CONDUCT.md, LICENSE, LICENSE-APACHE, LICENSE-MIT, docs/, README.md | [proposal](adr/ADR-0001-architecture-admission.md) |

## Architecture campaign reconciliation

[Recovered campaign inventory and consolidation plan](architecture/campaign-reconciliation.md) maps all 41 open contributor PRs to proposed domains, binds their exact heads and identifies unresolved decision evidence. This inventory is not an accepted owner assignment.

## Recovered decisions and conflicts

[Decision reconciliation](architecture/decision-reconciliation.md) records
effective contracts, explicit but undelivered decisions, historical proposals
and unresolved contradictions. The following recovered ADRs cite their
authority; none appoints an owner or creates a new approval.

- [Content identity and external digest boundaries](adr/ADR-0002-content-identity.md)
- [Release-line Lean pin and import compatibility](adr/ADR-0003-lean-toolchain.md)
- [Pinned Lean imports and proof trust boundary](adr/ADR-0004-proof-import-boundary.md)

- [Proof blocks and reusable certificates](adr/ADR-0005-proof-blocks.md) (proposed reconciliation)
- [JavaScript as a language target, and one generated browser runner](adr/ADR-0006-js-std-target.md) (accepted 2026-12-14; decision record for #728)
- [Runtime laws that multiplication by a factor keeps the order](adr/ADR-0007-multiplication-order-laws.md) (accepted 2026-12-14; decision record for #731)
- [rust-std reads a list's contiguous run in one step](adr/ADR-0008-rust-std-list-run.md) (accepted 2026-12-14; decision record for #729)
- [Correct Windows pinned-tool lookup and Lean failure diagnostics](adr/ADR-0672-windows-toolchain-diagnostics.md) (accepted for #672 only; protected adoption required)

[Repository-wide outstanding work](architecture/outstanding-work.md) maps all 108 issues and the remaining 15 PRs, complementing the 41-PR campaign record.
[Foundation governance alignment](architecture/foundation-governance-alignment.md) binds the active organizational policy and identifies local discrepancies through #530.

## Existing decision evidence to reconcile

- [CI architecture decision](../.github/CI-ARCHITECTURE-DECISION-603.md)
- [Imperative core design and amendments](https://github.com/UOR-Foundation/lexlean/issues/682)
- [Self-hosting scope and batching](https://github.com/UOR-Foundation/lexlean/issues/269)
- [Proof semantics decision request](https://github.com/UOR-Foundation/lexlean/issues/699)
- [Audit and governance findings](https://github.com/UOR-Foundation/lexlean/issues/555)

Report overlapping scopes and unmapped paths; do not choose an owner by
ordering. Proposed rows confer no authority.
