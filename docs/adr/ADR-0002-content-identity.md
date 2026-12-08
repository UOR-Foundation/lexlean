# ADR-0002: Content identity and external digest boundaries

Status: Recovered effective contract; historical maintainer decision record
still requires reconciliation. This record does not grant new authority.

## Effective contract and evidence

The normative specification, §21.1 and AR-15, uses BLAKE3 κ-labels for
LexLean-owned identities. SHA-256 is reserved for named external-format
requirements and the standard-library SHA-256 authority. The actual contract
is in the pinned specification, not restated independently here:

- [main at 8d3ab0a5](https://github.com/UOR-Foundation/lexlean/blob/8d3ab0a55a3d4ac6357403c03760e79c5d22f64a/SPEC.md#211-hash-framing)
- [v0.4 at 1c941150](https://github.com/UOR-Foundation/lexlean/blob/1c9411502ce2d39089182cb32c8d65b16e022b39/SPEC.md#211-hash-framing)
- [v0.5 at c4050685](https://github.com/UOR-Foundation/lexlean/blob/c405068521613a7bddadb7cdbf6138794c5aa332/SPEC.md#211-hash-framing)

The [#581 backport](https://github.com/UOR-Foundation/lexlean/pull/581) merged
as `5058ed0f06a5a6c4c2bb0afa5a0babe0bb4a30d0`. The earlier #571 and #569
are closed unmerged; do not revive their branches as normative authority.

## Conflict and disposition

[#506](https://github.com/UOR-Foundation/lexlean/pull/506) proposes SHA-256
for every owned identity. Its algorithm premise is superseded by the effective
contract, not merely delayed. Its canonical-bytes extraction and address API
ideas may have distinct value. Review those separately against the current
κ contract, domain separation and public API constraints. The obsolete hash design was closed unmerged on 2026-12-08 ([disposition](https://github.com/UOR-Foundation/lexlean/pull/506#issuecomment-7531734493)); its [exact source head](https://github.com/UOR-Foundation/lexlean/commit/e47799584bfd81b0caba96f91e9315173f8bfd95) remains preserved. Distinct API scope is unresolved, not accepted or discarded. No new algorithm change is authorized.

## Consequences

Preserve existing identity, migration and external digest exceptions; use the
normative register and audit-hashes. Obtain owner disposition of remaining
API scope and record decision provenance before marking this recovered ADR
accepted in the owner register.
