//! The `kt-std` rendering of a target program (design note
//! `kotlin-target-design.md`). Uncertified: no certificate relates the file
//! to the program, and `production build` refuses the target.
//!
//! Kotlin is a language module over the imperative core, not a renderer of
//! its own: the program is lowered to the core and printed by the generic
//! printer from `language/kt-1.2/KtLanguage.lex.tex`. That module holds every
//! piece of the language's text, its runtime included; this file holds none,
//! only the package's file layout and its provenance. A natural is a 64-bit
//! unsigned number and an integer a 64-bit signed one, each fixed width its
//! own type; a fallible result is nullable, the absent value being overflow,
//! which every fallible site tests and returns; an option, a result and a
//! list are closed class families with a tag, and a record is a tag with
//! its fields.

use crate::artifact::content_id::{FramedHasher, Kappa};

use super::language::{Language, PackageRequest, Printer};
use super::{Program, Ty, Value};

/// The target identifier of the production registry.
pub const TARGET: &str = "kt-std";

/// The schema tag of a `kt-std` package's provenance.
pub const PROVENANCE_SPEC: &str = "lexlean/kt-provenance/1";

/// The language module, as embedded.
pub const LANGUAGE_PATH: &str = "language/kt-1.2/KtLanguage.lex.tex";

/// The lowest language version the rendering is stated for.
pub const LANGUAGE_VERSION: &str = "1.9";

/// The source set the file is laid out in: the one every platform of a
/// multiplatform module compiles.
pub const SOURCE_SET: &str = "src/commonMain/kotlin";

fn language() -> Result<&'static Language, String> {
    Language::embedded(LANGUAGE_PATH)
}

/// The digest of the renderer: the generic printer, this file and the
/// language module.
///
/// # Errors
///
/// When the language module is not embedded.
pub fn renderer_digest() -> Result<Kappa, String> {
    let mut hasher = FramedHasher::new("lexlean-kt-renderer-v0");
    hasher.frame("language.rs", include_bytes!("language.rs"));
    hasher.frame("kt.rs", include_bytes!("kt.rs"));
    hasher.frame(
        LANGUAGE_PATH,
        Language::embedded_source(LANGUAGE_PATH)?.as_bytes(),
    );
    Ok(hasher.finish())
}

/// The runtime every `kt-std` file carries, as one text.
///
/// # Errors
///
/// When the language module does not decode.
pub fn runtime_text() -> Result<String, String> {
    let mut text = language()?.runtime().join("\n");
    text.push('\n');
    Ok(text)
}

/// The κ-label of the runtime text.
///
/// # Errors
///
/// When the language module does not decode.
pub fn runtime_kappa() -> Result<Kappa, String> {
    Ok(Kappa::of(runtime_text()?.as_bytes()))
}

/// The runtime and renderer the target descriptor states.
///
/// # Errors
///
/// When the language module does not decode.
pub fn descriptor_kappas() -> Result<(Kappa, Kappa), String> {
    Ok((runtime_kappa()?, renderer_digest()?))
}

/// The `kt-std` file of `program`, exporting `entry` as `name`, in the
/// package `package`.
///
/// # Errors
///
/// A reason when the program cannot be rendered faithfully: the language
/// module has no row for a construct the program uses.
pub fn render(
    program: &Program,
    entry: u64,
    name: &str,
    program_kappa: &str,
    package: &str,
) -> Result<String, String> {
    let core = super::imperative::lower(program)?;
    Printer::new(language()?, &core)
        .with_package(package)
        .module(program, entry, name, program_kappa)
}

/// A value of `program` as the language writes it, for a harness that calls
/// an export.
///
/// # Errors
///
/// When the language has no literal of the value at the type.
pub fn literal(program: &Program, value: &Value, ty: &Ty) -> Result<String, String> {
    let core = super::imperative::lower(program)?;
    Printer::new(language()?, &core).literal_text(value, ty)
}

/// The package a file joins, which is also its file name: the package's name with every character that is not an
/// ASCII letter, digit or underscore replaced by `_`, prefixed by `_` when
/// it would start with a digit.
#[must_use]
pub fn module_name(package: &str) -> String {
    let mut out: String = package
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    if out.is_empty() || out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out
}

/// The files of a `kt-std` package, by package-relative path in path order:
/// the provenance and the source file. LexLean's own manifest,
/// `lexlean-package.json`, which states the sources and effects, is written
/// beside them by the production export.
///
/// # Errors
///
/// As [`render`].
pub fn package(request: &PackageRequest<'_>) -> Result<Vec<(String, Vec<u8>)>, String> {
    let module = module_name(request.name);
    let text = render(
        request.program,
        request.entry,
        request.export,
        request.program_kappa,
        &module,
    )?;
    let mut files = vec![(format!("{SOURCE_SET}/{module}.kt"), text.into_bytes())];
    let hashes: serde_json::Map<String, serde_json::Value> = files
        .iter()
        .map(|(path, bytes)| (path.clone(), Kappa::of(bytes).label().into()))
        .collect();
    let provenance = serde_json::json!({
        "spec": PROVENANCE_SPEC,
        "name": request.name,
        "version": request.version,
        "target": TARGET,
        "module": module,
        "program": request.program_kappa,
        "compiler_semantics": crate::compiler_semantics_id_for(crate::LANGUAGE_1_2).label(),
        "runtime": runtime_kappa()?.label(),
        "renderer": renderer_digest()?.label(),
        "language_version": LANGUAGE_VERSION,
        "overflow": "a fallible export returns an absent value if and only if a result leaves its 64 bits",
        "stack": "the stack of the calling thread, which is never changed here; exhausting it stops the call with the platform's stack overflow error, the recursion effect's abort",
        "certified": false,
        "exports": [{"name": request.export, "function": request.entry}],
        "files": hashes,
    });
    let provenance =
        crate::artifact::canonical_json::Json::parse(provenance.to_string().as_bytes())
            .map_err(|error| format!("provenance is not canonical JSON: {error}"))?
            .to_file_bytes();
    files.push(("provenance.json".to_owned(), provenance));
    files.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::{module_name, package, render};
    use crate::calculus::fixtures;
    use crate::calculus::language::PackageRequest;
    use crate::calculus::{Expr, Function, Program, Ty, Value};

    /// Every fixture the TypeScript module renders, the Kotlin module
    /// renders too: the two tables cover the same rows.
    #[test]
    fn kt_std_renders_every_renderable_fixture() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let mut rendered = 0;
        let mut refused = Vec::new();
        for (name, fixture) in fixtures(&dir).expect("fixtures") {
            let label =
                crate::artifact::content_id::Kappa::of(&fixture.program.to_file_bytes()).label();
            if crate::calculus::ts::render(&fixture.program, fixture.entry, "run", &label).is_err()
            {
                continue;
            }
            match render(&fixture.program, fixture.entry, "run", &label, "fixture") {
                Ok(_) => rendered += 1,
                Err(reason) => refused.push(format!("{name}: {reason}")),
            }
        }
        eprintln!("kt-std: {rendered} rendered, {} refused", refused.len());
        assert!(refused.is_empty(), "{}", refused.join("\n"));
        assert!(rendered > 100, "too few fixtures rendered: {rendered}");
    }

    /// A package is its source file and its provenance, the same bytes on
    /// every run, and the provenance names the file's κ-label.
    #[test]
    fn a_package_is_two_files_with_the_same_bytes_every_run() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let (_, fixture) = fixtures(&dir)
            .expect("fixtures")
            .into_iter()
            .find(|(_, fixture)| render(&fixture.program, fixture.entry, "run", "k", "p").is_ok())
            .expect("a renderable fixture");
        let request = PackageRequest {
            program: &fixture.program,
            program_kappa: "k",
            entry: fixture.entry,
            export: "run",
            name: "Shape-Area",
            version: "0.1.0",
        };
        let first = package(&request).expect("a package");
        let second = package(&request).expect("a package");
        assert_eq!(first, second);
        let paths: Vec<&str> = first.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(
            paths,
            ["provenance.json", "src/commonMain/kotlin/shape_area.kt"]
        );
        let provenance: serde_json::Value = serde_json::from_slice(&first[0].1).expect("JSON");
        assert_eq!(provenance["certified"], false);
        assert_eq!(
            provenance["files"]["src/commonMain/kotlin/shape_area.kt"],
            crate::artifact::content_id::Kappa::of(&first[1].1).label()
        );
        assert_eq!(module_name("9 lives"), "_9_lives");
    }

    /// The file joins the package it is given, and a `$` in a string literal
    /// is spelled so that it is no template.
    #[test]
    fn the_file_names_its_package_and_spells_a_dollar() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let (_, fixture) = fixtures(&dir)
            .expect("fixtures")
            .into_iter()
            .next()
            .expect("a fixture");
        let program = Program {
            spec: fixture.program.spec.clone(),
            adts: Vec::new(),
            functions: vec![Function {
                types: Vec::new(),
                result: Ty::String,
                parameters: Vec::new(),
                body: Expr::Value {
                    ty: Ty::String,
                    value: Value::String {
                        value: "a\u{24}b".to_owned(),
                    },
                },
            }],
        };
        let text = render(&program, 0, "run", "k", "shape_area").expect("renders");
        assert!(text.lines().any(|line| line == "package shape_area"), "{text}");
        assert!(text.contains("a\\\u{24}b"), "{text}");
    }
}
