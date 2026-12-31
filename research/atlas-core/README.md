# Atlas Core formal model

The historical Prism project uses LexLean language 1.2 and its original lock. The native [UOR Atlas example](../../examples/uor-atlas/) uses a different graph. The two have separate verification commands. No language-model training or experiment is part of this import.

The [original 53 files](https://github.com/UOR-Foundation/lexlean/tree/bdcd3abca66ab286dc3b77d897f7c73d98b9c1bd/research/atlas-core/app) are preserved in Git history and packaged as `app.tar.gz` for shallow checkouts. The current compiler considers 22 of the historical modules noncanonical under AU-04. This is a versioned input to the historical toolchain, not native product source. The replay checks the archive digest and extracted Git tree before executing the compiler.

## Reproduce the result

From a committed checkout with Node.js 22 or later and npm, run `sh research/atlas-core/replay.sh` from the repository root. The script exports this project to a disposable directory and uses prism-code 0.11.8 for check, build and verify. The check requires 167 declared and verified theorems in 24 modules with no diagnostics. The pinned tool verifies this historical format. A migration to the current native compiler would require separate qualification.

## Provenance

The [source project](https://github.com/The-UOR-Foundation-Archive/atlas-core/tree/9db108c96dfb058d91d5581ee0728ebc83803eed/prism-init/atlas-claim) supplies the original app tree `f607ba45cf7d999603107cc07608eba6b94017f4` (53 files), claim model, scenarios, project metadata, policy files and dual license. The [source repository license](provenance/LICENSE) covers its research records. The [final report](provenance/FINAL-REPORT.md) and [pause record](provenance/PAUSED.md) document the limits of the results. The earlier reports in `provenance/work/` cover only 119 theorems. See the [source history](https://github.com/The-UOR-Foundation-Archive/atlas-core/commits/9db108c96dfb058d91d5581ee0728ebc83803eed/prism-init/atlas-claim/app) for the successive revisions.
