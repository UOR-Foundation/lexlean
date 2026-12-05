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

use crate::artifact::content_id::{FramedHasher, Kappa};

use super::language::{language_target, Language, PackageRequest, Printer};
use super::Program;

/// The target identifier of the production registry.
pub const TARGET: &str = "py-std";

/// The schema tag of a `py-std` package's provenance.
pub const PROVENANCE_SPEC: &str = "lexlean/py-provenance/1";

/// The language module, as embedded.
pub const LANGUAGE_PATH: &str = "language/py-1.2/PyLanguage.lex.tex";

/// The lowest CPython the rendering is stated for (decision 5).
pub const REQUIRES_PYTHON: &str = ">=3.11";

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
    let mut hasher = FramedHasher::new("lexlean-py-renderer-v0");
    hasher.frame("language.rs", include_bytes!("language.rs"));
    hasher.frame("py.rs", include_bytes!("py.rs"));
    hasher.frame(
        LANGUAGE_PATH,
        Language::embedded_source(LANGUAGE_PATH)?.as_bytes(),
    );
    Ok(hasher.finish())
}

/// The runtime every `py-std` module carries, as one text.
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

/// The `py-std` module of `program`, exporting `entry` as `name`.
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
) -> Result<String, String> {
    let core = super::imperative::lower(program)?;
    Printer::new(language()?, &core).module(program, entry, name, program_kappa)
}

/// What a `py-std` package states about its recursion depth.
const STACK: &str = "CPython's recursion limit of the host process (1000 frames by default); the package never changes it, and exhausting it raises RecursionError, the recursion effect's abort";

/// A package's `provenance.json` (`lexlean/py-provenance/1`), written by the
/// canonical writer, which puts its members in key order.
#[derive(serde::Serialize)]
struct Provenance<'a> {
    spec: &'a str,
    name: &'a str,
    version: &'a str,
    target: &'a str,
    module: &'a str,
    program: &'a str,
    compiler_semantics: String,
    runtime: String,
    renderer: String,
    requires_python: &'a str,
    stack: &'a str,
    certified: bool,
    exports: [Export<'a>; 1],
    files: std::collections::BTreeMap<String, String>,
}

/// One export of a package: its name and the core function it calls.
#[derive(serde::Serialize)]
struct Export<'a> {
    name: &'a str,
    function: u64,
}

/// The import name of a package: its name with every character that is not
/// an ASCII letter, digit or underscore replaced by `_`, prefixed by `_`
/// when it would start with a digit.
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

/// The files of a `py-std` package, by package-relative path in path order:
/// the native manifest, the provenance, the module and the typing marker.
/// LexLean's own manifest, `lexlean-package.json`, which states the sources
/// and effects, is written beside them by the production export.
///
/// # Errors
///
/// As [`render`].
pub fn package(request: &PackageRequest<'_>) -> Result<Vec<(String, Vec<u8>)>, String> {
    let module = module_name(request.name);
    // The root was lowered once for every target (`request.lowered`); print
    // from that, never lower again here.
    let text = Printer::of(language()?, request.lowered).module(
        request.program,
        request.entry,
        request.export,
        request.program_kappa,
    )?;
    // The runtime and renderer κ, computed once per process by the shared
    // layer: the same values the target descriptor states.
    let (runtime, renderer) = language_target(TARGET)
        .ok_or_else(|| format!("`{TARGET}` has no row in the language-target table"))?
        .kappas()?;
    let pyproject = format!(
        "[project]\nname = \"{}\"\nversion = \"{}\"\nrequires-python = \"{REQUIRES_PYTHON}\"\ndependencies = []\n",
        request.name, request.version
    );
    let mut files = vec![
        ("pyproject.toml".to_owned(), pyproject.into_bytes()),
        (format!("src/{module}/__init__.py"), text.into_bytes()),
        (format!("src/{module}/py.typed"), Vec::new()),
    ];
    let files_kappa: std::collections::BTreeMap<String, String> = files
        .iter()
        .map(|(path, bytes)| (path.clone(), Kappa::of(bytes).label()))
        .collect();
    let provenance = Provenance {
        spec: PROVENANCE_SPEC,
        name: request.name,
        version: request.version,
        target: TARGET,
        module: &module,
        program: request.program_kappa,
        compiler_semantics: crate::compiler_semantics_id_for(crate::LANGUAGE_1_2).label(),
        runtime: runtime.label(),
        renderer: renderer.label(),
        requires_python: REQUIRES_PYTHON,
        stack: STACK,
        certified: false,
        exports: [Export {
            name: request.export,
            function: request.entry,
        }],
        files: files_kappa,
    };
    let provenance = crate::artifact::canonical_ser::to_file_bytes(&provenance)
        .map_err(|error| format!("provenance is not canonical JSON: {error}"))?;
    files.push(("provenance.json".to_owned(), provenance));
    files.sort_by(|left, right| left.0.cmp(&right.0));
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
            let label =
                crate::artifact::content_id::Kappa::of(&fixture.program.to_file_bytes()).label();
            if crate::calculus::ts::render(&fixture.program, fixture.entry, "run", &label).is_err()
            {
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
