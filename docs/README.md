# Architecture owner register

[Repository ownership](../GOVERNANCE.md) rests with Alex (@afflom), primary,
and Kevin (@Knapp-Kevin), secondary. Route unassigned domains to those owners.
Individual domain appointments remain unconfirmed.

| Domain | Scope | Domain owner |
| --- | --- | --- |
| Compiler | [LexLean](../crates/lexlean/Cargo.toml) | Unconfirmed |
| Language and model | [Specification](../SPEC.md), [identifiers](../model/ids.toml) | Unconfirmed |
| Verification | [Evidence](../VERIFICATION.md), [Lean pin](../lean-toolchain) | Unconfirmed |
| Build and bootstrap | [Workspace](../Cargo.toml), [task runner](../xtask/Cargo.toml) | Unconfirmed |
| Qualification | [Conformance](../crates/conformance/Cargo.toml), [CI](../.github/workflows/ci.yml) | Unconfirmed |
| Governance | [Decisions](../GOVERNANCE.md), [security](../SECURITY.md) | Unconfirmed |

Record appointment evidence here when an owner confirms a delegation.
Return to the [architecture index](../ARCHITECTURE_INDEX.md).

## Repository implementation boundaries

- [Repository architecture and source boundaries](architecture/repository-boundaries.md).

## Embedded architecture registers

These are existing component entrypoints and retain their own local verification scope. They do not inherit root qualification.

- [research/atlas-core/ARCHITECTURE_INDEX.md](../research/atlas-core/ARCHITECTURE_INDEX.md)
