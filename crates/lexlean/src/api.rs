//! The stable public API (SPEC.md §24): `Engine` with its request and
//! result types. Requests cannot alter backends, toolchain, verification
//! stages, limits, policies, or the fixed artifact sets (CL-15).

use std::collections::{BTreeMap, BTreeSet};

use camino::{Utf8Path, Utf8PathBuf};

use crate::artifact::canonical_json::Json;
use crate::artifact::content_id::{build_id, Kappa};
use crate::artifact::manifest::{BuildManifest, FileRow, ModuleRow};
use crate::artifact::source_map::{ArtifactKind, MapArtifact, MapSource, SourceMap};
use crate::code;
use crate::diagnostic::Diagnostic;
use crate::error::LexLeanError;
use crate::link::CheckedProject;
use crate::lock::{compute_lock, parse_lock, read_current_lock, Lock};
use crate::project::Project;
pub use crate::project::Selection;
use crate::source::coverage::Coverage;
use crate::verify::answers::{ClaimAnswer, Evidence};

// The production export contract (§24.7): the stable façade through which a
// consumer compiles production roots to certified Rust packages and replays
// the result without the source.
pub mod production;

// The migration of a language-1.1 project to language 1.2 (§17.12): one
// function beside the stable engine, which keeps its seven entry points.
pub mod migrate;

/// Why nothing is refuted of a project that changed under its verification.
const SOURCES_CHANGED: &str = "the project's sources changed while it was being verified";

/// The stable engine (§24.1).
pub struct Engine {
    project: Project,
}

/// What a check is a check of: the project root, the κ-label of the loaded
/// project (its configuration and workspace as read), and the selection.
type CheckKey = (Utf8PathBuf, Kappa, Selection);

/// One shared check: what it is a check of, with what checking gave.
type SharedCheck = (CheckKey, std::rc::Rc<(CheckedProject, Lock)>);

/// A check kept from one `serve` request to the next: what it was computed
/// over, and the result. It is used again only while every file it read
/// still holds the same label and every path it looked for is still there
/// or still absent, so a kept check gives the answer a new one would. When
/// it does not hold, the next check of the same project and selection
/// resumes it after the longest unchanged prefix of its module order.
struct KeptCheck {
    key: CheckKey,
    root: std::path::PathBuf,
    observed: crate::observe::Observed,
    checked: std::rc::Rc<(CheckedProject, Lock)>,
    resume: crate::link::Resume,
}

/// How many checks `serve` keeps across requests: the most recent ones.
const KEPT_CHECKS: usize = 8;

std::thread_local! {
    /// The checks shared within one `serve` request, when one is open.
    static SHARED: std::cell::RefCell<Option<Vec<SharedCheck>>> =
        const { std::cell::RefCell::new(None) };
    /// The checks kept across `serve` requests, the most recent last.
    static KEPT: std::cell::RefCell<Vec<KeptCheck>> = const { std::cell::RefCell::new(Vec::new()) };
    /// How many times this thread has checked a project.
    static CHECKS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// How many checks this thread's answers asked for, kept or made.
    static ASKED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// How many modules this thread's checks inside `serve` linked rather
    /// than resumed.
    static LINKED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// While the returned guard lives, [`Engine::checked_shared`] shares one
/// check of each project and selection; it counts the checks made.
pub(crate) struct SharedChecks {
    start: u64,
    asked: u64,
    linked: u64,
}

/// Count `count` checks asked for by an answer `serve` takes from one kept
/// before (§23.4): the checks the kept answer was computed from, so that
/// `elaborations` is what a fresh process states.
pub(crate) fn count_asked(count: u64) {
    ASKED.with(|asked| asked.set(asked.get() + count));
}

/// Walk the source roots of the project whose configuration is `config`,
/// as a check does: a reader that keeps an answer notes the listing afresh.
pub(crate) fn walk_source_roots(config: &Utf8Path) -> bool {
    Engine::load(config).is_ok_and(|engine| engine.project.all_modules().is_ok())
}

/// Open a scope in which checks are shared (`serve`, §23.4).
pub(crate) fn share_checks() -> SharedChecks {
    SHARED.with(|shared| *shared.borrow_mut() = Some(Vec::new()));
    SharedChecks {
        start: CHECKS.with(std::cell::Cell::get),
        asked: ASKED.with(std::cell::Cell::get),
        linked: LINKED.with(std::cell::Cell::get),
    }
}

impl SharedChecks {
    /// The checks made since the scope opened.
    pub(crate) fn made(&self) -> u64 {
        CHECKS.with(std::cell::Cell::get) - self.start
    }

    /// The modules the checks made since the scope opened linked, rather
    /// than resumed from a kept check.
    pub(crate) fn linked(&self) -> u64 {
        LINKED.with(std::cell::Cell::get) - self.linked
    }

    /// The checks the answer is computed from, whether kept or made: what
    /// a fresh process would make, so it does not depend on history.
    pub(crate) fn asked(&self) -> u64 {
        ASKED.with(std::cell::Cell::get) - self.asked
    }
}

impl Drop for SharedChecks {
    fn drop(&mut self) {
        SHARED.with(|shared| *shared.borrow_mut() = None);
    }
}

/// A check request.
pub struct CheckRequest {
    /// The selection.
    pub selection: Selection,
}

/// A build request.
pub struct BuildRequest {
    /// The selection.
    pub selection: Selection,
}

/// A verify request.
pub struct VerifyRequest {
    /// The selection.
    pub selection: Selection,
}

/// Which modules one part of a verification runs (SPEC.md §9.4): full Lean
/// module names, as the verifier labels its processes (§22.11).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VerifyPlan {
    /// The modules the part elaborates.
    pub elaborate: Vec<String>,
    /// The modules the part replays and audits.
    pub replay: Vec<String>,
}

/// One part of a verification run as several parts on several hosts of one
/// run (SPEC.md §9.4). Every process of the verification runs exactly once
/// across the parts; the join publishes what a whole verification publishes.
pub enum VerifyPart {
    /// A shard: the plan's processes, written to `output`; nothing published.
    Shard {
        /// The processes of this shard.
        plan: VerifyPlan,
        /// The output directories of the parts whose `.olean` files this
        /// shard's elaborations import.
        imports: Vec<Utf8PathBuf>,
        /// Where the shard writes its `.olean` files and process records; it
        /// must not exist or must be empty.
        output: Utf8PathBuf,
    },
    /// The join: the plan's processes, every other part's records, then the
    /// attestation and publication.
    Join {
        /// The processes of the join itself.
        plan: VerifyPlan,
        /// The output directories of every other part.
        parts: Vec<Utf8PathBuf>,
    },
}

/// What a part of a verification produced.
// A κ-label is 71 bytes where the earlier digest was 32, which tips the
// published variant past the lint's threshold. One value is returned per
// verification part, so boxing it would change the public API for no saving.
#[allow(clippy::large_enum_variant)]
pub enum VerifyPartOutcome {
    /// A shard's output directory, and the number of processes it ran.
    Shard {
        /// The output directory.
        output: Utf8PathBuf,
        /// The elaborations, replays, and audit members it ran.
        processes: usize,
    },
    /// The join's published verification.
    Verified(VerifiedProject),
}

/// A format request.
pub struct FormatRequest {
    /// The selection.
    pub selection: Selection,
    /// Exact-byte comparison instead of rewriting.
    pub check_only: bool,
}

/// A lock request.
pub struct LockRequest {
    /// Exact-byte comparison instead of updating.
    pub check_only: bool,
    /// Permit acquiring missing exact Git commits (I15).
    pub allow_network: bool,
}

/// The outcome of a lock operation.
pub struct LockResult {
    /// The canonical lock bytes.
    pub bytes: Vec<u8>,
    /// Whether the on-disk lock was rewritten.
    pub written: bool,
}

/// A checked-unit summary (§24.4).
#[derive(Debug, Clone)]
pub struct CheckedUnitSummary {
    /// The full generated Lean module name.
    pub lean_module: String,
    /// The number of declarations.
    pub declarations: usize,
}

/// One checked unit.
#[derive(Debug, Clone)]
pub struct CheckedUnit {
    /// The module name.
    pub module: String,
    /// The summary.
    pub summary: CheckedUnitSummary,
}

/// The artifacts of one built module.
#[derive(Debug, Clone)]
pub struct ModuleArtifacts {
    /// Build-relative artifact paths.
    pub paths: Vec<String>,
}

/// One built unit.
#[derive(Debug, Clone)]
pub struct BuiltUnit {
    /// The module name.
    pub module: String,
    /// Its artifacts.
    pub artifacts: ModuleArtifacts,
}

/// One verified unit.
#[derive(Debug, Clone)]
pub struct VerifiedUnit {
    /// The module name.
    pub module: String,
    /// The full generated Lean module name.
    pub lean_module: String,
}

/// A project result set (§24.4): always a set, never a singular unit.
pub struct ProjectResultSet<U> {
    /// The source ID.
    pub source_id: Kappa,
    /// The semantic ID.
    pub semantic_id: Kappa,
    /// The build ID, present after a build.
    pub build_id: Option<Kappa>,
    /// Units by module name.
    pub units: BTreeMap<String, U>,
}

/// A verified project (§24.4).
pub struct VerifiedProject {
    /// The source ID.
    pub source_id: Kappa,
    /// The semantic ID.
    pub semantic_id: Kappa,
    /// The build ID.
    pub build_id: Kappa,
    /// The attestation ID.
    pub attestation_id: Kappa,
    /// The published verified directory.
    pub root: Utf8PathBuf,
    /// Units by module name.
    pub units: BTreeMap<String, VerifiedUnit>,
}

/// A format result set.
pub struct FormatResultSet {
    /// Per module: was it already canonical?
    pub units: BTreeMap<String, bool>,
}

/// One rendered module inside a build.
pub struct RenderedModule {
    /// The source module name.
    pub module: String,
    /// The full generated Lean module name.
    pub lean_module: String,
    /// Every declaration installed by the generated module, frozen before
    /// foundation-sized core expression DAGs are released.
    pub declaration_names: Vec<String>,
    /// The generated Lean text.
    pub lean_text: String,
    /// The canonical LaTeX text.
    pub tex_text: String,
    /// The complete coverage record.
    pub coverage: Coverage,
    /// The module source map.
    pub map: SourceMap,
    /// Build-relative artifact paths.
    pub lean_path: String,
    /// The `.tex` path.
    pub tex_path: String,
}

/// A fully rendered build (§21.5).
pub struct RenderedBuild {
    /// The build ID.
    pub build_id: Kappa,
    /// Modules in sorted name order.
    pub modules: Vec<RenderedModule>,
    /// Every file of the build directory as `(relative path, bytes)`,
    /// manifest included.
    pub files: Vec<(String, Vec<u8>)>,
    /// The manifest.
    pub manifest: BuildManifest,
    /// The canonical manifest bytes.
    pub manifest_bytes: Vec<u8>,
}

/// One Lean module a host elaborates for a selection (§23.4 `lean-modules`).
pub(crate) struct LeanModule {
    /// `text-laws` or `runtime` for a shipped library module, `project` for
    /// a generated module of the selection.
    kind: &'static str,
    /// The source module name of a project module.
    module: Option<String>,
    /// The Lean module name.
    lean_module: String,
    /// The exact Lean text: for a project module, the bytes `build` writes
    /// at its `modules/` path.
    text: String,
    /// The axiom policies verification holds the module's declarations to
    /// (§22.6): its entries of [`crate::verify::policy::table`].
    policies: Vec<crate::verify::policy::Entry>,
}

/// The `lexlean/lean-modules/1` document: every Lean module a host
/// elaborates for a selection, in elaboration order, and the identities that
/// pin them (§23.4).
pub(crate) struct LeanModules {
    language: String,
    semantics_id: Kappa,
    source_id: Kappa,
    semantic_id: Kappa,
    build_id: Kappa,
    modules: Vec<LeanModule>,
}

impl LeanModules {
    /// The source module names of the project modules.
    pub(crate) fn project_modules(&self) -> BTreeSet<String> {
        self.modules
            .iter()
            .filter_map(|module| module.module.clone())
            .collect()
    }

    /// The source ID.
    pub(crate) fn source_id(&self) -> Kappa {
        self.source_id
    }

    /// The semantic ID.
    pub(crate) fn semantic_id(&self) -> Kappa {
        self.semantic_id
    }

    /// The build ID `build` publishes the same modules under.
    pub(crate) fn build_id(&self) -> Kappa {
        self.build_id
    }

    /// The canonical file bytes of the document.
    pub(crate) fn canonical_bytes(&self) -> Vec<u8> {
        let modules = self
            .modules
            .iter()
            .map(|module| {
                let mut row = vec![
                    ("kind", Json::Str(module.kind.to_owned())),
                    ("lean_module", Json::Str(module.lean_module.clone())),
                    (
                        "kappa",
                        Json::Str(Kappa::of(module.text.as_bytes()).label()),
                    ),
                    ("text", Json::Str(module.text.clone())),
                ];
                if let Some(name) = &module.module {
                    row.push(("module", Json::Str(name.clone())));
                }
                let policies = module
                    .policies
                    .iter()
                    .map(|entry| {
                        let mut policy = vec![
                            ("declaration", Json::Str(entry.name.clone())),
                            ("kind", Json::Str(entry.policy.kind().to_owned())),
                            (
                                "axioms",
                                Json::Arr(
                                    entry
                                        .policy
                                        .axioms()
                                        .iter()
                                        .cloned()
                                        .map(Json::Str)
                                        .collect(),
                                ),
                            ),
                            ("rule", Json::Str(entry.rule.token().to_owned())),
                        ];
                        if let crate::verify::policy::Rule::Model { members } = &entry.rule {
                            policy.push((
                                "members",
                                Json::Arr(members.iter().cloned().map(Json::Str).collect()),
                            ));
                        }
                        Json::object(policy)
                    })
                    .collect();
                row.push(("axiom_policies", Json::Arr(policies)));
                Json::object(row)
            })
            .collect();
        Json::object(vec![
            ("spec", Json::Str("lexlean/lean-modules/1".to_owned())),
            (
                "compiler",
                Json::object(vec![
                    ("version", Json::Str(crate::COMPILER_VERSION.to_owned())),
                    ("semantics_id", Json::Str(self.semantics_id.label())),
                ]),
            ),
            ("language", Json::Str(self.language.clone())),
            (
                "lean_toolchain",
                Json::Str(crate::LEAN_TOOLCHAIN.to_owned()),
            ),
            ("source_id", Json::Str(self.source_id.label())),
            ("semantic_id", Json::Str(self.semantic_id.label())),
            ("build_id", Json::Str(self.build_id.label())),
            ("modules", Json::Arr(modules)),
        ])
        .to_file_bytes()
    }
}

/// One module of a selection in canonical form (§23.4 `fmt --stdout`).
pub(crate) struct FormattedModule {
    /// The source module name.
    module: String,
    /// The project-relative source path.
    path: String,
    /// Whether the file already holds exactly `text`.
    canonical: bool,
    /// The canonical source, the bytes `fmt` writes at `path`.
    text: String,
}

/// The canonical source of a selection, as `lexlean fmt --stdout` prints it.
pub(crate) struct FormattedSources {
    modules: Vec<FormattedModule>,
}

impl FormattedSources {
    /// The source module names.
    pub(crate) fn module_names(&self) -> BTreeSet<String> {
        self.modules
            .iter()
            .map(|module| module.module.clone())
            .collect()
    }

    /// The canonical file bytes of the document.
    pub(crate) fn canonical_bytes(&self) -> Vec<u8> {
        let modules = self
            .modules
            .iter()
            .map(|module| {
                Json::object(vec![
                    ("module", Json::Str(module.module.clone())),
                    ("path", Json::Str(module.path.clone())),
                    ("canonical", Json::Bool(module.canonical)),
                    (
                        "kappa",
                        Json::Str(Kappa::of(module.text.as_bytes()).label()),
                    ),
                    ("text", Json::Str(module.text.clone())),
                ])
            })
            .collect();
        Json::object(vec![
            ("spec", Json::Str("lexlean/formatted-source/1".to_owned())),
            ("modules", Json::Arr(modules)),
        ])
        .to_file_bytes()
    }
}

/// The kinds of the output rows of a build manifest (§21.6), which are the
/// kinds `lexlean build --stdout --kind` selects among.
pub(crate) const BUILD_OUTPUT_KINDS: [&str; 7] = [
    "coverage",
    "declarations",
    "lean",
    "lexicon-closure",
    "map",
    "production-eligibility",
    "tex",
];

/// The output files of a build, as `lexlean build --stdout` prints them.
pub(crate) struct BuildFiles {
    source_id: Kappa,
    semantic_id: Kappa,
    build_id: Kappa,
    modules: BTreeSet<String>,
    /// The selected output rows of the manifest, in its order, each with
    /// the text `build` writes at the row's path.
    files: Vec<(FileRow, String)>,
}

impl BuildFiles {
    /// The source module names of the build.
    pub(crate) fn module_names(&self) -> BTreeSet<String> {
        self.modules.clone()
    }

    /// The source ID.
    pub(crate) fn source_id(&self) -> Kappa {
        self.source_id
    }

    /// The semantic ID.
    pub(crate) fn semantic_id(&self) -> Kappa {
        self.semantic_id
    }

    /// The build ID `build` publishes the same files under.
    pub(crate) fn build_id(&self) -> Kappa {
        self.build_id
    }

    /// The canonical file bytes of the document.
    pub(crate) fn canonical_bytes(&self) -> Vec<u8> {
        let files = self
            .files
            .iter()
            .map(|(row, text)| {
                Json::object(vec![
                    ("kind", Json::Str(row.kind.clone())),
                    ("path", Json::Str(row.path.clone())),
                    ("byte_length", Json::from_usize(row.byte_length)),
                    ("kappa", Json::Str(row.kappa.label())),
                    ("text", Json::Str(text.clone())),
                ])
            })
            .collect();
        Json::object(vec![
            ("spec", Json::Str("lexlean/build-files/1".to_owned())),
            ("source_id", Json::Str(self.source_id.label())),
            ("semantic_id", Json::Str(self.semantic_id.label())),
            ("build_id", Json::Str(self.build_id.label())),
            ("files", Json::Arr(files)),
        ])
        .to_file_bytes()
    }
}

fn file_row(kind: &str, path: &str, bytes: &[u8]) -> FileRow {
    FileRow {
        kind: kind.to_owned(),
        path: path.to_owned(),
        byte_length: bytes.len(),
        kappa: Kappa::of(bytes),
    }
}

/// Render the complete platform-independent build artifact set from a
/// checked project (§21.5, §21.6). No Lean process runs here (CL-05).
/// The printers recurse once per level of what the compile thread admitted,
/// so they run on a stack of the same size (§25.5).
pub fn render_build(
    project: &Project,
    checked: &CheckedProject,
) -> Result<RenderedBuild, LexLeanError> {
    crate::on_stack(
        project.config.limits.compile_stack_plan().stack_bytes,
        || render_build_inline(project, checked),
    )
}

#[allow(clippy::too_many_lines)]
fn render_build_inline(
    project: &Project,
    checked: &CheckedProject,
) -> Result<RenderedBuild, LexLeanError> {
    let mut modules = Vec::new();
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut outputs: Vec<FileRow> = Vec::new();
    let mut manifest_modules = Vec::new();

    // Every module's definitions, so a numeral whose expected type is a
    // document type definition from an imported module is ascribed at what
    // the definition unfolds to (§17.7).
    let aliases = crate::backend::lean::DocumentAliases::of_documents(
        checked.modules.values().map(|module| &module.document),
    );
    // §21.9: every declaration of a language-1.2 semantic module is named by
    // its content and the IDs of the project declarations it references.
    let declaration_rows = if project.config.language == "1.2" {
        let semantic: Vec<(&str, &crate::ir::semantic::SemanticModule)> = checked
            .modules
            .iter()
            .filter_map(|(name, module)| {
                module
                    .document
                    .semantic
                    .as_ref()
                    .map(|semantic| (name.as_str(), semantic))
            })
            .collect();
        crate::artifact::declaration_id::declaration_ids(
            crate::compiler_semantics_id_for(&project.config.language),
            &project.config.language,
            &semantic,
        )
    } else {
        BTreeMap::new()
    };
    let mut report_total: u64 = 0;
    for (name, checked_module) in &checked.modules {
        let lean_emitter = crate::backend::lean::render_module(
            checked_module,
            &checked.closure,
            &project.config.module_prefix,
            &aliases,
        )
        .map_err(LexLeanError::from_diagnostic)?;
        let tex_emitter = crate::backend::latex::render_module(checked_module, &checked.closure)
            .map_err(LexLeanError::from_diagnostic)?;
        let lean_module = checked_module.document.lean_module.clone();
        let module_path = lean_module.replace('.', "/");
        let lean_path = format!("modules/{module_path}.lean");
        let tex_path = format!("modules/{module_path}.tex");
        let map_path = format!("maps/{module_path}.map.json");
        let coverage_path = format!("coverage/{module_path}.coverage.json");
        let closure_path = format!("lexicons/{name}.closure.json");

        // The module source map over both artifacts (§20.3).
        let mut map = SourceMap {
            source_id: checked.source_id,
            semantic_id: checked.semantic_id,
            module: name.clone(),
            sources: vec![MapSource::File {
                id: 0,
                path: checked_module.document.source_path.clone(),
                kappa: checked_module.document.source_kappa,
            }],
            artifacts: vec![
                MapArtifact {
                    id: 0,
                    kind: ArtifactKind::Lean,
                    path: lean_path.clone(),
                },
                MapArtifact {
                    id: 1,
                    kind: ArtifactKind::Tex,
                    path: tex_path.clone(),
                },
            ],
            nodes: Vec::new(),
            mappings: Vec::new(),
        };
        lean_emitter.fold_into_map(&mut map, 0, 0);
        tex_emitter.fold_into_map(&mut map, 1, 0);

        let coverage = Coverage {
            module: name.clone(),
            source: checked_module.coverage_source.clone(),
            latex: tex_emitter.coverage_rows(),
            lean: lean_emitter.coverage_rows(),
        };
        let mut declaration_names: Vec<String> = checked_module
            .document
            .declarations()
            .into_iter()
            .map(|declaration| format!("{lean_module}.{}", declaration.lean_name))
            .collect();
        if let Some(core) = &checked_module.document.core {
            // A private constant has no name a command can write (its module
            // prefix is a numbered segment), so the audit covers it through
            // every declaration that uses it, as the library audits do
            // (§17.17, §18.9).
            declaration_names.extend(
                crate::backend::core::environment_declarations(core)
                    .map_err(LexLeanError::from_diagnostic)?
                    .into_iter()
                    .map(|declaration| declaration.name.clone())
                    .filter(|name| !name.starts_with("_private.")),
            );
        }
        if let Some(semantic) = &checked_module.document.semantic {
            // §17.12 (models): a model declaration is audited as every Lean
            // declaration it generates, never by its own name.
            declaration_names.extend(
                semantic
                    .generated_names_without(&checked_module.omitted)
                    .into_iter()
                    .map(|name| format!("{lean_module}.{name}")),
            );
        }
        // Output coverage closure is checked mechanically before anything
        // is published (§19.6, §20.5).
        if let Err(reason) =
            crate::backend::check_output_closure(lean_emitter.text(), &coverage.lean)
        {
            return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                code!("LLB6001"),
                format!("generated Lean for `{name}` has incomplete output coverage: {reason}"),
            )));
        }
        if let Err(reason) =
            crate::backend::check_output_closure(tex_emitter.text(), &coverage.latex)
        {
            return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                code!("LLB6002"),
                format!("canonical LaTeX for `{name}` has incomplete output coverage: {reason}"),
            )));
        }

        let closure_json = checked
            .closure
            .closure_json(name, &checked_module.visible)
            .to_file_bytes();
        let lean_bytes = lean_emitter.text().as_bytes().to_vec();
        let tex_bytes = tex_emitter.text().as_bytes().to_vec();
        let map_bytes = map.to_json().to_file_bytes();
        let coverage_bytes = coverage.to_json().to_file_bytes();

        outputs.push(file_row("lean", &lean_path, &lean_bytes));
        outputs.push(file_row("tex", &tex_path, &tex_bytes));
        outputs.push(file_row("map", &map_path, &map_bytes));
        outputs.push(file_row("coverage", &coverage_path, &coverage_bytes));
        outputs.push(file_row("lexicon-closure", &closure_path, &closure_json));
        files.push((lean_path.clone(), lean_bytes));
        files.push((tex_path.clone(), tex_bytes));
        files.push((map_path, map_bytes));
        files.push((coverage_path, coverage_bytes));
        files.push((closure_path, closure_json));
        // §17.13: the eligibility of every production root is a build
        // artifact, so the closure, effects, and dispositions that admitted
        // a root are content-addressed evidence beside the generated code.
        if let Some(report) = &checked_module.production {
            let production_path = format!("production/{module_path}.eligibility.json");
            let production_bytes = report.to_file_bytes();
            // The analysis refuses a report beyond the limit by the same
            // length, that of `to_file_bytes`, so `check` and `build` cross
            // the limit at the same byte; this is the report as written. Like
            // an artifact declaration, it materializes bytes beyond the
            // sources, and counts toward `max_total_source_bytes` (§17.12
            // rule 2).
            report_total = report_total.saturating_add(production_bytes.len() as u64);
            if report_total > project.config.limits.max_total_source_bytes {
                return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLS8002"),
                    format!(
                        "max_total_source_bytes exceeded: configured {}, the production-eligibility reports of the project are {report_total} bytes once module `{name}` has written its {}",
                        project.config.limits.max_total_source_bytes,
                        production_bytes.len()
                    ),
                )));
            }
            outputs.push(file_row(
                "production-eligibility",
                &production_path,
                &production_bytes,
            ));
            files.push((production_path, production_bytes));
        }

        if let Some(rows) = declaration_rows.get(name) {
            let declarations_path = format!("declarations/{module_path}.json");
            let declarations_bytes =
                crate::artifact::declaration_id::declarations_json(name, rows).to_file_bytes();
            outputs.push(file_row(
                "declarations",
                &declarations_path,
                &declarations_bytes,
            ));
            files.push((declarations_path, declarations_bytes));
        }

        manifest_modules.push(ModuleRow {
            module: name.clone(),
            lean_module: lean_module.clone(),
            source_path: checked_module.document.source_path.clone(),
            origin: checked_module.document.origin.clone(),
        });
        modules.push(RenderedModule {
            module: name.clone(),
            lean_module,
            declaration_names,
            lean_text: lean_emitter.text().to_owned(),
            tex_text: tex_emitter.text().to_owned(),
            coverage,
            map,
            lean_path,
            tex_path,
        });
    }

    let mut inputs: Vec<FileRow> = Vec::new();
    inputs.push(file_row(
        "project-config",
        &project.config_name,
        project.config.canonical_toml().as_bytes(),
    ));
    inputs.push(file_row(
        "lock",
        &project.config.lockfile,
        &checked.canonical_lock,
    ));
    for (path, byte_length, kappa) in &checked.artifacts {
        inputs.push(FileRow {
            kind: "model-artifact".to_owned(),
            path: path.clone(),
            byte_length: *byte_length,
            kappa: *kappa,
        });
    }
    for (name, checked_module) in &checked.modules {
        let _ = name;
        inputs.push(file_row(
            "source",
            &checked_module.document.source_path,
            checked_module.normalized.as_bytes(),
        ));
    }
    for package in &checked.closure.packages {
        // A lexicon input row names where the package came from (§21.6):
        // the configured project-relative path for path packages,
        // `embedded` for builtin packages, and the pinned Git coordinate
        // (`git:<url>#<revision>/<subdirectory>`) otherwise.
        let path = project
            .config
            .lexicon_sources
            .iter()
            .find(|source| source.package() == package.id)
            .map_or_else(
                || "embedded".to_owned(),
                |source| match source {
                    crate::config::LexiconSource::Builtin { .. } => "embedded".to_owned(),
                    crate::config::LexiconSource::Path { path, .. } => path.clone(),
                    crate::config::LexiconSource::Git {
                        url,
                        revision,
                        subdirectory,
                        ..
                    } => format!("git:{url}#{revision}/{subdirectory}"),
                },
            );
        inputs.push(FileRow {
            kind: "lexicon".to_owned(),
            path,
            byte_length: package.total_bytes,
            kappa: package.tree_kappa,
        });
    }

    let this_build_id = build_id(checked.source_id, checked.semantic_id);
    let manifest = BuildManifest {
        language: project.config.language.clone(),
        compiler_version: crate::COMPILER_VERSION.to_owned(),
        semantics_id: crate::compiler_semantics_id_for(&project.config.language),
        project: project.config.name.clone(),
        source_id: checked.source_id,
        semantic_id: checked.semantic_id,
        build_id: this_build_id,
        selection: checked.modules.keys().cloned().collect(),
        modules: manifest_modules,
        inputs,
        outputs,
    };
    let manifest_bytes = manifest.to_json().to_file_bytes();
    files.push(("manifest.json".to_owned(), manifest_bytes.clone()));

    Ok(RenderedBuild {
        build_id: this_build_id,
        modules,
        files,
        manifest,
        manifest_bytes,
    })
}

/// A host filesystem or platform failure under the project (§23.6 exit 3):
/// never a language error and never blamed on the input.
fn host_failure(message: impl Into<String>) -> LexLeanError {
    LexLeanError::from_diagnostic(Diagnostic::new(code!("LLV7010"), message))
}

/// The held project mutation lock (§21.8). Dropping it releases the lock.
pub(crate) struct MutationGuard {
    _file: std::fs::File,
}

/// Acquire the project mutation lock at `<build_root>/.lock` (§21.8). The
/// build root's components are checked for symlinks first (§25.1).
#[cfg(not(target_os = "wasi"))]
fn acquire_lock(project: &Project) -> Result<MutationGuard, LexLeanError> {
    use fs4::fs_std::FileExt;
    let build_root = project
        .confined_creatable(&project.config.build_root)
        .map_err(LexLeanError::from_diagnostic)?;
    std::fs::create_dir_all(build_root.as_std_path()).map_err(|io_error| {
        host_failure(format!(
            "{}: cannot create the build root: {io_error}",
            project.config.build_root
        ))
    })?;
    let lock_relative = format!("{}/.lock", project.config.build_root);
    let lock_path = project
        .confined_creatable(&lock_relative)
        .map_err(LexLeanError::from_diagnostic)?;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(lock_path.as_std_path())
        .map_err(|io_error| host_failure(format!("{lock_relative}: {io_error}")))?;
    file.lock_exclusive()
        .map_err(|io_error| host_failure(format!("{lock_relative}: {io_error}")))?;
    Ok(MutationGuard { _file: file })
}

/// WASI has no file lock, and a WASI host may share its directories with
/// other processes, so a command that changes the project is refused there
/// before it touches anything rather than run without the lock (§8.3, §21.8).
#[cfg(target_os = "wasi")]
fn acquire_lock(project: &Project) -> Result<MutationGuard, LexLeanError> {
    Err(host_failure(format!(
        "{}/.lock: this host has no file lock, so it runs no command that changes the project",
        project.config.build_root
    )))
}

/// Publish a rendered build atomically at its content-addressed path
/// (§21.5, §21.8): staging, fsync, validate-before-reuse, rename.
pub fn publish_build(
    project: &Project,
    build: &RenderedBuild,
) -> Result<Utf8PathBuf, LexLeanError> {
    let guard = acquire_lock(project)?;
    publish_build_locked(project, build, &guard)
}

/// [`publish_build`] under an already-held mutation lock, so a caller such
/// as `verify` holds one lock across build publication and verification.
fn publish_build_locked(
    project: &Project,
    build: &RenderedBuild,
    guard: &MutationGuard,
) -> Result<Utf8PathBuf, LexLeanError> {
    publish_tree(project, "build", build.build_id.hex(), &build.files, guard)
}

/// Publish `files` atomically at `<build_root>/<area>/<name>`, a
/// content-addressed directory (§21.8): staging, fsync, validate-before-reuse,
/// rename. The build directory and the production bundle (§24.7) share it.
fn publish_tree(
    project: &Project,
    area: &str,
    name: &str,
    files: &[(String, Vec<u8>)],
    _guard: &MutationGuard,
) -> Result<Utf8PathBuf, LexLeanError> {
    let build_root_relative = format!("{}/{area}", project.config.build_root);
    let build_root = project
        .confined_creatable(&build_root_relative)
        .map_err(LexLeanError::from_diagnostic)?;
    std::fs::create_dir_all(build_root.as_std_path()).map_err(|io_error| {
        LexLeanError::from_diagnostic(Diagnostic::new(
            code!("LLB6003"),
            format!("{build_root_relative}: {io_error}"),
        ))
    })?;
    let target_relative = format!("{build_root_relative}/{name}");
    let target = build_root.join(name);
    if std::fs::symlink_metadata(target.as_std_path()).is_ok() {
        // Existing content-addressed output is reused only after every
        // file validates against the new manifest and no extra file is
        // present (§21.8); a symlinked
        // output is never followed (§25.1).
        project
            .confined_dir(&target_relative)
            .map_err(LexLeanError::from_diagnostic)?;
        for (relative, bytes) in files {
            let existing = std::fs::read(target.join(relative).as_std_path());
            match existing {
                Ok(found) if found == *bytes => {}
                _ => {
                    return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                        code!("LLB6003"),
                        format!(
                            "existing {area} directory {target_relative} does not validate against the manifest at `{relative}`; refusing to overwrite unexplained bytes"
                        ),
                    )));
                }
            }
        }
        let expected: BTreeSet<&str> = files
            .iter()
            .map(|(relative, _)| relative.as_str())
            .collect();
        for entry in walkdir::WalkDir::new(target.as_std_path())
            .into_iter()
            .flatten()
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let relative = entry
                .path()
                .strip_prefix(target.as_std_path())
                .map(|path| path.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default();
            if !expected.contains(relative.as_str()) {
                return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLB6003"),
                    format!(
                        "existing {area} directory {target_relative} holds the unexplained extra file `{relative}`; refusing to reuse it"
                    ),
                )));
            }
        }
        return Ok(target);
    }
    let staging = tempfile::Builder::new()
        .prefix(".staging-")
        .tempdir_in(build_root.as_std_path())
        .map_err(|io_error| {
            LexLeanError::from_diagnostic(Diagnostic::new(
                code!("LLB6003"),
                format!("staging: {io_error}"),
            ))
        })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(staging.path(), std::fs::Permissions::from_mode(0o700));
    }
    for (relative, bytes) in files {
        let destination = staging.path().join(relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).map_err(|io_error| {
                LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLB6003"),
                    format!("staging {relative}: {io_error}"),
                ))
            })?;
        }
        // Create-new semantics for staging files (§25.1).
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        let mut file = options.open(&destination).map_err(|io_error| {
            LexLeanError::from_diagnostic(Diagnostic::new(
                code!("LLB6003"),
                format!("staging {relative}: {io_error}"),
            ))
        })?;
        use std::io::Write;
        file.write_all(bytes)
            .and_then(|()| file.sync_all())
            .map_err(|io_error| {
                LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLB6003"),
                    format!("staging {relative}: {io_error}"),
                ))
            })?;
    }
    let staged = staging.keep();
    std::fs::rename(&staged, target.as_std_path()).map_err(|io_error| {
        let _ = std::fs::remove_dir_all(&staged);
        LexLeanError::from_diagnostic(Diagnostic::new(
            code!("LLB6003"),
            format!("publishing {target_relative}: {io_error}"),
        ))
    })?;
    crate::artifact::fsync_dir(build_root.as_std_path());
    Ok(target)
}

/// Copy a directory tree (regular files and directories only; symlinks
/// and special files are skipped because every consumer rejects them
/// anyway) for the formatter's scratch project.
fn copy_tree(from: &Utf8Path, to: &Utf8Path, shown: &str) -> Result<(), LexLeanError> {
    for entry in walkdir::WalkDir::new(from.as_std_path())
        .follow_links(false)
        .sort_by_file_name()
    {
        let entry = entry.map_err(|walk_error| {
            host_failure(format!(
                "fmt staging {shown}: {}",
                walk_error
                    .io_error()
                    .map_or_else(|| "walk failure".to_owned(), ToString::to_string)
            ))
        })?;
        let relative = entry.path().strip_prefix(from.as_std_path()).map_err(|_| {
            host_failure(format!("fmt staging {shown}: a walked entry left its root"))
        })?;
        let destination = to.as_std_path().join(relative);
        let file_type = entry.file_type();
        if file_type.is_dir() {
            std::fs::create_dir_all(&destination)
                .map_err(|io_error| host_failure(format!("fmt staging {shown}: {io_error}")))?;
        } else if file_type.is_file() {
            if let Some(parent) = destination.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|io_error| host_failure(format!("fmt staging {shown}: {io_error}")))?;
            }
            std::fs::copy(entry.path(), &destination)
                .map_err(|io_error| host_failure(format!("fmt staging {shown}: {io_error}")))?;
        }
    }
    Ok(())
}

impl Engine {
    /// Load a project from its configuration file (§24.1).
    pub fn load(project_file: &Utf8Path) -> Result<Self, LexLeanError> {
        Ok(Self {
            project: Project::load(project_file)?,
        })
    }

    /// The loaded project.
    #[must_use]
    pub(crate) fn project(&self) -> &Project {
        &self.project
    }

    /// Enforce `limits.max_diagnostics` on a failure (§10.2).
    fn bound<T>(&self, phase: &str, result: Result<T, LexLeanError>) -> Result<T, LexLeanError> {
        result.map_err(|mut error| {
            // Every diagnostic a project command emits carries a primary
            // location (§20.1). A failure that concerns no finer range is
            // anchored at the start of the file it concerns: lock-structure
            // failures at the lock file, everything else at the project
            // configuration whose settings select the toolchain, limits,
            // packages, and workspace the failure is about.
            for diagnostic in &mut error.diagnostics {
                if diagnostic.primary.is_none() {
                    let anchor = if diagnostic.code.as_str() == "LLC0102" {
                        self.project.config.lockfile.as_str()
                    } else {
                        self.project.config_name.as_str()
                    };
                    diagnostic.primary = Some(crate::diagnostic::Span::whole_file(anchor));
                }
            }
            error.bounded(self.project.config.limits.max_diagnostics, phase)
        })
    }

    /// Update or check the lock (§23.4).
    pub fn lock(&self, request: LockRequest) -> Result<LockResult, LexLeanError> {
        self.bound("lock", self.lock_inner(request))
    }

    fn lock_inner(&self, request: LockRequest) -> Result<LockResult, LexLeanError> {
        if request.check_only && request.allow_network {
            return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                code!("LLC0001"),
                "--check and --allow-network are mutually exclusive",
            )));
        }
        if request.check_only {
            // `lock --check` requires canonical bytes of both the lock and
            // the configuration (§10.1, §11.1); nothing is written.
            let canonical_config = self.project.config.canonical_toml();
            if self.project.config_bytes != canonical_config.as_bytes() {
                return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLC0101"),
                    format!(
                        "{} is not in canonical serialization; `lock --check` requires canonical configuration bytes (§10.1)",
                        self.project.config_name
                    ),
                )));
            }
            let (lock, _packages) =
                compute_lock(&self.project, false).map_err(LexLeanError::from_diagnostics)?;
            let bytes = lock.canonical_bytes();
            let existing = crate::lock::read_lock_bytes(&self.project)
                .map_err(LexLeanError::from_diagnostic)?;
            if existing != bytes {
                // §10.5: a source package that is not the one the lock pins
                // is named with both digests, not called a stale lock.
                if let Ok(committed) =
                    crate::lock::parse_lock(&self.project.config.lockfile, &existing)
                {
                    crate::source_package::check_pins(
                        &committed.source_packages,
                        &lock.source_packages,
                    )
                    .map_err(LexLeanError::from_diagnostics)?;
                }
                return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLC0102"),
                    format!(
                        "{} is stale or noncanonical; run `lexlean lock`",
                        self.project.config.lockfile
                    ),
                )));
            }
            return Ok(LockResult {
                bytes,
                written: false,
            });
        }
        // The whole update, acquisition included, runs under the mutation
        // lock (§21.8).
        let _guard = acquire_lock(&self.project)?;
        let (lock, _packages) = compute_lock(&self.project, request.allow_network)
            .map_err(LexLeanError::from_diagnostics)?;
        let bytes = lock.canonical_bytes();
        let lock_path = self
            .project
            .confined_creatable(&self.project.config.lockfile)
            .map_err(LexLeanError::from_diagnostic)?;
        if std::fs::symlink_metadata(lock_path.as_std_path()).is_ok() {
            let existing = crate::lock::read_lock_bytes(&self.project)
                .map_err(LexLeanError::from_diagnostic)?;
            if existing == bytes {
                return Ok(LockResult {
                    bytes,
                    written: false,
                });
            }
        }
        // Atomic write beside the target with ordinary file permissions.
        let parent = lock_path
            .parent()
            .map(Utf8Path::to_path_buf)
            .unwrap_or_else(|| self.project.root.clone());
        let lockfile = &self.project.config.lockfile;
        let mut temp = tempfile::NamedTempFile::new_in(parent.as_std_path())
            .map_err(|io_error| host_failure(format!("{lockfile}: staging: {io_error}")))?;
        use std::io::Write;
        temp.write_all(&bytes)
            .and_then(|()| temp.as_file().sync_all())
            .map_err(|io_error| host_failure(format!("{lockfile}: staging: {io_error}")))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(temp.path(), std::fs::Permissions::from_mode(0o644))
                .map_err(|io_error| host_failure(format!("{lockfile}: staging: {io_error}")))?;
        }
        temp.persist(lock_path.as_std_path())
            .map_err(|persist_error| {
                host_failure(format!("{lockfile}: publish: {}", persist_error.error))
            })?;
        Ok(LockResult {
            bytes,
            written: true,
        })
    }

    fn checked(&self, selection: &Selection) -> Result<(CheckedProject, Lock), LexLeanError> {
        self.checked_over(selection, &BTreeMap::new())
    }

    /// [`Self::checked`] with the bytes of some of the project's own modules
    /// given in place of their files (`link::check_project_over`).
    fn checked_over(
        &self,
        selection: &Selection,
        overlay: &BTreeMap<String, Vec<u8>>,
    ) -> Result<(CheckedProject, Lock), LexLeanError> {
        self.checked_resuming(selection, overlay, None)
    }

    /// [`Self::checked_over`], resuming the check `resume` keeps (`serve`).
    fn checked_resuming(
        &self,
        selection: &Selection,
        overlay: &BTreeMap<String, Vec<u8>>,
        resume: Option<&mut crate::link::Resume>,
    ) -> Result<(CheckedProject, Lock), LexLeanError> {
        let (lock, packages) =
            read_current_lock(&self.project).map_err(LexLeanError::from_diagnostics)?;
        CHECKS.with(|checks| checks.set(checks.get() + 1));
        let checked = crate::link::check_project_resuming(
            &self.project,
            selection,
            &lock,
            packages,
            overlay,
            resume,
        )?;
        Ok((checked, lock))
    }

    /// The canonical source of a selection as `lexlean fmt --stdout` prints
    /// it (§23.4): the text `fmt` writes for each module, proved as `fmt`
    /// proves it, with no lock and no write, so it runs where `fmt` is
    /// refused (§8.3). It is not an [`Engine`] method of §24.1; the CLI is
    /// its one caller.
    pub(crate) fn formatted(
        &self,
        selection: &Selection,
    ) -> Result<FormattedSources, LexLeanError> {
        self.bound("fmt", self.formatted_inner(selection))
    }

    fn formatted_inner(&self, selection: &Selection) -> Result<FormattedSources, LexLeanError> {
        let raw_bytes = |relative: &str| -> Result<Vec<u8>, LexLeanError> {
            let path = self
                .project
                .confined_file(relative)
                .map_err(LexLeanError::from_diagnostic)?;
            std::fs::read(path.as_std_path())
                .map_err(|io_error| host_failure(format!("{relative}: {io_error}")))
        };
        // What `fmt` does in its scratch copy is done here over the files:
        // every module of the project is NFC/LF-normalized first (the part
        // of formatting that precedes parsing, §23.5), the project is
        // checked as normalized (the "before" IR), and then with the
        // canonical text (the "after" IR).
        let mut overlay: BTreeMap<String, Vec<u8>> = BTreeMap::new();
        for relative in self
            .project
            .all_modules()
            .map_err(LexLeanError::from_diagnostics)?
            .values()
        {
            let bytes = raw_bytes(relative)?;
            let normalized = crate::source::normalize::normalize(relative, &bytes, true)
                .map_err(LexLeanError::from_diagnostics)?;
            if normalized.text.as_bytes() != bytes.as_slice() {
                overlay.insert(relative.clone(), normalized.text.into_bytes());
            }
        }
        let (before, _lock) = self.checked_over(selection, &overlay)?;
        let mut modules: Vec<FormattedModule> = Vec::new();
        let mut rewritten = false;
        for (name, module) in &before.modules {
            // A module of a source package is the package's file (§10.5).
            if module.document.origin.is_some() {
                continue;
            }
            let canonical = crate::fmt::canonical_source(module, &before.closure)
                .map_err(LexLeanError::from_diagnostic)?;
            let raw = raw_bytes(&module.document.source_path)?;
            let already = raw == canonical.as_bytes();
            if !already {
                rewritten = true;
                overlay.insert(
                    module.document.source_path.clone(),
                    canonical.clone().into_bytes(),
                );
            }
            modules.push(FormattedModule {
                module: name.clone(),
                path: module.document.source_path.clone(),
                canonical: already,
                text: canonical,
            });
        }
        if rewritten {
            match self.checked_over(selection, &overlay) {
                Ok((after, _)) => {
                    if before.semantic_id != after.semantic_id {
                        return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                            code!("LLI9001"),
                            "phase fmt: formatting did not preserve linked IR; nothing was printed",
                        )));
                    }
                    // The canonical text must itself be a fixed point.
                    for (name, module) in &after.modules {
                        if module.document.origin.is_some() {
                            continue;
                        }
                        let again = crate::fmt::canonical_source(module, &after.closure)
                            .map_err(LexLeanError::from_diagnostic)?;
                        if again != module.normalized {
                            return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                                code!("LLI9001"),
                                format!(
                                    "phase fmt: the canonical text of `{name}` is not a formatting fixed point; nothing was printed"
                                ),
                            )));
                        }
                    }
                }
                Err(error) => {
                    return Err(LexLeanError::from_diagnostic(
                        Diagnostic::new(
                            code!("LLI9001"),
                            "phase fmt: the canonical rewrite does not re-check; nothing was printed",
                        )
                        .with_note(format!("{error}")),
                    ));
                }
            }
        }
        Ok(FormattedSources { modules })
    }

    /// The output files of a build of a selection as `lexlean build --stdout`
    /// prints them (§23.4): the `check` pipeline and [`render_build`], with no
    /// lock and no publication, so it runs where `build` is refused (§8.3).
    /// `kinds` selects output rows of the manifest by kind; empty selects
    /// them all. It is not an [`Engine`] method of §24.1; the CLI is its one
    /// caller.
    pub(crate) fn build_files(
        &self,
        request: &BuildRequest,
        kinds: &BTreeSet<String>,
    ) -> Result<BuildFiles, LexLeanError> {
        self.bound("build", self.build_files_inner(request, kinds))
    }

    fn build_files_inner(
        &self,
        request: &BuildRequest,
        kinds: &BTreeSet<String>,
    ) -> Result<BuildFiles, LexLeanError> {
        let (checked, _lock) = self.checked(&request.selection)?;
        let rendered = render_build(&self.project, &checked)?;
        let by_path: BTreeMap<&str, &[u8]> = rendered
            .files
            .iter()
            .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
            .collect();
        let mut files: Vec<(FileRow, String)> = Vec::new();
        for row in &rendered.manifest.outputs {
            if !kinds.is_empty() && !kinds.contains(&row.kind) {
                continue;
            }
            let text = by_path
                .get(row.path.as_str())
                .and_then(|bytes| std::str::from_utf8(bytes).ok())
                .ok_or_else(|| {
                    LexLeanError::from_diagnostic(Diagnostic::new(
                        code!("LLI9001"),
                        format!(
                            "phase build: the output `{}` of the manifest is not a UTF-8 file of the build",
                            row.path
                        ),
                    ))
                })?;
            files.push((row.clone(), text.to_owned()));
        }
        // The order the manifest is written in: by kind, then path (§21.6).
        files.sort_by(|left, right| left.0.cmp(&right.0));
        Ok(BuildFiles {
            source_id: checked.source_id,
            semantic_id: checked.semantic_id,
            build_id: rendered.build_id,
            modules: checked.modules.keys().cloned().collect(),
            files,
        })
    }

    /// The entries of the project's lexicon as `lexlean lexicon` prints them
    /// (§23.4): the packages the current lock pins, read as `check` reads
    /// them, with no module checked, no lock taken, and nothing written.
    /// `ids` selects entries by qualified ID and `search` by a text their
    /// qualified ID or a form's surface contains; an entry must satisfy both.
    /// It is not an [`Engine`] method of §24.1; the CLI is its one caller.
    pub(crate) fn lexicon(
        &self,
        ids: &BTreeSet<String>,
        search: Option<&str>,
    ) -> Result<Vec<u8>, LexLeanError> {
        self.bound("lexicon", self.lexicon_inner(ids, search))
    }

    fn lexicon_inner(
        &self,
        ids: &BTreeSet<String>,
        search: Option<&str>,
    ) -> Result<Vec<u8>, LexLeanError> {
        use crate::lexicon::entry::{Associativity, Channel};
        let (_lock, mut packages) =
            read_current_lock(&self.project).map_err(LexLeanError::from_diagnostics)?;
        packages.sort_by(|left, right| left.id.cmp(&right.id));
        let mut found: BTreeSet<&str> = BTreeSet::new();
        let mut entries: Vec<Json> = Vec::new();
        for package in &packages {
            for entry in package.entries.values() {
                let qualified = format!("{}::{}", package.id, entry.id);
                if let Some(wanted) = ids.get(&qualified) {
                    found.insert(wanted.as_str());
                } else if !ids.is_empty() {
                    continue;
                }
                let matches = match search {
                    None => true,
                    Some(text) => {
                        qualified.contains(text)
                            || entry.forms.iter().any(|form| form.surface.contains(text))
                    }
                };
                if !matches {
                    continue;
                }
                let forms = entry
                    .forms
                    .iter()
                    .map(|form| {
                        Json::object(vec![
                            ("id", Json::Str(form.id.clone())),
                            (
                                "channel",
                                Json::Str(
                                    match form.channel {
                                        Channel::Text => "text",
                                        Channel::Math => "math",
                                        Channel::Both => "both",
                                    }
                                    .to_owned(),
                                ),
                            ),
                            ("surface", Json::Str(form.surface.clone())),
                            ("canonical_source", Json::Bool(form.canonical_source)),
                            (
                                "features",
                                Json::Arr(form.features.iter().cloned().map(Json::Str).collect()),
                            ),
                        ])
                    })
                    .collect();
                let mut row = vec![
                    ("id", Json::Str(qualified)),
                    ("package", Json::Str(package.id.clone())),
                    ("version", Json::Str(package.version.clone())),
                    ("entry", Json::Str(entry.id.clone())),
                    ("category", Json::Str(entry.category.as_str().to_owned())),
                    ("frame", Json::Str(entry.frame.as_str().to_owned())),
                    ("surface_arity", Json::Int(i64::from(entry.surface_arity))),
                    ("forms", Json::Arr(forms)),
                ];
                if let Some(signature) = &entry.signature_canonical {
                    row.push(("signature", Json::Str(signature.clone())));
                }
                if let Some(kappa) = &entry.signature_hash {
                    row.push(("signature_kappa", Json::Str(kappa.label())));
                }
                if let Some(precedence) = entry.precedence {
                    row.push(("precedence", Json::Int(i64::from(precedence))));
                }
                if let Some(associativity) = entry.associativity {
                    row.push((
                        "associativity",
                        Json::Str(
                            match associativity {
                                Associativity::Left => "left",
                                Associativity::Right => "right",
                                Associativity::None => "none",
                            }
                            .to_owned(),
                        ),
                    ));
                }
                entries.push(Json::object(row));
            }
        }
        if let Some(missing) = ids.iter().find(|id| !found.contains(id.as_str())) {
            return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                code!("LLC0001"),
                format!(
                    "`{missing}` is not an entry of the project's lexicon; an entry is named `<package>::<entry>`"
                ),
            )));
        }
        let packages = packages
            .iter()
            .map(|package| {
                Json::object(vec![
                    ("id", Json::Str(package.id.clone())),
                    ("version", Json::Str(package.version.clone())),
                    ("manifest_kappa", Json::Str(package.manifest_kappa.label())),
                    ("tree_kappa", Json::Str(package.tree_kappa.label())),
                ])
            })
            .collect();
        Ok(Json::object(vec![
            ("spec", Json::Str("lexlean/lexicon-entries/1".to_owned())),
            ("packages", Json::Arr(packages)),
            ("entries", Json::Arr(entries)),
        ])
        .to_file_bytes())
    }

    /// The checked project for reading only. Inside [`share_checks`] one
    /// check of a project and selection is shared by every reader: the
    /// files cannot change between the facets of one `serve` request
    /// (§23.4), so the second reader gets what the first computed.
    pub(crate) fn checked_shared(
        &self,
        selection: &Selection,
    ) -> Result<std::rc::Rc<(CheckedProject, Lock)>, LexLeanError> {
        let key = (
            self.project.root.clone(),
            Kappa::of(format!("{:?}", self.project).as_bytes()),
            selection.clone(),
        );
        let held = SHARED.with(|shared| {
            shared.borrow().as_ref().and_then(|rows| {
                rows.iter()
                    .find(|(row, _)| *row == key)
                    .map(|(_, checked)| std::rc::Rc::clone(checked))
            })
        });
        if let Some(checked) = held {
            return Ok(checked);
        }
        ASKED.with(|asked| asked.set(asked.get() + 1));
        let sharing = SHARED.with(|shared| shared.borrow().is_some());
        if !sharing {
            return Ok(std::rc::Rc::new(self.checked(selection)?));
        }
        // Recorded from the filesystem root: a check also reads beyond the
        // project's own directory (a workspace's source packages, §10.5).
        let root = self
            .project
            .root
            .as_std_path()
            .ancestors()
            .last()
            .unwrap_or_else(|| self.project.root.as_std_path())
            .to_path_buf();
        // A check kept from an earlier request, while what it read holds.
        let mut stale: Option<KeptCheck> = None;
        let kept = KEPT.with(|kept| {
            let mut kept = kept.borrow_mut();
            let at = kept.iter().position(|entry| entry.key == key)?;
            let entry = kept.remove(at);
            // The source roots are walked again, which notes the listing
            // afresh; a module that appeared or went is another question.
            let holds = crate::observe::still_holds(&entry.root, &entry.observed) && {
                let (walked, now) =
                    crate::observe::record(&entry.root, || self.project.all_modules());
                walked.is_ok() && now.listed == entry.observed.listed
            };
            if holds {
                Some(entry)
            } else {
                stale = Some(entry);
                None
            }
        });
        let checked = if let Some(entry) = kept {
            crate::observe::replay(&entry.root, &entry.observed);
            let checked = std::rc::Rc::clone(&entry.checked);
            KEPT.with(|kept| kept.borrow_mut().push(entry));
            checked
        } else {
            // A kept check that no longer holds is resumed after the
            // longest prefix of its module order that is unchanged; its
            // modules are moved out of its project, which nothing else
            // holds once the request that asked for it is answered.
            let mut resume = match stale {
                Some(entry) => {
                    let mut resume = entry.resume;
                    resume.modules = std::rc::Rc::try_unwrap(entry.checked)
                        .map(|(checked, _lock)| checked.modules)
                        .unwrap_or_default();
                    resume
                }
                None => crate::link::Resume::new(root.clone()),
            };
            let (result, observed) = crate::observe::record(&root, || {
                self.checked_resuming(selection, &BTreeMap::new(), Some(&mut resume))
            });
            LINKED.with(|linked| linked.set(linked.get() + resume.linked));
            // On an error nothing is kept, so the next check links every
            // module.
            let checked = std::rc::Rc::new(result?);
            KEPT.with(|kept| {
                let mut kept = kept.borrow_mut();
                kept.push(KeptCheck {
                    key: key.clone(),
                    root,
                    observed,
                    checked: std::rc::Rc::clone(&checked),
                    resume,
                });
                if kept.len() > KEPT_CHECKS {
                    kept.remove(0);
                }
            });
            checked
        };
        SHARED.with(|shared| {
            if let Some(rows) = shared.borrow_mut().as_mut() {
                rows.push((key, std::rc::Rc::clone(&checked)));
            }
        });
        Ok(checked)
    }

    /// Check a selection through linked IR; no build artifacts (§23.4).
    pub fn check(
        &self,
        request: CheckRequest,
    ) -> Result<ProjectResultSet<CheckedUnit>, LexLeanError> {
        self.bound("check", self.check_inner(&request))
    }

    /// Obtain the stable semantic snapshot (§24.1, Task 3).
    pub fn snapshot(
        &self,
        request: CheckRequest,
    ) -> Result<crate::artifact::snapshot::SemanticSnapshot, LexLeanError> {
        self.bound("snapshot", self.snapshot_inner(&request))
    }

    fn snapshot_inner(
        &self,
        request: &CheckRequest,
    ) -> Result<crate::artifact::snapshot::SemanticSnapshot, LexLeanError> {
        let shared = self.checked_shared(&request.selection)?;
        let (checked, _lock) = &*shared;
        Ok(crate::artifact::snapshot::SemanticSnapshot::from_checked(
            checked,
            &self.project.config.language,
            crate::compiler_semantics_id_for(&self.project.config.language),
        ))
    }

    /// The Lean modules of a selection as `lexlean lean-modules` prints them
    /// (§23.4): the `check` pipeline and [`render_build`], with no lock and
    /// no publication, so it runs where `build` is refused (§8.3). It is not
    /// an [`Engine`] method of §24.1; the CLI is its one caller.
    pub(crate) fn lean_modules(&self, request: &BuildRequest) -> Result<LeanModules, LexLeanError> {
        self.bound("lean-modules", self.lean_modules_inner(request))
    }

    fn lean_modules_inner(&self, request: &BuildRequest) -> Result<LeanModules, LexLeanError> {
        let shared = self.checked_shared(&request.selection)?;
        let (checked, _lock) = &*shared;
        let rendered = render_build(&self.project, checked)?;
        let mut modules: Vec<LeanModule> = Vec::new();
        // The shipped libraries the generated modules import come first, in
        // the order verification compiles them (§22.3): the text laws, then
        // the runtime closed under its own imports, leaving out a runtime
        // module the project generates itself (the runtime's own project).
        if rendered
            .modules
            .iter()
            .any(|module| crate::text_laws::imports_laws(&module.lean_text))
        {
            for file in crate::text_laws::stage().map_err(LexLeanError::from_diagnostic)? {
                modules.push(LeanModule {
                    kind: "text-laws",
                    module: None,
                    lean_module: file.module,
                    text: file.text,
                    policies: Vec::new(),
                });
            }
        }
        let mut runtime = crate::backend::runtime::imported_by(
            rendered
                .modules
                .iter()
                .map(|module| module.lean_text.as_str()),
        )
        .map_err(LexLeanError::from_diagnostic)?;
        runtime.retain(|library| {
            !rendered
                .modules
                .iter()
                .any(|module| module.lean_module == library.name)
        });
        // The table verification's policy stage evaluates, by module.
        let mut policies: BTreeMap<String, Vec<crate::verify::policy::Entry>> =
            crate::verify::policy::table(checked, &rendered.modules, &runtime)
                .into_iter()
                .map(|table| (table.lean_module, table.entries))
                .collect();
        for library in runtime {
            modules.push(LeanModule {
                kind: "runtime",
                module: None,
                lean_module: library.name.clone(),
                text: library.text.clone(),
                policies: policies.remove(&library.name).unwrap_or_default(),
            });
        }
        // The project's modules in the order verification elaborates them:
        // topological frontiers of the import graph, each in module order.
        let frontiers = crate::verify::partition::elaboration_order(
            rendered.modules.len(),
            &|index| rendered.modules[index].module.clone(),
            &|index| {
                checked.modules[&rendered.modules[index].module]
                    .document
                    .imports
                    .to_vec()
            },
        )
        .map_err(LexLeanError::from_diagnostic)?;
        for index in frontiers.into_iter().flatten() {
            let module = &rendered.modules[index];
            modules.push(LeanModule {
                kind: "project",
                module: Some(module.module.clone()),
                lean_module: module.lean_module.clone(),
                text: module.lean_text.clone(),
                policies: policies.remove(&module.lean_module).unwrap_or_default(),
            });
        }
        Ok(LeanModules {
            language: self.project.config.language.clone(),
            semantics_id: crate::compiler_semantics_id_for(&self.project.config.language),
            source_id: checked.source_id,
            semantic_id: checked.semantic_id,
            build_id: rendered.build_id,
            modules,
        })
    }

    fn check_inner(
        &self,
        request: &CheckRequest,
    ) -> Result<ProjectResultSet<CheckedUnit>, LexLeanError> {
        let shared = self.checked_shared(&request.selection)?;
        let (checked, _lock) = &*shared;
        Ok(ProjectResultSet {
            source_id: checked.source_id,
            semantic_id: checked.semantic_id,
            build_id: None,
            units: checked
                .modules
                .iter()
                .map(|(name, module)| {
                    (
                        name.clone(),
                        CheckedUnit {
                            module: name.clone(),
                            summary: CheckedUnitSummary {
                                lean_module: module.document.lean_module.clone(),
                                declarations: module.document.declarations().len()
                                    + module
                                        .document
                                        .core
                                        .as_ref()
                                        .map_or(0, |core| core.declarations.len())
                                    + module
                                        .document
                                        .semantic
                                        .as_ref()
                                        .map_or(0, |semantic| semantic.declarations.len()),
                            },
                        },
                    )
                })
                .collect(),
        })
    }

    /// Build a selection to the fixed content-addressed layout (§23.4).
    pub fn build(
        &self,
        request: BuildRequest,
    ) -> Result<ProjectResultSet<BuiltUnit>, LexLeanError> {
        self.bound("build", self.build_inner(&request))
    }

    fn build_inner(
        &self,
        request: &BuildRequest,
    ) -> Result<ProjectResultSet<BuiltUnit>, LexLeanError> {
        let (checked, _lock) = self.checked(&request.selection)?;
        let rendered = render_build(&self.project, &checked)?;
        publish_build(&self.project, &rendered)?;
        Ok(ProjectResultSet {
            source_id: checked.source_id,
            semantic_id: checked.semantic_id,
            build_id: Some(rendered.build_id),
            units: rendered
                .modules
                .iter()
                .map(|module| {
                    (
                        module.module.clone(),
                        BuiltUnit {
                            module: module.module.clone(),
                            artifacts: ModuleArtifacts {
                                paths: vec![module.lean_path.clone(), module.tex_path.clone()],
                            },
                        },
                    )
                })
                .collect(),
        })
    }

    /// Verify a selection through the complete fixed pipeline (§22).
    pub fn verify(&self, request: VerifyRequest) -> Result<VerifiedProject, LexLeanError> {
        self.verify_answered(&request).0
    }

    /// [`Engine::verify`], with the answer of every claim (§20.6): `None` when
    /// the run ended before the project was checked. The answers are taken
    /// before `limits.max_diagnostics` cuts the failure's diagnostics. It is
    /// not a method of §24.1; the CLI is its one other caller.
    pub(crate) fn verify_answered(
        &self,
        request: &VerifyRequest,
    ) -> (
        Result<VerifiedProject, LexLeanError>,
        Option<Vec<ClaimAnswer>>,
    ) {
        let mut answers = None;
        let result = self
            .verify_part_observed(request, &crate::verify::Part::Whole, &mut answers)
            .and_then(|outcome| match outcome {
                VerifyPartOutcome::Verified(verified) => Ok(verified),
                VerifyPartOutcome::Shard { .. } => Err(host_failure(
                    "the whole verification published no verified directory".to_owned(),
                )),
            });
        (self.bound("verify", result), answers)
    }

    fn verify_part_inner(
        &self,
        request: &VerifyRequest,
        part: &crate::verify::Part<'_>,
    ) -> Result<VerifyPartOutcome, LexLeanError> {
        self.verify_part_observed(request, part, &mut None)
    }

    /// Verify `part`, and state in `answers` what the run establishes of each
    /// claim (§20.6), once the project is checked.
    fn verify_part_observed(
        &self,
        request: &VerifyRequest,
        part: &crate::verify::Part<'_>,
        answers: &mut Option<Vec<ClaimAnswer>>,
    ) -> Result<VerifyPartOutcome, LexLeanError> {
        use crate::verify::{answers as answering, refute};
        // The operational settings (§22.11, §22.12) are resolved before any
        // work, so that a malformed width is refused without a build having
        // been published, and they are handed to the verifier whole: nothing
        // downstream reads the environment for them again.
        let operational = crate::verify::operational::Operational::from_environment()
            .map_err(LexLeanError::from_diagnostic)?;
        let (mut checked, lock) = self.checked(&request.selection)?;
        // Now: what follows releases the places of the declarations.
        let claims = self.deep(|| answering::Claims::of(&checked));
        let mut evidence = answering::Evidence::default();
        let mut verdicts = refute::Verdicts::new();
        let result = self.verify_checked(
            request,
            part,
            &operational,
            &mut checked,
            &lock,
            &mut evidence,
            &mut verdicts,
        );
        if let Err(error) = &result {
            if evidence.cause.is_empty() {
                evidence.cause = answering::cause(error);
            }
        }
        let open = evidence
            .stopped
            .as_ref()
            .map_or_else(Vec::new, |(module, _)| claims.semantic_theorems(module));
        let relations = answering::Relations {
            imports: refute::import_closures(&checked),
            // Without them, a claim is taken to depend on its whole module.
            needs: self
                .deep(|| refute::needs(&checked, &open, &claims.refused(&evidence)))
                .unwrap_or_default(),
        };
        *answers = Some(answering::answers(
            &claims, &relations, &evidence, &verdicts,
        ));
        result
    }

    /// Run `work`, which reads the declarations of a checked project, on the
    /// stack its check had: the caller's may be too small for their nesting.
    fn deep<T: Send>(&self, work: impl FnOnce() -> T + Send) -> T {
        crate::on_stack(
            self.project.config.limits.compile_stack_plan().stack_bytes,
            work,
        )
    }

    /// [`Self::verify_part_observed`], after the check.
    #[allow(clippy::too_many_arguments)]
    fn verify_checked(
        &self,
        request: &VerifyRequest,
        part: &crate::verify::Part<'_>,
        operational: &crate::verify::operational::Operational,
        checked: &mut CheckedProject,
        lock: &Lock,
        evidence: &mut Evidence,
        verdicts: &mut crate::verify::refute::Verdicts,
    ) -> Result<VerifyPartOutcome, LexLeanError> {
        // A project with a production root is certified, which needs the
        // native library; a build without it refuses here, before a build is
        // rendered or published (§8.4), not partway through verification.
        if checked
            .modules
            .values()
            .filter_map(|module| module.production.as_ref())
            .any(|report| !report.roots.is_empty())
        {
            crate::production::preserve::require_library()
                .map_err(LexLeanError::from_diagnostic)?;
        }
        let mut rendered = render_build(&self.project, checked)?;
        // Rendering is the last consumer of parser atoms,
        // declaration-origin tables, visibility sets, and the core
        // expression DAG. Diagnostics during verification use the frozen
        // source map, coverage rows, and normalized source instead.
        for module in checked.modules.values_mut() {
            module.atoms.clear();
            module.atoms.shrink_to_fit();
            module.decl_origins.clear();
            module.visible.clear();
            if let Some(core) = &mut module.document.core {
                core.nodes.clear();
                core.nodes.shrink_to_fit();
                core.proof_nodes.clear();
                core.proof_nodes.shrink_to_fit();
            }
        }
        checked.visible_union.clear();
        // One mutation lock spans build publication, every verification
        // stage, and the verified-set publication (§21.8).
        let guard = acquire_lock(&self.project)?;
        publish_build_locked(&self.project, &rendered, &guard)?;
        let outcome = match crate::verify::run_part(
            &self.project,
            lock,
            checked,
            &mut rendered,
            operational,
            part,
            evidence,
        ) {
            Ok(outcome) => outcome,
            // §22.14: only the whole verification refutes; a part has no
            // whole outcome to state a refutation against.
            Err(error) if matches!(part, crate::verify::Part::Whole) => {
                evidence.cause = crate::verify::answers::cause(&error);
                return Err(self.refute(
                    request,
                    lock,
                    operational,
                    &rendered,
                    error,
                    checked.source_id,
                    evidence,
                    verdicts,
                ));
            }
            Err(error) => return Err(error),
        };
        drop(guard);
        let outcome = match outcome {
            crate::verify::PartOutcome::Shard { output, processes } => {
                return Ok(VerifyPartOutcome::Shard { output, processes });
            }
            crate::verify::PartOutcome::Verified(outcome) => outcome,
        };
        Ok(VerifyPartOutcome::Verified(VerifiedProject {
            source_id: checked.source_id,
            semantic_id: checked.semantic_id,
            build_id: rendered.build_id,
            attestation_id: outcome.attestation_id,
            root: outcome.root,
            units: rendered
                .modules
                .iter()
                .map(|module| {
                    (
                        module.module.clone(),
                        VerifiedUnit {
                            module: module.module.clone(),
                            lean_module: module.lean_module.clone(),
                        },
                    )
                })
                .collect(),
        }))
    }

    /// Scoped refutation (§22.14), after a whole verification failed: each
    /// closed `decide` claim Lean rejected is negated, generated from its IR,
    /// and verified by a run of its own, published apart from the project's
    /// verified directories. The failure's diagnostics then say, for each
    /// claim, whether it is refuted or uncertain. Runs under the
    /// caller's mutation lock.
    ///
    /// The claims are negated together first, which settles them all when
    /// every negation verifies. A group whose run fails is split in two, down
    /// to single claims, so that what is said of a claim never depends on
    /// another claim or on anything else the project holds.
    ///
    /// Every run here checks the project again, and a check whose source ID is
    /// not `source`, the one that was verified, refutes nothing: the project
    /// changed while it was being verified.
    #[allow(clippy::too_many_arguments)]
    fn refute(
        &self,
        request: &VerifyRequest,
        lock: &Lock,
        operational: &crate::verify::operational::Operational,
        failed: &RenderedBuild,
        error: LexLeanError,
        source: Kappa,
        evidence: &mut Evidence,
        verdicts: &mut crate::verify::refute::Verdicts,
    ) -> LexLeanError {
        use crate::verify::refute;
        // The attestation of a language before 1.2 is a frozen shape that
        // states only `verified` (§22.9), so it cannot record a refutation.
        if self.project.config.language != crate::LANGUAGE_1_2 {
            evidence.unrefuted =
                Some("a project of a language before 1.2 cannot record a refutation".to_owned());
            return error;
        }
        if !error
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == code!("LLV7002"))
        {
            return error;
        }
        let checked = match self.checked(&request.selection) {
            Ok((checked, _)) if checked.source_id == source => checked,
            _ => {
                evidence.unrefuted = Some(SOURCES_CHANGED.to_owned());
                return error;
            }
        };
        let claims = self.deep(|| refute::candidates(&checked, failed, &error.diagnostics));
        if claims.is_empty() {
            return error;
        }
        let Ok(blocked) =
            self.deep(|| refute::blocked(&checked, failed, &claims, &error.diagnostics))
        else {
            evidence.unrefuted =
                Some("what the rejected claims depend on could not be read".to_owned());
            return error;
        };
        verdicts.extend(
            blocked
                .into_iter()
                .map(|(claim, reason)| (claim, Err(reason))),
        );
        let open: Vec<refute::Claim> = claims
            .into_iter()
            .filter(|claim| !verdicts.contains_key(claim))
            .collect();
        let mut groups = if open.is_empty() {
            Vec::new()
        } else {
            vec![open]
        };
        while let Some(mut group) = groups.pop() {
            match self.refutation_run(request, lock, operational, &group, source) {
                Ok(refutations) => verdicts.extend(
                    refutations
                        .into_iter()
                        .map(|(claim, refutation)| (claim, Ok(refutation))),
                ),
                // A failure of the machine is every open claim's reason, and
                // a smaller run would meet it again.
                Err(failure) if group.len() == 1 || refute::outside(&failure) => {
                    if refute::outside(&failure) {
                        group.extend(groups.drain(..).flatten());
                    }
                    for claim in group {
                        let reason =
                            self.deep(|| refute::reason(&checked, failed, &claim, &failure));
                        verdicts.insert(claim, Err(reason));
                    }
                }
                Err(_) => {
                    let rest = group.split_off(group.len() / 2);
                    groups.push(rest);
                    groups.push(group);
                }
            }
        }
        self.deep(|| refute::report(error, &checked, failed, verdicts))
    }

    /// One refutation run (§22.14): a fresh check of the project, narrowed to
    /// `claims` and what they depend on, with each of `claims` negated,
    /// verified and published under the refutations directory.
    fn refutation_run(
        &self,
        request: &VerifyRequest,
        lock: &Lock,
        operational: &crate::verify::operational::Operational,
        claims: &[crate::verify::refute::Claim],
        source: Kappa,
    ) -> Result<
        Vec<(
            crate::verify::refute::Claim,
            crate::verify::refute::Refutation,
        )>,
        LexLeanError,
    > {
        use crate::verify::refute;
        let mut copy = match self.checked(&request.selection) {
            Ok((copy, _)) if copy.source_id == source => copy,
            // Changed, also when it no longer checks. A failure that is no
            // claim's (`refute::outside`): it ends the splitting.
            _ => {
                return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLB6003"),
                    SOURCES_CHANGED,
                )));
            }
        };
        self.deep(|| refute::narrow(&mut copy, claims))
            .map_err(LexLeanError::from_diagnostic)?;
        let mut negated = render_build(&self.project, &copy)?;
        let negations =
            refute::negations(&negated, claims).map_err(LexLeanError::from_diagnostic)?;
        let root = refute::root(&self.project.root, &self.project.config.build_root);
        let outcome = crate::verify::run_part(
            &self.project,
            lock,
            &copy,
            &mut negated,
            operational,
            &crate::verify::Part::Refutation {
                root: &root,
                negations: &negations,
            },
            &mut Evidence::default(),
        )?;
        let crate::verify::PartOutcome::Verified(verified) = outcome else {
            return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                code!("LLI9001"),
                "a refutation run published no verified directory",
            )));
        };
        refute::refutations(&negations, &verified, &self.project.root)
            .map_err(LexLeanError::from_diagnostic)
    }

    /// Format a selection canonically, or exact-byte compare (§23.5). The
    /// formatter proves linked-IR preservation on the in-memory canonical
    /// text before any source file is touched, then rewrites each file
    /// atomically under the mutation lock.
    pub fn format(&self, request: FormatRequest) -> Result<FormatResultSet, LexLeanError> {
        self.bound("fmt", self.format_inner(&request))
    }

    #[allow(clippy::too_many_lines)]
    fn format_inner(&self, request: &FormatRequest) -> Result<FormatResultSet, LexLeanError> {
        let raw_bytes = |relative: &str| -> Result<Vec<u8>, LexLeanError> {
            let path = self
                .project
                .confined_file(relative)
                .map_err(LexLeanError::from_diagnostic)?;
            std::fs::read(path.as_std_path())
                .map_err(|io_error| host_failure(format!("{relative}: {io_error}")))
        };
        if request.check_only {
            // Exact-byte comparison against the file as it is on disk (§23.5):
            // a CRLF or otherwise noncanonical file is not canonical even
            // when its normalized text is.
            let (checked, _lock) = self.checked(&request.selection)?;
            let mut units = BTreeMap::new();
            for (name, module) in &checked.modules {
                // A module of a source package is the package's file (§10.5).
                if module.document.origin.is_some() {
                    continue;
                }
                let canonical = crate::fmt::canonical_source(module, &checked.closure)
                    .map_err(LexLeanError::from_diagnostic)?;
                let raw = raw_bytes(&module.document.source_path)?;
                if raw != canonical.as_bytes() {
                    return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                        code!("LLL1003"),
                        format!(
                            "{} is not canonical; run `lexlean fmt`",
                            module.document.source_path
                        ),
                    )));
                }
                units.insert(name.clone(), true);
            }
            return Ok(FormatResultSet { units });
        }

        // Every rewrite happens under the mutation lock (§21.8), and the
        // proof of IR preservation precedes the first write: the project is
        // copied to a scratch root under the build root, every module there
        // is NFC/LF-normalized (the part of formatting that precedes
        // parsing, §23.5), and the scratch copy is checked twice: once as
        // normalized (the "before" IR) and once with the canonical text (the
        // "after" IR).
        let _guard = acquire_lock(&self.project)?;
        let build_root = self
            .project
            .confined_creatable(&self.project.config.build_root)
            .map_err(LexLeanError::from_diagnostic)?;
        let staging = tempfile::Builder::new()
            .prefix(".staging-fmt-")
            .tempdir_in(build_root.as_std_path())
            .map_err(|io_error| host_failure(format!("fmt staging: {io_error}")))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ =
                std::fs::set_permissions(staging.path(), std::fs::Permissions::from_mode(0o700));
        }
        let scratch = crate::project::utf8_path(staging.path())
            .map(|path| path.join("project"))
            .map_err(LexLeanError::from_diagnostic)?;
        self.scratch_project_copy(&scratch)?;
        let scratch_engine = match (&self.project.workspace, &self.project.workspace_member) {
            (Some(workspace), Some(member)) => Self {
                project: Project::load_as_member(
                    &scratch.join(&self.project.config_name),
                    workspace,
                    member,
                )?,
            },
            _ => Self::load(&scratch.join(&self.project.config_name))?,
        };
        for relative in scratch_engine
            .project
            .all_modules()
            .map_err(LexLeanError::from_diagnostics)?
            .values()
        {
            let path = scratch.join(relative);
            let bytes = std::fs::read(path.as_std_path())
                .map_err(|io_error| host_failure(format!("fmt staging {relative}: {io_error}")))?;
            let normalized = crate::source::normalize::normalize(relative, &bytes, true)
                .map_err(LexLeanError::from_diagnostics)?;
            std::fs::write(path.as_std_path(), normalized.text)
                .map_err(|io_error| host_failure(format!("fmt staging {relative}: {io_error}")))?;
        }
        let (before, _lock) = scratch_engine.checked(&request.selection)?;
        let mut units = BTreeMap::new();
        let mut rewrites: Vec<(String, String)> = Vec::new();
        for (name, module) in &before.modules {
            if module.document.origin.is_some() {
                continue;
            }
            let canonical = crate::fmt::canonical_source(module, &before.closure)
                .map_err(LexLeanError::from_diagnostic)?;
            let raw = raw_bytes(&module.document.source_path)?;
            let already = raw == canonical.as_bytes();
            if !already {
                rewrites.push((module.document.source_path.clone(), canonical));
            }
            units.insert(name.clone(), already);
        }
        if rewrites.is_empty() {
            return Ok(FormatResultSet { units });
        }
        for (relative, canonical) in &rewrites {
            std::fs::write(scratch.join(relative).as_std_path(), canonical)
                .map_err(|io_error| host_failure(format!("fmt staging {relative}: {io_error}")))?;
        }
        match scratch_engine.checked(&request.selection) {
            Ok((after, _)) => {
                if before.semantic_id != after.semantic_id {
                    return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                        code!("LLI9001"),
                        "phase fmt: formatting did not preserve linked IR; no file was rewritten",
                    )));
                }
                // The canonical text must itself be a fixed point.
                for (name, module) in &after.modules {
                    if module.document.origin.is_some() {
                        continue;
                    }
                    let again = crate::fmt::canonical_source(module, &after.closure)
                        .map_err(LexLeanError::from_diagnostic)?;
                    if again != module.normalized {
                        return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                            code!("LLI9001"),
                            format!(
                                "phase fmt: the canonical text of `{name}` is not a formatting fixed point; no file was rewritten"
                            ),
                        )));
                    }
                }
            }
            Err(error) => {
                return Err(LexLeanError::from_diagnostic(
                    Diagnostic::new(
                        code!("LLI9001"),
                        "phase fmt: the canonical rewrite does not re-check; no file was rewritten",
                    )
                    .with_note(format!("{error}")),
                ));
            }
        }
        drop(scratch_engine);
        drop(staging);

        // Proven: rewrite each file through a sibling temporary and rename.
        for (relative, canonical) in &rewrites {
            let path = self
                .project
                .confined_file(relative)
                .map_err(LexLeanError::from_diagnostic)?;
            let parent = path
                .parent()
                .map(Utf8Path::to_path_buf)
                .unwrap_or_else(|| self.project.root.clone());
            let mut temp = tempfile::NamedTempFile::new_in(parent.as_std_path())
                .map_err(|io_error| host_failure(format!("{relative}: staging: {io_error}")))?;
            use std::io::Write;
            temp.write_all(canonical.as_bytes())
                .and_then(|()| temp.as_file().sync_all())
                .map_err(|io_error| host_failure(format!("{relative}: staging: {io_error}")))?;
            if let Ok(metadata) = std::fs::metadata(path.as_std_path()) {
                let _ = std::fs::set_permissions(temp.path(), metadata.permissions());
            }
            temp.persist(path.as_std_path()).map_err(|persist_error| {
                host_failure(format!("{relative}: publish: {}", persist_error.error))
            })?;
        }
        Ok(FormatResultSet { units })
    }

    /// Copy the inputs of a check (configuration, lock, workspace pins,
    /// source roots, path packages, the Git cache, PDF resources) into a
    /// scratch root so the canonical text can be re-checked without
    /// touching the user's files.
    fn scratch_project_copy(&self, scratch: &Utf8Path) -> Result<(), LexLeanError> {
        let config = &self.project.config;
        std::fs::create_dir_all(scratch.as_std_path())
            .map_err(|io_error| host_failure(format!("fmt staging: {io_error}")))?;
        let copy_file = |relative: &str| -> Result<(), LexLeanError> {
            let source = self.project.absolute(relative);
            if std::fs::symlink_metadata(source.as_std_path())
                .is_ok_and(|metadata| metadata.is_file())
            {
                let destination = scratch.join(relative);
                if let Some(parent) = destination.parent() {
                    std::fs::create_dir_all(parent.as_std_path())
                        .map_err(|io_error| host_failure(format!("{relative}: {io_error}")))?;
                }
                std::fs::copy(source.as_std_path(), destination.as_std_path())
                    .map_err(|io_error| host_failure(format!("{relative}: {io_error}")))?;
            }
            Ok(())
        };
        let copy_dir = |relative: &str| -> Result<(), LexLeanError> {
            let source = self.project.absolute(relative);
            if std::fs::symlink_metadata(source.as_std_path())
                .is_ok_and(|metadata| metadata.is_dir())
            {
                copy_tree(&source, &scratch.join(relative), relative)?;
            }
            Ok(())
        };
        copy_file(&self.project.config_name)?;
        copy_file(&config.lockfile)?;
        let workspace = |name: &str| {
            if config.lean_workspace == "." {
                name.to_owned()
            } else {
                format!("{}/{name}", config.lean_workspace)
            }
        };
        for pin in [
            "lean-toolchain",
            "lakefile.toml",
            "lakefile.lean",
            "lake-manifest.json",
        ] {
            copy_file(&workspace(pin))?;
        }
        for root in &config.source_roots {
            copy_dir(root)?;
        }
        for source in &config.lexicon_sources {
            if let crate::config::LexiconSource::Path { path, .. } = source {
                copy_dir(path)?;
            }
        }
        // Model artifacts are linking inputs (§10.1, §17.12): the scratch
        // copy re-checks only if it holds them.
        for source in &config.artifact_sources {
            copy_file(&source.path)?;
        }
        copy_dir(&format!("{}/cache", config.build_root))?;
        if let Some(pdf) = &config.pdf {
            for resource in &pdf.resources {
                copy_file(resource)?;
            }
        }
        Ok(())
    }

    /// Remove the configured build root (§23.4): only after verifying it is
    /// a nonsymlink directory inside the project whose path has no symlink
    /// component. An absent build root is reported as such.
    pub(crate) fn clean(&self) -> Result<CleanResult, LexLeanError> {
        let relative = &self.project.config.build_root;
        match std::fs::symlink_metadata(self.project.absolute(relative).as_std_path()) {
            Err(io_error) if io_error.kind() == std::io::ErrorKind::NotFound => {
                Ok(CleanResult::Absent)
            }
            Err(io_error) => Err(LexLeanError::from_diagnostic(Diagnostic::new(
                code!("LLS8001"),
                format!("{relative}: {io_error}"),
            ))),
            Ok(_) => {
                let build_root = self
                    .project
                    .confined_dir(relative)
                    .map_err(LexLeanError::from_diagnostic)?;
                let removal_failure = |io_error: std::io::Error| {
                    LexLeanError::from_diagnostic(Diagnostic::new(
                        code!("LLS8001"),
                        format!("{relative}: {io_error}"),
                    ))
                };
                // Everything but the mutation lock file goes under the
                // lock (§21.8), so no concurrent build publishes into a
                // directory being torn down; the lock file and the now
                // empty root are removed once the lock is released, which
                // keeps the removal portable to hosts that refuse to
                // delete an open file.
                {
                    let _guard = acquire_lock(&self.project)?;
                    for entry in
                        std::fs::read_dir(build_root.as_std_path()).map_err(removal_failure)?
                    {
                        let entry = entry.map_err(removal_failure)?;
                        if entry.file_name() == ".lock" {
                            continue;
                        }
                        let path = entry.path();
                        let file_type = entry.file_type().map_err(removal_failure)?;
                        if file_type.is_dir() {
                            std::fs::remove_dir_all(&path).map_err(removal_failure)?;
                        } else {
                            std::fs::remove_file(&path).map_err(removal_failure)?;
                        }
                    }
                }
                std::fs::remove_dir_all(build_root.as_std_path()).map_err(removal_failure)?;
                Ok(CleanResult::Removed)
            }
        }
    }
}

/// The outcome of `clean`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CleanResult {
    /// The build root was removed.
    Removed,
    /// There was no build root to remove.
    Absent,
}

/// Parse a lock file without a project, for tooling.
pub fn parse_lock_bytes(path: &str, bytes: &[u8]) -> Result<Lock, Vec<Diagnostic>> {
    parse_lock(path, bytes)
}

/// The content IDs a command may report in its JSON result (§20.6): each
/// is present exactly when the command produced it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CommandIds {
    /// The source ID.
    pub source_id: Option<Kappa>,
    /// The semantic ID.
    pub semantic_id: Option<Kappa>,
    /// The build ID.
    pub build_id: Option<Kappa>,
    /// The attestation ID.
    pub attestation_id: Option<Kappa>,
}

/// The canonical JSON command-result object (§20.6). Absent IDs are
/// omitted rather than encoded as `null`; `explanation` carries the
/// registered entry text for `explain`.
#[must_use]
pub fn command_result_json(
    command: &str,
    exit_code: i32,
    modules: &BTreeSet<String>,
    artifacts: &[String],
    diagnostics: &[Diagnostic],
    ids: &CommandIds,
    explanation: Option<&str>,
) -> Json {
    let mut fields = vec![
        ("spec", Json::Str("lexlean/command-result/1".to_owned())),
        ("command", Json::Str(command.to_owned())),
        ("success", Json::Bool(exit_code == 0)),
        ("exit_code", Json::Int(i64::from(exit_code))),
        (
            "modules",
            Json::Arr(modules.iter().cloned().map(Json::Str).collect()),
        ),
        (
            "artifacts",
            Json::Arr(artifacts.iter().cloned().map(Json::Str).collect()),
        ),
        (
            "diagnostics",
            Json::Arr(diagnostics.iter().map(Diagnostic::to_json).collect()),
        ),
    ];
    for (name, id) in [
        ("source_id", ids.source_id),
        ("semantic_id", ids.semantic_id),
        ("build_id", ids.build_id),
        ("attestation_id", ids.attestation_id),
    ] {
        if let Some(id) = id {
            fields.push((name, Json::Str(id.label())));
        }
    }
    if let Some(text) = explanation {
        fields.push(("explanation", Json::Str(text.to_owned())));
    }
    Json::object(fields)
}

/// Verify a project as one part of a verification run as several
/// parts (SPEC.md §9.4): a shard runs the processes its plan names and
/// writes them to its output directory; the join runs its own, reads
/// every other part's, and publishes through the same pipeline as
/// [`Engine::verify`]. It is repository tooling for the CI gate, not one of
/// the stable entry points of §24.1. A part is defined for a project without production
/// roots and without PDF rendering.
pub fn verify_part(
    engine: &Engine,
    request: VerifyRequest,
    part: VerifyPart,
) -> Result<VerifyPartOutcome, LexLeanError> {
    let plan_of = |plan: &VerifyPlan| crate::verify::Plan {
        elaborate: plan.elaborate.iter().cloned().collect(),
        replay: plan.replay.iter().cloned().collect(),
    };
    match &part {
        VerifyPart::Shard {
            plan,
            imports,
            output,
        } => {
            let plan = plan_of(plan);
            engine.bound(
                "verify",
                engine.verify_part_inner(
                    &request,
                    &crate::verify::Part::Shard {
                        plan: &plan,
                        imports,
                        output,
                    },
                ),
            )
        }
        VerifyPart::Join { plan, parts } => {
            let plan = plan_of(plan);
            engine.bound(
                "verify",
                engine
                    .verify_part_inner(&request, &crate::verify::Part::Join { plan: &plan, parts }),
            )
        }
    }
}
