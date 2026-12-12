//! The `js-std` rendering of a target program. Uncertified: no certificate
//! relates the module to the program, and `production build` refuses the
//! target.
//!
//! JavaScript is a language module over the imperative core, not a renderer
//! of its own: the program is lowered to the core and printed by the generic
//! printer from `language/js-1.2/JsLanguage.lex.tex`. That module holds every
//! piece of the language's text, its runtime included; this file holds none,
//! only the package's file layout. The representation is `ts-std`'s with its
//! type syntax erased, so a browser, Node.js, Deno or Bun loads the module
//! with no build step: naturals and integers are range-checked `bigint`,
//! fixed widths up to 32 bits are `number`, and overflow is the `OVERFLOW`
//! symbol every fallible site tests and returns.

use crate::artifact::content_id::{FramedHasher, Kappa};

use super::language::{Language, PackageRequest, Printer};
use super::Program;

/// The target identifier of the production registry.
pub const TARGET: &str = "js-std";

/// The language module, as embedded.
pub const LANGUAGE_PATH: &str = "language/js-1.2/JsLanguage.lex.tex";

fn language() -> Result<&'static Language, String> {
    Language::embedded(LANGUAGE_PATH)
}

/// The runtime every `js-std` module carries, as one text.
///
/// # Errors
///
/// When the language module does not decode.
pub fn runtime_text() -> Result<String, String> {
    let mut text = language()?.runtime().join("\n");
    text.push('\n');
    Ok(text)
}

/// The runtime's κ-label and the renderer digest: the generic printer, the
/// lowering to the core, this file and the language module, so an edit to
/// any of them moves it and an edit elsewhere does not.
///
/// # Errors
///
/// When the language module is not embedded or does not decode.
pub fn descriptor_kappas() -> Result<(Kappa, Kappa), String> {
    let mut hasher = FramedHasher::new("lexlean-js-renderer-v0");
    hasher.frame("language.rs", include_bytes!("language.rs"));
    hasher.frame("imperative.rs", include_bytes!("imperative.rs"));
    hasher.frame("js.rs", include_bytes!("js.rs"));
    hasher.frame(
        "module",
        super::language::embedded_bytes(LANGUAGE_PATH)?,
    );
    Ok((Kappa::of(runtime_text()?.as_bytes()), hasher.finish()))
}

/// The `js-std` module of `program`, exporting `entry` as `name`.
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

/// A `js-std` package's files: npm's manifest (`package.json`, an ES module
/// with no dependencies, private) and `src/index.js`.
///
/// # Errors
///
/// As [`render`].
pub fn package(request: &PackageRequest<'_>) -> Result<Vec<(String, Vec<u8>)>, String> {
    let text = render(
        request.program,
        request.entry,
        request.export,
        request.program_kappa,
    )?;
    let npm = format!(
        "{{\"exports\":\"./src/index.js\",\"name\":\"{}\",\"private\":true,\"type\":\"module\",\"version\":\"{}\"}}\n",
        request.name, request.version
    );
    Ok(vec![
        ("package.json".to_owned(), npm.into_bytes()),
        ("src/index.js".to_owned(), text.into_bytes()),
    ])
}
