# LexLean architecture

Start with the [specification](SPEC.md) for the language and release contract.
For a capability, trace its identifier through the following sources.

| Question | Source |
| --- | --- |
| What is claimed? | [Model identifiers](model/ids.toml) and [generated conformance register](CONFORMANCE.md) |
| Where is it implemented? | [Compiler crate](crates/lexlean/Cargo.toml) and [workspace](Cargo.toml) |
| How are failures reported? | [Diagnostics](ERRORS.md) |
| Which checks establish the result? | [Verification](VERIFICATION.md) and [conformance crate](crates/conformance/Cargo.toml) |
| How does CI run the checks? | [CI workflow](.github/workflows/ci.yml) and [task runner](xtask/Cargo.toml) |

See the [architecture owner register](docs/README.md) for review routing
and [governance](GOVERNANCE.md) for decisions.
