# Compiler, language and qualification boundaries

Status: implemented

Source inventory observed at `b77bae8666b8d502a2df987f8e86f816d232dfa0`. This status describes existing source boundaries, not a new design approval, claim of correctness or qualification.

Language and model inputs enter the compiler and pinned Lean toolchain; conformance and qualification are separate evidence gates. The imported research line is not proof of current compiler parity.

| Boundary | Existing owning source |
| --- | --- |
| Language specification and grammar | [SPEC.md](../../SPEC.md), [language](../../language) |
| Compiler crate and workspace | [crates/lexlean/Cargo.toml](../../crates/lexlean/Cargo.toml), [Cargo.toml](../../Cargo.toml) |
| Model claim and conformance sources | [model](../../model), [features](../../features), [crates/conformance](../../crates/conformance) |
| Lean input and library | [lean-toolchain](../../lean-toolchain), [lean](../../lean), [stdlib](../../stdlib) |
| Build and bootstrap | [bootstrap](../../bootstrap), [xtask](../../xtask) |
| Qualification and historical line | [VERIFICATION.md](../../VERIFICATION.md), [research/atlas-core/ARCHITECTURE_INDEX.md](../../research/atlas-core/ARCHITECTURE_INDEX.md) |

Follow the existing [verification map](../../VERIFICATION.md) and [repository governance](../../GOVERNANCE.md). Record exact-revision tests separately; this page does not change product gates.
