# ADR-0004: Pinned Lean imports and proof trust boundary

Status: Recovered scoped maintainer direction; implementation not admitted.

## Evidence and boundary

The [#362 maintainer correction](https://github.com/UOR-Foundation/lexlean/pull/362#issuecomment-6628868218)
separates the unused replay-cache prototype from the initial Mathlib
integration. The initial closure scope is #335, #336 and #341; the fetch
measurement, imported dependency closure replay, cache integration and other
broader issues retain their own acceptance criteria. The
[latest scoped direction](https://github.com/UOR-Foundation/lexlean/pull/362#issuecomment-6863071001)
keeps #362 draft on v0.5, requires source/schema corrections, coordinated
regeneration after #405 and a Mathlib pin matching #433.

The PR's description explicitly distinguishes loaded/signature-checked
imports from dependency-closure replay. Existing kernel replay and axiom
audit requirements continue. Do not label the imported closure independently
verified based on a successful load or a cache prototype.

## Conflicts requiring decision

- #699 requests changes to linear-arithmetic lowering and runtime laws; no
  direct maintainer acceptance was found in its visible comment history.
- #682 reports approval of Phase 3, but no direct maintainer approval of
  the exact amended design was found in that issue's visible comments.
  Its dependent #688/#689/#696/#697/#701/#706/#709/#710 implementation
  stack does not authorize proof changes.
- #295 effect discharge, #303 proof form, #594 public declaration output
  and #589 reflection lemmas require separate contract mapping. They are
  not implicitly approved by the import decision.

Keep these decisions distinct from [toolchain migration](ADR-0003-lean-toolchain.md).
Recover exact accepted revisions and proof obligations before promotion.
