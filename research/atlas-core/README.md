# Atlas Core formal model

The historical Prism project uses LexLean language 1.2 and its original lock. The native [UOR Atlas example](../../examples/uor-atlas/) uses a different graph. The two have separate verification commands. No language-model training or experiment is part of this import.

## Reproduce the result

From a committed checkout with Node.js 22 or later and npm, run `sh research/atlas-core/replay.sh` from the repository root. The script exports this project to a disposable directory and uses prism-code 0.11.8 for check, build and verify. The check requires 167 declared and verified theorems in 24 modules with no diagnostics. The pinned tool verifies this historical format. A migration to the current native compiler would require separate qualification.

## Provenance

The [source project](https://github.com/UOR-Foundation/atlas-core/tree/9db108c96dfb058d91d5581ee0728ebc83803eed/prism-init/atlas-claim) supplies the original app tree `f607ba45cf7d999603107cc07608eba6b94017f4` (53 files), claim model, scenarios, project metadata, policy files and dual license. The [source repository license](provenance/LICENSE) covers its research records. The [final report](provenance/FINAL-REPORT.md) and [pause record](provenance/PAUSED.md) document the limits of the results. The earlier reports in `provenance/work/` cover only 119 theorems. See the [source history](https://github.com/UOR-Foundation/atlas-core/commits/9db108c96dfb058d91d5581ee0728ebc83803eed/prism-init/atlas-claim/app) for the successive revisions.
