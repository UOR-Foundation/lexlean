# ADR-0003: Release-line Lean pin and import compatibility

Status: Recovered explicit maintainer decision; implementation pending for
v0.5. No new approval is claimed by this document.

## Decision evidence

The maintainer's [#420 decision](https://github.com/UOR-Foundation/lexlean/issues/420#issuecomment-6884746168)
explicitly chooses Lean 4.33.1 for v0.5 and retains 4.32.2 on v0.4.
The [earlier acceptance](https://github.com/UOR-Foundation/lexlean/issues/420#issuecomment-6606134149)
establishes the consumer requirement and coordination with #362, not
compatibility. [#518](https://github.com/UOR-Foundation/lexlean/pull/518)
merged the 4.32.2 soundness correction on v0.4 as
`4727a691ae042eb45969b5b1426fee00662dbe83`.

## Effective versus target state

| Line | Observed revision | Effective pin | Recorded target |
| --- | --- | --- | --- |
| main | 8d3ab0a55a3d4ac6357403c03760e79c5d22f64a | 4.32.2 | released line |
| v0.4 | 1c9411502ce2d39089182cb32c8d65b16e022b39 | 4.32.2 | 4.32.2 |
| v0.5 | c405068521613a7bddadb7cdbf6138794c5aa332 | 4.32.2 | 4.33.1 |

All three observed lean-toolchain blobs are
`0ec5999cc044e45c8e7c613fc6830e018b47d595`.
[#433](https://github.com/UOR-Foundation/lexlean/pull/433) is a draft
implementation from an older baseline; it reports Atlas failures, not
qualified migration. The owner-directed ordering says #433 lands last in
the v0.5 queue with one serialized toolchain regeneration; the #362 import
scope must use the matching Mathlib tag. Preserve the full final-head,
Atlas, real old-version refusal and measured compatibility requirements.

## Outstanding decisions

Reconcile the latest source against the accepted ordering, including the
forward-pin conflict and exact import integration point. Do not describe
the approved target as deployed. Do not replace frozen older-language
runtime text or modify downstream SDK pins as a side effect. The isolated
UORust SDK handoff is a separate compatibility boundary.
