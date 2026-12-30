# ADR-0007: Runtime laws that multiplication by a factor keeps the order

Status: Accepted. The repository owner accepted this record as drafted on
2026-12-14. It is the canonical decision record for
[#731](https://github.com/UOR-Foundation/lexlean/pull/731). Acceptance of the
decision does not admit the pull request: admission also needs an independent
exact-revision approval under [ADR-0001](ADR-0001-architecture-admission.md).

## Context and alternatives

A guarantee such as "a reservation covers any use within its bounds" has the
form `used <= reserved -> used * price <= reserved * price`.
`linear_arithmetic` ends in `omega`, which reads the two products as unrelated
atoms, so the guarantee does not prove. A `law` proof's premises must be prior
theorems, so they cannot be the hypothesis of the theorem being proved. The
alternatives are:

- add a nonlinear arithmetic procedure, which widens the proof kinds;
- import the fact from Mathlib, which widens the import boundary of
  [ADR-0004](ADR-0004-proof-import-boundary.md);
- add two laws to the runtime library, each stating its hypotheses inside its
  conclusion, proved by Lean's core.

## Decision

Add two laws to `LexLeanRuntime.Laws`, registered in
`language/runtime-1.2/laws.toml`, as #731 does:

- `nat_mul_le_mul_right (a b c : Nat) : a <= b -> multiply a c <= multiply b c`,
  which depends on no axioms;
- `int_mul_le_mul_right (a b c : Int) : a <= b -> 0 <= c -> multiply a c <= multiply b c`,
  which depends only on `propext`.

Constraints the pull request states and this record keeps:

- The `law` proof kind is unchanged. No Mathlib import and no nonlinear
  procedure is added.
- The committed laws module is kept whole: the two declarations are added
  after its last one. The record of the export is
  `tests/runtime-library/LAWS.md`.
- Identity locks are relocked by the regenerate workflow, not by hand.

## Disposition

Accepted: the two laws are part of the runtime library of the v0.5 line, with
the axiom dependencies stated above. No issue or pull request is closed by
this record.
