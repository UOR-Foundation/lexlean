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
use super::{Program, Ty};

/// The target identifier of the production registry.
pub const TARGET: &str = "js-std";

/// The language module, as embedded.
pub const LANGUAGE_PATH: &str = "language/js-1.2/JsLanguage.lex.tex";

/// The browser runner, a module of lines only, as embedded.
pub const BROWSER_PATH: &str = "language/js-1.2/JsBrowser.lex.tex";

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
    hasher.frame("module", super::language::embedded_bytes(LANGUAGE_PATH)?);
    hasher.frame("browser", super::language::embedded_bytes(BROWSER_PATH)?);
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

/// The browser runner's text: the lines of its module, as written.
///
/// # Errors
///
/// When the runner's module does not decode.
pub fn browser_text() -> Result<String, String> {
    let mut text = Language::embedded(BROWSER_PATH)?.runtime().join("\n");
    text.push('\n');
    Ok(text)
}

/// The constructors of each type of `LexLeanStd.View`, in the order
/// `stdlib/src/View.lex.tex` declares them, as the field types a program
/// gives them. Program types are nameless, so an app is recognized by these
/// shapes, as a command is by those of `LexLeanStd.Host`.
fn view_types(program: &Program, event: u64, request: u64) -> bool {
    let adt = |index: u64| {
        usize::try_from(index)
            .ok()
            .and_then(|at| program.adts.get(at))
            .map(|adt| adt.constructors.as_slice())
    };
    let string = || Ty::String;
    let bytes = || Ty::Bytes;
    let list = |element: Ty| Ty::List {
        element: Box::new(element),
    };
    let Some([render, ..]) = adt(request) else {
        return false;
    };
    let [Ty::Adt { index: node }] = render.as_slice() else {
        return false;
    };
    let Some([element, _]) = adt(*node) else {
        return false;
    };
    let [_, Ty::List { element: attribute }, _] = element.as_slice() else {
        return false;
    };
    let Ty::Adt { index: attribute } = attribute.as_ref() else {
        return false;
    };
    let node_index = *node;
    let node = Ty::Adt { index: node_index };
    let attribute_ty = Ty::Adt { index: *attribute };
    adt(*attribute) == Some(&[vec![string(), string()], vec![string(), Ty::Nat]][..])
        && adt(node_index)
            == Some(
                &[
                    vec![string(), list(attribute_ty), list(node.clone())],
                    vec![string()],
                ][..],
            )
        && adt(request)
            == Some(
                &[
                    vec![node],
                    vec![string(), string(), bytes()],
                    vec![string()],
                    vec![string()],
                    vec![string(), bytes()],
                    vec![string()],
                    vec![string(), string(), string(), bytes()],
                ][..],
            )
        && adt(event)
            == Some(
                &[
                    vec![],
                    vec![Ty::Nat, string()],
                    vec![string(), bytes()],
                    vec![string(), bytes()],
                    vec![string(), Ty::Nat, bytes()],
                    vec![string(), Ty::Nat, Ty::Nat],
                ][..],
            )
}

/// Whether the function `entry` is a browser app's step: of the type
/// `Option S -> View::Event -> S * List View::Request`, the types of
/// `LexLeanStd.View` having the shapes that module states.
#[must_use]
pub fn browser_app(program: &Program, entry: u64) -> bool {
    let Some(function) = usize::try_from(entry)
        .ok()
        .and_then(|at| program.functions.get(at))
    else {
        return false;
    };
    let [Ty::Option { value: state }, Ty::Adt { index: event }] = function.types.as_slice() else {
        return false;
    };
    let Ty::Pair { left, right } = &function.result else {
        return false;
    };
    let Ty::List { element } = right.as_ref() else {
        return false;
    };
    let Ty::Adt { index: request } = element.as_ref() else {
        return false;
    };
    left == state && view_types(program, *event, *request)
}

/// A `js-std` package's files: npm's manifest (`package.json`, an ES module
/// with no dependencies, private), `src/index.js`, and, for a browser app's
/// root, `src/browser.js`, the runner that serves its step on a page.
///
/// # Errors
///
/// As [`render`], and when the runner's module does not decode.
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
    let mut files = vec![
        ("package.json".to_owned(), npm.into_bytes()),
        ("src/index.js".to_owned(), text.into_bytes()),
    ];
    if browser_app(request.program, request.entry) {
        files.push(("src/browser.js".to_owned(), browser_text()?.into_bytes()));
    }
    Ok(files)
}
