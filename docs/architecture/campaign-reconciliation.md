# Architecture campaign reconciliation

Status: recovered work inventory, not accepted architecture or merge authority. Snapshot of open pull requests authored by humuhumu33 on 2026-12-07; 41 of 41 mapped using the live pull-request listing. This is a first-pass mapping of current open work, not a full historical source/decision audit. The [owner register](../README.md) remains the single owner map; this record links campaigns and revision-pinned evidence, not a second owner register. The specification remains normative. All campaign dispositions require scoped owner review; do not reinterpret a draft as accepted or discard work to reduce counts.

## Production targets and imperative core

Proposed domains: compiler, language-contract, verification.

#682 design and amendments; #699 proof semantics decision request. Recover exact approved design before interpreting implementation as authority. Uncertified projections must remain distinct from certified builds. Resolve shared lowering, runtime memory and target certification contracts. #654/#655 are proposal-only; retain design in RFC records, not independently landed feature implementations.

| Pull request | Exact head | Target | State |
| --- | --- | --- | --- |
| [#688](https://github.com/UOR-Foundation/lexlean/pull/688) | `723ebce2595291b28205a9b27a93070ec0d7e540` | `release/v0.5` | ready |
| [#689](https://github.com/UOR-Foundation/lexlean/pull/689) | `d61ad41242f4165677bd296d6a9231be1a9b8db6` | `release/v0.5` | draft |
| [#696](https://github.com/UOR-Foundation/lexlean/pull/696) | `5c986f4043440a0b768b8bb2b1e5711141895516` | `release/v0.5` | draft |
| [#697](https://github.com/UOR-Foundation/lexlean/pull/697) | `0df110088ddacb627363b5654aff8e49ce7229d1` | `release/v0.5` | draft |
| [#701](https://github.com/UOR-Foundation/lexlean/pull/701) | `fddeb91256121b3076996afbbcd428de9f417fbd` | `release/v0.5` | draft |
| [#706](https://github.com/UOR-Foundation/lexlean/pull/706) | `a2eae7874c967b05377ff53f940a5fac4e48086f` | `release/v0.5` | draft |
| [#709](https://github.com/UOR-Foundation/lexlean/pull/709) | `2e88d4d54e371bfa26a398bfe82ce89f172018ef` | `claude/core-phase1` | draft |
| [#710](https://github.com/UOR-Foundation/lexlean/pull/710) | `b86fa3c04b8043b2828b81f30922b659903ebe7b` | `claude/c-core` | draft |
| [#654](https://github.com/UOR-Foundation/lexlean/pull/654) | `ef12196f6be8aa4f7f7a7ea045fe51a529aa4c30` | `release/v0.5` | draft |
| [#655](https://github.com/UOR-Foundation/lexlean/pull/655) | `5d2ba21ae0fb10c2c1684014244db12a4428fd50` | `release/v0.5` | draft |

## Incremental serve and public API

Proposed domains: compiler, language-contract, qualification.

Merged #690 is predecessor; keep declaration identity, cache invalidation, memory ceilings, refusal consistency and request schema contracts distinct. #705 contains ancestry of #700, #702, #704; #703's divergent commit was recovered in isolated candidate `164e21b56626644dca945036fb07c957bac38dba` (23 verification lines, no implementation changes). Current release reconciliation and qualification are still required. See [decision reconciliation](decision-reconciliation.md).

| Pull request | Exact head | Target | State |
| --- | --- | --- | --- |
| [#700](https://github.com/UOR-Foundation/lexlean/pull/700) | `77a463f66b6768de1b64dc6c7d15d1b4e5f9ab01` | `release/v0.5` | draft |
| [#702](https://github.com/UOR-Foundation/lexlean/pull/702) | `501c3a20790c6bae89634f3f16234da501385219` | `release/v0.5` | draft |
| [#703](https://github.com/UOR-Foundation/lexlean/pull/703) | `ab72c9ffc70ab60d4a2a159d4c19eb664d627af3` | `release/v0.5` | draft |
| [#704](https://github.com/UOR-Foundation/lexlean/pull/704) | `61022194ca44b9dccdadee2a4e810d9ae6e79601` | `release/v0.5` | draft |
| [#705](https://github.com/UOR-Foundation/lexlean/pull/705) | `06df068fab960fae0552aef46a06549d448071a7` | `release/v0.5` | draft |
| [#692](https://github.com/UOR-Foundation/lexlean/pull/692) | `15cb5a3baaf2b51f63692759bec94cea1bd67242` | `release/v0.5` | draft |
| [#693](https://github.com/UOR-Foundation/lexlean/pull/693) | `463e3410f43adcb929ae4d63249ca832e1c534af` | `release/v0.5` | draft |

## Self-hosting and bootstrap

Proposed domains: bootstrap, compiler, language-contract, verification.

#269 and its maintainer batching decision govern BS-65..73. #592 contains all nine exact individual heads by ancestry, but has subsequent adaptations; verify exact current implementation and tests, regenerate once and qualify before closing superseded PRs. #532 merged; #592/#593 still target batch/bs35-52. #592 diverges from current release/v0.4 by 159 ahead/189 behind; reconcile against the live line, not the old base. #588 and #585 are separate scoped repairs.

| Pull request | Exact head | Target | State |
| --- | --- | --- | --- |
| [#592](https://github.com/UOR-Foundation/lexlean/pull/592) | `710ff66d93ee0c4b7de07983945af42403a72c0b` | `batch/bs35-52` | draft |
| [#593](https://github.com/UOR-Foundation/lexlean/pull/593) | `1147b4dcfe435524eb45b1646f1232270fba713a` | `batch/bs35-52` | draft |
| [#588](https://github.com/UOR-Foundation/lexlean/pull/588) | `248760f72e570a27ebe2a00a74cfc43e9dea7c15` | `main` | ready |
| [#585](https://github.com/UOR-Foundation/lexlean/pull/585) | `4ce9d54aa76bc513f469cf3d4c501e84ca2df44d` | `release/v0.4` | draft |
| [#484](https://github.com/UOR-Foundation/lexlean/pull/484) | `e8b402659c72c18d395b075e84da67560c57aa44` | `release/v0.4` | draft |
| [#485](https://github.com/UOR-Foundation/lexlean/pull/485) | `7ca79f727e34d3f822ca46ec2041e3ced1a66736` | `claude/issue-269-ir-term` | draft |
| [#487](https://github.com/UOR-Foundation/lexlean/pull/487) | `304319a87409b50ac5665335741af18c1d0d1263` | `claude/issue-269-ir-proof` | draft |
| [#488](https://github.com/UOR-Foundation/lexlean/pull/488) | `ebb4c582c23bee0288b6ef1e37e33340c172eabf` | `claude/issue-269-ir-document` | draft |
| [#490](https://github.com/UOR-Foundation/lexlean/pull/490) | `44b236bf7e8055743abb732045df1f9d7a91977a` | `claude/issue-269-semantic-types` | draft |
| [#491](https://github.com/UOR-Foundation/lexlean/pull/491) | `9996611cdc7dd67f3c2fe6dbd3accc97d9842dec` | `claude/issue-269-semantic-terms` | draft |
| [#496](https://github.com/UOR-Foundation/lexlean/pull/496) | `5645c61b60f9c0ac850835148255953759295dbb` | `claude/issue-269-semantic-decls` | draft |
| [#497](https://github.com/UOR-Foundation/lexlean/pull/497) | `eee6addb7eaa5239da24262c47b8e419da4305b2` | `claude/issue-269-semantic-models` | draft |
| [#504](https://github.com/UOR-Foundation/lexlean/pull/504) | `ee1542610585859af40e2a9fd0c726c7ed47f888` | `claude/issue-269-semantic-reasoning` | draft |

## Identity and process store

Proposed domains: language-contract, compiler, bootstrap, verification.

Recover current accepted identity algorithm, migration and store identity/compatibility boundaries. #506 describes SHA-256 while later changes use kappa/BLAKE3; determine supersession from normative source. #568 targets a predecessor branch whose PR #571 closed unmerged. Compare delivered release paths before porting or closing.

| Pull request | Exact head | Target | State |
| --- | --- | --- | --- |
| [#506](https://github.com/UOR-Foundation/lexlean/pull/506) | `e47799584bfd81b0caba96f91e9315173f8bfd95` | `release/v0.4` | draft |
| [#568](https://github.com/UOR-Foundation/lexlean/pull/568) | `2539f95f64ad5168910a70fa6e6c983afdb7b644` | `claude/blake3-kappa-main` | ready |

## Proof semantics and trust

Proposed domains: verification, language-contract, compiler.

Recover accepted proof and kernel contracts, pinned external imports, exact axiom/closure evidence, public declaration output and effect discharge. No claim of independent certification for generated declarations; no expansion of proof obligations without maintainer decision. Review #699 alongside these.

| Pull request | Exact head | Target | State |
| --- | --- | --- | --- |
| [#594](https://github.com/UOR-Foundation/lexlean/pull/594) | `8bc1fceb62dd71e9446376d990cbf050a564d8ca` | `main` | ready |
| [#589](https://github.com/UOR-Foundation/lexlean/pull/589) | `d38af68cc4afd1a344b2f5775f6468cbba2593fb` | `main` | ready |
| [#362](https://github.com/UOR-Foundation/lexlean/pull/362) | `7c6467d9417e3234bd16102418840e324a793935` | `release/v0.5` | draft |
| [#303](https://github.com/UOR-Foundation/lexlean/pull/303) | `300ffbbd7568855dc96568915c363351a5139917` | `release/v0.5` | draft |
| [#295](https://github.com/UOR-Foundation/lexlean/pull/295) | `bce27724e6137562a101fad7454fb4bca03eabbc` | `release/v0.5` | draft |

## Standard library and application contracts

Proposed domains: bootstrap, language-contract, verification.

Confirm standard-library authority and identity/version pin; distinguish new library behavior from changes to proof lowering. Keep proof acceptance and application compatibility explicit.

| Pull request | Exact head | Target | State |
| --- | --- | --- | --- |
| [#582](https://github.com/UOR-Foundation/lexlean/pull/582) | `4662dae4345c47832b8fc66a069f23cbc3e8053c` | `release/v0.5` | ready |
| [#565](https://github.com/UOR-Foundation/lexlean/pull/565) | `488933f9bb4dac4f34ade1ec0d7ba02936b33593` | `main` | ready |

## Toolchain and host compatibility

Proposed domains: verification, qualification, compiler.

Toolchain upgrade is an ADR with compatibility, version and proof qualification evidence. Windows tool discovery/diagnostics may be a routine bounded fix if it preserves the accepted toolchain and public contract.

| Pull request | Exact head | Target | State |
| --- | --- | --- | --- |
| [#433](https://github.com/UOR-Foundation/lexlean/pull/433) | `7dd6361b37c8b23f0b1b23966563b5ffe0f5b7d2` | `release/v0.5` | draft |
| [#672](https://github.com/UOR-Foundation/lexlean/pull/672) | `acab3b3c10bd3e7ddb7a0b2cf2ca0276d60e1df6` | `release/v0.5` | ready |

## Consolidation gates

Recover original source and decisions, compare exact heads and per-capability diffs, preserve test identities, register rows, proof obligations, source authorship and discussion. Git ancestry alone is not proof that later edits retained behavior. No superseded PR is closed until its replacement and all remaining acceptance criteria are proven to be preserved; distinguish a superseded PR from a merged PR. Do not force-push contributor branches. Review the relevant domain decisions with Ilya; obtain Alex's specific decision when scope, proof obligations or release authority change (see #637). Recheck exact refs before any mutation.

Next historical pass: inspect closed/merged predecessors and decision issues, determine which approved changes are actually present on each release line, and link their exact decision revisions to the owner register after acceptance. Unestablished authority remains explicit.
