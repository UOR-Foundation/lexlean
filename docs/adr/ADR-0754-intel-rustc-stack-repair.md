# ADR-0754: restore Intel conformance rustc stack capacity on v0.5

Status: Accepted in bounded scope by repository maintainer Alex (`afflom`)
on 2026-12-31, in [the recorded decision](https://github.com/UOR-Foundation/lexlean/pull/754#issuecomment-8261046668).
This record and its matching intake exception remain subject to separate
protected adoption on the trusted release/v0.5 base. They supply neither
independent exact-revision review nor qualification of the repair.

## Context and alternatives

The Intel macOS 15.8.3 runner image (20261207.0896) exposed a rustc parser
stack exhaustion (SIGBUS) when building generated harnesses for BS-38,
BS-39 and SL-05. The release/v0.4 repair in #726 passed its full gate
([run 48991232933](https://github.com/UOR-Foundation/lexlean/actions/runs/48991232933)).
That donor result alone does not qualify v0.5. The current v0.5 push failure
is tracked by #733 and the forward-integration obligation by #404.

## Decision

Permit only #754 against release/v0.5: port the 64 MiB to 256 MiB
`RUSTC_STACK` setting in `crates/conformance/src/rust_build.rs` and its
corresponding changelog entry. On the reviewed base
`29788d87f89510e17f502bbde0c9b03390cddb13`, the source blob is
`1ff7e759503ad993a86002ebef5c134e3e4a57ee`; the expected resulting source
blob is `004dfbbd3e8e8c2cb0ddb37a1014370ef5ab89f3`, exactly the donor
implementation. Re-review any change to the input or resulting source.
Keep the separate harness stack, timeouts, generated outputs, identities,
test inventory and all test/receipt checks unchanged. Print partitioning
is outside the scope, as is any compiler/backend or feature change.

## Admission and acceptance

Record the decision blob in both the decision and intake-exception entries
for #754 on the trusted base through independent protected adoption.
The policy PR must not admit itself; do not change reviewers, ceilings,
gate logic, permissions or branch rules. Once adoption lands, refresh #754
on the actual release base and obtain a new independent architecture
approval binding exact base, head and decision, plus separate backlog
admission against #404.

Require complete applicable CI and reproducibility; independently verify
actual Intel core, moves, print, remaining lanes and aggregate evidence on
the qualifying landed tree. A release-line PR may defer Intel to its
ordinary landing push; it cannot substitute the donor receipt for v0.5
execution. Keep #733 and #404 open until their respective original
acceptance and actual release-line push evidence are satisfied. A failed
artifact or missing receipt remains a failure. No policy bypass or scope
expansion is authorized.
