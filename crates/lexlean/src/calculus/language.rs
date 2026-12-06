//! Language modules and the one generic printer (Phase 1 step 3; design note
//! `imperative-core-design.md` §4a).
//!
//! A language is a language-1.2 semantic module under `language/` that
//! states rows: a key, `(construct, family)` or `(primitive, family)`, and a
//! list of template lines. The printer walks a core program, gives each
//! construct its holes (language-neutral: names, atoms, types, sub-blocks),
//! and instantiates the construct's row. No string of any language is held
//! here: every one is the module's data, under the compiler-semantics ID.
//!
//! Template lines: `{hole}` is a text hole, `{hole|sep}` a list hole joined by
//! `sep`, a line that is only `{>hole}` (`{>>hole}`) splices a block one (two)
//! levels deeper, a line that is only `{=hole}` splices it at the same level,
//! and `{{`, `}}` are literal braces.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
use std::sync::{Arc, Mutex, OnceLock};

use crate::artifact::canonical_json::Json;
use crate::artifact::content_id::{FramedHasher, Kappa};
use crate::surface::module;

use super::imperative::{Arm, ArmShape, Atom, CoreProgram, Function, Rhs, Stmt};
use super::{IntKind, OrderingValue, Prim, Program, Shape, Ty, Value};

/// The embedded path of the TypeScript language module.
pub const TS_PATH: &str = "language/ts-1.2/TsLanguage.lex.tex";
/// The embedded path of the C language module.
pub const C_PATH: &str = "language/c-1.2/CLanguage.lex.tex";

/// The bytes of an embedded file.
///
/// # Errors
///
/// When `path` is not embedded.
pub fn embedded_bytes(path: &str) -> Result<&'static [u8], String> {
    crate::embedded::FILES
        .iter()
        .find(|(found, _)| *found == path)
        .map(|(_, bytes)| *bytes)
        .map_or_else(|| fail(format!("`{path}` is not embedded")), Ok)
}

/// What a package of a language target is rendered from: the lowered
/// program, its κ-label, the function exported, and the package's name and
/// version.
pub struct PackageRequest<'a> {
    pub program: &'a Program,
    /// `Kappa::of(program.to_file_bytes())`, as a label.
    pub program_kappa: &'a str,
    /// `program` lowered to the core, once per root: every language target
    /// of the root prints from this one lowering.
    pub lowered: &'a Lowered,
    pub entry: u64,
    pub export: &'a str,
    pub name: &'a str,
    pub version: &'a str,
}

/// A production target realized by a language module (not by the Rust
/// backend): its registry ID, the κ-labels its descriptor states, and how
/// its package's files are rendered. One row per language: Python and C
/// each add their own row here, and nothing else in `targets()` or `plan()`
/// names a language. Every such target is uncertified: `production build`
/// refuses it (`LLC0203`) until its certificate B exists.
/// A package's files: paths relative to the package directory, with their bytes.
pub type PackageFiles = Vec<(String, Vec<u8>)>;

pub struct LanguageTarget {
    pub id: &'static str,
    /// The `spec` of the language's `lexlean-package.json` (Rust keeps
    /// `lexlean/rust-package/2`).
    pub manifest_spec: &'static str,
    /// The embedded path of the language module the target prints from.
    pub module: &'static str,
    /// The runtime's κ-label and the κ-label of the target's own sources.
    /// The descriptor records the first as it is and the second inside the
    /// renderer digest [`LanguageTarget::kappas`] gives.
    pub descriptor_kappas: fn() -> Result<(Kappa, Kappa), String>,
    /// The package's files, by path relative to the package directory
    /// (LexLean's manifest, `lexlean-package.json`, is added by the caller).
    pub package: fn(&PackageRequest<'_>) -> Result<PackageFiles, String>,
}

/// The language targets, in registry order.
pub const LANGUAGE_TARGETS: &[LanguageTarget] = &[
    LanguageTarget {
        id: "ts-std",
        manifest_spec: "lexlean/ts-package/1",
        module: TS_PATH,
        descriptor_kappas: super::ts::descriptor_kappas,
        package: super::ts::package,
    },
    LanguageTarget {
        id: "c-core",
        manifest_spec: "lexlean/c-package/1",
        module: C_PATH,
        descriptor_kappas: super::c::descriptor_kappas,
        package: super::c::package,
    },
    LanguageTarget {
        id: "c-std",
        manifest_spec: "lexlean/c-package/1",
        module: super::c::STD_PATH,
        descriptor_kappas: super::c::descriptor_kappas_std,
        package: super::c::package_std,
    },
];

impl LanguageTarget {
    /// The runtime's and the renderer's κ-labels, as the descriptor records
    /// them, computed once per process: both are functions of embedded
    /// sources alone, so no package or descriptor request hashes them again.
    ///
    /// The renderer digest is the same recipe for every language and covers
    /// everything that decides a module's text: the generic printer, the
    /// lowering to the core, the target's own sources and its language
    /// module. An edit to any of them moves it; an edit elsewhere does not.
    ///
    /// # Errors
    ///
    /// As the target's `descriptor_kappas`, and when its language module is
    /// not embedded. A failure is kept like a success: it is a function of
    /// the same embedded data, which cannot change in the process, so a
    /// language module that does not decode is not decoded again on every
    /// request.
    pub fn kappas(&self) -> Result<(Kappa, Kappa), String> {
        type Kept = Result<(Kappa, Kappa), String>;
        static KEPT: OnceLock<Mutex<HashMap<&'static str, Kept>>> = OnceLock::new();
        let kept = KEPT.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(hit) = kept.lock().ok().and_then(|held| held.get(self.id).cloned()) {
            return hit;
        }
        let fresh = self.digests();
        if let Ok(mut held) = kept.lock() {
            held.insert(self.id, fresh.clone());
        }
        fresh
    }

    /// The digests [`LanguageTarget::kappas`] keeps.
    fn digests(&self) -> Result<(Kappa, Kappa), String> {
        let (runtime, own) = (self.descriptor_kappas)()?;
        let mut hasher = FramedHasher::new("lexlean-language-renderer-v1");
        hasher.frame("language.rs", include_bytes!("language.rs"));
        hasher.frame("imperative.rs", include_bytes!("imperative.rs"));
        hasher.frame_kappa("target", own);
        hasher.frame_kappa("module", Kappa::of(embedded_bytes(self.module)?));
        Ok((runtime, hasher.finish()))
    }
}

/// The language target `id` names, if it is one.
#[must_use]
pub fn language_target(id: &str) -> Option<&'static LanguageTarget> {
    LANGUAGE_TARGETS.iter().find(|target| target.id == id)
}

/// A decoded language module.
#[derive(Debug)]
pub struct Language {
    rows: BTreeMap<String, Vec<String>>,
    runtime: Vec<String>,
    /// The runtime as a module carries it, printed once when the module is decoded.
    runtime_text: String,
    /// The κ-label of the module's source: the language κ of every cache key.
    kappa: Kappa,
}

/// Where a projected file's text came from: the byte range `start..end`
/// printed from core function `function` in language `language` (design note
/// §6a, `printed_from`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PrintedFrom {
    pub function: Kappa,
    pub language: Kappa,
    pub start: usize,
    pub end: usize,
}

/// A printed piece of a module, as its text: spliced into every module that
/// holds it, never printed twice.
type Fragment = Arc<str>;

/// The text of printed lines: each at its depth, two spaces a level, and an
/// empty line bare.
fn push_lines(lines: &[(usize, String)], out: &mut String) {
    for (depth, line) in lines {
        if !line.is_empty() {
            for _ in 0..*depth {
                out.push_str("  ");
            }
        }
        out.push_str(line);
        out.push('\n');
    }
}

/// The lines that declare a record, and the lines of its functions (P10h).
type AdtLines = (Vec<(usize, String)>, Vec<(usize, String)>);

/// A function's printed result type, its printed parameters, and the lines a
/// looped body starts with.
type Signature = (String, Vec<String>, Vec<(usize, String)>);

/// The printed text of core functions, by the κ of their derivation: kept
/// for the life of the process, so a kept `serve` prints a function once.
fn printed() -> &'static Mutex<HashMap<Kappa, Fragment>> {
    static PRINTED: OnceLock<Mutex<HashMap<Kappa, Fragment>>> = OnceLock::new();
    PRINTED.get_or_init(|| Mutex::new(HashMap::new()))
}

static HITS: AtomicU64 = AtomicU64::new(0);
static MISSES: AtomicU64 = AtomicU64::new(0);

/// The cache's hits and misses since the process started.
#[must_use]
pub fn cache_counts() -> (u64, u64) {
    (
        HITS.load(AtomicOrdering::Relaxed),
        MISSES.load(AtomicOrdering::Relaxed),
    )
}

/// The derivation key of a printed function: the language, the function's
/// program context (records and function-type heap bits), its place (its
/// printed name), and the core function itself, framed so no
/// field can run into another. Nothing else a printed function reads.
fn function_key(language: Kappa, context: Kappa, index: usize, function: &Function) -> Kappa {
    let mut hasher = FramedHasher::new("lexlean-core-print-v1");
    hasher.frame_kappa("language", language);
    hasher.frame_kappa("context", context);
    hasher.frame("index", index.to_string().as_bytes());
    hasher.frame(
        "function",
        serde_json::to_string(function)
            .unwrap_or_default()
            .as_bytes(),
    );
    hasher.finish()
}

/// The program-level facts a printed function may read beyond its own JSON:
/// the records and the function types' heap bits. They are in every
/// function's key, so a fragment printed under other facts is never served.
fn print_context(program: &CoreProgram) -> Kappa {
    let mut hasher = FramedHasher::new("lexlean-core-print-context-v1");
    hasher.frame(
        "records",
        serde_json::to_string(&program.records)
            .unwrap_or_default()
            .as_bytes(),
    );
    hasher.frame(
        "fn_heap",
        serde_json::to_string(&program.fn_heap)
            .unwrap_or_default()
            .as_bytes(),
    );
    hasher.finish()
}

/// A program lowered to the core once, with what every print of it shares:
/// the print context and, per language, the derivation key of each function.
/// The keys are the ones [`function_key`] gives, computed once, so a repeat
/// print of an unchanged program serializes nothing.
#[derive(Debug)]
pub struct Lowered {
    pub core: CoreProgram,
    context: OnceLock<Kappa>,
    keys: Mutex<HashMap<Kappa, Arc<Vec<Kappa>>>>,
    /// The declarations a module of this program opens with, per language.
    declared: Mutex<HashMap<Kappa, Fragment>>,
}

impl Lowered {
    /// `program` lowered to the imperative core.
    ///
    /// # Errors
    ///
    /// As [`super::imperative::lower`].
    pub fn of(program: &Program) -> Result<Self, String> {
        Ok(Self {
            core: super::imperative::lower(program)?,
            context: OnceLock::new(),
            keys: Mutex::new(HashMap::new()),
            declared: Mutex::new(HashMap::new()),
        })
    }

    /// The declarations already printed for `language`, if any.
    fn declared(&self, language: Kappa) -> Option<Fragment> {
        self.declared
            .lock()
            .ok()
            .and_then(|held| held.get(&language).cloned())
    }

    fn keep_declared(&self, language: Kappa, text: &Fragment) {
        if let Ok(mut held) = self.declared.lock() {
            held.insert(language, Arc::clone(text));
        }
    }

    fn context(&self) -> Kappa {
        *self.context.get_or_init(|| print_context(&self.core))
    }

    /// The derivation key of every function under `language`, in function order.
    fn keys(&self, language: Kappa) -> Arc<Vec<Kappa>> {
        if let Some(hit) = self
            .keys
            .lock()
            .ok()
            .and_then(|held| held.get(&language).cloned())
        {
            return hit;
        }
        let context = self.context();
        let fresh = Arc::new(
            self.core
                .functions
                .iter()
                .enumerate()
                .map(|(index, function)| function_key(language, context, index, function))
                .collect::<Vec<_>>(),
        );
        if let Ok(mut held) = self.keys.lock() {
            held.insert(language, Arc::clone(&fresh));
        }
        fresh
    }
}

/// How many lowered programs a process keeps: a kept `serve` projects the
/// roots of one project, and a large program's core is megabytes. Past this
/// the one used longest ago is dropped, so an edit's old lowering leaves as
/// new ones arrive and a project with more roots still keeps the latest.
const LOWERED_KEPT: usize = 8;

/// `program` lowered once per process, by the κ-label of its canonical file
/// bytes. `program_kappa` must be `Kappa::of(&program.to_file_bytes())`: the
/// key is the program's content and nothing a caller chooses, so a hit is
/// what a fresh lowering gives. A failed lowering is not kept.
///
/// # Errors
///
/// As [`Lowered::of`].
pub fn lowered(program_kappa: Kappa, program: &Program) -> Result<Arc<Lowered>, String> {
    // In order of last use, the latest last.
    type Kept = Vec<(Kappa, Arc<Lowered>)>;
    static KEPT: OnceLock<Mutex<Kept>> = OnceLock::new();
    let kept = KEPT.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut held) = kept.lock() {
        if let Some(at) = held.iter().position(|(kappa, _)| *kappa == program_kappa) {
            let hit = held.remove(at);
            let lowered = Arc::clone(&hit.1);
            held.push(hit);
            return Ok(lowered);
        }
    }
    let fresh = Arc::new(Lowered::of(program)?);
    if let Ok(mut held) = kept.lock() {
        if held.len() >= LOWERED_KEPT {
            held.remove(0);
        }
        held.push((program_kappa, Arc::clone(&fresh)));
    }
    Ok(fresh)
}

fn fail<T>(reason: impl Into<String>) -> Result<T, String> {
    Err(format!("language module: {}", reason.into()))
}

fn members<'a>(json: &'a Json, what: &str) -> Result<&'a BTreeMap<String, Json>, String> {
    match json {
        Json::Obj(members) => Ok(members),
        _ => fail(format!("{what} is not an object")),
    }
}

fn member<'a>(map: &'a BTreeMap<String, Json>, name: &str, what: &str) -> Result<&'a Json, String> {
    map.get(name)
        .map_or_else(|| fail(format!("{what} has no `{name}`")), Ok)
}

fn text<'a>(json: &'a Json, what: &str) -> Result<&'a str, String> {
    match json {
        Json::Str(text) => Ok(text),
        _ => fail(format!("{what} is not a string")),
    }
}

fn array<'a>(json: &'a Json, what: &str) -> Result<&'a [Json], String> {
    match json {
        Json::Arr(items) => Ok(items),
        _ => fail(format!("{what} is not an array")),
    }
}

fn kind<'a>(map: &'a BTreeMap<String, Json>, what: &str) -> Result<&'a str, String> {
    text(member(map, "kind", what)?, what)
}

fn string_term(term: &Json, what: &str) -> Result<String, String> {
    let map = members(term, what)?;
    if kind(map, what)? != "string" {
        return fail(format!("{what} is not a string literal"));
    }
    Ok(text(member(map, "value", what)?, what)?.to_owned())
}

fn list_term<T>(
    term: &Json,
    what: &str,
    mut element: impl FnMut(&Json) -> Result<T, String>,
) -> Result<Vec<T>, String> {
    let mut out = Vec::new();
    let mut rest = term;
    loop {
        let map = members(rest, what)?;
        match kind(map, what)? {
            "nil" => return Ok(out),
            "cons" => {
                out.push(element(member(map, "head", what)?)?);
                rest = member(map, "tail", what)?;
            }
            _ => return fail(format!("{what} is not a list of `cons` and `nil`")),
        }
    }
}

/// A `Row` record: its key and lines.
fn row_term(term: &Json) -> Result<(String, Vec<String>), String> {
    let what = "a row";
    let map = members(term, what)?;
    if kind(map, what)? != "record" {
        return fail("a row is not a record");
    }
    let mut key = None;
    let mut lines = None;
    for field in array(member(map, "fields", what)?, what)? {
        let field = members(field, what)?;
        let value = member(field, "value", what)?;
        match text(member(field, "field", what)?, what)? {
            "key" => key = Some(string_term(value, "a row key")?),
            "lines" => {
                lines = Some(list_term(value, "row lines", |line| {
                    string_term(line, "a row line")
                })?)
            }
            other => return fail(format!("a row states `{other}`")),
        }
    }
    match (key, lines) {
        (Some(key), Some(lines)) => Ok((key, lines)),
        _ => fail("a row lacks its key or its lines"),
    }
}

impl Language {
    /// Decodes a language module from its source: definitions `rows<n>`
    /// (lists of rows) and `runtime<n>` (lists of lines), each family read
    /// in ascending `n`.
    ///
    /// # Errors
    ///
    /// A reason when the module is not of this shape, or a key is stated
    /// twice.
    pub fn decode(source: &str) -> Result<Self, String> {
        let Some(found) = module::locate(source) else {
            return fail("holds no module");
        };
        let data = match found.data {
            Some((start, end)) => source[start..end].to_owned(),
            None => {
                let spec = (found.kind.spec)().map_or_else(|| fail("has no schema"), Ok)?;
                found
                    .kind
                    .data_text(&source[found.body.0..found.body.1], spec)
                    .map_err(|error| format!("language module: {}", error.message))?
            }
        };
        let json =
            Json::parse(data.as_bytes()).map_err(|error| format!("language module: {error}"))?;
        let root = members(&json, "the module")?;
        let mut rows_parts: BTreeMap<u64, Vec<(String, Vec<String>)>> = BTreeMap::new();
        let mut runtime_parts: BTreeMap<u64, Vec<String>> = BTreeMap::new();
        for declaration in array(member(root, "declarations", "the module")?, "declarations")? {
            let declaration = members(declaration, "a declaration")?;
            let name = text(member(declaration, "name", "a declaration")?, "a name")?;
            if name == "Row" {
                continue;
            }
            let body = member(declaration, "body", name)?;
            if let Some(index) = name
                .strip_prefix("rows")
                .and_then(|n| n.parse::<u64>().ok())
            {
                rows_parts.insert(index, list_term(body, name, row_term)?);
            } else if let Some(index) = name
                .strip_prefix("runtime")
                .and_then(|n| n.parse::<u64>().ok())
            {
                runtime_parts.insert(
                    index,
                    list_term(body, name, |line| string_term(line, "a runtime line"))?,
                );
            } else {
                return fail(format!(
                    "declares `{name}`, which the printer does not read"
                ));
            }
        }
        let mut rows = BTreeMap::new();
        for (key, lines) in rows_parts.into_values().flatten() {
            if rows.insert(key.clone(), lines).is_some() {
                return fail(format!("states the row `{key}` twice"));
            }
        }
        let runtime: Vec<String> = runtime_parts.into_values().flatten().collect();
        // The runtime as every module of the language carries it: its lines,
        // then one empty line.
        let mut runtime_text = String::new();
        for line in &runtime {
            runtime_text.push_str(line);
            runtime_text.push('\n');
        }
        runtime_text.push('\n');
        Ok(Self {
            rows,
            runtime,
            runtime_text,
            kappa: Kappa::of(source.as_bytes()),
        })
    }

    /// The embedded language module at `path` (under `language/`), decoded
    /// once.
    ///
    /// # Errors
    ///
    /// As [`Language::decode`], or when the module is not embedded.
    pub fn embedded_ts() -> Result<&'static Self, String> {
        Self::embedded(TS_PATH)
    }

    /// The embedded C language module (`c-core`), decoded once.
    ///
    /// # Errors
    ///
    /// As [`Language::embedded`].
    pub fn embedded_c() -> Result<&'static Self, String> {
        Self::embedded(C_PATH)
    }

    /// The embedded language module at `path`, decoded once per process.
    ///
    /// # Errors
    ///
    /// As [`Language::decode`], or when nothing is embedded at `path`.
    pub fn embedded(path: &str) -> Result<&'static Self, String> {
        static DECODED: OnceLock<Mutex<HashMap<String, &'static Result<Language, String>>>> =
            OnceLock::new();
        let table = DECODED.get_or_init(|| Mutex::new(HashMap::new()));
        let mut held = table
            .lock()
            .map_err(|_| "language module: the decoded table is poisoned".to_owned())?;
        let entry = *held.entry(path.to_owned()).or_insert_with(|| {
            let decoded = Self::embedded_source(path).and_then(Language::decode);
            Box::leak(Box::new(decoded))
        });
        entry.as_ref().map_err(Clone::clone)
    }

    /// The embedded source text at `path`.
    ///
    /// # Errors
    ///
    /// When nothing is embedded at `path`, or it is not UTF-8.
    pub fn embedded_source(path: &str) -> Result<&'static str, String> {
        let (_, bytes) = crate::embedded::FILES
            .iter()
            .find(|(found, _)| *found == path)
            .map_or_else(|| fail(format!("`{path}` is not embedded")), Ok)?;
        std::str::from_utf8(bytes).map_err(|_| format!("language module: `{path}` is not UTF-8"))
    }

    /// The runtime's lines, as the module states them.
    #[must_use]
    pub fn runtime(&self) -> &[String] {
        &self.runtime
    }

    /// The κ-label of the module's source.
    #[must_use]
    pub fn kappa(&self) -> Kappa {
        self.kappa
    }

    fn has(&self, key: &str) -> bool {
        self.rows.contains_key(key)
    }

    /// Whether the language declares types before use (any `decl/` row).
    fn declares(&self) -> bool {
        self.rows.keys().any(|key| key.starts_with("decl/"))
    }

    fn row(&self, key: &str) -> Result<&[String], String> {
        self.rows
            .get(key)
            .map(Vec::as_slice)
            .map_or_else(|| fail(format!("has no row `{key}`")), Ok)
    }

    fn row_or(&self, keys: &[&str]) -> Result<&[String], String> {
        for key in keys {
            if let Some(lines) = self.rows.get(*key) {
                return Ok(lines);
            }
        }
        fail(format!("has none of the rows {keys:?}"))
    }

    /// Instantiates a one-line row as text.
    fn inline(&self, key: &str, holes: &Holes) -> Result<String, String> {
        self.inline_lines(self.row(key)?, holes)
    }

    fn inline_lines(&self, lines: &[String], holes: &Holes) -> Result<String, String> {
        let rendered = render(lines, holes)?;
        if rendered.len() != 1 || rendered[0].0 != 0 {
            return fail("an inline row renders more than one line");
        }
        Ok(rendered
            .into_iter()
            .next()
            .map(|(_, line)| line)
            .unwrap_or_default())
    }
}

/// The holes a construct gives its row.
#[derive(Default)]
struct Holes {
    text: BTreeMap<&'static str, String>,
    lists: BTreeMap<&'static str, Vec<String>>,
    blocks: BTreeMap<&'static str, Vec<(usize, String)>>,
}

impl Holes {
    fn t(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.text.insert(name, value.into());
        self
    }
    fn l(mut self, name: &'static str, values: Vec<String>) -> Self {
        self.lists.insert(name, values);
        self
    }
    fn b(mut self, name: &'static str, lines: Vec<(usize, String)>) -> Self {
        self.blocks.insert(name, lines);
        self
    }
}

/// Renders a row's lines, each with its depth relative to the row.
fn render(lines: &[String], holes: &Holes) -> Result<Vec<(usize, String)>, String> {
    let mut out = Vec::new();
    for line in lines {
        let splice = |prefix: &str| {
            line.strip_prefix(prefix)
                .and_then(|rest| rest.strip_suffix('}'))
                .filter(|name| !name.contains(['{', '}', '|']))
        };
        if let Some(name) = splice("{>>") {
            let block = holes
                .blocks
                .get(name)
                .map_or_else(|| fail(format!("no block hole `{name}`")), Ok)?;
            out.extend(block.iter().map(|(depth, text)| (depth + 2, text.clone())));
        } else if let Some(name) = splice("{>") {
            let block = holes
                .blocks
                .get(name)
                .map_or_else(|| fail(format!("no block hole `{name}`")), Ok)?;
            out.extend(block.iter().map(|(depth, text)| (depth + 1, text.clone())));
        } else if let Some(name) = splice("{=") {
            let block = holes
                .blocks
                .get(name)
                .map_or_else(|| fail(format!("no block hole `{name}`")), Ok)?;
            out.extend(block.iter().cloned());
        } else {
            out.push((0, fill(line, holes)?));
        }
    }
    Ok(out)
}

fn fill(line: &str, holes: &Holes) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = line.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        match c {
            '{' if line[at + 1..].starts_with('{') => {
                chars.next();
                out.push('{');
            }
            '}' if line[at + 1..].starts_with('}') => {
                chars.next();
                out.push('}');
            }
            '{' => {
                let rest = &line[at + 1..];
                let end = rest
                    .find('}')
                    .map_or_else(|| fail(format!("an unclosed hole in `{line}`")), Ok)?;
                let hole = &rest[..end];
                if let Some((name, separator)) = hole.split_once('|') {
                    let items = holes
                        .lists
                        .get(name)
                        .map_or_else(|| fail(format!("no list hole `{name}`")), Ok)?;
                    // `{name|sep?empty}` (P11): `empty` stands for an empty list.
                    match separator.rsplit_once('?') {
                        Some((_, empty)) if items.is_empty() => out.push_str(empty),
                        Some((separator, _)) => out.push_str(&items.join(separator)),
                        None => out.push_str(&items.join(separator)),
                    }
                } else {
                    out.push_str(
                        holes
                            .text
                            .get(hole)
                            .map_or_else(|| fail(format!("no hole `{hole}`")), Ok)?,
                    );
                }
                for _ in 0..=end {
                    chars.next();
                }
            }
            '}' => return fail(format!("a lone `}}` in `{line}`")),
            other => out.push(other),
        }
    }
    Ok(out)
}

fn width_name(kind: IntKind) -> &'static str {
    kind.name()
}

fn shape_name(shape: Shape) -> &'static str {
    match shape {
        Shape::None => "none",
        Shape::Some => "some",
        Shape::Ok => "ok",
        Shape::Error => "error",
        Shape::Nil => "nil",
        Shape::Cons => "cons",
        Shape::Zero => "zero",
        Shape::Succ => "succ",
        Shape::Pair => "pair",
        Shape::True => "true",
        Shape::False => "false",
        Shape::Unit => "unit",
        Shape::Lt => "lt",
        Shape::Eq => "eq",
        Shape::Gt => "gt",
        Shape::Adt { .. } => "adt",
    }
}

fn prim_name(operation: &Prim) -> &'static str {
    match operation {
        Prim::NatAdd => "nat_add",
        Prim::NatSub => "nat_sub",
        Prim::NatMul => "nat_mul",
        Prim::NatQuot => "nat_quot",
        Prim::NatRem => "nat_rem",
        Prim::NatEq => "nat_eq",
        Prim::NatLe => "nat_le",
        Prim::NatLt => "nat_lt",
        Prim::IntAdd => "int_add",
        Prim::IntSub => "int_sub",
        Prim::IntMul => "int_mul",
        Prim::IntNeg => "int_neg",
        Prim::IntQuot => "int_quot",
        Prim::IntRem => "int_rem",
        Prim::CheckedAdd => "checked_add",
        Prim::CheckedSub => "checked_sub",
        Prim::CheckedMul => "checked_mul",
        Prim::CheckedNeg => "checked_neg",
        Prim::CheckedQuot => "checked_quot",
        Prim::BitAnd => "bit_and",
        Prim::BitOr => "bit_or",
        Prim::BitXor => "bit_xor",
        Prim::BitNot => "bit_not",
        Prim::ShiftLeft => "shift_left",
        Prim::ShiftRight => "shift_right",
        Prim::Equal => "equal",
        Prim::BoolNot => "bool_not",
        Prim::BoolAnd => "bool_and",
        Prim::BoolOr => "bool_or",
        Prim::Append => "append",
        Prim::Length => "length",
        Prim::Index => "index",
        Prim::Slice => "slice",
        Prim::Utf8Encode => "utf8_encode",
        Prim::Utf8Decode => "utf8_decode",
        Prim::CompareBytes => "compare_bytes",
        Prim::SplitExact => "split_exact",
        Prim::Join => "join",
        Prim::FormatDecimal => "format_decimal",
        Prim::Compare => "compare",
        Prim::Convert { .. } => "convert",
        Prim::ParseDecimal { .. } => "parse_decimal",
        Prim::Update => "update",
    }
}

/// The family of a type, as a row key reads it.
fn family(ty: &Ty) -> &'static str {
    match ty {
        Ty::Unit => "unit",
        Ty::Bool => "bool",
        Ty::Nat => "nat",
        Ty::Int => "int",
        Ty::Fixed { width } => width_name(*width),
        Ty::String => "string",
        Ty::Bytes => "bytes",
        Ty::Ordering => "ordering",
        Ty::Option { .. } => "option",
        Ty::Result { .. } => "result",
        Ty::List { .. } => "list",
        Ty::Pair { .. } => "pair",
        Ty::Adt { .. } => "adt",
        Ty::Fn { .. } => "fn",
    }
}

fn type_key(ty: &Ty) -> String {
    serde_json::to_string(ty).unwrap_or_default()
}

fn atom_types(atoms: &[Atom], out: &mut Vec<(Ty, bool)>) {
    for atom in atoms {
        if let Atom::Lit { ty, .. } = atom {
            out.push((ty.clone(), false));
        }
    }
}

/// Every type a block names, with whether it is wrapped as fallible there.
fn stmt_types(block: &[Stmt], out: &mut Vec<(Ty, bool)>) {
    for stmt in block {
        match stmt {
            Stmt::Let {
                ty, rhs, fallible, ..
            } => {
                match rhs {
                    Rhs::Atom { atom }
                    | Rhs::First { value: atom }
                    | Rhs::Second { value: atom }
                    | Rhs::Field { value: atom, .. } => {
                        atom_types(std::slice::from_ref(atom), out);
                    }
                    Rhs::Prim {
                        types, operands, ..
                    } => {
                        out.extend(types.iter().map(|ty| (ty.clone(), false)));
                        atom_types(operands, out);
                    }
                    Rhs::Make { ty, operands, .. } => {
                        out.push((ty.clone(), false));
                        atom_types(operands, out);
                    }
                    Rhs::Call { operands, .. } => atom_types(operands, out),
                    Rhs::Closure { captures, .. } => atom_types(captures, out),
                }
                out.push((ty.clone(), *fallible));
            }
            Stmt::Cond {
                condition,
                then_block,
                else_block,
                join,
                ..
            } => {
                atom_types(std::slice::from_ref(condition), out);
                if let Some((_, ty)) = join {
                    out.push((ty.clone(), false));
                }
                stmt_types(then_block, out);
                stmt_types(else_block, out);
            }
            Stmt::Switch {
                scrutinee,
                ty,
                arms,
                join,
            } => {
                atom_types(std::slice::from_ref(scrutinee), out);
                out.push((ty.clone(), false));
                if let Some((_, ty)) = join {
                    out.push((ty.clone(), false));
                }
                for arm in arms {
                    out.extend(arm.binders.iter().map(|(_, ty)| (ty.clone(), false)));
                    stmt_types(&arm.body, out);
                }
            }
            Stmt::Next { operands } => atom_types(operands, out),
            Stmt::Ret { atom } | Stmt::Give { atom, .. } => {
                atom_types(std::slice::from_ref(atom), out)
            }
            Stmt::Unreachable => {}
        }
    }
}

/// The generic printer: one language, one core program.
pub struct Printer<'a> {
    language: &'a Language,
    program: &'a CoreProgram,
    /// The shared lowering the program came from, when the caller has one:
    /// its print context and function keys are computed once, not per print.
    lowered: Option<&'a Lowered>,
    temp: u64,
    /// The function being printed: whether it is fallible, its printed
    /// result type (fallible form when fallible), and its parameter types.
    fallible: bool,
    result: String,
    parameter_types: Vec<Ty>,
    /// The type of every local of the function being printed (P10): its
    /// parameters, lets, binders and joins.
    locals: BTreeMap<u64, Ty>,
}

/// Every local a block binds, with its type.
fn block_locals(block: &[Stmt], out: &mut BTreeMap<u64, Ty>) {
    for stmt in block {
        match stmt {
            Stmt::Let { name, ty, .. } => {
                out.insert(*name, ty.clone());
            }
            Stmt::Cond {
                then_block,
                else_block,
                join,
                ..
            } => {
                if let Some((name, ty)) = join {
                    out.insert(*name, ty.clone());
                }
                block_locals(then_block, out);
                block_locals(else_block, out);
            }
            Stmt::Switch { arms, join, .. } => {
                if let Some((name, ty)) = join {
                    out.insert(*name, ty.clone());
                }
                for arm in arms {
                    out.extend(arm.binders.iter().cloned());
                    block_locals(&arm.body, out);
                }
            }
            Stmt::Next { .. } | Stmt::Ret { .. } | Stmt::Give { .. } | Stmt::Unreachable => {}
        }
    }
}

impl<'a> Printer<'a> {
    #[must_use]
    pub fn new(language: &'a Language, program: &'a CoreProgram) -> Self {
        Self {
            language,
            program,
            lowered: None,
            temp: 0,
            fallible: false,
            result: String::new(),
            parameter_types: Vec::new(),
            locals: BTreeMap::new(),
        }
    }

    /// A printer over a shared lowering: the same text as [`Printer::new`]
    /// over its core, with the cache keys taken from the lowering.
    #[must_use]
    pub fn of(language: &'a Language, lowered: &'a Lowered) -> Self {
        Self {
            lowered: Some(lowered),
            ..Self::new(language, &lowered.core)
        }
    }

    /// Whether field `at` of constructor `constructor` of ADT `index` reaches
    /// the ADT, as the core's records say (P10f).
    fn indirect(&self, index: u64, constructor: u64, at: usize) -> bool {
        self.program
            .records
            .get(index as usize)
            .and_then(|record| record.indirect.get(constructor as usize))
            .and_then(|fields| fields.get(at))
            .copied()
            .unwrap_or(false)
    }

    /// Whether capture `at` of a closure of `function` that captures
    /// `captured` values holds the closure's own function type by value
    /// (directly, or through an option, result or pair), for a language that
    /// boxes such a capture (P10j).
    fn capture_boxed(&self, function: u64, captured: usize, at: usize) -> bool {
        fn holds(ty: &Ty, target: &str) -> bool {
            if type_key(ty) == target {
                return true;
            }
            match ty {
                Ty::Option { value } => holds(value, target),
                Ty::Result { ok: a, error: b } | Ty::Pair { left: a, right: b } => {
                    holds(a, target) || holds(b, target)
                }
                Ty::Unit
                | Ty::Bool
                | Ty::Nat
                | Ty::Int
                | Ty::Fixed { .. }
                | Ty::String
                | Ty::Bytes
                | Ty::Ordering
                | Ty::List { .. }
                | Ty::Adt { .. }
                | Ty::Fn { .. } => false,
            }
        }
        if !self.language.has("decl/fn/capture/indirect") {
            return false;
        }
        let Some(callee) = self.program.functions.get(function as usize) else {
            return false;
        };
        let own = Ty::Fn {
            parameters: callee
                .parameters
                .iter()
                .skip(captured)
                .map(|(_, ty)| ty.clone())
                .collect(),
            result: Box::new(callee.result.clone()),
        };
        callee
            .parameters
            .get(at)
            .is_some_and(|(_, ty)| holds(ty, &type_key(&own)))
    }

    /// The heap type of a local, when the core says it holds heap storage.
    fn heap_local(&self, name: u64) -> Option<&Ty> {
        self.locals.get(&name).filter(|ty| self.program.heap(ty))
    }

    /// `drop` rows (P10b) for the heap locals the core says die here.
    fn drops(&self, names: &[u64]) -> Result<Vec<(usize, String)>, String> {
        let lang = self.language;
        let mut out = Vec::new();
        if !lang.has("drop") {
            return Ok(out);
        }
        for name in names {
            let ty = self
                .locals
                .get(name)
                .map_or_else(|| fail(format!("drop of an unknown local {name}")), Ok)?;
            out.extend(render(
                lang.row("drop")?,
                &Holes::default()
                    .t("name", name.to_string())
                    .t("type", self.ty(ty)?),
            )?);
        }
        Ok(out)
    }

    fn ty(&self, ty: &Ty) -> Result<String, String> {
        let holes = match ty {
            Ty::Option { value } | Ty::List { element: value } => {
                Holes::default().t("t0", self.ty(value)?)
            }
            Ty::Result { ok, error } => Holes::default()
                .t("t0", self.ty(ok)?)
                .t("t1", self.ty(error)?),
            Ty::Pair { left, right } => Holes::default()
                .t("t0", self.ty(left)?)
                .t("t1", self.ty(right)?),
            Ty::Adt { index } => Holes::default().t("index", index.to_string()),
            Ty::Fn { parameters, result } => Holes::default()
                .t("n", parameters.len().to_string())
                .l(
                    "params",
                    parameters
                        .iter()
                        .map(|parameter| self.ty(parameter))
                        .collect::<Result<_, _>>()?,
                )
                .t("result", self.ty(result)?),
            Ty::Unit
            | Ty::Bool
            | Ty::Nat
            | Ty::Int
            | Ty::Fixed { .. }
            | Ty::Ordering
            | Ty::String
            | Ty::Bytes => Holes::default(),
        };
        self.language
            .inline(&format!("type/{}", family(ty)), &holes)
    }

    fn fallible_ty(&self, ty: &Ty) -> Result<String, String> {
        self.language
            .inline("type/fallible", &Holes::default().t("t0", self.ty(ty)?))
    }

    fn escaped(&self, text: &str) -> Result<String, String> {
        let mut out = String::new();
        for character in text.chars() {
            match character {
                '"' => out.push_str(&self.language.inline("escape/quote", &Holes::default())?),
                '\\' => out.push_str(
                    &self
                        .language
                        .inline("escape/backslash", &Holes::default())?,
                ),
                ' '..='~' => out.push(character),
                other => out.push_str(&self.language.inline(
                    "escape/other",
                    &Holes::default().t("hex", format!("{:x}", u32::from(other))),
                )?),
            }
        }
        Ok(out)
    }

    fn digits(&self, key: &str, digits: &str) -> Result<String, String> {
        let holes = Holes::default().t("digits", digits);
        if digits.starts_with('-') {
            self.language.inline(&format!("{key}/negative"), &holes)
        } else {
            self.language.inline(key, &holes)
        }
    }

    fn literal(&self, value: &Value, ty: &Ty) -> Result<String, String> {
        // Every literal row may name its own printed type (`{type}`).
        let typed = || -> Result<Holes, String> { Ok(Holes::default().t("type", self.ty(ty)?)) };
        let one = |key: &str, v: String| self.language.inline(key, &typed()?.t("v0", v));
        let two = |key: &str, a: String, b: String| {
            self.language.inline(key, &typed()?.t("v0", a).t("v1", b))
        };
        match (value, ty) {
            (Value::Unit, Ty::Unit) => self.language.inline("lit/unit", &typed()?),
            (Value::Bool { value }, Ty::Bool) => self
                .language
                .inline(if *value { "lit/true" } else { "lit/false" }, &typed()?),
            (Value::Nat { value }, Ty::Nat) => self.digits("lit/nat", value),
            (Value::Int { value }, Ty::Int) => self.digits("lit/int", value),
            (
                Value::U8 { value }
                | Value::U16 { value }
                | Value::U32 { value }
                | Value::U64 { value }
                | Value::I8 { value }
                | Value::I16 { value }
                | Value::I32 { value }
                | Value::I64 { value },
                Ty::Fixed { width },
            ) => self.digits(&format!("lit/{}", width_name(*width)), value),
            (Value::String { value }, Ty::String) => {
                // P10i: the UTF-8 bytes too, for a language that builds text from bytes.
                let hex: String = value.bytes().map(|byte| format!("{byte:02x}")).collect();
                self.language.inline(
                    "lit/string",
                    &Holes::default()
                        .t("escaped", self.escaped(value)?)
                        .t("hex", hex),
                )
            }
            (Value::Bytes { hex }, Ty::Bytes) => {
                let digits: String = hex.bytes().map(|byte| format!("{byte:02x}")).collect();
                let quoted = self.language.inline(
                    "lit/string",
                    &Holes::default()
                        .t("escaped", self.escaped(hex)?)
                        .t("hex", digits),
                )?;
                // P10i: the raw hex digits too, for a language that builds bytes from them.
                self.language.inline(
                    "lit/bytes",
                    &Holes::default().t("hex", quoted).t("raw", hex.clone()),
                )
            }
            (Value::Ordering { value }, Ty::Ordering) => self.language.inline(
                match value {
                    OrderingValue::Lt => "lit/lt",
                    OrderingValue::Eq => "lit/eq",
                    OrderingValue::Gt => "lit/gt",
                },
                &Holes::default(),
            ),
            (Value::None, Ty::Option { .. }) => self.language.inline("lit/none", &typed()?),
            (Value::Some { value }, Ty::Option { value: inner }) => {
                one("lit/some", self.literal(value, inner)?)
            }
            (Value::Ok { value }, Ty::Result { ok, .. }) => one("lit/ok", self.literal(value, ok)?),
            (Value::Error { value }, Ty::Result { error, .. }) => {
                one("lit/error", self.literal(value, error)?)
            }
            (Value::List { items }, Ty::List { element }) => {
                let mut out = self.language.inline("lit/nil", &typed()?)?;
                for item in items.iter().rev() {
                    out = two("lit/cons", self.literal(item, element)?, out)?;
                }
                Ok(out)
            }
            (Value::Pair { left, right }, Ty::Pair { left: l, right: r }) => {
                two("lit/pair", self.literal(left, l)?, self.literal(right, r)?)
            }
            (
                Value::Adt {
                    constructor,
                    fields,
                },
                Ty::Adt { index },
            ) => {
                let types = self
                    .program
                    .adts
                    .get(*index as usize)
                    .and_then(|adt| adt.constructors.get(*constructor as usize))
                    .map_or_else(
                        || fail(format!("no constructor {constructor} of ADT {index}")),
                        Ok,
                    )?;
                if types.len() != fields.len() {
                    return fail(format!(
                        "constructor {constructor} of ADT {index} takes {} fields",
                        types.len()
                    ));
                }
                let mut items = Vec::new();
                for (at, (field, field_ty)) in fields.iter().zip(types).enumerate() {
                    let value = self.literal(field, field_ty)?;
                    // P10h: a literal boxes a boxed field as construction does.
                    let boxed = self.indirect(*index, *constructor, at)
                        && self.language.has("lit/adt/field/indirect");
                    items.push(
                        self.language.inline(
                            if boxed {
                                "lit/adt/field/indirect"
                            } else {
                                "lit/adt/field"
                            },
                            &typed()?
                                .t("i", at.to_string())
                                .t("value", value)
                                .t("ftype", self.ty(field_ty)?),
                        )?,
                    );
                }
                self.language.inline(
                    "lit/adt",
                    &typed()?
                        .t("tag", constructor.to_string())
                        .l("fields", items),
                )
            }
            (other, ty) => fail(format!("no literal of {other:?} at {ty:?}")),
        }
    }

    /// A value as the language writes it, for harnesses that call an export.
    ///
    /// # Errors
    ///
    /// When the language has no literal of the value's type.
    pub fn literal_text(&self, value: &Value, ty: &Ty) -> Result<String, String> {
        self.literal(value, ty)
    }

    /// An atom in an owning position (P10a): a heap local's last read moves it
    /// (`var/move`), any other read of it retains it (`var/retain`); every
    /// other atom prints as [`Self::borrowed`] does.
    fn atom(&self, atom: &Atom) -> Result<String, String> {
        let lang = self.language;
        if let Atom::Var { name, last } = atom {
            if let Some(ty) = self.heap_local(*name) {
                let holes = Holes::default()
                    .t("name", name.to_string())
                    .t("type", self.ty(ty)?);
                let key = if *last { "var/move" } else { "var/retain" };
                if lang.has(key) {
                    return lang.inline(key, &holes);
                }
            }
        }
        self.borrowed(atom)
    }

    /// An atom read without taking ownership: a scrutinee, or the operand of
    /// a component read.
    fn borrowed(&self, atom: &Atom) -> Result<String, String> {
        match atom {
            Atom::Var { name, .. } => self
                .language
                .inline("var", &Holes::default().t("name", name.to_string())),
            Atom::Lit { ty, value } => self.literal(value, ty),
        }
    }

    /// A component read (`rhs/first`, `rhs/second`, `rhs/field`): the operand
    /// borrowed, and the `/move` row (P10d) when the core marks it a heap
    /// local's last read, so a language that counts references can release
    /// the rest of the aggregate. `otype` is the operand's printed type.
    fn component(&self, key: &str, value: &Atom, holes: Holes) -> Result<String, String> {
        let lang = self.language;
        let mut holes = holes.t("a0", self.borrowed(value)?);
        if let Atom::Var { name, last } = value {
            if let Some(ty) = self.heap_local(*name) {
                holes = holes.t("otype", self.ty(ty)?);
                let moved = format!("{key}/move");
                if *last && lang.has(&moved) {
                    return lang.inline(&moved, &holes);
                }
            }
        }
        lang.inline(key, &holes)
    }

    fn atoms(&self, atoms: &[Atom]) -> Result<Vec<String>, String> {
        atoms.iter().map(|atom| self.atom(atom)).collect()
    }

    /// A right-hand side bound at `ty`; every rhs row may name `{type}`.
    fn rhs(&self, rhs: &Rhs, ty: &Ty) -> Result<String, String> {
        let bound = self.ty(ty)?;
        let a = |atoms: &[String]| {
            let mut holes = Holes::default().t("type", bound.clone());
            for (at, name) in ["a0", "a1", "a2"].into_iter().enumerate() {
                if let Some(value) = atoms.get(at) {
                    holes = holes.t(name, value.clone());
                }
            }
            holes
        };
        match rhs {
            Rhs::Atom { atom } => self.atom(atom),
            Rhs::Call { function, operands } => self.language.inline(
                "rhs/call",
                &a(&[])
                    .t("function", function.to_string())
                    .l("args", self.atoms(operands)?),
            ),
            Rhs::Closure { function, captures } => {
                let count = captures.len();
                let mut values = Vec::new();
                for (at, atom) in captures.iter().enumerate() {
                    let value = self.atom(atom)?;
                    values.push(if self.capture_boxed(*function, count, at) {
                        let ctype = self
                            .program
                            .functions
                            .get(*function as usize)
                            .and_then(|callee| callee.parameters.get(at))
                            .map_or_else(
                                || fail(format!("no capture {at} of {function}")),
                                |(_, ty)| self.ty(ty),
                            )?;
                        self.language.inline(
                            "rhs/closure/capture/indirect",
                            &Holes::default().t("value", value).t("ctype", ctype),
                        )?
                    } else {
                        value
                    });
                }
                self.language.inline(
                    "rhs/closure",
                    &a(&[])
                        .t("function", function.to_string())
                        .l("captures", values),
                )
            }
            Rhs::First { value } => self.component("rhs/first", value, a(&[])),
            Rhs::Second { value } => self.component("rhs/second", value, a(&[])),
            Rhs::Field { value, index } => {
                // P10f: a field of constructor 0 that reaches its record is held indirectly.
                let adt = match value {
                    Atom::Var { name, .. } => self.locals.get(name).and_then(|ty| match ty {
                        Ty::Adt { index } => Some(*index),
                        Ty::Unit
                        | Ty::Bool
                        | Ty::Nat
                        | Ty::Int
                        | Ty::Fixed { .. }
                        | Ty::String
                        | Ty::Bytes
                        | Ty::Ordering
                        | Ty::Option { .. }
                        | Ty::Result { .. }
                        | Ty::List { .. }
                        | Ty::Pair { .. }
                        | Ty::Fn { .. } => None,
                    }),
                    Atom::Lit { .. } => None,
                };
                let boxed = adt.is_some_and(|adt| self.indirect(adt, 0, *index as usize))
                    && self.language.has("rhs/field/indirect");
                self.component(
                    if boxed {
                        "rhs/field/indirect"
                    } else {
                        "rhs/field"
                    },
                    value,
                    a(&[]).t("index", index.to_string()),
                )
            }
            Rhs::Make {
                ty: made,
                shape,
                operands,
            } => {
                let values = self.atoms(operands)?;
                let mut holes = a(&values);
                if let Shape::Adt { constructor } = shape {
                    let index = match made {
                        Ty::Adt { index } => Some(*index),
                        Ty::Unit
                        | Ty::Bool
                        | Ty::Nat
                        | Ty::Int
                        | Ty::Fixed { .. }
                        | Ty::String
                        | Ty::Bytes
                        | Ty::Ordering
                        | Ty::Option { .. }
                        | Ty::Result { .. }
                        | Ty::List { .. }
                        | Ty::Pair { .. }
                        | Ty::Fn { .. } => None,
                    };
                    let fields = values
                        .iter()
                        .enumerate()
                        .map(|(at, value)| {
                            let boxed =
                                index.is_some_and(|index| self.indirect(index, *constructor, at));
                            let key = if boxed && self.language.has("make/adt/field/indirect") {
                                "make/adt/field/indirect"
                            } else {
                                "make/adt/field"
                            };
                            let field_ty = self
                                .program
                                .adts
                                .get(index.unwrap_or(u64::MAX) as usize)
                                .and_then(|adt| adt.constructors.get(*constructor as usize))
                                .and_then(|fields| fields.get(at));
                            let mut field = Holes::default()
                                .t("i", at.to_string())
                                .t("value", value.clone());
                            if let Some(field_ty) = field_ty {
                                field = field.t("ftype", self.ty(field_ty)?);
                            }
                            self.language.inline(key, &field)
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    holes = holes.t("tag", constructor.to_string()).l("fields", fields);
                }
                self.language
                    .inline(&format!("make/{}", shape_name(*shape)), &holes)
            }
            Rhs::Prim {
                operation,
                types,
                operands,
            } => {
                let values = self.atoms(operands)?;
                let first = types.first().map(family).unwrap_or("none");
                let name = prim_name(operation);
                let kind_key = match types.first() {
                    Some(Ty::Fixed { width }) => format!("kind/{}", width_name(*width)),
                    _ => "kind/default".to_owned(),
                };
                let mut holes =
                    a(&values).t("k", self.language.inline(&kind_key, &Holes::default())?);
                // P10j: the operands' printed types, for rows that name them.
                for (at, hole) in ["t0", "t1", "t2"].into_iter().enumerate() {
                    if let Some(operand) = types.get(at) {
                        holes = holes.t(hole, self.ty(operand)?);
                    }
                }
                let target_family = match operation {
                    Prim::Convert { target } => {
                        holes = holes.t(
                            "tk",
                            self.language.inline(
                                &format!("kind/{}", width_name(*target)),
                                &Holes::default(),
                            )?,
                        );
                        None
                    }
                    Prim::ParseDecimal {
                        target: Ty::Fixed { width },
                    } => {
                        holes = holes.t(
                            "tk",
                            self.language.inline(
                                &format!("kind/{}", width_name(*width)),
                                &Holes::default(),
                            )?,
                        );
                        Some("fixed")
                    }
                    Prim::ParseDecimal { target: Ty::Int } => Some("int"),
                    _ => None,
                };
                let keys = match target_family {
                    Some(target) => vec![format!("prim/{name}/{target}")],
                    None => vec![format!("prim/{name}/{first}"), format!("prim/{name}")],
                };
                let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
                self.language
                    .inline_lines(self.language.row_or(&keys)?, &holes)
            }
        }
    }

    /// Holes every exit row may name: the function's printed result type.
    fn exit(&self) -> Holes {
        Holes::default().t("result", self.result.clone())
    }

    fn block(
        &mut self,
        block: &[Stmt],
        parameters: &[u64],
    ) -> Result<Vec<(usize, String)>, String> {
        let mut out = Vec::new();
        for stmt in block {
            out.extend(self.stmt(stmt, parameters)?);
        }
        Ok(out)
    }

    fn stmt(&mut self, stmt: &Stmt, parameters: &[u64]) -> Result<Vec<(usize, String)>, String> {
        let lang = self.language;
        match stmt {
            Stmt::Let {
                name,
                ty,
                rhs,
                fallible,
                drops,
                overflow_drops,
            } => {
                let holes = self
                    .exit()
                    .t("name", name.to_string())
                    .t("type", self.ty(ty)?)
                    .t("rhs", self.rhs(rhs, ty)?);
                let mut out = if *fallible {
                    let holes = holes
                        .t("ftype", self.fallible_ty(ty)?)
                        .b("overflow_drops", self.drops(overflow_drops)?);
                    render(lang.row("let/fallible")?, &holes)?
                } else {
                    render(lang.row("let")?, &holes)?
                };
                out.extend(self.drops(drops)?);
                Ok(out)
            }
            Stmt::Cond {
                condition,
                then_block,
                else_block,
                join,
                then_drops,
                else_drops,
            } => {
                let mut then_lines = self.drops(then_drops)?;
                then_lines.extend(self.block(then_block, parameters)?);
                let mut else_lines = self.drops(else_drops)?;
                else_lines.extend(self.block(else_block, parameters)?);
                let mut holes = Holes::default()
                    .t("cond", self.atom(condition)?)
                    .b("then", then_lines)
                    .b("else", else_lines);
                let key = if let Some((name, ty)) = join {
                    holes = holes.t("join", name.to_string()).t("jtype", self.ty(ty)?);
                    "cond/join"
                } else {
                    "cond"
                };
                render(lang.row(key)?, &holes)
            }
            Stmt::Switch {
                scrutinee,
                ty,
                arms,
                join,
            } => {
                let m = self.borrowed(scrutinee)?;
                // P10c: a moved heap scrutinee is consumed after its arm's binds.
                let consume = match scrutinee {
                    Atom::Var { name, last: true } if lang.has("arm/consume") => {
                        self.heap_local(*name).map(|_| ty)
                    }
                    Atom::Var { .. } | Atom::Lit { .. } => None,
                };
                let consume = match consume {
                    Some(ty) => render(
                        lang.row("arm/consume")?,
                        &Holes::default().t("m", m.as_str()).t("type", self.ty(ty)?),
                    )?,
                    None => Vec::new(),
                };
                let adt = match ty {
                    Ty::Adt { index } => Some(*index),
                    Ty::Unit
                    | Ty::Bool
                    | Ty::Nat
                    | Ty::Int
                    | Ty::Fixed { .. }
                    | Ty::String
                    | Ty::Bytes
                    | Ty::Ordering
                    | Ty::Option { .. }
                    | Ty::Result { .. }
                    | Ty::List { .. }
                    | Ty::Pair { .. }
                    | Ty::Fn { .. } => None,
                };
                let mut lines = Vec::new();
                for (position, arm) in arms.iter().enumerate() {
                    lines.extend(self.arm(
                        &m,
                        position,
                        arms.len(),
                        arm,
                        parameters,
                        &consume,
                        adt,
                    )?);
                }
                let mut holes = Holes::default().b("arms", lines);
                let key = if let Some((name, ty)) = join {
                    holes = holes.t("join", name.to_string()).t("jtype", self.ty(ty)?);
                    "switch/join"
                } else {
                    "switch"
                };
                render(lang.row(key)?, &holes)
            }
            Stmt::Next { operands } => {
                let values = self.atoms(operands)?;
                let mut temps = Vec::new();
                let mut assigns = Vec::new();
                for (at, (value, parameter)) in values.into_iter().zip(parameters).enumerate() {
                    self.temp += 1;
                    let ty = self
                        .parameter_types
                        .get(at)
                        .map_or_else(|| fail("`next` past the parameters"), Ok)?;
                    let holes = Holes::default()
                        .t("temp", self.temp.to_string())
                        .t("value", value)
                        .t("name", parameter.to_string())
                        .t("type", self.ty(ty)?);
                    temps.extend(render(lang.row("next/temp")?, &holes)?);
                    assigns.extend(render(lang.row("next/assign")?, &holes)?);
                }
                render(
                    lang.row("next")?,
                    &Holes::default().b("temps", temps).b("assigns", assigns),
                )
            }
            Stmt::Ret { atom } => {
                let key = if self.fallible && lang.has("ret/fallible") {
                    "ret/fallible"
                } else {
                    "ret"
                };
                render(lang.row(key)?, &self.exit().t("atom", self.atom(atom)?))
            }
            Stmt::Give { name, atom } => render(
                lang.row("give")?,
                &Holes::default()
                    .t("name", name.to_string())
                    .t("atom", self.atom(atom)?),
            ),
            Stmt::Unreachable => render(lang.row("unreachable")?, &self.exit()),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn arm(
        &mut self,
        m: &str,
        position: usize,
        count: usize,
        arm: &Arm,
        parameters: &[u64],
        consume: &[(usize, String)],
        adt: Option<u64>,
    ) -> Result<Vec<(usize, String)>, String> {
        let lang = self.language;
        let (shape_key, holes) = match arm.shape {
            ArmShape::Value { shape } => {
                let mut holes = Holes::default().t("m", m);
                if let Shape::Adt { constructor } = shape {
                    holes = holes.t("tag", constructor.to_string());
                }
                (shape_name(shape).to_owned(), holes)
            }
            ArmShape::Closure { function, .. } => (
                "closure".to_owned(),
                Holes::default()
                    .t("m", m)
                    .t("function", function.to_string()),
            ),
        };
        let test = lang.inline(&format!("test/{shape_key}"), &holes)?;
        let mut binds = Vec::new();
        for (at, (name, ty)) in arm.binders.iter().enumerate() {
            // A read may name the arm's constructor or closed function, as its test does.
            let mut read_holes = Holes::default().t("m", m).t("i", at.to_string());
            for key in ["tag", "function"] {
                if let Some(value) = holes.text.get(key) {
                    read_holes = read_holes.t(key, value.clone());
                }
            }
            // P10f: a record's field that reaches the record is held indirectly.
            let indirect = match (adt, arm.shape) {
                (
                    Some(index),
                    ArmShape::Value {
                        shape: Shape::Adt { constructor },
                    },
                ) => self.indirect(index, constructor, at),
                (Some(_) | None, ArmShape::Closure { function, captured }) => {
                    self.capture_boxed(function, captured, at)
                }
                (Some(_) | None, ArmShape::Value { .. }) => false,
            };
            let mut keys = vec![
                format!("read/{shape_key}/{at}"),
                format!("read/{shape_key}"),
            ];
            if indirect && lang.has(&format!("read/{shape_key}/indirect")) {
                keys.insert(0, format!("read/{shape_key}/indirect"));
                // A boxed read names the field type, to open the box.
                read_holes = read_holes.t("type", self.ty(ty)?);
            }
            let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
            let read = lang.inline_lines(lang.row_or(&keys)?, &read_holes)?;
            // P10e: binding a heap field retains it (the scrutinee keeps its own).
            let bind = if self.program.heap(ty) && lang.has("bind/heap") {
                "bind/heap"
            } else {
                "bind"
            };
            binds.extend(render(
                lang.row(bind)?,
                &Holes::default()
                    .t("name", name.to_string())
                    .t("type", self.ty(ty)?)
                    .t("read", read),
            )?);
        }
        binds.extend(consume.iter().cloned());
        binds.extend(self.drops(&arm.drops)?);
        let body = self.block(&arm.body, parameters)?;
        let key = match (position, position + 1 == count) {
            (0, true) => "arm/only",
            (0, false) => "arm/first",
            (_, true) => "arm/last",
            _ => "arm/middle",
        };
        render(
            lang.row(key)?,
            &Holes::default()
                .t("test", test)
                .b("binds", binds)
                .b("body", body),
        )
    }

    /// A function's signature holes: its printed result and parameters, and
    /// the initializations a looped body starts with.
    fn signature(&self, function: &Function) -> Result<Signature, String> {
        let lang = self.language;
        let result = if function.fallible {
            self.fallible_ty(&function.result)?
        } else {
            self.ty(&function.result)?
        };
        let mut params = Vec::new();
        let mut inits = Vec::new();
        for (at, (name, ty)) in function.parameters.iter().enumerate() {
            let holes = Holes::default()
                .t("name", name.to_string())
                .t("type", self.ty(ty)?)
                .t("i", at.to_string());
            params.push(lang.inline(
                if function.looped {
                    "param/looped"
                } else {
                    "param"
                },
                &holes,
            )?);
            if function.looped {
                inits.extend(render(lang.row("init")?, &holes)?);
            }
        }
        Ok((result, params, inits))
    }

    fn function(
        &mut self,
        index: usize,
        function: &Function,
    ) -> Result<Vec<(usize, String)>, String> {
        let lang = self.language;
        self.temp = 0;
        let (result, params, inits) = self.signature(function)?;
        self.fallible = function.fallible;
        self.result = result.clone();
        self.parameter_types = function
            .parameters
            .iter()
            .map(|(_, ty)| ty.clone())
            .collect();
        self.locals = function.parameters.iter().cloned().collect();
        block_locals(&function.body, &mut self.locals);
        let names: Vec<u64> = function.parameters.iter().map(|(name, _)| *name).collect();
        let mut body = self.drops(&function.entry_drops)?;
        body.extend(self.block(&function.body, &names)?);
        let holes = Holes::default()
            .t("index", index.to_string())
            .l("params", params)
            .t("result", result)
            .b("body", body)
            .b("inits", inits);
        render(
            lang.row(if function.looped { "fn/looped" } else { "fn" })?,
            &holes,
        )
    }

    /// `fn/decl` per function, for a language that declares before use.
    fn prototypes(&self) -> Result<Vec<(usize, String)>, String> {
        let lang = self.language;
        let mut out = Vec::new();
        if !lang.has("fn/decl") {
            return Ok(out);
        }
        for (index, function) in self.program.functions.iter().enumerate() {
            let (result, params, _) = self.signature(function)?;
            out.extend(render(
                lang.row("fn/decl")?,
                &Holes::default()
                    .t("index", index.to_string())
                    .l("params", params)
                    .t("result", result),
            )?);
        }
        Ok(out)
    }

    /// The `adt` row of one ADT, and its `adt/ops` row (P10h) when the
    /// language states one (empty otherwise).
    fn adt(&self, index: usize, adt: &super::Adt) -> Result<AdtLines, String> {
        let lang = self.language;
        let mut cases = Vec::new();
        for (tag, fields) in adt.constructors.iter().enumerate() {
            let mut items = Vec::new();
            for (at, field) in fields.iter().enumerate() {
                let boxed =
                    self.indirect(index as u64, tag as u64, at) && lang.has("adt/field/indirect");
                let key = if boxed {
                    "adt/field/indirect"
                } else {
                    "adt/field"
                };
                items.push(
                    lang.inline(
                        key,
                        &Holes::default()
                            .t("i", at.to_string())
                            .t("type", self.ty(field)?),
                    )?,
                );
            }
            cases.push(
                lang.inline(
                    "adt/case",
                    &Holes::default()
                        .t("tag", tag.to_string())
                        .l("fields", items),
                )?,
            );
        }
        // P10e: a heap record states how it is retained and released.
        let heap = self.program.heap(&Ty::Adt {
            index: index as u64,
        });
        let key = if heap && lang.has("adt/heap") {
            "adt/heap"
        } else {
            "adt"
        };
        let mut holes = Holes::default()
            .t("index", index.to_string())
            .l("cases", cases);
        // P10g: per-constructor and per-field lists, for a language that
        // retains, releases and takes a record's fields (indirect ones apart).
        for (list, case_row, field_row) in [
            ("retains", "adt/retain", "adt/field/retain"),
            ("releases", "adt/release", "adt/field/release"),
            ("valids", "adt/valid", "adt/field/valid"),
        ] {
            if !lang.has(case_row) {
                continue;
            }
            let mut items = Vec::new();
            for (tag, fields) in adt.constructors.iter().enumerate() {
                let mut each = Vec::new();
                for (at, field) in fields.iter().enumerate() {
                    let indirect = format!("{field_row}/indirect");
                    let row = if self.indirect(index as u64, tag as u64, at) && lang.has(&indirect)
                    {
                        indirect
                    } else {
                        field_row.to_owned()
                    };
                    each.push(
                        lang.inline(
                            &row,
                            &Holes::default()
                                .t("tag", tag.to_string())
                                .t("i", at.to_string())
                                .t("type", self.ty(field)?),
                        )?,
                    );
                }
                items.push(lang.inline(
                    case_row,
                    &Holes::default().t("tag", tag.to_string()).l("fields", each),
                )?);
            }
            holes = holes.l(list, items);
        }
        if lang.has("adt/field/take") {
            let mut takes = Vec::new();
            for (tag, fields) in adt.constructors.iter().enumerate() {
                for (at, field) in fields.iter().enumerate() {
                    let row = if self.indirect(index as u64, tag as u64, at)
                        && lang.has("adt/field/take/indirect")
                    {
                        "adt/field/take/indirect"
                    } else {
                        "adt/field/take"
                    };
                    let field_holes = Holes::default()
                        .t("tag", tag.to_string())
                        .t("i", at.to_string())
                        .t("type", self.ty(field)?)
                        .t("index", index.to_string());
                    takes.push(lang.inline(row, &field_holes)?);
                }
            }
            holes = holes.l("takes", takes);
        }
        let ops = if lang.has("adt/ops") {
            render(lang.row("adt/ops")?, &holes)?
        } else {
            Vec::new()
        };
        Ok((render(lang.row(key)?, &holes)?, ops))
    }

    /// Every type the program names, declared once each in dependency order:
    /// ADTs by their `adt` row, and each structural type (and each fallible
    /// wrapper) by its `decl/<family>` row when the language has one.
    fn declarations(&self) -> Result<Vec<(usize, String)>, String> {
        let mut uses: Vec<(Ty, bool)> = Vec::new();
        for index in 0..self.program.adts.len() {
            uses.push((
                Ty::Adt {
                    index: index as u64,
                },
                false,
            ));
        }
        for function in &self.program.functions {
            for (_, ty) in &function.parameters {
                uses.push((ty.clone(), false));
            }
            uses.push((function.result.clone(), function.fallible));
            stmt_types(&function.body, &mut uses);
        }
        // The closures of each function type: the dispatchers' closure arms.
        let mut members: BTreeMap<String, Vec<(u64, Vec<Ty>)>> = BTreeMap::new();
        for function in
            &self.program.functions[self.program.calculus.min(self.program.functions.len())..]
        {
            let Some((_, ty)) = function.parameters.first() else {
                continue;
            };
            let entry = members.entry(type_key(ty)).or_default();
            for stmt in &function.body {
                if let Stmt::Switch { arms, .. } = stmt {
                    for arm in arms {
                        if let ArmShape::Closure {
                            function: closed,
                            captured,
                        } = arm.shape
                        {
                            let callee = self
                                .program
                                .functions
                                .get(closed as usize)
                                .map_or_else(|| fail(format!("no function {closed}")), Ok)?;
                            let captures = callee
                                .parameters
                                .iter()
                                .take(captured)
                                .map(|(_, ty)| ty.clone())
                                .collect();
                            entry.push((closed, captures));
                        }
                    }
                }
            }
        }
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        for (ty, fallible) in &uses {
            self.declare(ty, &members, &mut seen, &mut out)?;
            if *fallible {
                let key = format!("fallible:{}", type_key(ty));
                if seen.insert(key) && self.language.has("decl/fallible") {
                    let holes = Holes::default()
                        .t("name", self.fallible_ty(ty)?)
                        .t("t0", self.ty(ty)?);
                    out.extend(render(self.language.row("decl/fallible")?, &holes)?);
                }
            }
        }
        Ok(out)
    }

    fn declare(
        &self,
        ty: &Ty,
        members: &BTreeMap<String, Vec<(u64, Vec<Ty>)>>,
        seen: &mut BTreeSet<String>,
        out: &mut Vec<(usize, String)>,
    ) -> Result<(), String> {
        let lang = self.language;
        if !seen.insert(type_key(ty)) {
            return Ok(());
        }
        match ty {
            Ty::Option { value } | Ty::List { element: value } => {
                self.declare(value, members, seen, out)?
            }
            Ty::Result { ok: a, error: b } | Ty::Pair { left: a, right: b } => {
                self.declare(a, members, seen, out)?;
                self.declare(b, members, seen, out)?;
            }
            Ty::Fn { parameters, result } => {
                for parameter in parameters {
                    self.declare(parameter, members, seen, out)?;
                }
                self.declare(result, members, seen, out)?;
                for (_, captures) in members
                    .get(&type_key(ty))
                    .map(Vec::as_slice)
                    .unwrap_or_default()
                {
                    for capture in captures {
                        self.declare(capture, members, seen, out)?;
                    }
                }
            }
            Ty::Adt { index } => {
                let adt = self
                    .program
                    .adts
                    .get(*index as usize)
                    .map_or_else(|| fail(format!("no ADT {index}")), Ok)?;
                // P10h: a language that states `adt/ops` declares a record in
                // parts, so a boxed field may hold a type built from the
                // record: the record (its fields by box are pointers), then
                // the types it holds by box and each box, then its functions.
                let parts = lang.has("adt/ops");
                let boxed = |tag: usize, at: usize| parts && self.indirect(*index, tag as u64, at);
                for (tag, fields) in adt.constructors.iter().enumerate() {
                    for (at, field) in fields.iter().enumerate() {
                        if !boxed(tag, at) {
                            self.declare(field, members, seen, out)?;
                        }
                    }
                }
                let (head, ops) = self.adt(*index as usize, adt)?;
                out.extend(head);
                let mut boxes = BTreeSet::new();
                for (tag, fields) in adt.constructors.iter().enumerate() {
                    for (at, field) in fields.iter().enumerate() {
                        if boxed(tag, at) {
                            self.declare(field, members, seen, out)?;
                            if boxes.insert(type_key(field)) {
                                out.extend(render(
                                    lang.row("adt/box")?,
                                    &Holes::default().t("type", self.ty(field)?),
                                )?);
                            }
                        }
                    }
                }
                out.extend(ops);
                return Ok(());
            }
            Ty::Unit
            | Ty::Bool
            | Ty::Nat
            | Ty::Int
            | Ty::Fixed { .. }
            | Ty::Ordering
            | Ty::String
            | Ty::Bytes => {}
        }
        // P10e: a heap type's declaration also states its retain and release.
        let heap_key = format!("decl/{}/heap", family(ty));
        let key = if self.program.heap(ty) && lang.has(&heap_key) {
            heap_key
        } else {
            format!("decl/{}", family(ty))
        };
        if !lang.has(&key) {
            return Ok(());
        }
        let mut holes = Holes::default().t("name", self.ty(ty)?);
        match ty {
            Ty::Option { value } | Ty::List { element: value } => {
                holes = holes.t("t0", self.ty(value)?)
            }
            Ty::Result { ok: a, error: b } | Ty::Pair { left: a, right: b } => {
                holes = holes.t("t0", self.ty(a)?).t("t1", self.ty(b)?)
            }
            Ty::Fn { .. } => {
                let mut rendered = Vec::new();
                for (function, captures) in members
                    .get(&type_key(ty))
                    .map(Vec::as_slice)
                    .unwrap_or_default()
                {
                    let count = captures.len();
                    let captures = captures
                        .iter()
                        .enumerate()
                        .map(|(at, capture)| {
                            lang.inline(
                                if self.capture_boxed(*function, count, at) {
                                    "decl/fn/capture/indirect"
                                } else {
                                    "decl/fn/capture"
                                },
                                &Holes::default()
                                    .t("i", at.to_string())
                                    .t("type", self.ty(capture)?),
                            )
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    rendered.push(
                        lang.inline(
                            "decl/fn/member",
                            &Holes::default()
                                .t("function", function.to_string())
                                .l("captures", captures),
                        )?,
                    );
                }
                holes = holes.l("members", rendered);
                // P10g: per-member lists, for a language that retains and
                // releases a closure's captures.
                for (list, member_row, capture_row) in [
                    ("retains", "decl/fn/retain", "decl/fn/capture/retain"),
                    ("releases", "decl/fn/release", "decl/fn/capture/release"),
                ] {
                    if !lang.has(member_row) {
                        continue;
                    }
                    let mut items = Vec::new();
                    for (function, captures) in members
                        .get(&type_key(ty))
                        .map(Vec::as_slice)
                        .unwrap_or_default()
                    {
                        let count = captures.len();
                        let captures = captures
                            .iter()
                            .enumerate()
                            .map(|(at, capture)| {
                                let boxed = format!("{capture_row}/indirect");
                                lang.inline(
                                    if self.capture_boxed(*function, count, at) && lang.has(&boxed)
                                    {
                                        boxed.as_str()
                                    } else {
                                        capture_row
                                    },
                                    &Holes::default()
                                        .t("i", at.to_string())
                                        .t("type", self.ty(capture)?)
                                        .t("function", function.to_string()),
                                )
                            })
                            .collect::<Result<Vec<_>, _>>()?;
                        items.push(
                            lang.inline(
                                member_row,
                                &Holes::default()
                                    .t("function", function.to_string())
                                    .l("captures", captures),
                            )?,
                        );
                    }
                    holes = holes.l(list, items);
                }
            }
            Ty::Adt { .. }
            | Ty::Unit
            | Ty::Bool
            | Ty::Nat
            | Ty::Int
            | Ty::Fixed { .. }
            | Ty::Ordering
            | Ty::String
            | Ty::Bytes => {}
        }
        out.extend(render(lang.row(&key)?, &holes)?);
        Ok(())
    }

    fn check_of(
        &self,
        ty: &Ty,
        program: &Program,
        names: &mut BTreeMap<String, usize>,
        bodies: &mut Vec<String>,
    ) -> Result<String, String> {
        let lang = self.language;
        let key = serde_json::to_string(ty).unwrap_or_default();
        if let Some(index) = names.get(&key) {
            return lang.inline(
                "check/name",
                &Holes::default().t("index", index.to_string()),
            );
        }
        let index = bodies.len();
        names.insert(key, index);
        bodies.push(String::new());
        let name = lang.inline(
            "check/name",
            &Holes::default().t("index", index.to_string()),
        )?;
        let body = match ty {
            Ty::Fixed { width } => lang.inline(
                "check/fixed",
                &Holes::default().t(
                    "k",
                    lang.inline(&format!("kind/{}", width_name(*width)), &Holes::default())?,
                ),
            )?,
            Ty::Option { value } | Ty::List { element: value } => {
                let c0 = self.check_of(value, program, names, bodies)?;
                lang.inline(
                    &format!("check/{}", family(ty)),
                    &Holes::default().t("c0", c0).t("type", self.ty(ty)?),
                )?
            }
            Ty::Result { ok: a, error: b } | Ty::Pair { left: a, right: b } => {
                let c0 = self.check_of(a, program, names, bodies)?;
                let c1 = self.check_of(b, program, names, bodies)?;
                lang.inline(
                    &format!("check/{}", family(ty)),
                    &Holes::default().t("c0", c0).t("c1", c1),
                )?
            }
            Ty::Adt { index: adt } => {
                let constructors = program
                    .adts
                    .get(*adt as usize)
                    .map_or_else(|| fail(format!("no ADT {adt}")), Ok)?
                    .constructors
                    .clone();
                let mut cases = Vec::new();
                for (tag, fields) in constructors.iter().enumerate() {
                    let mut items = Vec::new();
                    for (at, field) in fields.iter().enumerate() {
                        let c = self.check_of(field, program, names, bodies)?;
                        items.push(
                            lang.inline(
                                "check/adt/field",
                                &Holes::default()
                                    .t("c", c)
                                    .t("i", at.to_string())
                                    .t("tag", tag.to_string()),
                            )?,
                        );
                    }
                    cases.push(
                        lang.inline(
                            "check/adt/case",
                            &Holes::default()
                                .t("tag", tag.to_string())
                                .t("n", fields.len().to_string())
                                .l("fields", items),
                        )?,
                    );
                }
                lang.inline("check/adt", &Holes::default().l("cases", cases))?
            }
            Ty::Fn { .. } => return fail("a function value at a root boundary"),
            Ty::Unit | Ty::Bool | Ty::Nat | Ty::Int | Ty::String | Ty::Bytes | Ty::Ordering => {
                lang.inline(&format!("check/{}", family(ty)), &Holes::default())?
            }
        };
        // P10h: the checked type, for a language whose checks are typed functions.
        bodies[index] = lang.inline(
            "check/decl",
            &Holes::default()
                .t("name", name.clone())
                .t("body", body)
                .t("type", self.ty(ty)?),
        )?;
        Ok(name)
    }

    /// The whole module: header, runtime, types, functions, boundary checks
    /// and the export of `entry` as `name`.
    ///
    /// # Errors
    ///
    /// A reason when the language has no row for a construct the program uses.
    pub fn module(
        &mut self,
        program: &Program,
        entry: u64,
        name: &str,
        program_kappa: &str,
    ) -> Result<String, String> {
        self.module_with_provenance(program, entry, name, program_kappa)
            .map(|(text, _)| text)
    }

    /// The whole module, and where each printed function's text came from.
    ///
    /// # Errors
    ///
    /// As [`Printer::module`].
    pub fn module_with_provenance(
        &mut self,
        program: &Program,
        entry: u64,
        name: &str,
        program_kappa: &str,
    ) -> Result<(String, Vec<PrintedFrom>), String> {
        let lang = self.language;
        let mut spans: Vec<PrintedFrom> = Vec::new();
        // Every function's key holds the print context; a shared lowering
        // has both already.
        let context = self
            .lowered
            .map_or_else(|| print_context(self.program), Lowered::context);
        let keys = self.lowered.map(|lowered| lowered.keys(lang.kappa));
        // The module is spliced from fragments of text: the header, the
        // runtime (one fragment per language), the declarations (one per
        // language and lowering), each function (one per derivation key),
        // then the export. Only the header and the export are printed anew
        // for an unchanged program.
        let mut text = String::new();
        push_lines(
            &render(
                lang.row("module/header")?,
                &Holes::default().t("kappa", program_kappa),
            )?,
            &mut text,
        );
        text.push_str(&lang.runtime_text);
        let kept = self
            .lowered
            .and_then(|lowered| lowered.declared(lang.kappa));
        let declared = if let Some(hit) = kept {
            hit
        } else {
            let mut lines = Vec::new();
            if lang.declares() {
                lines.extend(self.declarations()?);
                lines.extend(self.prototypes()?);
            } else {
                // The core's own copy of the ADTs (`lower` copies them
                // unchanged), so what is kept on a lowering is a function
                // of that lowering alone, whatever program a caller passes.
                let core = self.program;
                for (index, adt) in core.adts.iter().enumerate() {
                    let (head, ops) = self.adt(index, adt)?;
                    lines.extend(head);
                    lines.extend(ops);
                }
            }
            let mut fresh = String::new();
            push_lines(&lines, &mut fresh);
            let fresh: Fragment = Arc::from(fresh);
            if let Some(lowered) = self.lowered {
                lowered.keep_declared(lang.kappa, &fresh);
            }
            fresh
        };
        text.push_str(&declared);
        for (index, function) in self.program.functions.iter().enumerate() {
            let key = keys
                .as_ref()
                .and_then(|kept| kept.get(index).copied())
                .unwrap_or_else(|| function_key(lang.kappa, context, index, function));
            let cached = printed()
                .lock()
                .ok()
                .and_then(|held| held.get(&key).cloned());
            let fragment = if let Some(hit) = cached {
                HITS.fetch_add(1, AtomicOrdering::Relaxed);
                hit
            } else {
                MISSES.fetch_add(1, AtomicOrdering::Relaxed);
                let mut fresh = String::new();
                push_lines(&self.function(index, function)?, &mut fresh);
                let fresh: Fragment = Arc::from(fresh);
                if let Ok(mut held) = printed().lock() {
                    if held.len() >= 1 << 16 {
                        held.clear();
                    }
                    held.insert(key, Arc::clone(&fresh));
                }
                fresh
            };
            let start = text.len();
            text.push_str(&fragment);
            spans.push(PrintedFrom {
                function: key,
                language: lang.kappa,
                start,
                end: text.len(),
            });
        }
        let root = program
            .functions
            .get(entry as usize)
            .map_or_else(|| fail(format!("no function {entry}")), Ok)?;
        let mut names = BTreeMap::new();
        let mut bodies = Vec::new();
        let mut guards = Vec::new();
        let mut params = Vec::new();
        let mut args = Vec::new();
        for (at, ty) in root.types.iter().enumerate() {
            let check = self.check_of(ty, program, &mut names, &mut bodies)?;
            let holes = Holes::default()
                .t("check", check)
                .t("i", at.to_string())
                .t("name", name)
                .t("type", self.ty(ty)?);
            guards.extend(render(lang.row("export/guard")?, &holes)?);
            params.push(lang.inline("export/param", &holes)?);
            // P10e: an export borrows its arguments, so a heap one is retained
            // into the entry, which owns its parameters.
            let arg = if self.program.heap(ty) && lang.has("export/arg/heap") {
                "export/arg/heap"
            } else {
                "export/arg"
            };
            args.push(lang.inline(arg, &holes)?);
        }
        for body in bodies {
            text.push_str(&body);
            text.push('\n');
        }
        let fallible = self
            .program
            .functions
            .get(entry as usize)
            .is_some_and(|f| f.fallible);
        let result = if fallible {
            self.fallible_ty(&root.result)?
        } else {
            self.ty(&root.result)?
        };
        let holes = Holes::default()
            .t("name", name)
            .l("params", params)
            .t("result", result)
            .b("guards", guards)
            .t("entry", entry.to_string())
            .l("args", args);
        push_lines(&render(lang.row("export")?, &holes)?, &mut text);
        Ok((text, spans))
    }

    /// The interface file of a language that states an `interface` row (P9):
    /// every type the program names, declared as the module declares it, and
    /// the signature of the export of `entry` as `name` (`export/decl`).
    /// `None` for a language with no interface file.
    ///
    /// # Errors
    ///
    /// As [`Printer::module`].
    pub fn interface(
        &self,
        program: &Program,
        entry: u64,
        name: &str,
        program_kappa: &str,
    ) -> Result<Option<String>, String> {
        let lang = self.language;
        if !lang.has("interface") {
            return Ok(None);
        }
        let root = program
            .functions
            .get(entry as usize)
            .map_or_else(|| fail(format!("no function {entry}")), Ok)?;
        let mut params = Vec::new();
        for (at, ty) in root.types.iter().enumerate() {
            let holes = Holes::default()
                .t("i", at.to_string())
                .t("name", name)
                .t("type", self.ty(ty)?);
            params.push(lang.inline("export/param", &holes)?);
        }
        let fallible = self
            .program
            .functions
            .get(entry as usize)
            .is_some_and(|f| f.fallible);
        let result = if fallible {
            self.fallible_ty(&root.result)?
        } else {
            self.ty(&root.result)?
        };
        let export = render(
            lang.row("export/decl")?,
            &Holes::default()
                .t("name", name)
                .l("params", params)
                .t("result", result),
        )?;
        let holes = Holes::default()
            .t("kappa", program_kappa)
            .t("name", name)
            .b("decls", self.declarations()?)
            .b("export", export);
        let mut text = String::new();
        push_lines(&render(lang.row("interface")?, &holes)?, &mut text);
        Ok(Some(text))
    }
}

#[cfg(test)]
mod tests {
    use super::{Language, Printer};
    use crate::calculus::{fixtures, imperative, ts};

    /// The table-driven printer over the TypeScript module reproduces the
    /// hand-written ts-std printer byte for byte on every fixture.
    #[test]
    fn the_generic_printer_reproduces_ts_std() {
        let language = Language::embedded_ts().expect("the ts-std language module");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let mut same = 0;
        let mut differ = Vec::new();
        for (name, fixture) in fixtures(&dir).expect("fixtures") {
            let Ok(reference) =
                ts::render_reference(&fixture.program, fixture.entry, "run", "blake3:test")
            else {
                continue;
            };
            let core = imperative::lower(&fixture.program).expect("lowers");
            let generic = Printer::new(language, &core).module(
                &fixture.program,
                fixture.entry,
                "run",
                "blake3:test",
            );
            match generic {
                Ok(text) if text == reference => same += 1,
                Ok(text) => {
                    let line = text
                        .lines()
                        .zip(reference.lines())
                        .position(|(a, b)| a != b)
                        .unwrap_or(0);
                    differ.push(format!(
                        "{name}: first difference at line {}: {:?} vs {:?}",
                        line + 1,
                        text.lines().nth(line),
                        reference.lines().nth(line)
                    ));
                }
                Err(reason) => differ.push(format!("{name}: {reason}")),
            }
        }
        eprintln!("generic printer: {same} identical, {} differ", differ.len());
        assert!(differ.is_empty(), "{}", differ.join("\n"));
        assert!(same > 100, "too few fixtures rendered: {same}");
    }

    /// A print over a shared lowering is the print over its core, byte for
    /// byte and span for span, and the lowering is kept by the program's κ.
    #[test]
    fn a_shared_lowering_prints_what_a_fresh_one_does() {
        let language = Language::embedded_ts().expect("the ts-std language module");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let mut checked = 0;
        for (name, fixture) in fixtures(&dir).expect("fixtures") {
            let kappa = crate::artifact::content_id::Kappa::of(&fixture.program.to_file_bytes());
            let Ok(shared) = super::lowered(kappa, &fixture.program) else {
                assert!(
                    imperative::lower(&fixture.program).is_err(),
                    "{name}: only the shared lowering fails"
                );
                continue;
            };
            let core = imperative::lower(&fixture.program).expect("lowers");
            assert_eq!(shared.core, core, "{name}: the kept core differs");
            let fresh = Printer::new(language, &core).module_with_provenance(
                &fixture.program,
                fixture.entry,
                "run",
                "k",
            );
            // Twice: the second print takes its keys from the lowering.
            for _ in 0..2 {
                let kept = Printer::of(language, &shared).module_with_provenance(
                    &fixture.program,
                    fixture.entry,
                    "run",
                    "k",
                );
                assert_eq!(fresh, kept, "{name}: a shared lowering prints differently");
            }
            let again = super::lowered(kappa, &fixture.program).expect("kept");
            assert_eq!(again.core, core, "{name}: a kept lowering differs");
            assert_eq!(
                ts::render(&fixture.program, fixture.entry, "run", "k"),
                ts::render_lowered(&shared, &fixture.program, fixture.entry, "run", "k"),
                "{name}: ts-std differs over a shared lowering"
            );
            checked += 1;
        }
        assert!(checked > 100);
    }

    /// A second print of the same program is all cache hits and the same
    /// bytes, and each `printed_from` range is exactly its function's text.
    #[test]
    fn printed_functions_are_cached_by_kappa_with_their_provenance() {
        let language = Language::embedded_ts().expect("the ts-std language module");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let mut checked = 0;
        for (name, fixture) in fixtures(&dir).expect("fixtures") {
            let core = imperative::lower(&fixture.program).expect("lowers");
            let Ok((first, spans)) = Printer::new(language, &core).module_with_provenance(
                &fixture.program,
                fixture.entry,
                "run",
                "k",
            ) else {
                continue;
            };
            let (second, again) = Printer::new(language, &core)
                .module_with_provenance(&fixture.program, fixture.entry, "run", "k")
                .expect("prints");
            assert_eq!(first, second, "{name}: a cached print differs");
            assert_eq!(spans, again, "{name}: provenance differs");
            let held = super::printed().lock().expect("the cache");
            assert!(
                spans.iter().all(|span| held.contains_key(&span.function)),
                "{name}: a printed function is not cached"
            );
            drop(held);
            assert_eq!(
                spans.len(),
                core.functions.len(),
                "{name}: one span per function"
            );
            for span in &spans {
                assert!(
                    first[span.start..span.end].starts_with("function f"),
                    "{name}: a span is not a function"
                );
            }
            checked += 1;
        }
        assert!(checked > 100);
    }

    /// A function printed under other program-level facts (a record's heap
    /// bit) has another key, so the cache never serves it a stale fragment.
    #[test]
    fn the_cache_key_covers_the_program_context() {
        let language = Language::embedded_ts().expect("the ts-std language module");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let mut checked = 0;
        for (name, fixture) in fixtures(&dir).expect("fixtures") {
            let mut core = imperative::lower(&fixture.program).expect("lowers");
            if core.records.is_empty() {
                continue;
            }
            let Ok((_, before)) = Printer::new(language, &core).module_with_provenance(
                &fixture.program,
                fixture.entry,
                "run",
                "k",
            ) else {
                continue;
            };
            core.records[0].heap = !core.records[0].heap;
            let (_, after) = Printer::new(language, &core)
                .module_with_provenance(&fixture.program, fixture.entry, "run", "k")
                .expect("prints");
            for (a, b) in before.iter().zip(&after) {
                assert_ne!(
                    a.function, b.function,
                    "{name}: a changed record left a key unchanged"
                );
            }
            checked += 1;
        }
        assert!(checked > 5, "too few fixtures with records: {checked}");
    }
}
