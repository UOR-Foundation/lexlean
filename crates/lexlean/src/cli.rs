//! The command-line interface (SPEC.md §23): exact commands, exact exit
//! codes, and the two diagnostic output modes. No environment variable
//! changes semantic configuration (CL-17).

use std::collections::BTreeSet;
use std::io::Write;

use camino::{Utf8Path, Utf8PathBuf};
use clap::{Parser, Subcommand, ValueEnum};

use crate::api::{
    command_result_json, BuildRequest, CheckRequest, CleanResult, CommandIds, Engine,
    FormatRequest, LockRequest, Selection, VerifyRequest,
};
use crate::artifact::canonical_json::Json;
use crate::code;
use crate::config::{is_module_segment, is_project_name, LexiconSource, Limits, ProjectConfig};
use crate::diagnostic::Diagnostic;
use crate::error::LexLeanError;
use crate::verify::answers::{Answer, ClaimAnswer};

/// The diagnostic output modes (§20.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum DiagnosticFormat {
    /// Deterministic text to stderr.
    Human,
    /// One canonical JSON command-result object to stdout.
    Json,
}

/// The color modes; ignored for JSON (§23.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ColorMode {
    /// Color when the stream is a terminal.
    Auto,
    /// Always color.
    Always,
    /// Never color.
    Never,
}

#[derive(Parser)]
#[command(
    name = "lexlean",
    disable_version_flag = true,
    about = "A closed-lexicon LaTeX-to-Lean 4 compiler whose canonical document and prose-free Lean program are generated from one semantic representation."
)]
struct Cli {
    /// The project configuration file; defaults to lexlean.toml discovered
    /// upward.
    #[arg(long, global = true)]
    project: Option<Utf8PathBuf>,
    /// The diagnostic output mode.
    #[arg(long, global = true, value_enum, default_value = "human")]
    diagnostic_format: DiagnosticFormat,
    /// The color mode; ignored for json.
    #[arg(long, global = true, value_enum, default_value = "auto")]
    color: ColorMode,
    /// With json: add the registered entry of every diagnostic code reported.
    #[arg(long, global = true)]
    explain_diagnostics: bool,
    /// Report the compiler, language, semantics ID, and Lean toolchain.
    #[arg(long)]
    version: bool,
    #[command(subcommand)]
    command: Option<CommandKind>,
}

#[derive(Subcommand)]
enum CommandKind {
    /// Create a new project in an absent or empty directory.
    Init {
        /// The destination directory.
        path: Option<Utf8PathBuf>,
        /// The project name.
        #[arg(long)]
        name: String,
        /// The Lean module prefix.
        #[arg(long)]
        module_prefix: String,
        /// Fixed source-language version. Languages 1.1 and 1.2 create a
        /// source-free Lake workspace; 1.0 retains the historical
        /// host-module skeleton.
        #[arg(long, default_value = "1.0", value_parser = ["1.0", "1.1", "1.2"])]
        language: String,
    },
    /// Update or check the lock file.
    Lock {
        /// Exact-byte check instead of updating.
        #[arg(long)]
        check: bool,
        /// Permit acquiring missing exact Git commits.
        #[arg(long)]
        allow_network: bool,
    },
    /// Check a selection through linked IR.
    Check {
        /// Every module beneath every source root.
        #[arg(long)]
        all: bool,
        /// Explicit input modules.
        inputs: Vec<Utf8PathBuf>,
    },
    /// Write the semantic snapshot of a selection to stdout.
    Snapshot {
        /// Every module beneath every source root.
        #[arg(long)]
        all: bool,
        /// Explicit input modules.
        inputs: Vec<Utf8PathBuf>,
    },
    /// Write the Lean modules a build of a selection elaborates to stdout.
    LeanModules {
        /// Every module beneath every source root.
        #[arg(long)]
        all: bool,
        /// Explicit input modules.
        inputs: Vec<Utf8PathBuf>,
    },
    /// Build a selection to the fixed content-addressed layout.
    Build {
        /// Write the output files to stdout as one document; publish nothing.
        #[arg(long)]
        stdout: bool,
        /// With --stdout: only the output files of this manifest kind.
        #[arg(long, value_name = "KIND", requires = "stdout")]
        kind: Vec<String>,
        /// Every module beneath every source root.
        #[arg(long)]
        all: bool,
        /// Explicit input modules.
        inputs: Vec<Utf8PathBuf>,
    },
    /// Verify a selection through the complete fixed pipeline.
    Verify {
        /// Every module beneath every source root.
        #[arg(long)]
        all: bool,
        /// Explicit input modules.
        inputs: Vec<Utf8PathBuf>,
    },
    /// Rewrite canonical source, or exact-byte compare.
    Fmt {
        /// Exact-byte check instead of rewriting.
        #[arg(long)]
        check: bool,
        /// Write the canonical source to stdout as one document; rewrite nothing.
        #[arg(long, conflicts_with = "check")]
        stdout: bool,
        /// Every module beneath every source root.
        #[arg(long)]
        all: bool,
        /// Explicit input modules.
        inputs: Vec<Utf8PathBuf>,
    },
    /// Migrate a language-1.1 project to language 1.2 (SPEC.md section 17.12).
    Migrate {
        /// The target language.
        #[arg(long, value_parser = ["1.2"])]
        to: String,
        /// Prove the migration and report it without writing any file.
        #[arg(long)]
        check: bool,
    },
    /// Remove the configured build root.
    Clean,
    /// Print the registered entry for one diagnostic code.
    Explain {
        /// The diagnostic code.
        code: String,
    },
    /// Print entries of the project's lexicon.
    Lexicon {
        /// Only the entry with this qualified ID, `<package>::<entry>`.
        #[arg(long, value_name = "ID")]
        entry: Vec<String>,
        /// Only entries whose qualified ID or a form's spelling contains TEXT.
        #[arg(long, value_name = "TEXT")]
        search: Option<String>,
    },
    /// Answer one command per line of stdin without exiting between them.
    Serve,
    /// Export production roots to certified Rust packages (§24.7).
    Production {
        #[command(subcommand)]
        action: ProductionAction,
    },
}

/// The production export actions (§24.7), mirroring `api::production`.
#[derive(Subcommand)]
enum ProductionAction {
    /// Print the canonical target-descriptor document.
    Targets,
    /// Verify the project and publish the bundle a request names.
    Build {
        /// The `lexlean/production-request/2` file.
        #[arg(long)]
        request: Utf8PathBuf,
    },
    /// Render the packages a request names and certify nothing: no Lean, no
    /// certificate, nothing written. Prints `lexlean/production-projection/1`.
    Project {
        /// The `lexlean/production-request/2` file.
        #[arg(long)]
        request: Utf8PathBuf,
    },
    /// Run a production root on `Bytes` arguments with the reference
    /// interpreter (§17.14) and write the bytes it returns to stdout, byte
    /// for byte. No Lean, no certificate, nothing written.
    Run {
        /// The root's full name, as its eligibility report states it.
        #[arg(long)]
        root: String,
        /// One `Bytes` argument, in parameter order; repeat it. Hex, or
        /// `@path` for the raw bytes of a file (one argument of a process is
        /// at most 128 KiB on Linux, so a large seed comes from a file).
        #[arg(long = "argument")]
        arguments: Vec<String>,
    },
    /// Replay a published bundle without the source, Lean, or the network.
    VerifyArtifact {
        /// The bundle directory.
        bundle: Utf8PathBuf,
    },
}

/// The command names, in the order of §23.4.
const COMMAND_NAMES: [&str; 14] = [
    "init",
    "lock",
    "check",
    "snapshot",
    "lean-modules",
    "build",
    "verify",
    "fmt",
    "migrate",
    "clean",
    "explain",
    "lexicon",
    "serve",
    "production",
];

/// The embedded diagnostic registry, for `explain` (§23.4). The registry
/// file is the single source (R1); the binary carries a copy.
const ERRORS_TOML: &str = include_str!(concat!(env!("OUT_DIR"), "/errors.toml"));

/// The default explicit resource policy written by `init` (§10.1's
/// schema example).
const INIT_LIMITS: Limits = Limits {
    max_file_bytes: 4_194_304,
    max_total_source_bytes: 67_108_864,
    max_primitive_atoms: 2_000_000,
    max_token_lattice_edges: 4_000_000,
    max_parse_states: 4_000_000,
    max_ir_nodes: 2_000_000,
    max_scope_depth: 1024,
    max_import_depth: 128,
    max_diagnostics: 256,
    max_child_output_bytes: 16_777_216,
    child_timeout_ms: 300_000,
};

/// `"1 module"` or `"3 modules"`: a summary that says "1 modules" reads as a
/// defect in the tool that printed it, and §24.2 already refuses to treat a
/// multi-module operation as singular anywhere else.
fn canonical(count: usize) -> String {
    if count == 1 {
        "1 module is".to_owned()
    } else {
        format!("{count} modules are")
    }
}

fn modules(count: usize) -> String {
    if count == 1 {
        "1 module".to_owned()
    } else {
        format!("{count} modules")
    }
}

fn usage_error(message: impl Into<String>) -> LexLeanError {
    LexLeanError::from_diagnostic(Diagnostic::new(code!("LLC0001"), message))
}

fn selection_from(all: bool, inputs: Vec<Utf8PathBuf>) -> Result<Selection, LexLeanError> {
    match (all, inputs.is_empty()) {
        (true, true) => Ok(Selection::All),
        (true, false) => Err(LexLeanError::from_diagnostic(Diagnostic::new(
            code!("LLC0002"),
            "--all and explicit inputs are mutually exclusive",
        ))),
        (false, true) => Ok(Selection::Entrypoints),
        (false, false) => {
            // The same input given twice is a duplicate selection (§23.3),
            // reported rather than silently collapsed into the set.
            let mut seen: BTreeSet<&Utf8PathBuf> = BTreeSet::new();
            for input in &inputs {
                if !seen.insert(input) {
                    return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                        code!("LLC0002"),
                        format!("input `{input}` is given more than once"),
                    )));
                }
            }
            Ok(Selection::Files(inputs.into_iter().collect()))
        }
    }
}

/// SGR wrapping for human diagnostics; empty strings when color is off.
struct Palette {
    bold_red: &'static str,
    bold: &'static str,
    cyan: &'static str,
    reset: &'static str,
}

impl Palette {
    const COLOR: Self = Self {
        bold_red: "\u{1b}[1;31m",
        bold: "\u{1b}[1m",
        cyan: "\u{1b}[36m",
        reset: "\u{1b}[0m",
    };
    const PLAIN: Self = Self {
        bold_red: "",
        bold: "",
        cyan: "",
        reset: "",
    };
}

fn palette(mode: ColorMode) -> &'static Palette {
    use std::io::IsTerminal;
    match mode {
        ColorMode::Always => &Palette::COLOR,
        ColorMode::Never => &Palette::PLAIN,
        // `auto` colors a terminal stderr only; NO_COLOR is a presentation
        // convention, never semantic configuration.
        ColorMode::Auto => {
            if std::io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none() {
                &Palette::COLOR
            } else {
                &Palette::PLAIN
            }
        }
    }
}

/// The human diagnostic text of a failure as `run` writes it to stderr
/// (§20.6), with color or without; the oracle of the bootstrap's `BS-30`.
#[doc(hidden)]
#[must_use]
pub fn human_diagnostics_text(error: &LexLeanError, color: bool) -> String {
    let mut out: Vec<u8> = Vec::new();
    let colors = if color {
        &Palette::COLOR
    } else {
        &Palette::PLAIN
    };
    print_human_diagnostics(&mut out, error, colors);
    String::from_utf8(out).unwrap_or_default()
}

fn print_human_diagnostics(stderr: &mut dyn Write, error: &LexLeanError, colors: &Palette) {
    for diagnostic in &error.diagnostics {
        let _ = write!(
            stderr,
            "{}error{}[{}]: {}{}{}",
            colors.bold_red,
            colors.reset,
            diagnostic.code.as_str(),
            colors.bold,
            diagnostic.message,
            colors.reset
        );
        if let Some(span) = &diagnostic.primary {
            let _ = write!(
                stderr,
                "\n  {}-->{} {}:{}:{}",
                colors.cyan, colors.reset, span.path, span.line_start, span.column_start
            );
        }
        let _ = writeln!(stderr);
        for label in &diagnostic.labels {
            let _ = writeln!(
                stderr,
                "  label: {} ({}:{}:{})",
                label.message, label.span.path, label.span.line_start, label.span.column_start
            );
        }
        for note in &diagnostic.notes {
            let _ = writeln!(stderr, "  note: {}", note.message);
        }
        for help in &diagnostic.help {
            let _ = writeln!(stderr, "  help: {help}");
        }
        for cause in &diagnostic.causes {
            let _ = writeln!(stderr, "  cause: {cause}");
        }
    }
}

/// The §30.3 version report: the compiler version, then every supported
/// language in ascending order, each followed by its own compiler-semantics
/// ID (§21.2), then the Lean toolchain.
fn version_text() -> String {
    use std::fmt::Write as _;
    let mut text = format!("lexlean {}\n", crate::COMPILER_VERSION);
    for language in crate::LANGUAGE_VERSIONS {
        let _ = write!(
            text,
            "language {language}\ncompiler-semantics {}\n",
            crate::compiler_semantics_id_for(language).label()
        );
    }
    let _ = writeln!(text, "lean-toolchain {}", crate::LEAN_TOOLCHAIN);
    // A build without the production data shares the compiler-semantics IDs
    // of a full build but cannot certify, so it says what it is: the same
    // lines would let it pass for a release binary (§8.4, §30.3).
    if !crate::embedded::PRODUCTION_DATA {
        text.push_str("variant check-only\n");
    }
    text
}

/// The generated `ERRORS.md` entry for one registered code (§23.4).
#[must_use]
pub fn explain_text(requested: &str) -> Option<String> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Row {
        code: String,
        class: String,
        exit: u8,
        title: String,
        statement: String,
    }
    #[derive(serde::Deserialize)]
    struct Loose {
        #[allow(dead_code)]
        spec: String,
        #[serde(rename = "error")]
        errors: Vec<Row>,
    }
    let registry: Loose = toml::from_str(ERRORS_TOML).ok()?;
    registry
        .errors
        .iter()
        .find(|row| row.code == requested)
        .map(|row| {
            format!(
                "## `{}` --- {}\n\n{}\n\nClass: `{}`. Exit code: {}.\n",
                row.code, row.title, row.statement, row.class, row.exit
            )
        })
}

/// Pre-scan argv for `--diagnostic-format json` (§20.6), so even a usage
/// error is reported inside the one JSON result object.
#[doc(hidden)]
#[must_use]
pub fn wants_json(arguments: &[String]) -> bool {
    let mut previous: Option<&str> = None;
    for argument in arguments.iter().skip(1) {
        if argument == "--diagnostic-format=json" {
            return true;
        }
        if previous == Some("--diagnostic-format") && argument == "json" {
            return true;
        }
        previous = Some(argument.as_str());
    }
    false
}

/// How a finished command is written: the output mode, and whether a JSON
/// result explains the codes it reports. Both are read from argv before it
/// is parsed, so a usage error is written the way the caller asked (§20.6).
#[derive(Clone, Copy)]
struct Mode {
    json: bool,
    explain: bool,
}

impl Mode {
    fn of(arguments: &[String]) -> Self {
        Self {
            json: wants_json(arguments),
            explain: arguments
                .iter()
                .skip(1)
                .any(|argument| argument == "--explain-diagnostics"),
        }
    }
}

/// The subcommand named on argv, when any, for the JSON `command` field
/// of a usage failure.
#[doc(hidden)]
#[must_use]
pub fn named_command(arguments: &[String]) -> &'static str {
    arguments
        .iter()
        .skip(1)
        .find_map(|argument| COMMAND_NAMES.iter().find(|name| **name == argument))
        .copied()
        .unwrap_or("")
}

/// Everything one command run produces besides its exit code.
#[derive(Default)]
struct Outcome {
    modules: BTreeSet<String>,
    artifacts: Vec<String>,
    ids: CommandIds,
    summary: String,
    explanation: Option<String>,
    /// The bytes human mode writes in place of a summary: the semantic
    /// snapshot's canonical file bytes for `snapshot`, the
    /// `lexlean/lean-modules/1` document for `lean-modules`, and the
    /// documents of `build --stdout` and `fmt --stdout` (§23.4).
    document: Option<Vec<u8>>,
    /// For `verify`, what it establishes of each claim (§20.6): `None` inside
    /// when the run ended before the project was checked.
    answers: Option<Option<Vec<ClaimAnswer>>>,
}

/// The `answers` member of the command result (§20.6).
fn answers_json(answers: &[ClaimAnswer]) -> Json {
    Json::Arr(
        answers
            .iter()
            .map(|answer| {
                Json::object(vec![
                    ("module", Json::Str(answer.module.clone())),
                    ("claim", Json::Str(answer.claim.clone())),
                    ("answer", Json::Str(answer.answer.as_str().to_owned())),
                    ("reason", Json::Str(answer.reason.clone())),
                ])
            })
            .collect(),
    )
}

/// The answers in human mode: one line on stderr for each claim that is not
/// proved, after the diagnostics (§23.7).
fn print_human_answers(stderr: &mut dyn Write, answers: Option<&[ClaimAnswer]>) {
    let Some(answers) = answers else {
        let _ = writeln!(
            stderr,
            "no claim was checked: the run ended before the project was checked"
        );
        return;
    };
    for answer in answers {
        if answer.answer != Answer::Proved {
            let _ = writeln!(
                stderr,
                "{}: `{}` of `{}`: {}",
                answer.answer.as_str(),
                answer.claim,
                answer.module,
                answer.reason
            );
        }
    }
}

/// Emit a finished command's result in the selected mode and return the
/// exit code.
fn emit(
    json_mode: Mode,
    color: ColorMode,
    command_name: &str,
    outcome: &Outcome,
    result: Result<(), LexLeanError>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> i32 {
    let (exit_code, error) = match result {
        Ok(()) => (0, None),
        Err(error) => (error.class.exit_code(), Some(error)),
    };
    if json_mode.json {
        let empty = Vec::new();
        let diagnostics = error.as_ref().map_or(&empty, |e| &e.diagnostics);
        let mut json = command_result_json(
            command_name,
            exit_code,
            &outcome.modules,
            &outcome.artifacts,
            diagnostics,
            &outcome.ids,
            outcome.explanation.as_deref(),
        );
        if let (Some(Some(answers)), Json::Obj(members)) = (&outcome.answers, &mut json) {
            members.insert("answers".to_owned(), answers_json(answers));
        }
        if json_mode.explain {
            // One entry for each distinct code reported, the text `explain`
            // prints for it: a caller repairs from one result (§20.6).
            let codes: BTreeSet<&str> = diagnostics
                .iter()
                .map(|diagnostic| diagnostic.code.as_str())
                .collect();
            let entries = codes
                .into_iter()
                .filter_map(|code| {
                    explain_text(code).map(|text| (code.to_owned(), Json::Str(text)))
                })
                .collect();
            if let Json::Obj(members) = &mut json {
                members.insert("explanations".to_owned(), Json::Obj(entries));
            }
        }
        let _ = stdout.write_all(&json.to_file_bytes());
    } else {
        if exit_code == 0 {
            if let Some(explanation) = &outcome.explanation {
                let _ = write!(stdout, "{explanation}");
            } else if let Some(document) = &outcome.document {
                let _ = stdout.write_all(document);
            } else if !outcome.summary.is_empty() {
                let _ = write!(stdout, "{}", outcome.summary);
            }
        }
        if let Some(error) = &error {
            print_human_diagnostics(stderr, error, palette(color));
        }
        if let Some(answers) = &outcome.answers {
            print_human_answers(stderr, answers.as_deref());
        }
    }
    exit_code
}

/// Run the CLI against explicit argument and output streams; returns the
/// exact documented exit code (§23.6).
pub fn run(
    arguments: &[String],
    working_directory: &Utf8Path,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> i32 {
    run_request(arguments, working_directory, stdout, stderr, false)
}

/// The `spec` of a request line of `serve` (§23.4).
const SERVE_REQUEST_SPEC: &str = "lexlean/serve-request/1";
/// The `spec` of an answer line of `serve`.
const SERVE_ANSWER_SPEC: &str = "lexlean/serve-answer/1";
/// The `spec` of the object a question's label is the κ-label of.
const SERVE_QUESTION_SPEC: &str = "lexlean/serve-question/1";
/// The `spec` of the list of facets, and its media type.
const SERVE_FACETS_SPEC: &str = "lexlean/serve-facets/1";
const SERVE_FACETS_MEDIA_TYPE: &str = "application/vnd.lexlean.serve-facets+json";

/// A facet `serve` offers: a media type, the `spec` strings its body may
/// state, the command whose stdout the body is, byte for byte, and the
/// `params` that command reads.
struct Facet {
    media_type: &'static str,
    specs: &'static [&'static str],
    command: &'static [&'static str],
    params: &'static [&'static str],
}

/// The parameters of a facet that checks a selection.
const SELECTION_PARAMS: &[&str] = &["project", "selection"];

/// The `spec` of a generated facet: its body is the bytes the generator
/// returned for the media type, as `production run` writes them.
const GENERATED_SPEC: &str = "lexlean/generated/1";
/// The generator's own list of media types, one per line: the router given
/// the empty media type.
const GENERATOR_FACETS_MEDIA_TYPE: &str = "text/vnd.lexlean.generator-facets";
const GENERATOR_FACETS_SPEC: &str = "lexlean/generator-facets/1";

/// The media type of the projection facet, the one facet that reads
/// `params.request` instead of a selection.
const PROJECTION_MEDIA_TYPE: &str = "application/vnd.lexlean.production-projection+json";

/// The facets, the diagnostics first: it is the one a refusal is stated in.
const FACETS: [Facet; 4] = [
    Facet {
        media_type: "application/vnd.lexlean.command-result+json",
        specs: &["lexlean/command-result/1"],
        command: &["--diagnostic-format", "json", "check"],
        params: SELECTION_PARAMS,
    },
    Facet {
        media_type: "application/vnd.lexlean.semantic-snapshot+json",
        specs: &["lexlean/semantic-snapshot/3", "lexlean/semantic-snapshot/4"],
        command: &["--color", "never", "snapshot"],
        params: SELECTION_PARAMS,
    },
    Facet {
        media_type: "application/vnd.lexlean.lean-modules+json",
        specs: &["lexlean/lean-modules/1"],
        command: &["--color", "never", "lean-modules"],
        params: SELECTION_PARAMS,
    },
    Facet {
        media_type: PROJECTION_MEDIA_TYPE,
        specs: &["lexlean/production-projection/1"],
        command: &["--color", "never", "production", "project"],
        params: &["project", "request"],
    },
];

/// The projection as a command result: what a refused projection states,
/// since the project may check while the request names what it cannot
/// project (an unknown root, a target the root does not allow).
const PROJECTION_RESULT: Facet = Facet {
    media_type: PROJECTION_MEDIA_TYPE,
    specs: &["lexlean/command-result/1"],
    command: &["--diagnostic-format", "json", "production", "project"],
    params: &["project", "request"],
};

/// One request of `serve`, read and held to its form.
struct ServeRequest {
    /// Path to κ-label, relative to the working directory: what the host
    /// says each file holds.
    files: std::collections::BTreeMap<String, String>,
    /// The facets asked for, by their place in [`FACETS`], in order.
    facets: Vec<usize>,
    /// The media types asked of the generator, in order: every media type
    /// that is not one of [`FACETS`] when `params.generator` is given.
    generated: Vec<String>,
    /// The generator: a production root `(mediaType : Bytes) (seed : Bytes)
    /// -> Bytes`, and the seed as bytes.
    generator: Option<(String, Vec<u8>)>,
    /// `params` as given, for the question's label.
    params: crate::artifact::canonical_json::Json,
    /// The selection as command-line arguments.
    selection: Vec<String>,
    /// The project configuration, when it is named.
    project: Option<String>,
    /// The production request the projection facet reads, inline: the
    /// canonical bytes of the `lexlean/production-request/2` object at
    /// `params.request`.
    production_request: Option<Vec<u8>>,
    /// Whether the caller asked for the time each facet took.
    timing: bool,
    /// The caller's name for the request, echoed.
    id: Option<String>,
}

/// Read one request line, or say what about it is not a request.
fn parse_serve_request(line: &[u8]) -> Result<ServeRequest, String> {
    use crate::artifact::canonical_json::Json;
    let value = Json::parse(line).map_err(|error| format!("the line is not JSON ({error})"))?;
    let Json::Obj(mut members) = value else {
        return Err("the line is not a JSON object".to_owned());
    };
    match members.remove("spec") {
        Some(Json::Str(spec)) if spec == SERVE_REQUEST_SPEC => {}
        _ => return Err(format!("`spec` is not `{SERVE_REQUEST_SPEC}`")),
    }
    let mut files = std::collections::BTreeMap::new();
    match members.remove("files") {
        Some(Json::Obj(rows)) => {
            for (path, label) in rows {
                let Json::Str(label) = label else {
                    return Err(format!("the label of `{path}` is not a string"));
                };
                if crate::artifact::content_id::Kappa::parse(&label).is_err() {
                    return Err(format!("the label of `{path}` is not a κ-label"));
                }
                files.insert(path, label);
            }
        }
        _ => return Err("`files` is not an object of path to κ-label".to_owned()),
    }
    let mut facets: Vec<usize> = Vec::new();
    let mut generated: Vec<String> = Vec::new();
    match members.remove("media_types") {
        Some(Json::Arr(items)) => {
            for item in items {
                let Json::Str(media_type) = item else {
                    return Err("`media_types` holds a value that is not a string".to_owned());
                };
                let Some(at) = FACETS
                    .iter()
                    .position(|facet| facet.media_type == media_type)
                else {
                    if generated.contains(&media_type) {
                        return Err(format!("`media_types` names `{media_type}` twice"));
                    }
                    generated.push(media_type);
                    continue;
                };
                if facets.contains(&at) {
                    return Err(format!("`media_types` names `{media_type}` twice"));
                }
                facets.push(at);
            }
        }
        _ => return Err("`media_types` is not an array of media types".to_owned()),
    }
    let Some(Json::Obj(given)) = members.remove("params") else {
        return Err("`params` is not an object".to_owned());
    };
    let params = Json::Obj(given.clone());
    let mut given = given;
    let selection = match given.remove("selection") {
        None => Vec::new(),
        Some(Json::Str(mode)) if mode == "entrypoints" => Vec::new(),
        Some(Json::Str(mode)) if mode == "all" => vec!["--all".to_owned()],
        Some(Json::Arr(paths)) if !paths.is_empty() => {
            let mut inputs = Vec::new();
            for path in paths {
                let Json::Str(path) = path else {
                    return Err("`params.selection` holds a value that is not a path".to_owned());
                };
                inputs.push(path);
            }
            inputs
        }
        Some(_) => {
            return Err(
                "`params.selection` is not `entrypoints`, `all`, or a list of module paths"
                    .to_owned(),
            )
        }
    };
    let generator = match (given.remove("generator"), given.remove("seed")) {
        (None, None) => None,
        (Some(Json::Str(root)), Some(Json::Str(seed))) => {
            let Some(seed) = crate::api::production::bytes_of(&seed) else {
                return Err("`params.seed` is not hex".to_owned());
            };
            Some((root, seed))
        }
        _ => {
            return Err(
                "`params.generator` (a production root) and `params.seed` (hex) come together"
                    .to_owned(),
            )
        }
    };
    if generator.is_none() {
        if let Some(media_type) = generated.first() {
            return Err(format!(
                "`{media_type}` is not a media type `serve` offers; an empty `media_types` lists them, and a generator's media types need `params.generator`"
            ));
        }
    }
    let project = match given.remove("project") {
        None => None,
        Some(Json::Str(path)) => Some(path),
        Some(_) => return Err("`params.project` is not a path".to_owned()),
    };
    let production_request = match given.remove("request") {
        None => None,
        Some(object @ Json::Obj(_)) => Some(object.to_file_bytes()),
        Some(_) => {
            return Err(
                "`params.request` is not a `lexlean/production-request/2` object".to_owned(),
            )
        }
    };
    let projects = facets
        .iter()
        .any(|at| FACETS[*at].media_type == PROJECTION_MEDIA_TYPE);
    if projects && production_request.is_none() {
        return Err(format!(
            "`{PROJECTION_MEDIA_TYPE}` needs `params.request`, a production request"
        ));
    }
    if !projects && production_request.is_some() {
        return Err(format!(
            "`params.request` is read only by `{PROJECTION_MEDIA_TYPE}`"
        ));
    }
    if let Some(name) = given.keys().next() {
        return Err(format!("`params` has the unknown member `{name}`"));
    }
    let id = match members.remove("id") {
        None => None,
        Some(Json::Str(id)) => Some(id),
        Some(_) => return Err("`id` is not a string".to_owned()),
    };
    let timing = match members.remove("timing") {
        None | Some(Json::Bool(false)) => false,
        Some(Json::Bool(true)) => true,
        Some(_) => return Err("`timing` is not a boolean".to_owned()),
    };
    if members.contains_key("supply") {
        return Err("`supply` is reserved and is not read by this version".to_owned());
    }
    if let Some(name) = members.keys().next() {
        return Err(format!("the request has the unknown member `{name}`"));
    }
    Ok(ServeRequest {
        files,
        facets,
        generated,
        generator,
        params,
        selection,
        project,
        production_request,
        timing,
        id,
    })
}

/// The compiler as an answer names it: the name, version, and variant that
/// `--version` states (§30.3). A host adds the label of the module it loaded.
fn serve_compiler() -> String {
    let mut name = format!("lexlean {}", crate::COMPILER_VERSION);
    if !crate::embedded::PRODUCTION_DATA {
        name.push_str(" check-only");
    }
    name
}

/// A body with its κ-label.
fn serve_labelled(body: &str) -> Vec<(&'static str, crate::artifact::canonical_json::Json)> {
    use crate::artifact::canonical_json::Json;
    vec![
        ("body", Json::Str(body.to_owned())),
        (
            "kappa",
            Json::Str(crate::artifact::content_id::Kappa::of(body.as_bytes()).label()),
        ),
    ]
}

/// The answer to a line that is no request, or to requests that cannot be
/// read: a refusal is an answer (§23.4), stated as the command result of
/// `serve` itself.
fn serve_refused(result: Result<(), LexLeanError>) -> Vec<u8> {
    use crate::artifact::canonical_json::Json;
    let mut body: Vec<u8> = Vec::new();
    let mut unused: Vec<u8> = Vec::new();
    emit(
        Mode {
            json: true,
            explain: false,
        },
        ColorMode::Never,
        "serve",
        &Outcome::default(),
        result,
        &mut body,
        &mut unused,
    );
    Json::object(vec![
        ("spec", Json::Str(SERVE_ANSWER_SPEC.to_owned())),
        ("compiler", Json::Str(serve_compiler())),
        ("elaborations", Json::Int(0)),
        ("facets", Json::Arr(Vec::new())),
        ("mismatches", Json::Arr(Vec::new())),
        ("modules", Json::Arr(Vec::new())),
        (
            "refused",
            Json::object(serve_labelled(&String::from_utf8_lossy(&body))),
        ),
    ])
    .to_file_bytes()
}

/// Run the command of one facet for a request and return its exit code and
/// its stdout: the facet's body is exactly what the separate command prints.
fn serve_command(
    facet: &Facet,
    request: &ServeRequest,
    working_directory: &Utf8Path,
) -> (i32, String) {
    let mut arguments = vec!["lexlean".to_owned()];
    if let Some(project) = &request.project {
        let path = Utf8Path::new(project);
        arguments.push("--project".to_owned());
        arguments.push(if path.is_relative() {
            working_directory.join(path).into_string()
        } else {
            project.clone()
        });
    }
    arguments.extend(facet.command.iter().map(|argument| (*argument).to_owned()));
    let inline = facet.params.contains(&"request");
    if inline {
        arguments.push("--request".to_owned());
        arguments.push(INLINE_REQUEST_NAME.to_owned());
        INLINE_REQUEST.with(|held| held.borrow_mut().clone_from(&request.production_request));
    } else {
        arguments.extend(request.selection.iter().cloned());
    }
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let exit_code = run_request(
        &arguments,
        working_directory,
        &mut stdout,
        &mut stderr,
        true,
    );
    if inline {
        INLINE_REQUEST.with(|held| *held.borrow_mut() = None);
    }
    (exit_code, String::from_utf8_lossy(&stdout).into_owned())
}

/// Run the generator of a request for one media type: the exit code and
/// the bytes `lexlean production run --root R --argument <media type>
/// --argument <seed>` writes to stdout.
fn serve_generated(
    request: &ServeRequest,
    media_type: &str,
    working_directory: &Utf8Path,
    json: bool,
) -> (i32, Vec<u8>) {
    let Some((root, seed)) = &request.generator else {
        return (2, Vec::new());
    };
    let hex = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let mut arguments = vec!["lexlean".to_owned()];
    if json {
        arguments.extend(["--diagnostic-format".to_owned(), "json".to_owned()]);
    }
    if let Some(project) = &request.project {
        let path = Utf8Path::new(project);
        arguments.push("--project".to_owned());
        arguments.push(if path.is_relative() {
            working_directory.join(path).into_string()
        } else {
            project.clone()
        });
    }
    arguments.extend([
        "production".to_owned(),
        "run".to_owned(),
        "--root".to_owned(),
        root.clone(),
        "--argument".to_owned(),
        hex(media_type.as_bytes()),
        "--argument".to_owned(),
        hex(seed),
    ]);
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    let exit_code = run_request(
        &arguments,
        working_directory,
        &mut stdout,
        &mut stderr,
        true,
    );
    (exit_code, stdout)
}

/// A generated body with its κ-label, the label of its bytes: text as
/// `body`, other bytes as hex in `body_hex`.
fn serve_generated_labelled(
    body: &[u8],
) -> Vec<(&'static str, crate::artifact::canonical_json::Json)> {
    use crate::artifact::canonical_json::Json;
    let kappa = Json::Str(crate::artifact::content_id::Kappa::of(body).label());
    match std::str::from_utf8(body) {
        Ok(text) => vec![("body", Json::Str(text.to_owned())), ("kappa", kappa)],
        Err(_) => vec![
            (
                "body_hex",
                Json::Str(body.iter().map(|byte| format!("{byte:02x}")).collect()),
            ),
            ("kappa", kappa),
        ],
    }
}

/// The name `production project` is given for a request `serve` holds
/// inline; it names no file.
const INLINE_REQUEST_NAME: &str = "params.request";

std::thread_local! {
    /// The steps of the last `production run` on this thread, for the
    /// `timing` of `serve`: outside every label, as the time is.
    static RUN_STEPS: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

std::thread_local! {
    /// The production request of the projection facet being answered.
    static INLINE_REQUEST: std::cell::RefCell<Option<Vec<u8>>> =
        const { std::cell::RefCell::new(None) };
}

/// The body that lists what `serve` offers (§23.4): the answer to an empty
/// `media_types`.
fn serve_facets_body() -> String {
    use crate::artifact::canonical_json::Json;
    let rows = FACETS
        .iter()
        .map(|facet| {
            Json::object(vec![
                ("media_type", Json::Str(facet.media_type.to_owned())),
                (
                    "specs",
                    Json::Arr(
                        facet
                            .specs
                            .iter()
                            .map(|spec| Json::Str((*spec).to_owned()))
                            .collect(),
                    ),
                ),
                (
                    "params",
                    Json::Arr(
                        facet
                            .params
                            .iter()
                            .map(|param| Json::Str((*param).to_owned()))
                            .collect(),
                    ),
                ),
            ])
        })
        .collect();
    let bytes = Json::object(vec![
        ("spec", Json::Str(SERVE_FACETS_SPEC.to_owned())),
        ("facets", Json::Arr(rows)),
    ])
    .to_file_bytes();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// An answer `serve` keeps from one request to the next (§23.4): what it
/// was computed over, and what it computed. It is used again for the same
/// question only while every file it read holds the same label, every path
/// it looked for is still there or still absent, and the source roots list
/// the same modules, so a kept answer is the one a fresh process gives.
/// What it read is recorded from the filesystem root, as a kept check's
/// reads are: an answer also reads beyond the directory `serve` runs in (a
/// project found above it, a workspace's source packages, §10.5).
struct KeptAnswer {
    root: std::path::PathBuf,
    /// The filesystem root `observed` names its paths beneath.
    wide: std::path::PathBuf,
    /// The media types and `params`, canonical: the question but its reads.
    asked: String,
    observed: crate::observe::Observed,
    bodies: std::rc::Rc<Vec<Option<String>>>,
    refusal: Option<String>,
    generated_bodies: std::rc::Rc<Vec<Option<Vec<u8>>>>,
    generator_listing: Option<Vec<u8>>,
    /// The media type of each generated facet, with the steps it ran.
    generated_steps: Vec<(String, Option<u64>)>,
    /// The checks the answer was computed from.
    elaborations: u64,
    /// The members `facets` and `refused` as an answer without a mismatch
    /// writes them, once one has been written: a function of the bodies, so
    /// a kept answer is written again without labelling its bodies again.
    written: Option<WrittenFacets>,
}

/// The canonical JSON of the member `facets` of an answer, and of its
/// member `refused` when it has one.
type WrittenFacets = (std::rc::Rc<str>, Option<std::rc::Rc<str>>);

/// How many answers `serve` keeps: the most recent ones.
const KEPT_ANSWERS: usize = 2;

std::thread_local! {
    /// The answers kept across requests, the most recent last.
    static KEPT_ANSWERS_HELD: std::cell::RefCell<Vec<KeptAnswer>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// The kept answer to the question `asked` beneath `root`, while what it
/// was computed over holds; its reads are noted again, and the source
/// roots walked again, in the record open on `root`.
fn serve_kept_answer(
    root: &std::path::Path,
    asked: &str,
    request: &ServeRequest,
    working_directory: &Utf8Path,
) -> Option<KeptAnswer> {
    let kept = KEPT_ANSWERS_HELD.with(|held| {
        let mut held = held.borrow_mut();
        let at = held
            .iter()
            .position(|kept| kept.root == root && kept.asked == asked)?;
        Some(held.remove(at))
    })?;
    if !crate::observe::still_holds(&kept.wide, &kept.observed) {
        return None;
    }
    let config = match &request.project {
        Some(project) => working_directory.join(project),
        None => crate::project::discover(working_directory).ok()?,
    };
    // The source roots are walked again only for an answer that walked them:
    // one refused before the project's modules were looked for (a stale
    // lock) read no listing, and a fresh process reads none either.
    if kept.observed.walked {
        let (walked, now) =
            crate::observe::record(&kept.wide, || crate::api::walk_source_roots(&config));
        if !walked || now.listed != kept.observed.listed {
            return None;
        }
    }
    crate::observe::replay(&kept.wide, &kept.observed);
    crate::api::count_asked(kept.elaborations);
    Some(kept)
}

/// Keep `answer`, the most recent beside the others.
fn serve_keep_answer(answer: KeptAnswer) {
    KEPT_ANSWERS_HELD.with(|held| {
        let mut held = held.borrow_mut();
        held.retain(|kept| !(kept.root == answer.root && kept.asked == answer.asked));
        held.push(answer);
        if held.len() > KEPT_ANSWERS {
            held.remove(0);
        }
    });
}

/// Answer one request line of `serve` (§23.4).
#[allow(clippy::too_many_lines)]
fn serve_line(line: &[u8], working_directory: &Utf8Path) -> Vec<u8> {
    use crate::artifact::canonical_json::Json;
    use crate::artifact::content_id::Kappa;
    let request = match parse_serve_request(line) {
        Ok(request) => request,
        Err(reason) => {
            return serve_refused(Err(usage_error(format!(
                "a request of `serve` is one line holding a `{SERVE_REQUEST_SPEC}` object: {reason}"
            ))));
        }
    };
    // The facets are answered with every read of a project file recorded:
    // the answer is a function of what was read, and of nothing else that
    // the working directory holds.
    let root = std::fs::canonicalize(working_directory.as_std_path())
        .unwrap_or_else(|_| working_directory.as_std_path().to_path_buf());
    let shared_checks = crate::api::share_checks();
    let mut timings: Vec<(usize, u128, u64, u64)> = Vec::new();
    let mut generated_timings: Vec<(String, u128, Option<u64>)> = Vec::new();
    let mut generated_bodies: std::rc::Rc<Vec<Option<Vec<u8>>>> = std::rc::Rc::default();
    let mut generator_refusal: Option<String> = None;
    let mut generator_listing: Option<Vec<u8>> = None;
    // The question but its reads: an answer kept for it is used again
    // while what it read holds.
    let asked = Json::object(vec![
        (
            "media_types",
            Json::Arr(
                request
                    .facets
                    .iter()
                    .map(|at| Json::Str(FACETS[*at].media_type.to_owned()))
                    .chain(request.generated.iter().cloned().map(Json::Str))
                    .collect(),
            ),
        ),
        ("params", request.params.clone()),
    ])
    .to_canonical_string();
    let mut answer_kept = false;
    // What the answer reads anywhere, for keeping it: the record on `root`
    // is what the answer states, and names nothing above `root`.
    let wide = root.ancestors().last().unwrap_or(&root).to_path_buf();
    let everything = crate::observe::open(&wide);
    let mut written: Option<WrittenFacets> = None;
    let ((bodies, refusal), observed) = crate::observe::record(&root, || {
        let started = std::time::Instant::now();
        if let Some(kept) = serve_kept_answer(&root, &asked, &request, working_directory) {
            answer_kept = true;
            written.clone_from(&kept.written);
            timings.extend(request.facets.iter().map(|at| (*at, 0, 0, 0)));
            generated_timings.extend(
                kept.generated_steps
                    .iter()
                    .map(|(media_type, steps)| (media_type.clone(), 0, *steps)),
            );
            if let Some(first) = timings.first_mut() {
                first.1 = started.elapsed().as_millis();
            }
            generated_bodies = std::rc::Rc::clone(&kept.generated_bodies);
            generator_listing.clone_from(&kept.generator_listing);
            let answer = (std::rc::Rc::clone(&kept.bodies), kept.refusal.clone());
            serve_keep_answer(kept);
            return answer;
        }
        let mut generated: Vec<Option<Vec<u8>>> = Vec::new();
        let mut bodies: Vec<Option<String>> = Vec::new();
        let mut result: Option<(i32, String)> = None;
        let mut projection_refusal: Option<String> = None;
        for at in &request.facets {
            let started = std::time::Instant::now();
            let checks_before = shared_checks.made();
            let linked_before = shared_checks.linked();
            let (exit_code, stdout) = serve_command(&FACETS[*at], &request, working_directory);
            timings.push((
                *at,
                started.elapsed().as_millis(),
                shared_checks.made() - checks_before,
                shared_checks.linked() - linked_before,
            ));
            if *at == 0 {
                result = Some((exit_code, stdout.clone()));
                bodies.push(Some(stdout));
            } else {
                if exit_code != 0 && FACETS[*at].media_type == PROJECTION_MEDIA_TYPE {
                    projection_refusal =
                        Some(serve_command(&PROJECTION_RESULT, &request, working_directory).1);
                }
                bodies.push((exit_code == 0).then_some(stdout));
            }
        }
        for media_type in &request.generated {
            let started = std::time::Instant::now();
            RUN_STEPS.with(|held| held.set(None));
            let (exit_code, stdout) =
                serve_generated(&request, media_type, working_directory, false);
            generated_timings.push((
                media_type.clone(),
                started.elapsed().as_millis(),
                RUN_STEPS.with(std::cell::Cell::get),
            ));
            if exit_code != 0 && generator_refusal.is_none() {
                generator_refusal = Some(
                    String::from_utf8_lossy(
                        &serve_generated(&request, media_type, working_directory, true).1,
                    )
                    .into_owned(),
                );
            }
            generated.push((exit_code == 0).then_some(stdout));
        }
        generated_bodies = std::rc::Rc::new(generated);
        // The generator's own list: the router given the empty media type.
        if request.facets.is_empty() && request.generated.is_empty() && request.generator.is_some()
        {
            let (exit_code, stdout) = serve_generated(&request, "", working_directory, false);
            if exit_code == 0 {
                generator_listing = Some(stdout);
            }
        }
        // A facet with no body is refused, and the refusal is stated once,
        // as a command result: the project's, when it does not check, and
        // otherwise the projection's, when what it refused is the request.
        let refusal = if generator_refusal.is_some() && !bodies.iter().any(Option::is_none) {
            generator_refusal.clone()
        } else if bodies.iter().any(Option::is_none) {
            Some(match (result, projection_refusal) {
                (Some((exit_code, result)), _) if exit_code != 0 => result,
                (_, Some(projection)) => projection,
                (Some((_, result)), None) => result,
                (None, None) => serve_command(&FACETS[0], &request, working_directory).1,
            })
        } else {
            None
        };
        (std::rc::Rc::new(bodies), refusal)
    });
    let everything = everything.finish();
    if !answer_kept {
        serve_keep_answer(KeptAnswer {
            root: root.clone(),
            wide,
            asked: asked.clone(),
            observed: everything,
            bodies: std::rc::Rc::clone(&bodies),
            refusal: refusal.clone(),
            generated_bodies: std::rc::Rc::clone(&generated_bodies),
            generator_listing: generator_listing.clone(),
            generated_steps: generated_timings
                .iter()
                .map(|(media_type, _, steps)| (media_type.clone(), *steps))
                .collect(),
            elaborations: shared_checks.asked(),
            written: None,
        });
    }

    let mut fields = vec![
        ("spec", Json::Str(SERVE_ANSWER_SPEC.to_owned())),
        ("compiler", Json::Str(serve_compiler())),
        (
            "elaborations",
            Json::Int(i64::try_from(shared_checks.asked()).unwrap_or(i64::MAX)),
        ),
    ];
    if let Some(id) = &request.id {
        fields.push(("id", Json::Str(id.clone())));
    }
    // Times are asked for apart from the question and stand outside every
    // label: they differ from run to run, as the answer does not.
    if request.timing {
        let rows = timings
            .iter()
            .map(|(at, millis, checks, linked)| {
                Json::object(vec![
                    ("media_type", Json::Str(FACETS[*at].media_type.to_owned())),
                    ("ms", Json::Int(i64::try_from(*millis).unwrap_or(i64::MAX))),
                    (
                        "checks",
                        Json::Int(i64::try_from(*checks).unwrap_or(i64::MAX)),
                    ),
                    (
                        "modules_checked",
                        Json::Int(i64::try_from(*linked).unwrap_or(i64::MAX)),
                    ),
                    ("kept", Json::Bool(answer_kept)),
                ])
            })
            .chain(generated_timings.iter().map(|(media_type, millis, steps)| {
                let mut row = vec![
                    ("media_type", Json::Str(media_type.clone())),
                    ("ms", Json::Int(i64::try_from(*millis).unwrap_or(i64::MAX))),
                    ("kept", Json::Bool(answer_kept)),
                ];
                if let Some(steps) = steps {
                    row.push((
                        "steps",
                        Json::Int(i64::try_from(*steps).unwrap_or(i64::MAX)),
                    ));
                }
                Json::object(row)
            }))
            .collect();
        fields.push(("timing", Json::Arr(rows)));
    }
    // Every file read must hold the bytes the request names for it, and a
    // path that was looked for and is not there must not be named.
    let mut mismatches: Vec<(&String, Json)> = observed
        .read
        .iter()
        .filter(|(path, found)| request.files.get(*path) != Some(&found.label()))
        .map(|(path, found)| {
            let mut row = vec![
                ("path", Json::Str(path.clone())),
                ("found", Json::Str(found.label())),
            ];
            if let Some(given) = request.files.get(path) {
                row.push(("given", Json::Str(given.clone())));
            }
            (path, Json::object(row))
        })
        .collect();
    for (path, there) in &observed.probed {
        if let (false, Some(given)) = (*there, request.files.get(path)) {
            mismatches.push((
                path,
                Json::object(vec![
                    ("path", Json::Str(path.clone())),
                    ("given", Json::Str(given.clone())),
                ]),
            ));
        }
    }
    mismatches.sort_by(|left, right| left.0.cmp(right.0));
    let mismatches: Vec<Json> = mismatches.into_iter().map(|(_, row)| row).collect();
    // What the answer was computed over, for the host: what was looked for,
    // `present` or `absent`, with the label of its bytes for what was read,
    // and the module paths the walk of the source roots found. A kept
    // answer holds for as long as these do. They are in the question's
    // label and are stated beside it, in no body.
    let read = Json::Obj(
        observed
            .probed
            .iter()
            .map(|(path, there)| {
                let state = if *there { "present" } else { "absent" };
                (path.clone(), Json::Str(state.to_owned()))
            })
            .chain(
                observed
                    .read
                    .iter()
                    .map(|(path, kappa)| (path.clone(), Json::Str(kappa.label()))),
            )
            .collect(),
    );
    fields.push(("read", read.clone()));
    fields.push((
        "listed",
        Json::Arr(observed.listed.iter().cloned().map(Json::Str).collect()),
    ));
    if !mismatches.is_empty() {
        fields.push(("facets", Json::Arr(Vec::new())));
        fields.push(("mismatches", Json::Arr(mismatches)));
        fields.push(("modules", Json::Arr(Vec::new())));
        return Json::object(fields).to_file_bytes();
    }

    let media_types: Vec<Json> = request
        .facets
        .iter()
        .map(|at| Json::Str(FACETS[*at].media_type.to_owned()))
        .chain(request.generated.iter().cloned().map(Json::Str))
        .collect();
    let listed: Vec<&str> = observed.listed.iter().map(String::as_str).collect();
    let question = Json::object(vec![
        ("spec", Json::Str(SERVE_QUESTION_SPEC.to_owned())),
        ("compiler", Json::Str(serve_compiler())),
        ("media_types", Json::Arr(media_types)),
        ("params", request.params.clone()),
        ("read", read),
        (
            "listed",
            Json::Str(Kappa::of(listed.join("\n").as_bytes()).label()),
        ),
    ]);
    fields.push((
        "request",
        Json::Str(Kappa::of(question.to_canonical_string().as_bytes()).label()),
    ));

    // The facets and the refusal are written once for an answer and kept
    // with it: they are a function of its bodies.
    let (facets, refused) = match written {
        Some(written) => written,
        None => {
            let mut facets: Vec<Json> = Vec::new();
            if request.facets.is_empty() && request.generated.is_empty() {
                let mut row = vec![
                    ("media_type", Json::Str(SERVE_FACETS_MEDIA_TYPE.to_owned())),
                    ("spec", Json::Str(SERVE_FACETS_SPEC.to_owned())),
                ];
                row.extend(serve_labelled(&serve_facets_body()));
                facets.push(Json::object(row));
                if let Some(listing) = &generator_listing {
                    let mut row = vec![
                        (
                            "media_type",
                            Json::Str(GENERATOR_FACETS_MEDIA_TYPE.to_owned()),
                        ),
                        ("spec", Json::Str(GENERATOR_FACETS_SPEC.to_owned())),
                    ];
                    row.extend(serve_generated_labelled(listing));
                    facets.push(Json::object(row));
                }
            }
            for (at, body) in request.facets.iter().zip(bodies.iter()) {
                let mut row = vec![("media_type", Json::Str(FACETS[*at].media_type.to_owned()))];
                match body {
                    Some(body) => {
                        // The body states its own `spec`; the facet repeats it.
                        let stated = serde_json::from_str::<serde_json::Value>(body)
                            .ok()
                            .and_then(|value| value["spec"].as_str().map(str::to_owned))
                            .unwrap_or_else(|| FACETS[*at].specs[0].to_owned());
                        row.push(("spec", Json::Str(stated)));
                        row.extend(serve_labelled(body));
                    }
                    None => row.push(("refused", Json::Bool(true))),
                }
                facets.push(Json::object(row));
            }
            for (media_type, body) in request.generated.iter().zip(generated_bodies.iter()) {
                let mut row = vec![
                    ("media_type", Json::Str(media_type.clone())),
                    ("spec", Json::Str(GENERATED_SPEC.to_owned())),
                ];
                match body {
                    Some(body) => row.extend(serve_generated_labelled(body)),
                    None => row.push(("refused", Json::Bool(true))),
                }
                facets.push(Json::object(row));
            }
            let facets: std::rc::Rc<str> = Json::Arr(facets).to_canonical_string().into();
            let refused: Option<std::rc::Rc<str>> = refusal.as_ref().map(|refusal| {
                Json::object(serve_labelled(refusal))
                    .to_canonical_string()
                    .into()
            });
            KEPT_ANSWERS_HELD.with(|held| {
                if let Some(kept) = held
                    .borrow_mut()
                    .iter_mut()
                    .find(|kept| kept.root == root && kept.asked == asked)
                {
                    kept.written = Some((std::rc::Rc::clone(&facets), refused.clone()));
                }
            });
            (facets, refused)
        }
    };
    fields.push(("mismatches", Json::Arr(Vec::new())));
    let modules: Vec<Json> = {
        let mut rows: Vec<(&String, &String)> = observed
            .modules
            .iter()
            .map(|(path, module)| (module, path))
            .collect();
        rows.sort();
        rows.into_iter()
            .filter_map(|(module, path)| {
                observed.read.get(path).map(|source| {
                    Json::object(vec![
                        ("module", Json::Str(module.clone())),
                        ("path", Json::Str(path.clone())),
                        ("source", Json::Str(source.label())),
                        ("reused", Json::Bool(false)),
                    ])
                })
            })
            .collect()
    };
    fields.push(("modules", Json::Arr(modules)));
    // The answer is the canonical object of its members, in the byte order
    // of their names, the facets and the refusal as they were written.
    let mut members: std::collections::BTreeMap<&str, std::borrow::Cow<'_, str>> = fields
        .iter()
        .map(|(name, value)| (*name, std::borrow::Cow::Owned(value.to_canonical_string())))
        .collect();
    let facets: &str = &facets;
    members.insert("facets", std::borrow::Cow::Borrowed(facets));
    if let Some(refused) = &refused {
        let refused: &str = refused;
        members.insert("refused", std::borrow::Cow::Borrowed(refused));
    }
    let mut line = String::with_capacity(
        members
            .values()
            .map(|value| value.len() + 24)
            .sum::<usize>()
            + 3,
    );
    line.push('{');
    for (index, (name, value)) in members.iter().enumerate() {
        if index > 0 {
            line.push(',');
        }
        line.push('"');
        line.push_str(name);
        line.push_str("\":");
        line.push_str(value);
    }
    line.push_str("}\n");
    line.into_bytes()
}

/// `lexlean serve` (§23.4): answer the requests of `requests`, one per line,
/// in this process, and write one answer line for each, flushed before the
/// next request is read. Nothing of a project is kept from one request to the
/// next: what the process keeps is what the compiler computes from its own
/// embedded data, which no request changes. The end of `requests` is the end
/// of the command, with exit code 0; a host that keeps a WASI instance gives
/// each call the requests that are waiting and enters it again for the next.
pub fn serve(
    working_directory: &Utf8Path,
    requests: &mut dyn std::io::BufRead,
    stdout: &mut dyn Write,
) -> i32 {
    let mut line: Vec<u8> = Vec::new();
    loop {
        line.clear();
        let answer = match requests.read_until(b'\n', &mut line) {
            Ok(0) => return 0,
            Ok(_) => {
                if line.last() == Some(&b'\n') {
                    line.pop();
                }
                serve_line(&line, working_directory)
            }
            Err(io_error) => {
                let error = LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLV7010"),
                    format!("the requests of `serve` cannot be read: {io_error}"),
                ));
                let exit_code = error.class.exit_code();
                let _ = stdout.write_all(&serve_refused(Err(error)));
                let _ = stdout.flush();
                return exit_code;
            }
        };
        if stdout
            .write_all(&answer)
            .and_then(|()| stdout.flush())
            .is_err()
        {
            // Nobody reads the results any more (§23.6 exit 3).
            return 3;
        }
    }
}

/// [`run`], or one request of `serve` when `kept`: a kept request is answered
/// into buffers, so `--color auto` never colors it, and it cannot be `serve`.
#[allow(clippy::too_many_lines)]
fn run_request(
    arguments: &[String],
    working_directory: &Utf8Path,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    kept: bool,
) -> i32 {
    let json_mode = Mode::of(arguments);
    let parsed = match Cli::try_parse_from(arguments) {
        Ok(parsed) => parsed,
        Err(clap_error) => {
            use clap::error::ErrorKind;
            if matches!(
                clap_error.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) {
                let _ = write!(stdout, "{clap_error}");
                return 0;
            }
            // Usage errors are LLC0001 (§26.3); in JSON mode they live
            // inside the result object and stderr stays empty (§23.7).
            // The parser's first line is the error; every further line
            // (usage, tips, the `--help` pointer) is help, one entry per
            // line, so the human rendering keeps the multi-line form.
            let rendered = clap_error.render().to_string();
            let mut lines = rendered
                .lines()
                .map(str::trim_end)
                .filter(|line| !line.is_empty());
            let message = lines.next().map_or_else(
                || "invalid command line".to_owned(),
                |line| line.strip_prefix("error: ").unwrap_or(line).to_owned(),
            );
            let mut diagnostic = Diagnostic::new(code!("LLC0001"), message);
            for line in lines {
                diagnostic = diagnostic.with_help(line.trim_start());
            }
            let error = LexLeanError::from_diagnostic(diagnostic);
            return emit(
                json_mode,
                ColorMode::Never,
                named_command(arguments),
                &Outcome::default(),
                Err(error),
                stdout,
                stderr,
            );
        }
    };
    if parsed.version {
        let _ = write!(stdout, "{}", version_text());
        return 0;
    }
    let color = if kept && parsed.color == ColorMode::Auto {
        ColorMode::Never
    } else {
        parsed.color
    };
    let Some(command) = parsed.command else {
        return emit(
            json_mode,
            color,
            "",
            &Outcome::default(),
            Err(usage_error("a command is required; see --help")),
            stdout,
            stderr,
        );
    };
    // The kept process reads its requests from the process's stdin and
    // writes one result line for each; it is not a project command and
    // emits no command result of its own (§23.4).
    if matches!(command, CommandKind::Serve) {
        if kept {
            return emit(
                json_mode,
                color,
                "serve",
                &Outcome::default(),
                Err(usage_error("`serve` is not a request of `serve`")),
                stdout,
                stderr,
            );
        }
        return serve(working_directory, &mut std::io::stdin().lock(), stdout);
    }
    // The target descriptors are the compiler's, not a project's: like
    // `--version`, they print one document in either mode (§24.7).
    if matches!(
        command,
        CommandKind::Production {
            action: ProductionAction::Targets
        }
    ) {
        return match crate::api::production::targets_document() {
            Ok(document) => {
                let _ = stdout.write_all(&document);
                0
            }
            Err(error) => emit(
                json_mode,
                color,
                "production",
                &Outcome::default(),
                Err(error),
                stdout,
                stderr,
            ),
        };
    }
    let command_name = match &command {
        CommandKind::Init { .. } => "init",
        CommandKind::Lock { .. } => "lock",
        CommandKind::Check { .. } => "check",
        CommandKind::Snapshot { .. } => "snapshot",
        CommandKind::LeanModules { .. } => "lean-modules",
        CommandKind::Build { .. } => "build",
        CommandKind::Verify { .. } => "verify",
        CommandKind::Fmt { .. } => "fmt",
        CommandKind::Migrate { .. } => "migrate",
        CommandKind::Clean => "clean",
        CommandKind::Explain { .. } => "explain",
        CommandKind::Lexicon { .. } => "lexicon",
        CommandKind::Serve => "serve",
        CommandKind::Production { .. } => "production",
    };

    let mut outcome = Outcome {
        // A run that ends before the project is checked says so.
        answers: matches!(command, CommandKind::Verify { .. }).then_some(None),
        ..Outcome::default()
    };
    let result: Result<(), LexLeanError> = (|| match command {
        CommandKind::Explain { code: requested } => match explain_text(&requested) {
            Some(text) => {
                outcome.explanation = Some(text);
                Ok(())
            }
            None => Err(usage_error(format!(
                "`{requested}` is not a registered diagnostic code"
            ))),
        },
        // Replay needs no project: the bundle is self-contained.
        CommandKind::Production {
            action: ProductionAction::VerifyArtifact { bundle },
        } => {
            let path = if bundle.is_relative() {
                working_directory.join(&bundle)
            } else {
                bundle.clone()
            };
            let report = crate::api::production::verify_artifact(&path)?;
            outcome.summary = format!(
                "replayed result {}: {} outputs, bindings verified; not re-run: {}\n",
                report.result_id.label(),
                report.outputs,
                report.not_rechecked.join(", ")
            );
            Ok(())
        }
        CommandKind::Init {
            path,
            name,
            module_prefix,
            language,
        } => {
            let (destination, shown) = match path {
                Some(given) if given.is_relative() => {
                    (working_directory.join(&given), given.to_string())
                }
                Some(given) => (given.clone(), given.to_string()),
                None => (working_directory.to_path_buf(), ".".to_owned()),
            };
            init_project(&destination, &name, &module_prefix, &language)?;
            outcome.summary = format!("initialized {shown}\n");
            Ok(())
        }
        other => {
            let config_path = match &parsed.project {
                Some(explicit) => explicit.clone(),
                None => crate::project::discover(working_directory)?,
            };
            let engine = Engine::load(&config_path)?;
            match other {
                CommandKind::Lock {
                    check,
                    allow_network,
                } => {
                    let result = engine.lock(LockRequest {
                        check_only: check,
                        allow_network,
                    })?;
                    outcome.summary = if result.written {
                        format!("wrote {}\n", engine.project().config.lockfile)
                    } else {
                        format!("{} is current\n", engine.project().config.lockfile)
                    };
                    Ok(())
                }
                CommandKind::Check { all, inputs } => {
                    let result = engine.check(CheckRequest {
                        selection: selection_from(all, inputs)?,
                    })?;
                    outcome.modules = result.units.keys().cloned().collect();
                    outcome.ids.source_id = Some(result.source_id);
                    outcome.ids.semantic_id = Some(result.semantic_id);
                    outcome.summary = format!(
                        "checked {} (source {}, semantic {})\n",
                        modules(result.units.len()),
                        result.source_id.label(),
                        result.semantic_id.label()
                    );
                    Ok(())
                }
                CommandKind::Snapshot { all, inputs } => {
                    // The same pipeline as `check`, taking no lock; the
                    // snapshot is the stable read-only DTO of §24.1.
                    let snapshot = engine.snapshot(CheckRequest {
                        selection: selection_from(all, inputs)?,
                    })?;
                    outcome.modules = snapshot
                        .modules()
                        .iter()
                        .map(|module| module.name().to_owned())
                        .collect();
                    outcome.ids.source_id = Some(snapshot.source_id());
                    outcome.ids.semantic_id = Some(snapshot.semantic_id());
                    outcome.document = Some(snapshot.canonical_bytes());
                    Ok(())
                }
                CommandKind::LeanModules { all, inputs } => {
                    // `build`'s rendering without its publication, so it
                    // takes no lock and writes nothing (§8.3, §23.4).
                    let rendered = engine.lean_modules(&BuildRequest {
                        selection: selection_from(all, inputs)?,
                    })?;
                    outcome.modules = rendered.project_modules();
                    outcome.ids.source_id = Some(rendered.source_id());
                    outcome.ids.semantic_id = Some(rendered.semantic_id());
                    outcome.ids.build_id = Some(rendered.build_id());
                    outcome.document = Some(rendered.canonical_bytes());
                    Ok(())
                }
                CommandKind::Build {
                    stdout: true,
                    kind,
                    all,
                    inputs,
                } => {
                    // `build`'s rendering without its publication, so it
                    // takes no lock and writes nothing (§8.3, §23.4).
                    let mut kinds: BTreeSet<String> = BTreeSet::new();
                    for given in kind {
                        if !crate::api::BUILD_OUTPUT_KINDS.contains(&given.as_str()) {
                            return Err(usage_error(format!(
                                "`{given}` is not a kind of build output: {}",
                                crate::api::BUILD_OUTPUT_KINDS.join(", ")
                            )));
                        }
                        kinds.insert(given);
                    }
                    let files = engine.build_files(
                        &BuildRequest {
                            selection: selection_from(all, inputs)?,
                        },
                        &kinds,
                    )?;
                    outcome.modules = files.module_names();
                    outcome.ids.source_id = Some(files.source_id());
                    outcome.ids.semantic_id = Some(files.semantic_id());
                    outcome.ids.build_id = Some(files.build_id());
                    outcome.document = Some(files.canonical_bytes());
                    Ok(())
                }
                CommandKind::Build { all, inputs, .. } => {
                    let result = engine.build(BuildRequest {
                        selection: selection_from(all, inputs)?,
                    })?;
                    outcome.modules = result.units.keys().cloned().collect();
                    outcome.ids.source_id = Some(result.source_id);
                    outcome.ids.semantic_id = Some(result.semantic_id);
                    outcome.ids.build_id = result.build_id;
                    if let Some(id) = result.build_id {
                        let artifact =
                            format!("{}/build/{}", engine.project().config.build_root, id.hex());
                        outcome.summary =
                            format!("built {} at {artifact}\n", modules(result.units.len()));
                        outcome.artifacts.push(artifact);
                    }
                    Ok(())
                }
                CommandKind::Verify { all, inputs } => {
                    let (result, answers) = engine.verify_answered(&VerifyRequest {
                        selection: selection_from(all, inputs)?,
                    });
                    outcome.answers = Some(answers);
                    let result = result?;
                    outcome.modules = result.units.keys().cloned().collect();
                    outcome.ids.source_id = Some(result.source_id);
                    outcome.ids.semantic_id = Some(result.semantic_id);
                    outcome.ids.build_id = Some(result.build_id);
                    outcome.ids.attestation_id = Some(result.attestation_id);
                    outcome.artifacts.push(format!(
                        "{}/verified/{}",
                        engine.project().config.build_root,
                        result.attestation_id.hex()
                    ));
                    outcome.summary = format!(
                        "verified {}; attestation {}\n",
                        modules(result.units.len()),
                        result.attestation_id.label()
                    );
                    Ok(())
                }
                CommandKind::Fmt {
                    stdout: true,
                    all,
                    inputs,
                    ..
                } => {
                    // `fmt`'s canonical text and its proof without the
                    // rewrite: no lock, no write (§8.3, §23.4).
                    let formatted = engine.formatted(&selection_from(all, inputs)?)?;
                    outcome.modules = formatted.module_names();
                    outcome.document = Some(formatted.canonical_bytes());
                    Ok(())
                }
                CommandKind::Fmt {
                    check, all, inputs, ..
                } => {
                    let result = engine.format(FormatRequest {
                        selection: selection_from(all, inputs)?,
                        check_only: check,
                    })?;
                    outcome.modules = result.units.keys().cloned().collect();
                    let rewritten = result.units.values().filter(|already| !**already).count();
                    outcome.summary = if check {
                        format!("{} canonical\n", canonical(result.units.len()))
                    } else {
                        format!("formatted {}\n", modules(rewritten))
                    };
                    Ok(())
                }
                CommandKind::Migrate { to: _, check } => {
                    let result = crate::api::migrate::migrate(
                        &engine,
                        &crate::api::migrate::MigrateRequest { check_only: check },
                    )?;
                    let manifests = match result.manifests.len() {
                        0 => String::new(),
                        1 => " and 1 lexicon package".to_owned(),
                        count => format!(" and {count} lexicon packages"),
                    };
                    outcome.summary = if result.written {
                        format!(
                            "migrated {}{manifests} to language 1.2; wrote {}\n",
                            modules(result.modules.len()),
                            engine.project().config.lockfile
                        )
                    } else {
                        format!(
                            "{}{manifests} migrate to language 1.2; nothing was written\n",
                            modules(result.modules.len())
                        )
                    };
                    outcome.modules = result.modules.into_iter().collect();
                    Ok(())
                }
                CommandKind::Lexicon { entry, search } => {
                    // The lexicon the lock pins, as `check` reads it: no
                    // module, no lock, no write (§23.4).
                    let ids: BTreeSet<String> = entry.into_iter().collect();
                    outcome.document = Some(engine.lexicon(&ids, search.as_deref())?);
                    Ok(())
                }
                CommandKind::Clean => {
                    let build_root = engine.project().config.build_root.clone();
                    outcome.summary = match engine.clean()? {
                        CleanResult::Removed => format!("removed {build_root}\n"),
                        CleanResult::Absent => {
                            format!("nothing to remove: {build_root} does not exist\n")
                        }
                    };
                    Ok(())
                }
                CommandKind::Production {
                    action: ProductionAction::Build { request },
                } => {
                    let path = if request.is_relative() {
                        working_directory.join(&request)
                    } else {
                        request.clone()
                    };
                    let bytes = std::fs::read(path.as_std_path()).map_err(|io_error| {
                        usage_error(format!("production request {request}: {io_error}"))
                    })?;
                    let parsed = crate::api::production::ProductionRequest::from_json(&bytes)?;
                    let output = crate::api::production::build(&engine, &parsed)?;
                    let result = &output.result;
                    outcome.ids.source_id = Some(result.source.source_id);
                    outcome.ids.semantic_id = Some(result.source.semantic_id);
                    outcome.ids.build_id = Some(result.verification.build_id);
                    outcome.ids.attestation_id = Some(result.verification.attestation_id);
                    outcome.artifacts.push(output.bundle.to_string());
                    let packages: usize = result.roots.iter().map(|root| root.outputs.len()).sum();
                    let recursive = result.recursive_outputs();
                    let host = if recursive == 0 {
                        String::new()
                    } else {
                        format!(
                            "; {recursive} recurse to a depth bounded only by their input and need a host stack that fits it"
                        )
                    };
                    outcome.summary = format!(
                        "exported {packages} packages at {}; result {}{host}\n",
                        output.bundle,
                        result.result_id.label()
                    );
                    Ok(())
                }
                CommandKind::Production {
                    action: ProductionAction::Run { root, arguments },
                } => {
                    let mut values = Vec::new();
                    for argument in arguments.iter() {
                        if let Some(file) = argument.strip_prefix('@') {
                            let path = Utf8Path::new(file);
                            let path = if path.is_relative() {
                                working_directory.join(path)
                            } else {
                                path.to_owned()
                            };
                            values.push(crate::observe::read(path.as_std_path()).map_err(
                                |io_error| {
                                    usage_error(format!("`--argument {argument}`: {io_error}"))
                                },
                            )?);
                            continue;
                        }
                        values.push(crate::api::production::bytes_of(argument).ok_or_else(
                            || {
                                usage_error(format!(
                                    "`--argument {argument}` is not hex or `@path`"
                                ))
                            },
                        )?);
                    }
                    let run = crate::api::production::run(&engine, &root, &values)?;
                    RUN_STEPS.with(|held| held.set(Some(run.steps)));
                    outcome.ids.source_id = Some(run.source_id);
                    outcome.ids.semantic_id = Some(run.semantic_id);
                    outcome.document = Some(run.bytes);
                    Ok(())
                }
                CommandKind::Production {
                    action: ProductionAction::Project { request },
                } => {
                    let path = if request.is_relative() {
                        working_directory.join(&request)
                    } else {
                        request.clone()
                    };
                    // Under `serve` the request is held inline (§23.4);
                    // otherwise it is read through the recorder.
                    let held = INLINE_REQUEST.with(|held| held.borrow().clone());
                    let bytes = match held {
                        Some(bytes) => bytes,
                        None => crate::observe::read(path.as_std_path()).map_err(|io_error| {
                            usage_error(format!("production request {request}: {io_error}"))
                        })?,
                    };
                    let parsed = crate::api::production::ProductionRequest::from_json(&bytes)?;
                    let projection = crate::api::production::project(&engine, &parsed)?;
                    outcome.ids.source_id = Some(projection.source_id);
                    outcome.ids.semantic_id = Some(projection.semantic_id);
                    for (path, _) in &projection.files {
                        outcome.artifacts.push(path.clone());
                    }
                    outcome.document = Some(projection.document()?);
                    Ok(())
                }
                CommandKind::Init { .. }
                | CommandKind::Explain { .. }
                | CommandKind::Serve
                | CommandKind::Production { .. } => {
                    unreachable!("handled above")
                }
            }
        }
    })();

    emit(
        json_mode,
        color,
        command_name,
        &outcome,
        result,
        stdout,
        stderr,
    )
}

/// The Lake manifest `init` writes (§23.4): the shape Lake itself writes
/// for a dependency-free workspace, so `lake env` never rewrites the
/// workspace files pinned by the lock (§10.4, §22.2).
fn lake_manifest_text(lake_name: &str) -> String {
    format!(
        "{{\"version\": \"1.2.0\",\n \"packagesDir\": \".lake/packages\",\n \"packages\": [],\n \"name\": \"{lake_name}\",\n \"lakeDir\": \".lake\",\n \"fixedToolchain\": false}}\n"
    )
}

/// Create a new project skeleton (§23.4): only in an absent or empty
/// directory, never overwriting; the inputs are validated before anything
/// is written, and any later failure removes everything init created.
fn init_project(
    destination: &Utf8Path,
    name: &str,
    module_prefix: &str,
    language: &str,
) -> Result<(), LexLeanError> {
    if !is_project_name(name) {
        return Err(usage_error(format!(
            "`{name}` is not a valid project name: `[a-z][a-z0-9-]{{0,62}}` (§10.1)"
        )));
    }
    if module_prefix.is_empty() || !module_prefix.split('.').all(is_module_segment) {
        return Err(usage_error(format!(
            "`{module_prefix}` is not a valid module prefix: dot-separated `[A-Z][A-Za-z0-9_]*` segments (§10.1)"
        )));
    }
    let host_lib = format!("{}Host", module_prefix.replace('.', ""));
    let lake_name = format!("{}_host", name.replace('-', "_"));
    let config = ProjectConfig {
        name: name.to_owned(),
        language: language.to_owned(),
        module_prefix: module_prefix.to_owned(),
        source_roots: vec!["src".to_owned()],
        entrypoints: vec!["src/Main.lex.tex".to_owned()],
        build_root: ".lexlean".to_owned(),
        lockfile: "lexlean.lock".to_owned(),
        lean_workspace: ".".to_owned(),
        lexicon_sources: vec![LexiconSource::Builtin {
            package: "lexlean.std.nat".to_owned(),
        }],
        artifact_sources: Vec::new(),
        source_packages: Vec::new(),
        limits: INIT_LIMITS,
        pdf: None,
    };
    let builtin_version = match language {
        "1.2" => "1.2.0",
        "1.1" => "1.1.0",
        _ => "1.0.0",
    };
    let lakefile = if language == "1.1" || language == "1.2" {
        format!("name = \"{lake_name}\"\nversion = \"0.1.0\"\n")
    } else {
        format!(
            "name = \"{lake_name}\"\nversion = \"0.1.0\"\ndefaultTargets = [\"{host_lib}\"]\n\n[[lean_lib]]\nname = \"{host_lib}\"\n"
        )
    };
    let mut files: Vec<(String, Vec<u8>)> = vec![
        ("lexlean.toml".to_owned(), config.canonical_toml().into_bytes()),
        (
            "lean-toolchain".to_owned(),
            format!("{}\n", crate::LEAN_TOOLCHAIN).into_bytes(),
        ),
        ("lakefile.toml".to_owned(), lakefile.into_bytes()),
        (
            "lake-manifest.json".to_owned(),
            lake_manifest_text(&lake_name).into_bytes(),
        ),
        (
            "src/Main.lex.tex".to_owned(),
            format!(
                "\\begin{{lexlean}}{{Main}}\n\\useglossary{{lexlean.std.nat@{builtin_version}}}\n\\title{{addition}}\n\\end{{lexlean}}\n"
            )
            .into_bytes(),
        ),
        (".gitignore".to_owned(), b"/.lexlean/\n/.lake/\n".to_vec()),
    ];
    if language == "1.0" {
        files.push((
            format!("{host_lib}.lean"),
            b"module\nimport Init\n".to_vec(),
        ));
    }

    let created_destination = match std::fs::symlink_metadata(destination.as_std_path()) {
        Ok(metadata) => {
            if !metadata.is_dir() {
                return Err(usage_error(format!(
                    "{destination} exists and is not a directory; init never overwrites"
                )));
            }
            let mut entries = std::fs::read_dir(destination.as_std_path())
                .map_err(|io_error| usage_error(format!("{destination}: {io_error}")))?;
            if entries.next().is_some() {
                return Err(usage_error(format!(
                    "{destination} is not empty; init never overwrites"
                )));
            }
            false
        }
        Err(_) => {
            std::fs::create_dir_all(destination.as_std_path())
                .map_err(|io_error| usage_error(format!("{destination}: {io_error}")))?;
            true
        }
    };

    // Everything below either completes or is removed again.
    let outcome = write_skeleton(destination, &files);
    if let Err(error) = outcome {
        if created_destination {
            let _ = std::fs::remove_dir_all(destination.as_std_path());
        } else {
            for (relative, _) in &files {
                let _ = std::fs::remove_file(destination.join(relative).as_std_path());
            }
            let _ = std::fs::remove_file(destination.join("lexlean.lock").as_std_path());
            let _ = std::fs::remove_dir_all(destination.join(".lexlean").as_std_path());
            let _ = std::fs::remove_dir(destination.join("src").as_std_path());
        }
        return Err(error);
    }
    Ok(())
}

fn write_skeleton(destination: &Utf8Path, files: &[(String, Vec<u8>)]) -> Result<(), LexLeanError> {
    for (relative, bytes) in files {
        let path = destination.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent.as_std_path()).map_err(|io_error| {
                LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLV7010"),
                    format!("{relative}: {io_error}"),
                ))
            })?;
        }
        std::fs::write(path.as_std_path(), bytes).map_err(|io_error| {
            LexLeanError::from_diagnostic(Diagnostic::new(
                code!("LLV7010"),
                format!("{relative}: {io_error}"),
            ))
        })?;
    }
    // The canonical initial lock for builtin packages and workspace pins.
    let engine = Engine::load(&destination.join("lexlean.toml"))?;
    engine.lock(LockRequest {
        check_only: false,
        allow_network: false,
    })?;
    // The mutation lock file under the build root is not part of the
    // skeleton.
    let _ = std::fs::remove_dir_all(destination.join(".lexlean").as_std_path());
    Ok(())
}

/// The process entry point used by `main`: non-UTF-8 arguments or working
/// directory are the §8.3 environment diagnostic, never a panic.
#[must_use]
pub fn main_entry() -> i32 {
    // Only the executable ends its children when it is interrupted: a host
    // that calls `run` owns its signals (see `verify::lifeline`).
    crate::verify::lifeline::arm();
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    let mut arguments: Vec<String> = Vec::new();
    let mut failure: Option<LexLeanError> = None;
    for argument in std::env::args_os() {
        match argument.into_string() {
            Ok(text) => arguments.push(text),
            Err(bad) => {
                if failure.is_none() {
                    failure = Some(LexLeanError::from_diagnostic(Diagnostic::new(
                        code!("LLV7008"),
                        format!(
                            "command-line argument {} is not valid UTF-8: {}",
                            arguments.len(),
                            bad.to_string_lossy()
                        ),
                    )));
                }
                arguments.push(bad.to_string_lossy().into_owned());
            }
        }
    }
    let working_directory = match std::env::current_dir() {
        Ok(directory) => match Utf8PathBuf::from_path_buf(directory) {
            Ok(utf8) => Some(utf8),
            Err(bad) => {
                if failure.is_none() {
                    failure = Some(LexLeanError::from_diagnostic(
                        crate::project::non_utf8_path(&bad),
                    ));
                }
                None
            }
        },
        Err(io_error) => {
            if failure.is_none() {
                failure = Some(LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLV7010"),
                    format!("the working directory is not available: {io_error}"),
                )));
            }
            None
        }
    };
    match (failure, working_directory) {
        (None, Some(directory)) => run(&arguments, &directory, &mut stdout, &mut stderr),
        (failure, _) => {
            let error = failure.unwrap_or_else(|| {
                LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLV7010"),
                    "the working directory is not available",
                ))
            });
            // The mode and command are taken from the arguments that did
            // decode, so a JSON consumer still receives one object.
            emit(
                Mode::of(&arguments),
                ColorMode::Auto,
                named_command(&arguments),
                &Outcome::default(),
                Err(error),
                &mut stdout,
                &mut stderr,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_capturing(arguments: &[&str]) -> (i32, String, String) {
        let arguments: Vec<String> = arguments.iter().map(|s| (*s).to_owned()).collect();
        let cwd = tempfile::tempdir().expect("tempdir");
        let cwd = Utf8Path::from_path(cwd.path()).expect("utf8").to_owned();
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let exit = run(&arguments, &cwd, &mut stdout, &mut stderr);
        (
            exit,
            String::from_utf8(stdout).expect("utf8"),
            String::from_utf8(stderr).expect("utf8"),
        )
    }

    #[test]
    fn usage_errors_keep_the_parser_lines_as_help() {
        // Human mode: the parser's first line is the LLC0001 message and
        // every further line is one help line, so the usage block keeps
        // its multi-line form instead of being flattened onto one line.
        let (exit, stdout, stderr) =
            run_capturing(&["lexlean", "--color", "never", "check", "--bogus"]);
        assert_eq!(exit, 2);
        assert!(stdout.is_empty(), "{stdout}");
        assert_eq!(
            stderr,
            "error[LLC0001]: unexpected argument '--bogus' found\n  help: tip: to pass '--bogus' as a value, use '-- --bogus'\n  help: Usage: lexlean check [OPTIONS] [INPUTS]...\n  help: For more information, try '--help'.\n"
        );
        // JSON mode carries the same lines structurally, stderr empty.
        let (exit, stdout, stderr) =
            run_capturing(&["lexlean", "--diagnostic-format", "json", "check", "--bogus"]);
        assert_eq!(exit, 2);
        assert!(stderr.is_empty(), "{stderr}");
        let value: serde_json::Value = serde_json::from_str(&stdout).expect("json");
        assert_eq!(value["diagnostics"][0]["code"], "LLC0001");
        assert_eq!(
            value["diagnostics"][0]["message"],
            "unexpected argument '--bogus' found"
        );
        assert_eq!(
            value["diagnostics"][0]["help"],
            serde_json::json!([
                "tip: to pass '--bogus' as a value, use '-- --bogus'",
                "Usage: lexlean check [OPTIONS] [INPUTS]...",
                "For more information, try '--help'."
            ])
        );
    }
}
