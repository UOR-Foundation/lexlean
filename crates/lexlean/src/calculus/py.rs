//! The `py-std` rendering of a target program (slice; design note
//! `python-target-design.md`, realization table §1b). Uncertified: no
//! certificate relates the module to the program, and `production build`
//! refuses the target.
//!
//! Python is a language module over the imperative core, not a renderer of
//! its own: the program is lowered to the core and printed by the generic
//! printer from `language/py-1.2/PyLanguage.lex.tex`. That module holds every
//! Python string, its runtime included; this file holds none, only the
//! package's file layout and its provenance. Natural, integer and fixed-width
//! numbers are range-checked `int`; a value outside its realization is the
//! `OVERFLOW` sentinel (the `...` singleton), which every fallible site tests
//! with `is` and returns; records are tuples with the tag first; a list is
//! `None` or `(head, tail)`.

use std::collections::BTreeMap;

use crate::artifact::content_id::{FramedHasher, Kappa};

use super::language::{Language, Printer};
use super::Program;

/// The target identifier of the production registry.
pub const TARGET: &str = "py-std";

/// The schema tag of LexLean's manifest of a `py-std` package
/// (`lexlean-package.json`, decision 11).
pub const MANIFEST_SPEC: &str = "lexlean/py-package/1";

/// The schema tag of a `py-std` package's provenance.
pub const PROVENANCE_SPEC: &str = "lexlean/py-provenance/1";

/// The language module, as embedded.
pub const LANGUAGE_PATH: &str = super::language::PY_PATH;

/// The lowest CPython the rendering is stated for (decision 5).
pub const REQUIRES_PYTHON: &str = ">=3.11";

/// The digest of the renderer: the generic printer, this file and the
/// language module.
///
/// # Errors
///
/// When the language module is not embedded.
pub fn renderer_digest() -> Result<Kappa, String> {
    let mut hasher = FramedHasher::new("lexlean-py-renderer-v0");
    hasher.frame("language.rs", include_bytes!("language.rs"));
    hasher.frame("py.rs", include_bytes!("py.rs"));
    hasher.frame(LANGUAGE_PATH, Language::embedded_source(LANGUAGE_PATH)?.as_bytes());
    Ok(hasher.finish())
}

/// The runtime every `py-std` module carries, as one text.
///
/// # Errors
///
/// When the language module does not decode.
pub fn runtime_text() -> Result<String, String> {
    let mut text = Language::embedded_py()?.runtime().join("\n");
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

/// The `py-std` module of `program`, exporting `entry` as `name`.
///
/// # Errors
///
/// A reason when the program cannot be rendered faithfully: the language
/// module has no row for a construct the program uses.
pub fn render(program: &Program, entry: u64, name: &str, program_kappa: &str) -> Result<String, String> {
    let core = super::imperative::lower(program)?;
    Printer::new(Language::embedded_py()?, &core).module(program, entry, name, program_kappa)
}

/// The import name of a package: its name with every character that is not
/// an ASCII letter, digit or underscore replaced by `_`, prefixed by `_`
/// when it would start with a digit.
#[must_use]
pub fn module_name(package: &str) -> String {
    let mut out: String = package
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c.to_ascii_lowercase() } else { '_' })
        .collect();
    if out.is_empty() || out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out
}

/// What a `py-std` package states of itself.
pub struct PackageFacts<'a> {
    pub name: &'a str,
    pub version: &'a str,
    pub program: &'a Program,
    pub entry: u64,
    pub export: &'a str,
    pub program_kappa: Kappa,
    pub sources: &'a [String],
    pub effects: &'a [String],
}

/// The files of a `py-std` package, by package-relative path: the native
/// manifest, the module, the typing marker and the provenance. LexLean's own
/// manifest is written beside them by the caller.
///
/// # Errors
///
/// As [`render`].
pub fn package(facts: &PackageFacts<'_>) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let module = module_name(facts.name);
    let text = render(facts.program, facts.entry, facts.export, &facts.program_kappa.label())?;
    let pyproject = format!(
        "[project]\nname = \"{}\"\nversion = \"{}\"\nrequires-python = \"{REQUIRES_PYTHON}\"\ndependencies = []\n",
        facts.name, facts.version
    );
    let source_path = format!("src/{module}/__init__.py");
    let typed_path = format!("src/{module}/py.typed");
    let mut files = BTreeMap::new();
    files.insert("pyproject.toml".to_owned(), pyproject.into_bytes());
    files.insert(source_path, text.into_bytes());
    files.insert(typed_path, Vec::new());
    let hashes: serde_json::Map<String, serde_json::Value> =
        files.iter().map(|(path, bytes)| (path.clone(), Kappa::of(bytes).label().into())).collect();
    let provenance = serde_json::json!({
        "spec": PROVENANCE_SPEC,
        "name": facts.name,
        "version": facts.version,
        "target": TARGET,
        "module": module,
        "program": facts.program_kappa.label(),
        "compiler_semantics": crate::compiler_semantics_id_for(crate::LANGUAGE_1_2).label(),
        "runtime": runtime_kappa()?.label(),
        "renderer": renderer_digest()?.label(),
        "requires_python": REQUIRES_PYTHON,
        "stack": "CPython's recursion limit of the host process (1000 frames by default); the package never changes it, and exhausting it raises RecursionError, the recursion effect's abort",
        "certified": false,
        "sources": facts.sources,
        "effects": facts.effects,
        "exports": [{"name": facts.export, "function": facts.entry}],
        "files": hashes,
    });
    let provenance = crate::artifact::canonical_json::Json::parse(provenance.to_string().as_bytes())
        .map_err(|error| format!("provenance is not canonical JSON: {error}"))?
        .to_file_bytes();
    files.insert("provenance.json".to_owned(), provenance);
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::render;
    use crate::calculus::fixtures;

    /// Every fixture the TypeScript module renders, the Python module renders
    /// too: the two tables cover the same rows.
    #[test]
    fn py_std_renders_every_renderable_fixture() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let mut rendered = 0;
        let mut refused = Vec::new();
        for (name, fixture) in fixtures(&dir).expect("fixtures") {
            // Each fixture's own κ-label: `ts::render` memoizes whole modules
            // by it, so a constant label would return another fixture's text.
            let label = crate::artifact::content_id::Kappa::of(&fixture.program.to_file_bytes()).label();
            if crate::calculus::ts::render(&fixture.program, fixture.entry, "run", &label).is_err() {
                continue;
            }
            match render(&fixture.program, fixture.entry, "run", &label) {
                Ok(_) => rendered += 1,
                Err(reason) => refused.push(format!("{name}: {reason}")),
            }
        }
        eprintln!("py-std: {rendered} rendered, {} refused", refused.len());
        assert!(refused.is_empty(), "{}", refused.join("\n"));
        assert!(rendered > 100, "too few fixtures rendered: {rendered}");
    }
}
