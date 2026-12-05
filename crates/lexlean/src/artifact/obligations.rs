//! Proof obligations (prototype, proposed CL-45): what Lean's kernel has to
//! accept for a selection, one row per declaration of a language-1.2
//! semantic module, each named by its declaration ID (SPEC.md §21.9).
//!
//! The document adds no identity of its own. A declaration ID already covers
//! the declaration's canonical JSON, the IDs of the project declarations it
//! references, the compiler-semantics ID and the Lean toolchain, so it
//! changes exactly when the declaration or something it reaches changes. A
//! host that kept the kernel's verdict under an ID checks again only the
//! rows whose ID it has not seen.
//!
//! The document carries no verdict and no proof term: it says what is to be
//! checked and under which key, never that it was checked.

use std::collections::BTreeMap;

use crate::artifact::canonical_json::Json;
use crate::artifact::content_id::Kappa;
use crate::artifact::declaration_id::{declaration_ids, DeclarationRow};
use crate::ir::semantic::{SemanticDeclaration, SemanticModule};
use crate::link::CheckedProject;

/// The schema tag of the document.
pub const OBLIGATIONS_SPEC: &str = "lexlean/proof-obligations/1";

/// The proof form of a theorem as its canonical JSON states it.
fn proof_kind(declaration: &SemanticDeclaration) -> Option<String> {
    let SemanticDeclaration::Theorem { proof, .. } = declaration else {
        return None;
    };
    match serde_json::to_value(proof).ok()?.get("kind")? {
        serde_json::Value::String(kind) => Some(kind.clone()),
        _ => None,
    }
}

/// The Lean declarations a model declaration generates, by full name: the
/// members the axiom audit holds to the declaration's stated axioms (§22.6).
fn members(semantic: &SemanticModule, index: usize, lean_module: &str) -> Vec<Json> {
    semantic
        .elaborated(index)
        .unwrap_or_default()
        .iter()
        .map(|derived| derived.name().to_owned())
        .chain(
            semantic
                .elaboration
                .theorems(index)
                .iter()
                .map(|theorem| theorem.name.clone()),
        )
        .chain(
            semantic
                .elaboration
                .checks(index)
                .iter()
                .map(|check| check.name.clone()),
        )
        .map(|member| Json::Str(format!("{lean_module}.{member}")))
        .collect()
}

fn obligation(
    module: &str,
    lean_module: &str,
    semantic: &SemanticModule,
    index: usize,
    row: &DeclarationRow,
    ids: &BTreeMap<(String, String), Kappa>,
) -> Json {
    let declaration = &semantic.declarations[index];
    let mut fields = vec![
        ("name", Json::Str(row.name.clone())),
        (
            "lean_name",
            Json::Str(format!("{lean_module}.{}", row.name)),
        ),
        ("kind", Json::Str(row.kind.to_owned())),
        ("id", Json::Str(row.id.label())),
    ];
    if let Some(statement) = row.statement_id {
        fields.push(("statement_id", Json::Str(statement.label())));
    }
    if let Some(kind) = proof_kind(declaration) {
        fields.push(("proof", Json::Str(kind)));
    }
    let references = row
        .references
        .iter()
        .map(|(target, name)| {
            let owner = target.clone().unwrap_or_else(|| module.to_owned());
            let mut reference = vec![("name", Json::Str(name.clone()))];
            if let Some(target) = target {
                reference.push(("module", Json::Str(target.clone())));
            }
            reference.push(("id", Json::Str(ids[&(owner, name.clone())].label())));
            Json::object(reference)
        })
        .collect();
    fields.push(("references", Json::Arr(references)));
    // The policy verification's stage 11 applies to the row (§22.6): a
    // semantic declaration states its axioms exactly.
    let stated = declaration.axioms();
    let policy = if stated.is_empty() { "none" } else { "exact" };
    let mut axioms = vec![
        ("kind", Json::Str(policy.to_owned())),
        (
            "names",
            Json::Arr(stated.iter().cloned().map(Json::Str).collect()),
        ),
    ];
    if crate::ir::semantic::model::elaborated_construct(declaration).is_some() {
        axioms.push(("rule", Json::Str("model".to_owned())));
        axioms.push(("members", Json::Arr(members(semantic, index, lean_module))));
    } else {
        axioms.push(("rule", Json::Str("semantic".to_owned())));
    }
    fields.push(("axioms", Json::object(axioms)));
    Json::object(fields)
}

/// The declaration rows (§21.9) of the semantic modules, by module, each in
/// source order. The one place the facet gets its IDs: when the declaration
/// pass `serve` keeps per module lands (`link::declaration_rows`, read through
/// `Engine::kept_declarations`), this body becomes a call to it, so the facet
/// stops recomputing the IDs of modules whose CL-40 step was resumed.
fn declaration_rows(
    compiler_semantics: Kappa,
    language: &str,
    semantic: &[(&str, &SemanticModule)],
) -> BTreeMap<String, Vec<DeclarationRow>> {
    declaration_ids(compiler_semantics, language, semantic)
}

/// The canonical file bytes of the obligations of a checked project. A
/// project in another language than 1.2 has no declaration IDs and so no
/// rows.
#[must_use]
pub fn obligations_bytes(
    checked: &CheckedProject,
    language: &str,
    compiler_semantics: Kappa,
) -> Vec<u8> {
    let semantic: Vec<(&str, &SemanticModule)> = if language == "1.2" {
        checked
            .modules
            .iter()
            .filter_map(|(name, module)| {
                module
                    .document
                    .semantic
                    .as_ref()
                    .map(|semantic| (name.as_str(), semantic))
            })
            .collect()
    } else {
        Vec::new()
    };
    let rows = declaration_rows(compiler_semantics, language, &semantic);
    let ids: BTreeMap<(String, String), Kappa> = rows
        .iter()
        .flat_map(|(module, rows)| {
            rows.iter()
                .map(move |row| ((module.clone(), row.name.clone()), row.id))
        })
        .collect();
    let modules = semantic
        .iter()
        .map(|(name, semantic)| {
            let lean_module = &checked.modules[*name].document.lean_module;
            let obligations = rows[*name]
                .iter()
                .enumerate()
                .map(|(index, row)| obligation(name, lean_module, semantic, index, row, &ids))
                .collect();
            Json::object(vec![
                ("module", Json::Str((*name).to_owned())),
                ("lean_module", Json::Str(lean_module.clone())),
                ("obligations", Json::Arr(obligations)),
            ])
        })
        .collect();
    Json::object(vec![
        ("spec", Json::Str(OBLIGATIONS_SPEC.to_owned())),
        (
            "compiler",
            Json::object(vec![
                ("version", Json::Str(crate::COMPILER_VERSION.to_owned())),
                ("semantics_id", Json::Str(compiler_semantics.label())),
            ]),
        ),
        ("language", Json::Str(language.to_owned())),
        (
            "lean_toolchain",
            Json::Str(crate::LEAN_TOOLCHAIN.to_owned()),
        ),
        ("semantic_id", Json::Str(checked.semantic_id.label())),
        ("modules", Json::Arr(modules)),
    ])
    .to_file_bytes()
}
