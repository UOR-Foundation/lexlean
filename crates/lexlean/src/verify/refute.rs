//! Scoped refutation (SPEC.md §22.14).
//!
//! A verification that fails leaves no verified directory (I11), and a
//! rejected proof has no axioms of its own. Two different facts share that one
//! report: a claim that is uncertain, and a claim that is false. For the
//! claims Lean's `decide` settles, the second can be established: the
//! negation of the claim is stated, generated from the claim's own IR, and
//! verified by a run of its own. This module finds those claims after a
//! failed verification, marks them on a fresh copy of the project, and turns
//! the refutation run's outcome into the diagnostics of the claims.
//!
//! The negation is never the author's text: a verified theorem the author
//! wrote, such as `x = x` beside a false `x = y`, says nothing about `x = y`,
//! so only the compiler states the negation (`backend::semantic` renders a
//! marked theorem as `¬(statement)`).
//!
//! A refutation run holds only the claims it negates and what they depend on:
//! nothing else of the project is rendered, so no failure elsewhere can decide
//! what is said of a claim. Of that, the run is the whole verification:
//! elaboration, replay, the axiom audit, and policy, with the negation held to
//! `allow` over the claim's axioms (§22.6).

use std::collections::{BTreeMap, BTreeSet};

use camino::{Utf8Path, Utf8PathBuf};

use crate::api::RenderedBuild;
use crate::artifact::declaration_id::{references_of, Key};
use crate::artifact::source_map::MapSource;
use crate::artifact::statement_block::Unresolved;
use crate::code;
use crate::diagnostic::{Diagnostic, DiagnosticCode, Span};
use crate::error::LexLeanError;
use crate::ir::semantic::{SemanticDeclaration, SemanticProof};
use crate::link::CheckedProject;
use crate::verify::VerifyOutcome;

/// A claim a refutation run negates: its module and its theorem.
pub type Claim = Key;

/// The negation a refutation run states of one claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Negation {
    /// The full Lean name it is stated under, which is the claim's.
    pub name: String,
    /// The statement, as Lean reads it: `¬(…)`.
    pub statement: String,
}

/// What a verified refutation run establishes of one claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refutation {
    /// The negation, as Lean states it.
    pub statement: String,
    /// The ID of the attestation that verifies it.
    pub attestation: String,
    /// The refutation's directory, relative to the project.
    pub root: String,
    /// The axioms the negation observed.
    pub axioms: Vec<String>,
}

/// What is known of each claim: its refutation, or why its negation did not
/// verify.
pub type Verdicts = BTreeMap<Claim, Result<Refutation, String>>;

/// Did a run fail for a reason that is no claim's: the files it writes or the
/// toolchain it starts? Running fewer claims would fail the same way.
#[must_use]
pub fn outside(failure: &LexLeanError) -> bool {
    failure.diagnostics.iter().any(|diagnostic| {
        diagnostic.code == code!("LLB6003") || diagnostic.code == code!("LLV7001")
    })
}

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

/// A semantic declaration and the place of it in the sources.
struct Located<'a> {
    /// The module that declares it.
    module: String,
    /// The declaration.
    declaration: &'a SemanticDeclaration,
    /// The module's source file.
    path: String,
    /// The byte range of the declaration in that file.
    range: (usize, usize),
}

impl Located<'_> {
    /// The declaration as a claim: its module and its name.
    fn claim(&self) -> Claim {
        (self.module.clone(), self.declaration.name().to_owned())
    }
}

/// Each semantic declaration that `keep` accepts, by module, with its place.
fn locate<'a>(
    checked: &'a CheckedProject,
    build: &RenderedBuild,
    mut keep: impl FnMut(&str, &SemanticDeclaration) -> bool,
) -> Vec<Located<'a>> {
    let mut found = Vec::new();
    for (name, module) in &checked.modules {
        let Some(semantic) = &module.document.semantic else {
            continue;
        };
        let Some(path) = module_path(build, name) else {
            continue;
        };
        let Some(ranges) = declaration_ranges(&module.normalized)
            .filter(|ranges| ranges.len() == semantic.declarations.len())
        else {
            continue;
        };
        for (declaration, range) in semantic.declarations.iter().zip(ranges) {
            if keep(name, declaration) {
                found.push(Located {
                    module: name.clone(),
                    declaration,
                    path: path.clone(),
                    range,
                });
            }
        }
    }
    found
}

/// The refutable theorems a failed verification rejected, in module and source
/// order: each a `decide` theorem without parameters in whose source range a
/// Lean rejection (`LLV7002`) lies. `checked` is a fresh check of the project,
/// `build` the build the failed verification rendered.
#[must_use]
pub fn candidates(
    checked: &CheckedProject,
    build: &RenderedBuild,
    diagnostics: &[Diagnostic],
) -> Vec<Claim> {
    locate(checked, build, |_, declaration| refutable(declaration))
        .into_iter()
        .filter(|found| {
            diagnostics
                .iter()
                .any(|diagnostic| rejects(diagnostic, &found.path, found.range))
        })
        .map(|found| found.claim())
        .collect()
}

/// `modules` and those they import, directly or through others.
pub(super) fn imported<'a>(
    checked: &CheckedProject,
    modules: impl IntoIterator<Item = &'a str>,
) -> BTreeSet<String> {
    let mut open: Vec<String> = modules.into_iter().map(str::to_owned).collect();
    let mut modules: BTreeSet<String> = BTreeSet::new();
    while let Some(name) = open.pop() {
        if let Some(module) = checked.modules.get(&name) {
            if modules.insert(name) {
                open.extend(module.document.imports.iter().cloned());
            }
        }
    }
    modules
}

/// The modules `claims` are stated in.
fn owning(claims: &[Claim]) -> impl Iterator<Item = &str> {
    claims.iter().map(|(module, _)| module.as_str())
}

/// The theorems `diagnostics` leave without a proof, each with the code its
/// own elaboration ended with. A theorem that Lean rejected and that also
/// reached a limit is rejected.
#[must_use]
pub fn unresolved(
    checked: &CheckedProject,
    build: &RenderedBuild,
    diagnostics: &[Diagnostic],
) -> BTreeMap<Claim, Unresolved> {
    let located = locate(checked, build, |_, declaration| {
        matches!(declaration, SemanticDeclaration::Theorem { .. })
    });
    let ended = |place: &Located<'_>, code: DiagnosticCode| {
        diagnostics.iter().any(|diagnostic| {
            diagnostic.code == code
                && diagnostic
                    .primary
                    .as_ref()
                    .is_some_and(|span| inside(span, &place.path, place.range))
        })
    };
    located
        .iter()
        .filter_map(|place| {
            let reason = if ended(place, code!("LLV7002")) {
                Unresolved::Rejected
            } else if ended(place, code!("LLS8002")) {
                Unresolved::Limit
            } else {
                return None;
            };
            Some((place.claim(), reason))
        })
        .collect()
}

/// The claims that need no run: Lean already rejected, in the failed
/// verification, a declaration each depends on, so the negation would fail on
/// it too. Each with that rejection as its reason.
///
/// # Errors
///
/// `LLI9001` when a declaration has no canonical form.
pub fn blocked(
    checked: &CheckedProject,
    build: &RenderedBuild,
    claims: &[Claim],
    diagnostics: &[Diagnostic],
) -> Result<Vec<(Claim, String)>, Diagnostic> {
    let graph = Graph::of(checked)?;
    let rejected: Vec<(&Diagnostic, Option<Claim>)> = owners(checked, build, diagnostics)
        .into_iter()
        .filter(|(diagnostic, _)| diagnostic.code == code!("LLV7002"))
        .collect();
    Ok(claims
        .iter()
        .filter_map(|claim| {
            let claims = std::slice::from_ref(claim);
            let needed = graph.closure(claims, &imported(checked, owning(claims)));
            let failed: Vec<_> = rejected
                .iter()
                .filter(|(_, owner)| {
                    owner
                        .as_ref()
                        .is_some_and(|owner| owner != claim && needed.contains(owner))
                })
                .cloned()
                .collect();
            (!failed.is_empty()).then(|| (claim.clone(), reason_among(claim, &failed)))
        })
        .collect())
}

/// Narrow `checked`, a copy no other run uses, to `claims` and what they
/// depend on, and mark `claims` negated.
///
/// A module the claims' modules do not import, directly or through others, is
/// dropped. Of the semantic modules left, every declaration no claim depends
/// on is omitted; a module of another kind is kept whole. Production roots are
/// not certified: what a realization computes is not what a claim states.
///
/// # Errors
///
/// `LLI9001` when a declaration has no canonical form.
pub fn narrow(checked: &mut CheckedProject, claims: &[Claim]) -> Result<(), Diagnostic> {
    let modules = imported(checked, owning(claims));
    checked.modules.retain(|name, _| modules.contains(name));

    let needed = Graph::of(checked)?.closure(claims, &modules);
    for (name, module) in &mut checked.modules {
        module.production = None;
        module.refuted = claims
            .iter()
            .filter(|(owner, _)| owner == name)
            .map(|(_, theorem)| theorem.clone())
            .collect();
        if let Some(semantic) = &module.document.semantic {
            module.omitted = semantic
                .declarations
                .iter()
                .map(|declaration| declaration.name().to_owned())
                .filter(|declaration| !needed.contains(&(name.clone(), declaration.clone())))
                .collect();
        }
    }
    Ok(())
}

/// What each semantic declaration of a project depends on.
///
/// A declaration depends on every declaration it names, in its source or in
/// what it elaborates to; a member of a mutual group depends on the whole
/// group. An instance is named by nothing that uses it: it is a dependency
/// when its class and every type it is an instance at are.
struct Graph {
    /// What each declaration names.
    references: BTreeMap<Key, BTreeSet<Key>>,
    /// Each instance with its head: its class and the types it is at.
    instances: Vec<(Key, BTreeSet<Key>)>,
}

impl Graph {
    fn of(checked: &CheckedProject) -> Result<Self, Diagnostic> {
        let mut known: BTreeSet<Key> = BTreeSet::new();
        for (module, checked_module) in &checked.modules {
            if let Some(semantic) = &checked_module.document.semantic {
                known.extend(
                    semantic
                        .declarations
                        .iter()
                        .map(|declaration| (module.clone(), declaration.name().to_owned())),
                );
            }
        }
        let internal = |name: &str| {
            Diagnostic::new(
                code!("LLI9001"),
                format!("refutation: the declaration `{name}` has no canonical form"),
            )
        };
        let mut references: BTreeMap<Key, BTreeSet<Key>> = BTreeMap::new();
        let mut groups: BTreeMap<(String, String), BTreeSet<Key>> = BTreeMap::new();
        let mut instances: Vec<(Key, BTreeSet<Key>)> = Vec::new();
        for (module, checked_module) in &checked.modules {
            let Some(semantic) = &checked_module.document.semantic else {
                continue;
            };
            for (index, declaration) in semantic.declarations.iter().enumerate() {
                let key = (module.clone(), declaration.name().to_owned());
                let found = references_of(
                    module,
                    &(
                        declaration,
                        semantic.elaborated(index),
                        semantic.elaboration.theorems(index),
                        semantic.elaboration.checks(index),
                    ),
                    &known,
                )
                .ok_or_else(|| internal(declaration.name()))?;
                references.insert(key.clone(), found);
                match declaration {
                    SemanticDeclaration::Inductive {
                        mutual: Some(label),
                        ..
                    }
                    | SemanticDeclaration::Definition {
                        mutual: Some(label),
                        ..
                    } => {
                        groups
                            .entry((module.clone(), label.clone()))
                            .or_default()
                            .insert(key);
                    }
                    SemanticDeclaration::Instance {
                        class, arguments, ..
                    } => {
                        let head = references_of(module, &(class, arguments), &known)
                            .ok_or_else(|| internal(declaration.name()))?;
                        instances.push((key, head));
                    }
                    _ => {}
                }
            }
        }
        for group in groups.values() {
            for member in group {
                references
                    .entry(member.clone())
                    .or_default()
                    .extend(group.iter().cloned());
            }
        }
        Ok(Self {
            references,
            instances,
        })
    }

    /// `claims` and all they depend on, with every instance of `modules` whose
    /// head is reached, and what that reaches.
    fn closure(&self, claims: &[Claim], modules: &BTreeSet<String>) -> BTreeSet<Key> {
        let mut reached: BTreeSet<Key> = BTreeSet::new();
        let mut open: Vec<Key> = claims.to_vec();
        loop {
            while let Some(key) = open.pop() {
                if reached.insert(key.clone()) {
                    open.extend(self.references.get(&key).into_iter().flatten().cloned());
                }
            }
            open.extend(
                self.instances
                    .iter()
                    .filter(|(instance, head)| {
                        modules.contains(&instance.0)
                            && !reached.contains(instance)
                            && head.is_subset(&reached)
                    })
                    .map(|(instance, _)| instance.clone()),
            );
            if open.is_empty() {
                return reached;
            }
        }
    }
}

/// The negation the refutation build states of each claim: the text between
/// the theorem's name and `:= by`. Read before the run, which releases the
/// generated text.
///
/// # Errors
///
/// `LLI9001` when the build does not state a claim as a negation: nothing is
/// run, and nothing is published, for a claim that is not negated.
pub fn negations(
    build: &RenderedBuild,
    claims: &[Claim],
) -> Result<BTreeMap<Claim, Negation>, Diagnostic> {
    claims
        .iter()
        .map(|claim| {
            let opener = format!(
                "public theorem {} : ",
                crate::backend::semantic::identifier(&claim.1)
            );
            build
                .modules
                .iter()
                .find(|rendered| rendered.module == claim.0)
                .and_then(|rendered| {
                    let (_, rest) = rendered.lean_text.split_once(&opener)?;
                    let (statement, _) = rest.split_once(" := by\n")?;
                    (statement.starts_with("¬(") && statement.ends_with(')')).then(|| {
                        let negation = Negation {
                            name: format!("{}.{}", rendered.lean_module, claim.1),
                            statement: statement.to_owned(),
                        };
                        (claim.clone(), negation)
                    })
                })
                .ok_or_else(|| {
                    Diagnostic::new(
                        code!("LLI9001"),
                        format!("refutation: the build does not state `{}` negated", claim.1),
                    )
                })
        })
        .collect()
}

/// The axioms an attestation records each declaration observed, by full Lean
/// name; `None` when the attestation cannot be read.
pub(super) fn observed_axioms(root: &Utf8Path) -> Option<BTreeMap<String, Vec<String>>> {
    let bytes = std::fs::read(root.join("attestation.json").as_std_path()).ok()?;
    let attestation: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let mut found = BTreeMap::new();
    for row in attestation["declarations"].as_array()? {
        found.insert(
            row["name"].as_str()?.to_owned(),
            row["observed"]
                .as_array()?
                .iter()
                .map(|axiom| axiom.as_str().map(str::to_owned))
                .collect::<Option<Vec<_>>>()?,
        );
    }
    Some(found)
}

/// What a verified refutation run establishes of each of its claims, read from
/// the negations it stated and the attestation it published.
///
/// # Errors
///
/// `LLI9001` when the attestation has no row for a negation: a claim is never
/// called refuted without one.
pub fn refutations(
    negations: &BTreeMap<Claim, Negation>,
    verified: &VerifyOutcome,
    project_root: &Utf8Path,
) -> Result<Vec<(Claim, Refutation)>, Diagnostic> {
    let observed = observed_axioms(&verified.root).unwrap_or_default();
    let root = verified
        .root
        .strip_prefix(project_root)
        .map_or_else(|_| verified.root.to_string(), ToString::to_string);
    negations
        .iter()
        .map(|(claim, negation)| {
            let axioms = observed.get(&negation.name).ok_or_else(|| {
                Diagnostic::new(
                    code!("LLI9001"),
                    format!(
                        "refutation: the attestation has no row for the negation of `{}`",
                        claim.1
                    ),
                )
            })?;
            Ok((
                claim.clone(),
                Refutation {
                    statement: negation.statement.clone(),
                    attestation: verified.attestation_id.hex().to_owned(),
                    root: root.clone(),
                    axioms: axioms.clone(),
                },
            ))
        })
        .collect()
}

/// Why the negation of `claim` did not verify, from the failure of the run
/// that held only `claim` and what it depends on. A failure located in a
/// declaration the claim depends on comes first, and is named: until it is
/// repaired, nothing is said of the claim itself.
#[must_use]
pub fn reason(
    checked: &CheckedProject,
    build: &RenderedBuild,
    claim: &Claim,
    failure: &LexLeanError,
) -> String {
    reason_among(claim, &owners(checked, build, &failure.diagnostics))
}

/// Each diagnostic with the semantic declaration it is located in.
fn owners<'a>(
    checked: &CheckedProject,
    build: &RenderedBuild,
    diagnostics: &'a [Diagnostic],
) -> Vec<(&'a Diagnostic, Option<Claim>)> {
    let located = locate(checked, build, |_, _| true);
    diagnostics
        .iter()
        .map(|diagnostic| {
            let owner = diagnostic.primary.as_ref().and_then(|span| {
                located
                    .iter()
                    .find(|found| inside(span, &found.path, found.range))
                    .map(Located::claim)
            });
            (diagnostic, owner)
        })
        .collect()
}

/// [`reason`], from each diagnostic and the declaration it is located in.
fn reason_among(claim: &Claim, owned: &[(&Diagnostic, Option<Claim>)]) -> String {
    let dependency = owned
        .iter()
        .find(|(_, owner)| owner.as_ref().is_some_and(|owner| owner != claim));
    let Some((diagnostic, owner)) = dependency.or_else(|| owned.first()) else {
        return "the refutation run failed".to_owned();
    };
    let place = match owner {
        Some(owner) if owner == claim => format!(", in the negation of `{}`", claim.1),
        Some((_, name)) => format!(", in `{name}`, which `{}` depends on", claim.1),
        None => String::new(),
    };
    format!(
        "{}{place}: {}",
        diagnostic.code.as_str(),
        diagnostic.message
    )
}

/// The failed verification's diagnostics, with what is known of each claim
/// stated on it (§22.14).
///
/// The Lean rejections inside a refuted claim become one `LLV7019` diagnostic
/// at the same location, which names the negation, the attestation that
/// verifies it, and the axioms that attestation observed. The rejections of
/// any other claim stay `LLV7002`, worded as uncertain, with the reason
/// its negation did not verify. The failure as a whole stands either way:
/// no verified directory exists for the project.
#[must_use]
pub fn report(
    error: LexLeanError,
    checked: &CheckedProject,
    build: &RenderedBuild,
    verdicts: &Verdicts,
) -> LexLeanError {
    let located = locate(checked, build, |module, declaration| {
        verdicts.contains_key(&(module.to_owned(), declaration.name().to_owned()))
    });
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut refuted: BTreeSet<Claim> = BTreeSet::new();
    for diagnostic in error.diagnostics {
        let claim = located
            .iter()
            .find(|found| rejects(&diagnostic, &found.path, found.range))
            .map(Located::claim);
        match claim.and_then(|claim| verdicts.get(&claim).map(|verdict| (claim, verdict))) {
            None => diagnostics.push(diagnostic),
            Some((claim, Ok(refutation))) => {
                // One refutation per claim, however many messages Lean gave.
                if refuted.insert(claim.clone()) {
                    diagnostics.push(refuted_diagnostic(&claim.1, refutation, &diagnostic));
                }
            }
            Some((_, Err(reason))) => diagnostics.push(
                diagnostic
                    .with_note("uncertain: a rejected proof alone does not make the claim false")
                    .with_note(format!("the negation did not verify: {reason}")),
            ),
        }
    }
    LexLeanError::from_diagnostics(diagnostics)
}

/// The `LLV7019` diagnostic of a refuted claim, at the place of `rejection`.
fn refuted_diagnostic(name: &str, refutation: &Refutation, rejection: &Diagnostic) -> Diagnostic {
    // The name and the attestation lead; the statement, which may run to
    // hundreds of characters, is a note.
    let diagnostic = Diagnostic::new(
        code!("LLV7019"),
        format!(
            "`{name}` is refuted (refutation attestation {})",
            refutation.attestation
        ),
    )
    .with_note(format!("verified negation: {}", refutation.statement))
    .with_note(
        "the negation was generated by the compiler from the theorem's statement, not written in the source (§22.14)",
    )
    .with_note(format!("refutation directory: {}", refutation.root))
    .with_note(format!(
        "axioms the negation observed: [{}], held to `allow` over the theorem's policy",
        refutation.axioms.join(", ")
    ))
    .with_note(format!("Lean: {}", rejection.message));
    match rejection.primary.clone() {
        Some(span) => diagnostic.with_span(span),
        None => diagnostic,
    }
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

    fn key(name: &str) -> Key {
        ("Main".to_owned(), name.to_owned())
    }

    fn keys(names: &[&str]) -> BTreeSet<Key> {
        names.iter().map(|name| key(name)).collect()
    }

    #[test]
    fn a_claim_reaches_what_it_names_and_the_instances_it_can_use() {
        let references = BTreeMap::from([
            (key("claim"), keys(&["size"])),
            (key("size"), keys(&["Tree", "Sized"])),
            (key("sized_tree"), keys(&["Sized", "Tree", "helper"])),
            (key("sized_other"), keys(&["Sized", "Other"])),
            (key("unrelated"), keys(&["size"])),
        ]);
        let elsewhere: Key = ("Other".to_owned(), "sized_elsewhere".to_owned());
        let instances = vec![
            (elsewhere, keys(&["Sized", "Tree"])),
            (key("sized_tree"), keys(&["Sized", "Tree"])),
            (key("sized_other"), keys(&["Sized", "Other"])),
        ];
        assert_eq!(
            Graph {
                references,
                instances
            }
            .closure(&[key("claim")], &BTreeSet::from(["Main".to_owned()])),
            keys(&["claim", "size", "Tree", "Sized", "sized_tree", "helper"])
        );
    }

    #[test]
    fn only_a_failure_of_the_machine_stops_the_splitting() {
        let failure = |code| LexLeanError::from_diagnostic(Diagnostic::new(code, "failed"));
        assert!(outside(&failure(code!("LLB6003"))));
        assert!(outside(&failure(code!("LLV7001"))));
        assert!(!outside(&failure(code!("LLV7002"))));
        assert!(!outside(&failure(code!("LLS8002"))));
    }

    #[test]
    fn a_reason_is_the_claims_own_unless_a_dependency_failed() {
        let limit = Diagnostic::new(code!("LLS8002"), "the pinned Lean exhausted a resource");
        let own = Diagnostic::new(code!("LLV7002"), "the negation is rejected");
        let dependency = Diagnostic::new(code!("LLV7002"), "the helper is rejected");
        let claim = key("claim");
        assert_eq!(
            reason_among(&claim, &[(&limit, None)]),
            "LLS8002: the pinned Lean exhausted a resource"
        );
        assert_eq!(
            reason_among(&claim, &[(&own, Some(claim.clone()))]),
            "LLV7002, in the negation of `claim`: the negation is rejected"
        );
        assert_eq!(
            reason_among(
                &claim,
                &[
                    (&own, Some(claim.clone())),
                    (&dependency, Some(key("helper")))
                ]
            ),
            "LLV7002, in `helper`, which `claim` depends on: the helper is rejected"
        );
        assert_eq!(reason_among(&claim, &[]), "the refutation run failed");
    }
}
