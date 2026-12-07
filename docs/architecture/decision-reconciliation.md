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
| AR-C01 | #506 SHA-256 proposal contradicts current κ identity contract | algorithm premise superseded; AR-16 and current Kappa API cover parts of the proposed surface; isolate remaining per-kind carrier/export API and test coverage before closure |
| AR-C02 | #433 approved target versus live pin and reported Atlas incompatibility | reconcile latest v0.5; preserve the ordered migration and proof gate |
| AR-C03 | #362 initial imports versus unused replay cache and closure claims | maintain scope separation and review status wording; no imported closure claim |
| AR-C04 | #568 depends on closed-unmerged #571 and a historical release target | owner decides branch-specific backport necessity after exact source comparison |
| AR-C05 | #682 reported approval, amendments, dependent target stack and #699 proof request | recover direct revision-specific owner acceptance; reconcile #654/#655 browser proposals with the target architecture before selecting implementation |
| AR-C06 | #592 stale aggregate and original nine PRs | compare actual per-root implementations, tests and obligations; qualify aggregate before supersession closure |
| AR-C07 | #705 serve stack vs #703 verification evidence and current release | recovered exact evidence in review candidate 164e21b56626644dca945036fb07c957bac38dba; still 17 commits behind current v0.5 and three observed overlap paths (README.md, semantic.rs, link.rs); reconcile semantics before promotion |
| AR-C08 | Main-only historical MAINTAINERS.md versus release-line CODEOWNERS and missing owner appointments | recover actual scoped authority and preserve historical roster; no self-appointed authority or automatic cross-line copy |
| AR-C09 | #342 and #343 explicitly overlap phases 3–6; supersession not authorized | [ADR-0005](../adr/ADR-0005-proof-blocks.md): choose one tracker and preserve independent import/block obligations |
| AR-C10 | #438 future SHA-256 cache prerequisite cites obsolete SL-06 semantics and an occupied SL-15 identifier | historical identifier reservation invalid at current head; retain bounded streaming, overflow and differential obligations only for a demonstrated external-format consumer; reconcile #338 before a new R3 allocation |
| AR-C11 | #353 certificate naming and #558/#568 process-store overlaps | current v0.5 naming source and §17.17 agree; #558 residual parallel-stage/root naming scope and #353 replay/binding obligations remain; #568 backport separate |
| AR-C12 | #530 historical two-review proposal versus active v2.2 zero-review baseline and main's empty required contexts | review-count conflict resolved at baseline by #530 dated 2026-11-23 amendment; separate proposed stricter local policy from required file/status-check remediation; retain #530 |
| AR-C13 | #440 asks for BLAKE3, SHA-512 and Ed25519; SL-06 covers certified BLAKE3 and KA-05 covers SHA-512 addressing | verify reusable stdlib/consumer interface and KX acceptance independently; preserve Ed25519 and unresolved SHA-512 integration; no full issue closure |
| AR-C14 | Generic Foundation main/squash contribution guide versus LexLean release-line merge-only workflow | reconcile local release policy and Foundation applicability through #530; no silent override |

## Exact-revision reference and acceptance reconciliation

Evidence bound to [candidate a62665a1](https://github.com/UOR-Foundation/lexlean/commit/a62665a1076075bbb31e90bb01c60dc904686c9e) and its [normative projection](https://github.com/UOR-Foundation/lexlean/blob/a62665a1076075bbb31e90bb01c60dc904686c9e/SPEC.md), with current register blob `476bfee8ec9723cbc7a58e29809b1fe8d682f0f2`. These are recovered facts and scoped dispositions, not new design acceptance.

- **AR-C01 / #506:** AR-15 supersedes SHA-256 for owned identities; AR-16 specifies canonical carriers and independent reproduction. Current [content_id.rs](https://github.com/UOR-Foundation/lexlean/blob/a62665a1076075bbb31e90bb01c60dc904686c9e/crates/lexlean/src/artifact/content_id.rs) (blob `8c9bd0be5c0d34cbb8060bec6286c151c98395f9`) implements Kappa parsing/formatting and a shared framed carrier; [vectors](https://github.com/UOR-Foundation/lexlean/blob/a62665a1076075bbb31e90bb01c60dc904686c9e/tests/kappa/vectors.json) bind carrier bytes and labels. The historical PR's per-kind carrier exposure and hidden content_identities API still require exact acceptance comparison. Do not reintroduce its SHA-256 implementation or obsolete register changes.
- **AR-C09 / #342 and #343:** the latter explicitly asks whether it supersedes the former; both link the same #357 design-only result ([#342 comment](https://github.com/UOR-Foundation/lexlean/issues/342#issuecomment-7250800576), [#343 comment](https://github.com/UOR-Foundation/lexlean/issues/343#issuecomment-7250800969)). Reuse this evidence rather than repeating the design. Recommend one umbrella (#343) with unique import obligations retained, subject to explicit owner acceptance. Neither tracker is completed.
- **AR-C10 / #438:** the original prerequisite names SL-06 as certified SHA-256 and reserves SL-15 for incremental hashing. At the pinned head SL-06 is certified BLAKE3 and SL-15 is OrdMap. These are semantic identifier collisions, not missing links. #438 itself explicitly excludes initial #362 scope and ties the proposed stream writer to future #338. No implementation under the historical ID, no automatic substitution with BLAKE3, and no dropping bounded memory, overflow, or differential requirements. Re-evaluate against actual external DigestSet consumers; if needed allocate an unused ID through R3 at the then-current source revision.
- **AR-C12 / #530:** the issue body's dated 2026-11-23 amendment explicitly records owner acceptance of zero mandatory approving reviews with PRs and required CI preserved. This agrees with active Foundation v2.2. #617 merged into v0.5 at `2603b6c91c971263db87aacefd1656dea78ec399`; [readback](https://github.com/UOR-Foundation/lexlean/issues/530#issuecomment-7252269638) confirms CODEOWNERS on that line only. No new decision is needed to reject the obsolete two-review baseline; any stricter architecture-specific authority or local review requirement still needs explicit approval. Keep file coverage, default-branch required contexts and release propagation open.
- **AR-C13 / #440:** SL-06 specifies certified BLAKE3 and reference-vector checks; KA-05 specifies SHA-512 as an addressing axis with differential and planted rotation/padding checks. This does not establish a standalone stdlib SHA-512 API or Ed25519 verification, nor KX end-to-end acceptance. Reuse the existing implementation where qualified; do not independently rebuild SHA-512 without inspecting package exports and consumer boundaries.

These cases demonstrate why a governance reference must resolve the intended statement and revision, not merely a syntactically valid ID or latest document. Historical evidence remains intact. The register distinguishes superseded premises, recovered effective contracts, partially covered acceptance, and decisions still requiring an authorized disposition. No issue closure or mandatory enforcement follows from this evidence alone.

## Verification campaign disposition

Readback at [3f0373dd](https://github.com/UOR-Foundation/lexlean/commit/3f0373dd0b7d48ad746dcb036f6700ccc54bc162) and live release projections:

- **AR-C04 / #568:** current main and v0.4 SPEC projections lack §22.13 (blobs `b701f36981200ceb537397fba522d810be470aa2` and `31a1ab08a31ccfab07add9c2b1966288216b2cbe`); v0.5 has it (blob `37aae1ea1af72dec554f0a55676911bf8d54ec41`). #568's [closure](https://github.com/UOR-Foundation/lexlean/pull/568#issuecomment-6962777045) and [reopening](https://github.com/UOR-Foundation/lexlean/pull/568#issuecomment-6976162806) explicitly depended on changing release decisions. Its current base is the historical branch claude/blake3-kappa-main, head `2539f95f64ad5168910a70fa6e6c983afdb7b644`; #571 closed unmerged. Do not revive that dependency or treat v0.5 delivery as main coverage. Request a release-owner decision: retire this historical backport or port only its surviving obligations through the supported release line.
- **AR-C11 / #558:** [maintainer scope comment](https://github.com/UOR-Foundation/lexlean/pull/558#issuecomment-7052767954) explicitly separates #563's merged process store from parallel certificate-stage scheduling and root-content naming. #559 subsequently merged at `a7d173894f5dabdabd1b4d0f31eb8e35d15c11c2` but concerns staged release and conditional proof generation, not these remaining contracts. #558 head `c06c769c044335a3e87d5d1ac96ee255687f493b` targets claude/evaluation-proof, not an active release line. Preserve its unique scheduling and root-naming acceptance; do not merge the historical stack wholesale.
- **Naming contradiction resolved at inspected source:** §17.17 names certificates by project semantic ID, and [verify/mod.rs lines 880–891](https://github.com/UOR-Foundation/lexlean/blob/3f0373dd0b7d48ad746dcb036f6700ccc54bc162/crates/lexlean/src/verify/mod.rs#L880-L891) uses the same semantic prefix and root order (blob `b4f4f13b38cb996343582eb70843878a597d6397`). #568's earlier mismatch is historical at this revision. This is source alignment, not new execution evidence. #353 still requires root-closure/compiler identity, stable cross-project bytes, replay/binding, a planted edit and measured savings. A lowered-program hash alone has not established all these requirements.
- **Process-store trust boundary:** [verify/store.rs](https://github.com/UOR-Foundation/lexlean/blob/3f0373dd0b7d48ad746dcb036f6700ccc54bc162/crates/lexlean/src/verify/store.rs) (blob `01fbbfb68659c2df01167ac843ced8c03f198131`) restores a successful matching-executable record after checking stored output digests. This operational same-host contract (§22.13) is not evidence of #354's independent post-replay declaration binding or #343's untrusted-store resolver. Preserve separate acceptance for the T3 valid-but-wrong-artifact substitution; no security equivalence inferred from content addressing alone.
- **#391/#481:** #481 explicitly carries #391, with same-run replay guards and an outstanding all-language writer/full qualification. Its exact head `40c9f6a586f4a78e366fd284a92d9a7deced0387` is currently draft and not mergeable against v0.4; VR-28 is absent from all three observed normative projections. Keep this sole implementation carrier, re-evaluate applicability and identifier allocation on the selected current release base, and preserve publication, replay and binding requirements. No duplicate implementation or kernel-check waiver.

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
