# ADR-0744: restore the v0.5 format check for #733

Status: Accepted by secondary repository owner Kevin on 2026-12-21.
This scoped decision and matching intake exception do not supply independent review.

## Scope

Only PR #744 against release/v0.5. Run 49620242642 failed at the
format check in honesty. The four host collectors had no receipts
because their producers were skipped. Missing receipts must still fail.

## Decision

Permit the two rustfmt line wraps in crates/conformance/src/cases/repository.rs.
Preserve the protected preflight count of one and ordinary documentation
count of three, their messages and all other tokens. The expected source
blob is 1586cbebb66c3d95c02fc20ec626444d8dbe65a3 and the resulting blob
is 3a352d5f0573461afa984ec96ba061bdb2787e36. Re-review any changed input.

## Alternatives and acceptance

Do not weaken the collectors, skip honesty, exempt source files by type
or combine this with a feature integration. Keep the independent backlog
and exact-revision approvals. Verify format, honesty, four host joins,
qualification and reproducibility. Confirm the landed push before closing
#733. Investigate any remaining receipt failure on its own evidence.
