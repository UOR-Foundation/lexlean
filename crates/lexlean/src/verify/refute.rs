//! Scoped refutation (SPEC.md §22.14).
//!
//! A verification that fails leaves no verified directory (I11), and a
//! rejected proof has no axioms of its own. Two different facts share that one
//! report: a claim that is not established, and a claim that is false. For the
//! claims Lean's `decide` settles, the second can be established: the
//! negation of the claim is stated, generated from the claim's own IR, and
//! verified by a run of its own. This module finds those claims after a
//! failed verification, marks them on a fresh copy of the project, and turns
//! the refutation run's outcome into the diagnostics of the claims.
//!
//! The negation is never the author's text: a verified theorem the author
//! wrote, such as `x = x` beside a false `x = y`, says nothing about `x = y`,
//! so only the compiler states the negation (`backend::semantic` renders a
//! marked theorem as `¬(statement)`). Everything else about the run is the
//! whole verification, unchanged: elaboration, replay, the axiom audit, and
//! policy, with the negation held to `allow` over the claim's axioms (§22.6).

use std::collections::{BTreeMap, BTreeSet};

use camino::{Utf8Path, Utf8PathBuf};

use crate::api::RenderedBuild;
use crate::artifact::source_map::MapSource;
use crate::code;
use crate::diagnostic::{Diagnostic, Span};
use crate::error::LexLeanError;
use crate::ir::semantic::{SemanticDeclaration, SemanticProof};
use crate::link::CheckedProject;
use crate::verify::VerifyOutcome;

/// The theorems a refutation run negates: by module name, the semantic
/// theorems of that module.
pub type Candidates = BTreeMap<String, BTreeSet<String>>;

/// The directory refutation runs publish their verified directories under:
/// `<build_root>/refutations`, apart from the project's `verified` (§22.14).
#[must_use]
pub fn root(project_root: &Utf8Path, build_root: &str) -> Utf8PathBuf {
    project_root.join(build_root).join("refutations")
}

/// The project-relative path of a rendered module's source file.
fn module_path(build: &RenderedBuild, module: &str) -> Option<String> {
    let rendered = build
        .modules
        .iter()
        .find(|rendered| rendered.module == module)?;
    rendered.map.sources.iter().find_map(|source| match source {
        MapSource::File { path, .. } => Some(path.clone()),
        _ => None,
    })
}

/// The normalized-source byte range of every declaration of a semantic
/// module, in source order: the ranges the Lean backend maps each declaration
/// to, so the ranges a rejection of that declaration is located in.
fn declaration_ranges(normalized: &str) -> Option<Vec<(usize, usize)>> {
    crate::backend::semantic::notation_declaration_spans(normalized, "semanticmodule")
        .or_else(|| crate::backend::semantic::declaration_spans_in(normalized, "\\semanticdata{"))
}

/// Is `declaration` a claim a refutation run may negate: a theorem with no
/// parameters and no type parameters, proved by `decide`? Its statement is
/// closed, so `decide` settles it one way or the other.
fn refutable(declaration: &SemanticDeclaration) -> bool {
    matches!(
        declaration,
        SemanticDeclaration::Theorem {
            type_parameters,
            parameters,
            proof: SemanticProof::Decide,
            ..
        } if type_parameters.is_empty() && parameters.is_empty()
    )
}

/// Does `span` start inside `range` of the file `path`?
#[must_use]
pub fn inside(span: &Span, path: &str, range: (usize, usize)) -> bool {
    span.path == path && range.0 <= span.byte_start && span.byte_start < range.1
}

/// Is `diagnostic` a Lean rejection located inside `range` of `path`?
fn rejects(diagnostic: &Diagnostic, path: &str, range: (usize, usize)) -> bool {
    diagnostic.code == code!("LLV7002")
        && diagnostic
            .primary
            .as_ref()
            .is_some_and(|span| inside(span, path, range))
}

/// Each semantic theorem named in `names`, by module, with its full Lean name,
/// its source file, and its source range.
fn locate<'a>(
    checked: &'a CheckedProject,
    build: &RenderedBuild,
    mut keep: impl FnMut(&str, &SemanticDeclaration) -> bool,
) -> Vec<(
    String,
    String,
    &'a SemanticDeclaration,
    String,
    (usize, usize),
)> {
    let mut found = Vec::new();
    for (name, module) in &checked.modules {
        let Some(semantic) = &module.document.semantic else {
            continue;
        };
        let (Some(path), Some(lean_module)) = (
            module_path(build, name),
            build
                .modules
                .iter()
                .find(|rendered| &rendered.module == name)
                .map(|rendered| rendered.lean_module.clone()),
        ) else {
            continue;
        };
        let Some(ranges) = declaration_ranges(&module.normalized)
            .filter(|ranges| ranges.len() == semantic.declarations.len())
        else {
            continue;
        };
        for (declaration, range) in semantic.declarations.iter().zip(ranges) {
            if keep(name, declaration) {
                found.push((
                    name.clone(),
                    format!("{lean_module}.{}", declaration.name()),
                    declaration,
                    path.clone(),
                    range,
                ));
            }
        }
    }
    found
}

/// The refutable theorems a failed verification rejected: each a `decide`
/// theorem without parameters in whose source range a Lean rejection
/// (`LLV7002`) lies. `checked` is a fresh check of the project, `build` the
/// build the failed verification rendered.
#[must_use]
pub fn candidates(
    checked: &CheckedProject,
    build: &RenderedBuild,
    diagnostics: &[Diagnostic],
) -> Candidates {
    let mut found = Candidates::new();
    for (module, _, declaration, path, range) in
        locate(checked, build, |_, declaration| refutable(declaration))
    {
        if diagnostics
            .iter()
            .any(|diagnostic| rejects(diagnostic, &path, range))
        {
            found
                .entry(module)
                .or_default()
                .insert(declaration.name().to_owned());
        }
    }
    found
}

/// Mark `candidates` on `checked`, so that the Lean backend renders each of
/// them negated. `checked` is a copy no other run uses.
pub fn mark(checked: &mut CheckedProject, candidates: &Candidates) {
    for (module, theorems) in candidates {
        if let Some(checked_module) = checked.modules.get_mut(module) {
            checked_module.refuted.clone_from(theorems);
        }
    }
}

/// The statement each marked theorem has in the refutation build, as Lean
/// reads it, by full Lean name: the text between the theorem's name and
/// `:= by`. Read before the run, which releases the generated text.
#[must_use]
pub fn statements(build: &RenderedBuild, candidates: &Candidates) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for rendered in &build.modules {
        let Some(theorems) = candidates.get(&rendered.module) else {
            continue;
        };
        for theorem in theorems {
            let opener = format!(
                "public theorem {} : ",
                crate::backend::semantic::identifier(theorem)
            );
            let Some(start) = rendered.lean_text.find(&opener) else {
                continue;
            };
            let rest = &rendered.lean_text[start + opener.len()..];
            if let Some(end) = rest.find(" := by\n") {
                found.insert(
                    format!("{}.{theorem}", rendered.lean_module),
                    rest[..end].to_owned(),
                );
            }
        }
    }
    found
}

/// The observed axioms the refutation's attestation records, by declaration
/// name; empty when the attestation cannot be read.
fn observed_axioms(root: &Utf8Path) -> BTreeMap<String, Vec<String>> {
    let Ok(bytes) = std::fs::read(root.join("attestation.json").as_std_path()) else {
        return BTreeMap::new();
    };
    let Ok(attestation) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return BTreeMap::new();
    };
    let mut found = BTreeMap::new();
    for row in attestation["declarations"].as_array().into_iter().flatten() {
        if let (Some(name), Some(observed)) = (row["name"].as_str(), row["observed"].as_array()) {
            found.insert(
                name.to_owned(),
                observed
                    .iter()
                    .filter_map(|axiom| axiom.as_str().map(str::to_owned))
                    .collect(),
            );
        }
    }
    found
}

/// The failed verification's diagnostics, with the refutation run's outcome
/// stated on each candidate (§22.14).
///
/// When the run verified, the Lean rejections inside a candidate become one
/// `LLV7019` diagnostic at the same location: the claim is refuted, and the
/// diagnostic names the negation, the attestation that verifies it, and the
/// axioms that attestation observed. When it did not, every rejection stays
/// `LLV7002`, worded as not established, with the reason the negation was not
/// established. The failure as a whole stands either way: no verified
/// directory exists for the project.
#[must_use]
pub fn report(
    error: LexLeanError,
    checked: &CheckedProject,
    build: &RenderedBuild,
    candidates: &Candidates,
    statements: &BTreeMap<String, String>,
    outcome: &Result<VerifyOutcome, LexLeanError>,
    project_root: &Utf8Path,
) -> LexLeanError {
    let located = locate(checked, build, |module, declaration| {
        candidates
            .get(module)
            .is_some_and(|theorems| theorems.contains(declaration.name()))
    });
    let observed = match outcome {
        Ok(verified) => observed_axioms(&verified.root),
        Err(_) => BTreeMap::new(),
    };
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut refuted: BTreeSet<String> = BTreeSet::new();
    for diagnostic in error.diagnostics {
        let Some((_, full, declaration, ..)) = located
            .iter()
            .find(|(_, _, _, path, range)| rejects(&diagnostic, path, *range))
        else {
            diagnostics.push(diagnostic);
            continue;
        };
        match outcome {
            Ok(verified) => {
                // One refutation per claim, however many messages Lean gave.
                if !refuted.insert(full.clone()) {
                    continue;
                }
                let statement = statements.get(full).map_or("¬(…)", String::as_str);
                let axioms = observed
                    .get(full)
                    .map_or_else(String::new, |set| set.join(", "));
                let root = verified
                    .root
                    .strip_prefix(project_root)
                    .map_or_else(|_| verified.root.to_string(), ToString::to_string);
                let mut refutation = Diagnostic::new(
                    code!("LLV7019"),
                    // The name and the attestation lead; the statement,
                    // which may run to hundreds of characters, is a note.
                    format!(
                        "`{}` is refuted (refutation attestation {})",
                        declaration.name(),
                        verified.attestation_id.hex()
                    ),
                )
                .with_note(format!("verified negation: {statement}"))
                .with_note(
                    "the negation was generated by the compiler from the theorem's statement, not written in the source (§22.14)",
                )
                .with_note(format!("refutation directory: {root}"))
                .with_note(format!(
                    "axioms the negation observed: [{axioms}], held to `allow` over the theorem's policy"
                ))
                .with_note(format!("Lean: {}", diagnostic.message));
                if let Some(span) = diagnostic.primary.clone() {
                    refutation = refutation.with_span(span);
                }
                diagnostics.push(refutation);
            }
            Err(failure) => {
                let reason = failure.diagnostics.first().map_or_else(
                    || "the refutation run failed".to_owned(),
                    |first| format!("{}: {}", first.code.as_str(), first.message),
                );
                diagnostics.push(
                    diagnostic
                        .with_note(
                            "not established: a rejected proof alone does not make the claim false",
                        )
                        .with_note(format!("negation not established: {reason}")),
                );
            }
        }
    }
    LexLeanError::from_diagnostics(diagnostics)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::semantic::{SemanticParameter, SemanticTerm, SemanticType};

    fn span(path: &str, start: usize) -> Span {
        Span {
            path: path.to_owned(),
            byte_start: start,
            byte_end: start + 1,
            line_start: 1,
            column_start: 1,
            line_end: 1,
            column_end: 2,
        }
    }

    fn theorem(parameters: Vec<SemanticParameter>, proof: SemanticProof) -> SemanticDeclaration {
        SemanticDeclaration::Theorem {
            name: "claim".to_owned(),
            type_parameters: Vec::new(),
            parameters,
            statement: SemanticTerm::Var {
                name: "x".to_owned(),
            },
            proof,
            axioms: Vec::new(),
        }
    }

    #[test]
    fn a_rejection_is_located_by_its_file_and_start_byte() {
        assert!(inside(
            &span("src/A.lex.tex", 10),
            "src/A.lex.tex",
            (10, 20)
        ));
        assert!(!inside(
            &span("src/A.lex.tex", 20),
            "src/A.lex.tex",
            (10, 20)
        ));
        assert!(!inside(
            &span("src/B.lex.tex", 15),
            "src/A.lex.tex",
            (10, 20)
        ));
    }

    #[test]
    fn only_a_closed_decide_theorem_is_refutable() {
        assert!(refutable(&theorem(Vec::new(), SemanticProof::Decide)));
        assert!(!refutable(&theorem(Vec::new(), SemanticProof::Reflexivity)));
        let open = vec![SemanticParameter {
            name: "p".to_owned(),
            r#type: SemanticType::Nat,
        }];
        assert!(!refutable(&theorem(open, SemanticProof::Decide)));
    }

    #[test]
    fn only_a_lean_rejection_inside_the_claim_counts() {
        let elsewhere =
            Diagnostic::new(code!("LLV7002"), "elsewhere").with_span(span("src/A.lex.tex", 5));
        assert!(!rejects(&elsewhere, "src/A.lex.tex", (10, 20)));
        let policy =
            Diagnostic::new(code!("LLV7005"), "policy").with_span(span("src/A.lex.tex", 12));
        assert!(!rejects(&policy, "src/A.lex.tex", (10, 20)));
        let here = Diagnostic::new(code!("LLV7002"), "here").with_span(span("src/A.lex.tex", 12));
        assert!(rejects(&here, "src/A.lex.tex", (10, 20)));
    }
}
