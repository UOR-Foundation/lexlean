# ADR-0672: correct Windows pinned-tool lookup and Lean failure diagnostics

Status: Accepted in bounded scope for the protected decision process by
repository maintainer Alex (afflom) on 2026-12-31, in
[the recorded decision](https://github.com/UOR-Foundation/lexlean/pull/672#issuecomment-8261049587).
Protected adoption of this decision on the trusted release/v0.5 base remains
necessary. This record is not an independent exact-revision approval.

## Context

Windows x86-64 is a supported host under SPEC §8.3. The pinned toolchain
lookup in verify joins a bare tool name to the bin directory, missing the
host executable suffix and returning LLV7001 on Windows. Lean failures with no
line containing the word "error" also lose useful diagnostic output.
The contributor's earlier Windows reproduction
([evidence](https://github.com/UOR-Foundation/lexlean/pull/672#issuecomment-7378514386))
demonstrated the lookup failure and a successful patched short-path verify.
The separate long-path failure (#670) is not fixed by this decision.

## Decision

Permit only the two-file defect repair in #672 on release/v0.5, reviewed
at head `8229dbd09ffa945cc2f9cee4d080ad5999b5a6fb` against base
`29788d87f89510e17f502bbde0c9b03390cddb13`:

- `crates/lexlean/src/verify/toolchain.rs`: base blob
  `57bee33d7e6b7d1f44ce15c1105c4f832c6b753f`, expected repair
  `1d7983e7ae8b9e8742da55a8eb7094bdb20bd4c2`. Use the host executable
  suffix for lean, lake and leanchecker. Preserve pinned identity and version
  checks, trust policy and Unix lookup semantics.
- `crates/lexlean/src/verify/mod.rs`: base blob
  `44cd971a86c57a5456545e69f16f50f12b9a4b29`, expected repair
  `d8d78c29b37b0fa4f1956e8e2b55172ff8713203`. If no error line is present,
  include the first nonempty trimmed line capped at 300 characters with an
  ellipsis when truncated; retain the original empty-output diagnostic and
  existing error-line continuation behavior. Retain tests for both repairs.

Re-review any change to these input or resulting blobs. This is not approval
for #670 staging, an identity change, new effects or unrelated conformance work.

## Adoption and acceptance

#672 is already in the trusted existing_prs intake set. Record only this
canonical decision blob in the decisions register through the independent
protected review route. No new intake exception is required; the adoption
must not admit itself or modify reviewers, ceilings, gates or branch rules.
Keep #754 ahead in the qualification queue.

After adoption, refresh #672 onto the actual accepted base and obtain fresh
independent architecture approval binding the exact base, head and decision,
and the applicable backlog admission. On that revision, verify the pinned
Windows tool lookup and actual verify execution, including successful
short-path verification, empty output, no-error diagnostics and long
diagnostics. Verify exact pinned versions and identities, unchanged non-Windows
behavior, complete applicable CI and reproducibility. Earlier donor tests
and the reported Linux unit results are supporting evidence, not substitutes
for current Windows execution. Retain #670 independently.
