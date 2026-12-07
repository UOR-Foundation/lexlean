# Decision reconciliation and unresolved authority

Snapshot: 2026-12-07. This is an evidence-backed reconciliation record linked
from the [owner register](../README.md), not a second architecture authority.
Only existing normative source and recorded authorized decisions govern.
A merge receipt proves integration, not unlimited architectural authorization.

## Decision recovery

| Area | Evidence | Disposition |
| --- | --- | --- |
| Content identity | [ADR-0002](../adr/ADR-0002-content-identity.md), #581 merged, §21.1 on all three lines | #506 SHA-256 premise superseded; preserve distinct API scope for review |
| Lean pin | [ADR-0003](../adr/ADR-0003-lean-toolchain.md), #420 explicit maintainer decision | 4.33.1 approved for v0.5, not delivered; current pin 4.32.2 |
| Imported proofs | [ADR-0004](../adr/ADR-0004-proof-import-boundary.md), #362 maintainer scope corrections | initial integration distinct from cache and closure replay; draft |
| Process store | #563 merged at 94b8595153c3acfa8f171928ede0230c726a2cec | v0.5 §22.13 and store.rs present; main and v0.4 lack both at snapshot. #568's stated 0.4.4 delivery target is historical; owner to decide backport need, not assume superseded implementation |
| Kept serve answers | #690 merged at 6de51a1f8086357aa97494998739640e1cca6f74 | effective predecessor; new cache/invalidation and public request contracts still need reconciliation |
| Self-hosting | [#269 batching direction](https://github.com/UOR-Foundation/lexlean/issues/269#issuecomment-6863023527), #532 merged c0cbb7159ec020e700c892173c0f480e11c1e628 | batching direction recorded, current #592 scope not qualified |
| CI lifecycle | [existing CI decision](../../.github/CI-ARCHITECTURE-DECISION-603.md), #619 merged 44616baaa0fcd1551a92dea468b07b5847e2eb7c | retain existing Ready/full-gate boundary and no automatic Draft fanout |
| Documentation admission | [#598 closure evidence](https://github.com/UOR-Foundation/lexlean/issues/598#issuecomment-7489658964), #711 merged c405068521613a7bddadb7cdbf6138794c5aa332 | effective descriptive route; architecture exception in #712 not yet effective |

## Unresolved conflicts and supersessions

| ID | Conflict | Required disposition |
| --- | --- | --- |
| AR-C01 | #506 SHA-256 proposal contradicts current κ identity contract | reject obsolete algorithm premise; review independent address API changes before closure |
| AR-C02 | #433 approved target versus live pin and reported Atlas incompatibility | reconcile latest v0.5; preserve the ordered migration and proof gate |
| AR-C03 | #362 initial imports versus unused replay cache and closure claims | maintain scope separation and review status wording; no imported closure claim |
| AR-C04 | #568 depends on closed-unmerged #571 and a historical release target | owner decides branch-specific backport necessity after exact source comparison |
| AR-C05 | #682 reported approval, amendments, dependent target stack and #699 proof request | recover direct revision-specific owner acceptance; reconcile #654/#655 browser proposals with the target architecture before selecting implementation |
| AR-C06 | #592 stale aggregate and original nine PRs | compare actual per-root implementations, tests and obligations; qualify aggregate before supersession closure |
| AR-C07 | #705 serve stack vs #703 verification evidence and current release | recovered exact evidence in review candidate 164e21b56626644dca945036fb07c957bac38dba; still 17 commits behind current v0.5 and three observed overlap paths (README.md, semantic.rs, link.rs); reconcile semantics before promotion |
| AR-C08 | Main-only historical MAINTAINERS.md versus release-line CODEOWNERS and missing owner appointments | recover actual scoped authority and preserve historical roster; no self-appointed authority or automatic cross-line copy |

| AR-C09 | #342 and #343 explicitly overlap phases 3–6; supersession not authorized | [ADR-0005](../adr/ADR-0005-proof-blocks.md): choose one tracker and preserve independent import/block obligations |
| AR-C10 | #438 future SHA-256 cache prerequisite versus current κ contract and dual-digest external design | reconcile external format vs internal identity before any implementation; no algorithm substitution |
| AR-C11 | #353 certificate naming and #558/#568 process-store overlaps | verify current §17.17 and actual source/qualification; process store alone does not establish cross-project binding |
| AR-C12 | #530 historical two-review proposal versus active v2.2 zero-review baseline and main's empty required contexts | [Foundation alignment](foundation-governance-alignment.md): resolve actual local decision and file/status-check gaps, retain existing #530 |
| AR-C13 | #440 asks for BLAKE3, SHA-512 and Ed25519; certified BLAKE3 already exists | preserve remaining signature and SHA-512 acceptance, no full issue closure based on partial delivery |

| AR-C14 | Generic Foundation main/squash contribution guide versus LexLean release-line merge-only workflow | reconcile local release policy and Foundation applicability through #530; no silent override |

## Owner-review boundary

The main maintainer directory at
[8d3ab0a5](https://github.com/UOR-Foundation/lexlean/blob/8d3ab0a55a3d4ac6357403c03760e79c5d22f64a/MAINTAINERS.md)
(blob 5bf1f304d591dced2302812dcd82e32cc4d8b1ea) explicitly does not grant
authority. It is absent on the observed release lines. Current release
CODEOWNERS provides review visibility, not an approval requirement. Obtain
actual scoped decision authority, policy amendment authority and security
reporting/response commitments before marking the owner register established.
Do not activate the backlog ratchet, required check or new architectural
scope before this reconciliation and owner acceptance. Genuine defect
reporting and existing qualified delivery remain permitted.

The current open-PR inventory is complete for the 41 mapped contributor PRs;
historical closed/merged work and per-issue decision/acceptance evidence still need
further reconciliation. The complete outstanding inventory is mapped in
[outstanding work](outstanding-work.md). These fourteen findings are not an exhaustive conflict
audit. New evidence must update these records rather than silently replace
decision history.
