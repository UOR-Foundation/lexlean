//! The production export contract (SPEC.md §24.7): the stable, versioned
//! boundary through which a consumer compiles a project's production roots
//! to certified Rust packages, and replays the result without the source.
//!
//! A request names roots, targets by closed ID and descriptor digest, the
//! identities the caller pinned during setup, and certificate evidence to be
//! re-checked. It has no field through which a caller could state a
//! certification, an optimality claim, Lean, LCNF, a program, or Rust: every
//! such value in a result is computed here, and replay recomputes it.

use std::collections::{BTreeMap, BTreeSet};

use camino::{Utf8Path, Utf8PathBuf};
use serde::{Deserialize, Serialize};

use super::{acquire_lock, publish_tree, Engine, Selection, VerifyRequest};
use crate::artifact::canonical_json::Json;
use crate::artifact::content_id::{FramedHasher, Kappa};
use crate::calculus::rust::package::{self, Errors, Export, Manifest, Passing};
use crate::calculus::rust::Profile;
use crate::calculus::Program;
use crate::code;
use crate::diagnostic::Diagnostic;
use crate::error::LexLeanError;

/// The schema tag of a production request.
pub const REQUEST_SPEC: &str = "lexlean/production-request/2";
/// The schema tag of a production result.
pub const RESULT_SPEC: &str = "lexlean/production-result/3";
/// The schema tag of one target descriptor.
pub const TARGET_SPEC: &str = "lexlean/target-descriptor/2";
/// The schema tag of the target-descriptor document.
pub const TARGETS_SPEC: &str = "lexlean/target-descriptors/2";
/// The schema tag of a replay report.
pub const REPLAY_SPEC: &str = "lexlean/production-replay/2";
/// The name every package exports its root's recorded entry under.
pub const EXPORT_NAME: &str = "run";
/// The build-root area that holds production bundles.
pub const BUNDLE_AREA: &str = "production";
/// The stages a replay does not re-run, because each needs the generated Lean
/// modules and the pinned toolchain; the attestation records that they ran.
pub const NOT_RECHECKED: [&str; 4] = [
    "axiom-audit",
    "lean-elaboration",
    "leanchecker-replay",
    "named-root-extraction",
];

const RESULT_FILE: &str = "result.json";
const SEMANTICS_PATH: &str = "language/semantics-1.2.toml";

// ---------------------------------------------------------------------------
// Request
// ---------------------------------------------------------------------------

/// A production request (`lexlean/production-request/2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProductionRequest {
    /// Exactly [`REQUEST_SPEC`].
    pub spec: String,
    /// The roots to export, strictly ascending by root name.
    pub roots: Vec<RootRequest>,
    /// The identities the caller pinned during setup.
    #[serde(default, skip_serializing_if = "Expectation::is_empty")]
    pub expect: Expectation,
    /// Certificate evidence to re-check, strictly ascending by root.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<Evidence>,
}

/// One requested root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootRequest {
    /// The fully qualified Lean name of a production root.
    pub root: String,
    /// The crate name and version of its packages.
    pub package: PackageName,
    /// The targets to export, strictly ascending by ID.
    pub targets: Vec<TargetRef>,
}

/// A crate name and version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackageName {
    /// A lowercase snake-case crate name of at most 64 characters.
    pub name: String,
    /// Three canonical decimals, each at most `2^64 - 1`.
    pub version: String,
}

/// A target by its closed ID and the digest of its descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetRef {
    /// A registered target ID.
    pub id: String,
    /// The digest of that target's descriptor ([`targets`]).
    pub digest: Kappa,
}

/// Identities pinned during setup; each present one must still hold.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expectation {
    /// The project's source ID (§21.3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<Kappa>,
    /// The project's semantic ID (§21.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semantic_id: Option<Kappa>,
    /// The κ-label of the lock file's bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lock_kappa: Option<Kappa>,
}

impl Expectation {
    fn is_empty(&self) -> bool {
        self.source_id.is_none() && self.semantic_id.is_none() && self.lock_kappa.is_none()
    }
}

/// The closed kinds of certificate evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    /// A GNAF request and certificate (§17.15, §17.18).
    Gnaf,
}

/// Certificate evidence for one root: inputs to re-check, never a claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    /// The requested root it is offered for.
    pub root: String,
    /// Its kind.
    pub kind: EvidenceKind,
    /// The project-relative path of the `lexlean/gnaf-request/2` document.
    pub request: String,
    /// The project-relative path of the `lexlean/gnaf-certificate/2` document.
    pub certificate: String,
    /// The identity of the certificate (§17.18) the caller means.
    pub certificate_id: Kappa,
}

fn request_error(message: impl Into<String>) -> LexLeanError {
    LexLeanError::from_diagnostic(Diagnostic::new(code!("LLC0201"), message))
}

fn strictly_ascending<T, K: Ord>(items: &[T], key: impl Fn(&T) -> K) -> bool {
    items.windows(2).all(|pair| key(&pair[0]) < key(&pair[1]))
}

/// A crate name of the package form (§17.16); the renderer refuses the
/// keywords and reserved crate names among these.
fn is_crate_name(name: &str) -> bool {
    let mut characters = name.chars();
    name.len() <= 64
        && characters
            .next()
            .is_some_and(|first| first.is_ascii_lowercase())
        && characters.all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        })
}

fn is_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty()
                && part.chars().all(|character| character.is_ascii_digit())
                && part
                    .parse::<u64>()
                    .is_ok_and(|number| number.to_string() == *part)
        })
}

/// A root name is looked up, never interpreted: it is refused only when it
/// cannot be a Lean name at all, so that Lean text is not representable.
fn is_root_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 1024
        && name.split('.').count() >= 2
        && name.split('.').all(|segment| !segment.is_empty())
        && !name
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
        && !name.contains([
            ':', '(', ')', '{', '}', '[', ']', ',', ';', '"', '`', '\\', '/',
        ])
}

impl ProductionRequest {
    /// Read a request from its JSON bytes.
    ///
    /// # Errors
    ///
    /// `LLC0201` for bytes that are not a closed request of the right form.
    pub fn from_json(bytes: &[u8]) -> Result<Self, LexLeanError> {
        Json::parse(bytes)
            .map_err(|error| request_error(format!("production request: {error}")))?;
        let request: Self = serde_json::from_slice(bytes)
            .map_err(|error| request_error(format!("production request: {error}")))?;
        request.validate()?;
        Ok(request)
    }

    /// The canonical JSON bytes of the request.
    #[must_use]
    pub fn to_json(&self) -> Vec<u8> {
        canonical_bytes(self)
    }

    /// Check the request's form, independently of any project.
    ///
    /// # Errors
    ///
    /// `LLC0201` naming the first violated rule.
    pub fn validate(&self) -> Result<(), LexLeanError> {
        if self.spec != REQUEST_SPEC {
            return Err(request_error(format!(
                "production request has spec `{}`, expected `{REQUEST_SPEC}`",
                self.spec
            )));
        }
        if self.roots.is_empty() {
            return Err(request_error(
                "a production request names at least one root",
            ));
        }
        if !strictly_ascending(&self.roots, |root| root.root.clone()) {
            return Err(request_error(
                "production request roots are not strictly ascending by name",
            ));
        }
        let mut names: BTreeSet<(String, String)> = BTreeSet::new();
        for root in &self.roots {
            if !is_root_name(&root.root) {
                return Err(request_error(format!(
                    "`{}` is not the qualified name of a root",
                    root.root
                )));
            }
            if !is_crate_name(&root.package.name) {
                return Err(request_error(format!(
                    "root `{}`: `{}` is not a crate name `[a-z][a-z0-9_]{{0,63}}`",
                    root.root, root.package.name
                )));
            }
            if !is_version(&root.package.version) {
                return Err(request_error(format!(
                    "root `{}`: `{}` is not a version of three canonical decimals",
                    root.root, root.package.version
                )));
            }
            if root.targets.is_empty() {
                return Err(request_error(format!(
                    "root `{}` names no target",
                    root.root
                )));
            }
            if !strictly_ascending(&root.targets, |target| target.id.clone()) {
                return Err(request_error(format!(
                    "root `{}`: targets are not strictly ascending by ID",
                    root.root
                )));
            }
            for target in &root.targets {
                if !names.insert((target.id.clone(), root.package.name.clone())) {
                    return Err(request_error(format!(
                        "package `{}` is exported twice for target `{}`",
                        root.package.name, target.id
                    )));
                }
            }
        }
        if !strictly_ascending(&self.evidence, |evidence| evidence.root.clone()) {
            return Err(request_error(
                "production request evidence is not strictly ascending by root",
            ));
        }
        for evidence in &self.evidence {
            if !self.roots.iter().any(|root| root.root == evidence.root) {
                return Err(request_error(format!(
                    "evidence names `{}`, which the request does not export",
                    evidence.root
                )));
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Target descriptors
// ---------------------------------------------------------------------------

/// What a registered target means (`lexlean/target-descriptor/2`): its
/// registry row, the runtime its profile carries, and the renderer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetDescriptor {
    /// Exactly [`TARGET_SPEC`].
    pub spec: String,
    /// The registered target ID.
    pub id: String,
    /// The registry's statement of the target.
    pub statement: String,
    /// Whether the target provides heap allocation.
    pub allocation: bool,
    /// The width of the natural-number representation.
    pub natural_bits: u32,
    /// The width of the integer representation.
    pub integer_bits: u32,
    /// The κ-label of the runtime the target's profile carries.
    pub runtime: Kappa,
    /// The digest of the Rust renderer's sources.
    pub renderer: Kappa,
    /// The framed κ-label of the canonical descriptor without this field.
    pub digest: Kappa,
}

fn internal(message: impl Into<String>) -> LexLeanError {
    LexLeanError::from_diagnostic(Diagnostic::new(
        code!("LLI9001"),
        format!("phase production: {}", message.into()),
    ))
}

/// The framed digest of `value`'s canonical JSON with `field` removed.
fn digest_without<T: Serialize>(value: &T, field: &str, domain: &str, label: &str) -> Kappa {
    let mut json = serde_json::to_value(value).unwrap_or(serde_json::Value::Null);
    if let serde_json::Value::Object(map) = &mut json {
        map.remove(field);
    }
    let canonical = Json::parse(json.to_string().as_bytes())
        .map(|parsed| parsed.to_canonical_string())
        .unwrap_or_default();
    let mut hasher = FramedHasher::new(domain);
    hasher.frame(label, canonical.as_bytes());
    hasher.finish()
}

fn canonical_bytes<T: Serialize>(value: &T) -> Vec<u8> {
    let text = serde_json::to_string(value).unwrap_or_default();
    Json::parse(text.as_bytes())
        .map(|parsed| parsed.to_file_bytes())
        .unwrap_or_default()
}

/// Every registered target's descriptor, in registry order.
///
/// # Errors
///
/// `LLI9001` when the embedded registry or semantics record is unreadable,
/// which the conformance suite rules out for a shipped compiler.
pub fn targets() -> Result<Vec<TargetDescriptor>, LexLeanError> {
    let registry = crate::production::registry().map_err(internal)?;
    let semantics = crate::embedded::FILES
        .iter()
        .find(|(path, _)| *path == SEMANTICS_PATH)
        .and_then(|(_, bytes)| std::str::from_utf8(bytes).ok())
        .and_then(|text| text.parse::<toml::Table>().ok())
        .ok_or_else(|| internal(format!("embedded `{SEMANTICS_PATH}` is unreadable")))?;
    let record = |key: &str| -> Result<Kappa, LexLeanError> {
        semantics
            .get(key)
            .and_then(toml::Value::as_str)
            .ok_or_else(|| internal(format!("`{SEMANTICS_PATH}` records no `{key}`")))
            .and_then(|hex| Kappa::parse(hex).map_err(internal))
    };
    let renderer = record("rust_renderer")?;
    let mut out = Vec::new();
    for target in registry.targets.values() {
        // `ts-std` (uncertified slice): its runtime and renderer are the
        // TypeScript renderer's own, computed rather than recorded.
        let (runtime, renderer) = if let Some(language) =
            crate::calculus::language::language_target(&target.id)
        {
            language.kappas().map_err(internal)?
        } else {
            let profile = Profile::named(&target.id)
                .ok_or_else(|| internal(format!("target `{}` has no Rust profile", target.id)))?;
            let runtime = record(match profile {
                Profile::Core => "rust_runtime_core",
                Profile::Std => "rust_runtime_std",
            })?;
            (runtime, renderer)
        };
        let mut descriptor = TargetDescriptor {
            spec: TARGET_SPEC.to_owned(),
            id: target.id.clone(),
            statement: target.statement.clone(),
            allocation: target.allocation,
            natural_bits: target.natural_bits,
            integer_bits: target.integer_bits,
            runtime,
            renderer,
            digest: Kappa::ZERO,
        };
        descriptor.digest = digest_without(
            &descriptor,
            "digest",
            "lexlean-target-descriptor-v2",
            "descriptor",
        );
        out.push(descriptor);
    }
    Ok(out)
}

/// The canonical `lexlean/target-descriptors/2` document.
///
/// # Errors
///
/// As [`targets`].
pub fn targets_document() -> Result<Vec<u8>, LexLeanError> {
    #[derive(Serialize)]
    struct Document {
        spec: &'static str,
        targets: Vec<TargetDescriptor>,
    }
    Ok(canonical_bytes(&Document {
        spec: TARGETS_SPEC,
        targets: targets()?,
    }))
}

// ---------------------------------------------------------------------------
// Result
// ---------------------------------------------------------------------------

/// A production result (`lexlean/production-result/3`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProductionResult {
    /// Exactly [`RESULT_SPEC`].
    pub spec: String,
    /// The framed κ-label of the canonical result without this field.
    pub result_id: Kappa,
    /// The compiler that produced it.
    pub compiler: CompilerBinding,
    /// The project it was produced from.
    pub source: SourceBinding,
    /// The verification it rests on.
    pub verification: VerificationBinding,
    /// The exported roots, ascending by name.
    pub roots: Vec<RootOutput>,
}

/// The producing compiler.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompilerBinding {
    /// The crate version.
    pub version: String,
    /// The language-1.2 compiler-semantics ID (§21.2), an opaque digest.
    pub semantics: Kappa,
    /// The pinned Lean toolchain.
    pub lean_toolchain: String,
}

/// The project's identities.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceBinding {
    /// The source ID (§21.3).
    pub source_id: Kappa,
    /// The semantic ID (§21.4).
    pub semantic_id: Kappa,
    /// The κ-label of the lock file's bytes.
    pub lock_kappa: Kappa,
}

/// One file of the bundle by its bundle-relative path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileDigest {
    /// The bundle-relative path.
    pub path: String,
    /// The byte length.
    pub byte_length: u64,
    /// The κ-label of the bytes.
    pub kappa: Kappa,
}

/// The verification the outputs rest on (§22.9).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerificationBinding {
    /// The build ID.
    pub build_id: Kappa,
    /// The attestation ID.
    pub attestation_id: Kappa,
    /// The attestation.
    pub attestation: FileDigest,
    /// The canonical compiler input; its κ-label is the compiler-input ID.
    pub compiler_input: FileDigest,
    /// The preservation record.
    pub preservation: FileDigest,
}

/// One exported root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootOutput {
    /// The fully qualified root name.
    pub root: String,
    /// Its position among the project's production roots (`R<index>`).
    pub index: u64,
    /// Its lowered program.
    pub program: FileDigest,
    /// What its certificate evidence establishes about optimality.
    pub optimality: Optimality,
    /// One output per requested target, ascending by target ID.
    pub outputs: Vec<TargetOutput>,
}

/// The output of one root in one target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetOutput {
    /// The target and its descriptor digest.
    pub target: TargetRef,
    /// The exporting package.
    pub package: PackageOutput,
    /// The crate certificates B and E are about (§17.17).
    #[serde(rename = "crate")]
    pub krate: FileDigest,
    /// The function a caller of the package invokes.
    pub entry: Entry,
    /// Its certification.
    pub certification: Certification,
    /// The effects its realization can exhibit on this target, ascending:
    /// exactly those eligibility requires of the root there (§17.13). With
    /// `recursion`, the host must give the call a stack its depth fits, a
    /// depth bounded only by the input; exhausting it aborts the process.
    pub effects: Vec<String>,
}

/// An exporting package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackageOutput {
    /// The crate name.
    pub name: String,
    /// The crate version.
    pub version: String,
    /// The bundle-relative package directory.
    pub directory: String,
    /// The name the entry is exported under: [`EXPORT_NAME`].
    pub export: String,
    /// Its files, ascending by path.
    pub files: Vec<FileDigest>,
}

/// The entry of a crate (`preservation.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The program function.
    pub function: u64,
    /// Its symbol, `f<function>`.
    pub symbol: String,
}

/// The closed certification statuses of an output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CertificationStatus {
    /// Certificates A, B, and E compiled silently under the pinned Lean,
    /// replayed through `leanchecker`, and their root theorems depend on
    /// exactly the stated axioms (§17.17). Constructed here and checked by
    /// Lean's kernel: it is preservation, not optimality.
    KernelChecked,
}

/// The roles of a preservation certificate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CertificateRole {
    /// Certificate A: source to lowered program.
    A,
    /// Certificate B: lowered program to crate.
    B,
    /// Certificate E: A and B composed.
    E,
}

/// One preservation certificate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CertificateRef {
    /// Its role.
    pub role: CertificateRole,
    /// Its Lean module.
    pub module: String,
    /// Its theorem.
    pub theorem: String,
    /// Its file.
    pub file: FileDigest,
}

/// The certification of one output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Certification {
    /// The status.
    pub status: CertificationStatus,
    /// The exact axioms the root theorems depend on.
    pub axioms: Vec<String>,
    /// Certificates A, B, and E.
    pub certificates: Vec<CertificateRef>,
}

/// What certificate evidence establishes about a root's optimality.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Optimality {
    /// No evidence was offered; nothing is claimed.
    NotClaimed,
    /// A GNAF certificate re-checked by the host checker (§17.18).
    Gnaf(Box<GnafOptimality>),
}

/// A GNAF certificate's recorded re-check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GnafOptimality {
    /// The certificate's identity.
    pub certificate_id: Kappa,
    /// The `SystemUniverseId` of its request.
    pub universe_id: Kappa,
    /// The request.
    pub request: FileDigest,
    /// The certificate.
    pub certificate: FileDigest,
    /// The verdict the checker gives it: `certified` or `incomplete`.
    pub verdict: serde_json::Value,
}

/// The outcome of [`build`].
#[derive(Debug, Clone)]
pub struct ProductionOutput {
    /// The result.
    pub result: ProductionResult,
    /// The project-relative bundle directory.
    pub bundle: Utf8PathBuf,
}

impl ProductionResult {
    /// The identity of this result's content.
    #[must_use]
    pub fn recomputed_id(&self) -> Kappa {
        digest_without(
            self,
            "result_id",
            "lexlean-production-result-v2",
            "result-body",
        )
    }

    /// The canonical file bytes.
    #[must_use]
    pub fn to_json(&self) -> Vec<u8> {
        canonical_bytes(self)
    }

    /// The outputs whose realization can recurse, each of which needs a host
    /// stack its input-dependent depth fits (§17.13).
    #[must_use]
    pub fn recursive_outputs(&self) -> usize {
        self.roots
            .iter()
            .flat_map(|root| &root.outputs)
            .filter(|output| output.effects.iter().any(|effect| effect == "recursion"))
            .count()
    }
}

// ---------------------------------------------------------------------------
// Records read from a verified directory
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Digested {
    byte_length: u64,
    kappa: Kappa,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Theorem {
    byte_length: u64,
    module: String,
    kappa: Kappa,
    theorem: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryRecord {
    function: u64,
    symbol: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rendering {
    byte_length: u64,
    composed: Theorem,
    #[serde(rename = "crate")]
    krate: Digested,
    entry: EntryRecord,
    module: String,
    kappa: Kappa,
    target: String,
    theorem: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PreservedRoot {
    byte_length: u64,
    module: String,
    program: Digested,
    renderings: Vec<Rendering>,
    root: String,
    kappa: Kappa,
    #[allow(dead_code)]
    targets: Vec<String>,
    theorem: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Library {
    axioms: Vec<String>,
    #[allow(dead_code)]
    registry_kappa: Kappa,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Preservation {
    library: Library,
    roots: Vec<PreservedRoot>,
    spec: String,
}

const PRESERVATION_SPEC: &str = "lexlean/preservation/2";

fn parse_preservation(bytes: &[u8]) -> Result<Preservation, String> {
    let record: Preservation =
        serde_json::from_slice(bytes).map_err(|error| format!("preservation.json: {error}"))?;
    if record.spec != PRESERVATION_SPEC {
        return Err(format!("preservation.json has spec `{}`", record.spec));
    }
    Ok(record)
}

/// The fields of an attestation the result binds, after its identity is
/// recomputed from its body (§22.9).
struct AttestationFacts {
    attestation_id: Kappa,
    compiler_version: String,
    compiler_semantics: Kappa,
    source_id: Kappa,
    semantic_id: Kappa,
    build_id: Kappa,
    compiler_input: (u64, Kappa),
    preservation: (u64, Kappa),
}

fn require_attested_toolchain(body: &BTreeMap<String, Json>) -> Result<(), String> {
    let Some(Json::Obj(toolchain)) = body.get("toolchain") else {
        return Err("attestation.json states no `toolchain` object".to_owned());
    };
    for tool in ["lean", "lake"] {
        let Some(Json::Obj(record)) = toolchain.get(tool) else {
            return Err(format!(
                "attestation.json states no `toolchain.{tool}` object"
            ));
        };
        let Some(Json::Str(banner)) = record.get("version_output") else {
            return Err(format!(
                "attestation.json states no string `toolchain.{tool}.version_output`"
            ));
        };
        if !crate::verify::toolchain::reports_pinned_version(tool, banner) {
            return Err(format!(
                "attestation.json `toolchain.{tool}.version_output` does not report Lean {}",
                crate::LEAN_VERSION
            ));
        }
    }
    Ok(())
}

fn attestation_facts(bytes: &[u8]) -> Result<AttestationFacts, String> {
    let parsed = Json::parse(bytes).map_err(|error| format!("attestation.json: {error}"))?;
    let Json::Obj(mut body) = parsed else {
        return Err("attestation.json is not an object".to_owned());
    };
    let stated = match body.remove("attestation_id") {
        Some(Json::Str(hex)) => Kappa::parse(&hex)?,
        _ => return Err("attestation.json states no attestation_id".to_owned()),
    };
    let recomputed =
        crate::artifact::content_id::attestation_id(&Json::Obj(body.clone()).to_canonical_string());
    if recomputed != stated {
        return Err(format!(
            "attestation.json states {stated}, its body hashes to {recomputed}"
        ));
    }
    for (field, expected) in [("spec", "lexlean/attestation/4"), ("status", "verified")] {
        if !matches!(body.get(field), Some(Json::Str(value)) if value == expected) {
            return Err(format!(
                "attestation.json requires `{field}` = `{expected}`"
            ));
        }
    }
    let Some(Json::Obj(compiler)) = body.get("lexlean") else {
        return Err("attestation.json states no `lexlean` compiler object".to_owned());
    };
    let Some(Json::Str(compiler_version)) = compiler.get("version") else {
        return Err("attestation.json states no string `lexlean.version`".to_owned());
    };
    if compiler_version.is_empty() {
        return Err("attestation.json states an empty `lexlean.version`".to_owned());
    }
    let Some(Json::Str(compiler_semantics)) = compiler.get("compiler_semantics") else {
        return Err("attestation.json states no string `lexlean.compiler_semantics`".to_owned());
    };
    let compiler_semantics = Kappa::parse(compiler_semantics)
        .map_err(|reason| format!("attestation.json `lexlean.compiler_semantics`: {reason}"))?;
    require_attested_toolchain(&body)?;
    let digest = |name: &str| -> Result<Kappa, String> {
        match body.get(name) {
            Some(Json::Str(hex)) => Kappa::parse(hex),
            _ => Err(format!("attestation.json states no `{name}`")),
        }
    };
    let row = |name: &str| -> Result<(u64, Kappa), String> {
        let Some(Json::Obj(row)) = body.get(name) else {
            return Err(format!(
                "attestation.json binds no `{name}`: the project has no production root"
            ));
        };
        let length = match row.get("byte_length") {
            Some(Json::Int(value)) => u64::try_from(*value).map_err(|error| error.to_string())?,
            _ => return Err(format!("attestation.json `{name}` has no byte_length")),
        };
        let sha = match row.get("kappa") {
            Some(Json::Str(hex)) => Kappa::parse(hex)?,
            _ => return Err(format!("attestation.json `{name}` has no kappa")),
        };
        Ok((length, sha))
    };
    Ok(AttestationFacts {
        attestation_id: stated,
        compiler_version: compiler_version.clone(),
        compiler_semantics,
        source_id: digest("source_id")?,
        semantic_id: digest("semantic_id")?,
        build_id: digest("build_id")?,
        compiler_input: row("compiler_input")?,
        preservation: row("preservation")?,
    })
}

fn deserialize_object<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct ObjectVisitor<T>(std::marker::PhantomData<T>);

    impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for ObjectVisitor<T> {
        type Value = T;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("a JSON object")
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
            T::deserialize(serde::de::value::MapAccessDeserializer::new(map))
        }
    }

    deserializer.deserialize_map(ObjectVisitor(std::marker::PhantomData))
}

fn require_compiler_input_identity(bytes: &[u8]) -> Result<(), String> {
    #[derive(Deserialize)]
    struct Header {
        #[serde(deserialize_with = "deserialize_object")]
        lean: crate::production::lcnf::LeanIdentity,
    }
    // The LCNF payload can nest beyond the JSON parser's ordinary limit.
    // Deserialize only the identity: ignored fields are skipped iteratively.
    // Require objects while preserving the derived readers' duplicate checks.
    let mut reader = serde_json::Deserializer::from_slice(bytes);
    let header: Header = deserialize_object(&mut reader)
        .map_err(|error| format!("compiler-input.json Lean identity: {error}"))?;
    reader
        .end()
        .map_err(|error| format!("compiler-input.json Lean identity: {error}"))?;
    if header.lean.version != crate::LEAN_VERSION || header.lean.githash != crate::LEAN_GITHASH {
        return Err(format!(
            "compiler-input.json reports Lean {} at {}, expected {} at {}",
            header.lean.version,
            header.lean.githash,
            crate::LEAN_VERSION,
            crate::LEAN_GITHASH
        ));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Build
// ---------------------------------------------------------------------------

/// A requested root, resolved against the checked project before any Lean
/// runs.
struct Planned {
    request: RootRequest,
    program_bytes: Vec<u8>,
    entry: u64,
    packages: Vec<(TargetRef, Manifest, package::Package, Vec<String>)>,
    evidence: Option<CheckedEvidence>,
}

struct CheckedEvidence {
    request_bytes: Vec<u8>,
    certificate_bytes: Vec<u8>,
    certificate_id: Kappa,
    universe_id: Kappa,
    verdict: serde_json::Value,
}

fn evidence_error(message: impl Into<String>) -> LexLeanError {
    LexLeanError::from_diagnostic(Diagnostic::new(code!("LLV7101"), message))
}

/// Re-check GNAF evidence against a root's lowered program (§17.18).
fn check_gnaf(
    root: &str,
    program: &Program,
    request_bytes: Vec<u8>,
    certificate_bytes: Vec<u8>,
    pinned: Kappa,
) -> Result<CheckedEvidence, LexLeanError> {
    use crate::gnaf::certification::{self, Verdict};
    let request = crate::gnaf::load(&request_bytes)?;
    let certificate = certification::load(&certificate_bytes)?;
    let certificate_id = certification::certificate_id(&certificate)?;
    if certificate_id != pinned {
        return Err(evidence_error(format!(
            "root `{root}`: the certificate's identity is {certificate_id}, the request pins {pinned}"
        )));
    }
    let reference = request
        .reference
        .id()
        .map_err(|reason| evidence_error(format!("root `{root}`: {reason}")))?;
    let lowered = program
        .id()
        .map_err(|reason| internal(format!("root `{root}`: {reason}")))?;
    if reference != lowered {
        return Err(evidence_error(format!(
            "root `{root}`: the GNAF request's reference program {reference} is not the root's lowered program {lowered}"
        )));
    }
    let universe_id = crate::gnaf::universe_id(&request)?;
    let verdict = certification::check(&request, &certificate)?;
    if let Verdict::Refused { refusal } = &verdict {
        return Err(evidence_error(format!(
            "root `{root}`: the certificate does not bind its request: {refusal:?}"
        )));
    }
    let verdict = serde_json::to_value(&verdict).map_err(|error| internal(error.to_string()))?;
    Ok(CheckedEvidence {
        request_bytes,
        certificate_bytes,
        certificate_id,
        universe_id,
        verdict,
    })
}

/// The manifest of the package exporting `entry` of `program` as `run`.
fn manifest_for(
    package: &PackageName,
    target: &str,
    program: &Program,
    entry: u64,
    semantic_id: Kappa,
    effects: Vec<String>,
) -> Result<Manifest, String> {
    let fallible = crate::calculus::rust::fallible_functions(program)?;
    let function = program
        .functions
        .get(usize::try_from(entry).map_err(|error| error.to_string())?)
        .ok_or_else(|| format!("the program has no function {entry}"))?;
    let exports = vec![Export {
        function: entry,
        name: EXPORT_NAME.to_owned(),
        parameters: vec![Passing::Own; function.types.len()],
        errors: if fallible.get(entry as usize).copied().unwrap_or(false) {
            Errors::Overflow
        } else {
            Errors::None
        },
    }];
    // A root of the type of a command's step is a command: its package gets
    // a driver. A root of any other type is an ordinary pure root and gets
    // none, so no error code is needed to tell them apart (§17.13).
    let command = target == "rust-std"
        && crate::calculus::rust::host::recognize(program, &exports, EXPORT_NAME).is_ok();
    Ok(Manifest {
        spec: package::MANIFEST_SPEC.to_owned(),
        name: package.name.clone(),
        version: package.version.clone(),
        profile: target.to_owned(),
        program: program.clone(),
        exports,
        sources: vec![semantic_id.label()],
        effects,
        entry: command.then(|| EXPORT_NAME.to_owned()),
    })
}

fn file_digest(path: String, bytes: &[u8]) -> FileDigest {
    FileDigest {
        path,
        byte_length: bytes.len() as u64,
        kappa: Kappa::of(bytes),
    }
}

fn stale(message: impl Into<String>) -> LexLeanError {
    LexLeanError::from_diagnostic(Diagnostic::new(code!("LLC0204"), message))
}

fn target_error(message: impl Into<String>) -> LexLeanError {
    LexLeanError::from_diagnostic(Diagnostic::new(code!("LLC0203"), message))
}

/// Compile the requested production roots to certified Rust packages.
///
/// Every request, root, target, expectation, evidence, and package defect is
/// refused before any Lean runs or anything is published. The project is then
/// verified by the unchanged §22 pipeline, each package is rendered from the
/// verified lowered program exporting only the recorded entry, and the bundle
/// is published atomically at `<build_root>/production/<result-id>/`.
///
/// # Errors
///
/// The registered codes of §24.7, and every code of `verify`.
pub fn build(
    engine: &Engine,
    request: &ProductionRequest,
) -> Result<ProductionOutput, LexLeanError> {
    engine.bound("production", build_inner(engine, request))
}

/// What a request asks for, resolved against the checked project: each root
/// lowered and each of its packages rendered. No Lean runs here, and nothing
/// of `language/preservation-1.2/library/` is read, so every byte of a
/// package is fixed at this point.
struct Plan {
    planned: Vec<Planned>,
    lock_kappa: Kappa,
    source_id: Kappa,
    semantic_id: Kappa,
}

/// Resolve `request` against the checked project. `with_evidence` reads and
/// checks the request's GNAF evidence; a projection, which certifies
/// nothing, leaves it unread.
#[allow(clippy::too_many_lines)]
fn plan(
    engine: &Engine,
    request: &ProductionRequest,
    with_evidence: bool,
) -> Result<Plan, LexLeanError> {
    let project = &engine.project;
    let shared = engine.checked_shared(&Selection::Entrypoints)?;
    let (checked, _lock) = &*shared;
    let lock_bytes =
        crate::lock::read_lock_bytes(project).map_err(LexLeanError::from_diagnostic)?;
    let lock_kappa = Kappa::of(&lock_bytes);
    for (what, pinned, actual) in [
        ("source ID", request.expect.source_id, checked.source_id),
        (
            "semantic ID",
            request.expect.semantic_id,
            checked.semantic_id,
        ),
        ("lock digest", request.expect.lock_kappa, lock_kappa),
    ] {
        if let Some(pinned) = pinned {
            if pinned != actual {
                return Err(stale(format!(
                    "the request pins the {what} {pinned}; the project's is {actual}"
                )));
            }
        }
    }
    let descriptors: BTreeMap<String, TargetDescriptor> = targets()?
        .into_iter()
        .map(|descriptor| (descriptor.id.clone(), descriptor))
        .collect();
    let linked = crate::production::lower::linked_modules(checked);
    let all_roots =
        crate::production::lower::roots(checked).map_err(LexLeanError::from_diagnostic)?;
    let limits = project.config.limits;
    let mut planned = Vec::new();
    for wanted in &request.roots {
        let Some(root) = all_roots
            .iter()
            .find(|root| root.report.root == wanted.root)
        else {
            return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                code!("LLC0202"),
                format!(
                    "`{}` is not a production root of the project's entrypoint closure",
                    wanted.root
                ),
            )));
        };
        for target in &wanted.targets {
            let Some(descriptor) = descriptors.get(&target.id) else {
                return Err(target_error(format!(
                    "root `{}`: `{}` is not a registered target",
                    wanted.root, target.id
                )));
            };
            if descriptor.digest != target.digest {
                return Err(target_error(format!(
                    "root `{}`: target `{}` has descriptor digest {}, the request pins {}",
                    wanted.root, target.id, descriptor.digest, target.digest
                )));
            }
            if !root
                .report
                .targets
                .iter()
                .any(|row| row.target == target.id)
            {
                return Err(target_error(format!(
                    "root `{}` does not declare the target `{}`",
                    wanted.root, target.id
                )));
            }
        }
        // The root lowered to the calculus program, with its canonical bytes
        // and κ-label: kept by the thread, so a repeated request neither
        // lowers it nor serializes it again (a large program, MNIST's 4.7 MB
        // of literals, costs as much to serialize as to print).
        let kept = crate::production::lower::kept_root(
            checked.semantic_id,
            &wanted.root,
            &limits,
            || {
                crate::production::lower::lower_root(
                    &linked,
                    &root.module,
                    &root.name,
                    root.report,
                    &limits,
                )
                .map_err(LexLeanError::from_diagnostic)
            },
        )?;
        let entry = kept.lowered.entry();
        let program = &kept.lowered.program;
        let program_bytes = kept.program_bytes.clone();
        let program_kappa = kept.program_kappa;
        let mut packages = Vec::new();
        // The program lowered to the core, once per root and only when a
        // language target asks: every language prints from this lowering.
        let mut core: Option<Result<std::sync::Arc<crate::calculus::language::Lowered>, String>> =
            None;
        for target in &wanted.targets {
            let effects: Vec<String> = root
                .report
                .targets
                .iter()
                .find(|row| row.target == target.id)
                .map(|row| {
                    let ids: BTreeSet<String> = row
                        .effects
                        .iter()
                        .map(|effect| effect.effect.clone())
                        .collect();
                    ids.into_iter().collect()
                })
                .unwrap_or_default();
            let mut manifest = manifest_for(
                &wanted.package,
                &target.id,
                &program,
                entry,
                checked.semantic_id,
                effects.clone(),
            )
            .map_err(|reason| internal(format!("root `{}`: {reason}", wanted.root)))?;
            let refuse = |reason: String| {
                LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLB6005"),
                    format!(
                        "root `{}`: package `{}` for {}: {reason}",
                        wanted.root, wanted.package.name, target.id
                    ),
                ))
            };
            let rendered = if let Some(language) =
                crate::calculus::language::language_target(&target.id)
            {
                // A language target has no certificate B yet: `project`
                // answers it, `build` refuses it before any Lean runs.
                if with_evidence {
                    return Err(target_error(format!(
                        "root `{}`: `{}` is projected uncertified only; `production build` cannot certify it",
                        wanted.root, target.id
                    )));
                }
                // Each language's manifest states its own spec.
                manifest.spec = language.manifest_spec.to_owned();
                let lowered = core
                    .get_or_insert_with(|| {
                        crate::calculus::language::lowered(program_kappa, &program)
                    })
                    .clone()
                    .map_err(refuse)?;
                let files = (language.package)(&crate::calculus::language::PackageRequest {
                    program: &program,
                    program_kappa: &program_kappa.label(),
                    lowered: &lowered,
                    entry,
                    export: EXPORT_NAME,
                    name: &wanted.package.name,
                    version: &wanted.package.version,
                })
                .map_err(refuse)?;
                package::Package {
                    files: files.into_iter().collect(),
                }
            } else {
                kept_rust_package(&manifest, program_kappa).map_err(refuse)?
            };
            packages.push((target.clone(), manifest, rendered, effects));
        }
        let evidence = match request
            .evidence
            .iter()
            .find(|evidence| evidence.root == wanted.root)
        {
            Some(evidence) if with_evidence => {
                // Confinement refuses an absolute path, `..`, and any
                // symlinked component (§25.1), as `LLS8001`.
                let read = |relative: &str| -> Result<Vec<u8>, LexLeanError> {
                    let path = project
                        .confined_file(relative)
                        .map_err(LexLeanError::from_diagnostic)?;
                    std::fs::read(path.as_std_path()).map_err(|io_error| {
                        LexLeanError::from_diagnostic(Diagnostic::new(
                            code!("LLV7010"),
                            format!("evidence `{relative}`: {io_error}"),
                        ))
                    })
                };
                Some(check_gnaf(
                    &wanted.root,
                    &program,
                    read(&evidence.request)?,
                    read(&evidence.certificate)?,
                    evidence.certificate_id,
                )?)
            }
            _ => None,
        };
        planned.push(Planned {
            request: wanted.clone(),
            program_bytes,
            entry,
            packages,
            evidence,
        });
    }
    Ok(Plan {
        planned,
        lock_kappa,
        source_id: checked.source_id,
        semantic_id: checked.semantic_id,
    })
}

/// How many rendered Rust packages a process keeps: the most recent ones.
const KEPT_RUST_PACKAGES: usize = 8;

/// The digest a kept Rust package is rendered with in place of its one
/// source: no semantic ID, and unique in the files that state it.
const SOURCE_HOLE: &str = "blake3:5c1e0b7d93a24f685c1e0b7d93a24f685c1e0b7d93a24f685c1e0b7d93a24f68";

/// The files [`package::package`] writes for `manifest`, taken from the
/// package kept for the same program and the same manifest but its source.
///
/// A package is a function of its manifest, and of the manifest only
/// `sources` (the project's semantic ID) moves when an edit leaves the
/// root's program alone: the printed crate keeps its bytes and the
/// provenance changes in that one digest. So a package is rendered once
/// with a placeholder digest and kept by the κ of its program and of the
/// rest of its manifest; a later request with another source takes the kept
/// files and writes its own digest where the placeholder stands. The
/// placeholder must stand exactly once in `provenance.json` and nowhere
/// else, or the package is rendered directly and not kept
/// (`a_kept_rust_package_is_the_direct_package`). It lives here, outside the
/// Rust renderer's sources, so the renderer's recorded digest (§17.16) does
/// not move.
///
/// # Errors
///
/// As [`package::package`].
fn kept_rust_package(
    manifest: &Manifest,
    program_kappa: Kappa,
) -> Result<package::Package, String> {
    use crate::artifact::content_id::FramedHasher;
    type Kept = Vec<(Kappa, std::sync::Arc<package::Package>)>;
    static KEPT: std::sync::Mutex<Kept> = std::sync::Mutex::new(Vec::new());
    const PROVENANCE: &str = "provenance.json";
    let [source] = manifest.sources.as_slice() else {
        return package::package(manifest);
    };
    if source.len() != SOURCE_HOLE.len() || source == SOURCE_HOLE {
        return package::package(manifest);
    }
    let held = |program: crate::calculus::Program| Manifest {
        spec: manifest.spec.clone(),
        name: manifest.name.clone(),
        version: manifest.version.clone(),
        profile: manifest.profile.clone(),
        program,
        exports: manifest.exports.clone(),
        sources: vec![SOURCE_HOLE.to_owned()],
        effects: manifest.effects.clone(),
        entry: manifest.entry.clone(),
    };
    // The key names the program by its κ and states the rest in full.
    let shell = serde_json::to_string(&held(crate::calculus::Program {
        spec: manifest.program.spec.clone(),
        adts: Vec::new(),
        functions: Vec::new(),
    }))
    .map_err(|error| format!("package manifest does not serialize: {error}"))?;
    let mut hasher = FramedHasher::new("lexlean-kept-rust-package-v1");
    hasher.frame_kappa("program", program_kappa);
    hasher.frame("manifest", shell.as_bytes());
    let key = hasher.finish();
    let kept = {
        let mut kept = KEPT
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        kept.iter().position(|(held, _)| *held == key).map(|at| {
            let hit = kept.remove(at);
            let package = std::sync::Arc::clone(&hit.1);
            kept.push(hit);
            package
        })
    };
    let package = match kept {
        Some(package) => package,
        None => {
            let rendered = package::package(&held(manifest.program.clone()))?;
            let hole = SOURCE_HOLE.as_bytes();
            let count = |bytes: &[u8]| bytes.windows(hole.len()).filter(|at| *at == hole).count();
            let placed = rendered
                .files
                .iter()
                .all(|(path, bytes)| count(bytes) == usize::from(path == PROVENANCE));
            if !placed {
                return package::package(manifest);
            }
            let package = std::sync::Arc::new(rendered);
            let mut kept = KEPT
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            kept.push((key, std::sync::Arc::clone(&package)));
            if kept.len() > KEPT_RUST_PACKAGES {
                kept.remove(0);
            }
            package
        }
    };
    let mut files = package.files.clone();
    let provenance = files
        .get_mut(PROVENANCE)
        .ok_or_else(|| "a Rust package has no provenance".to_owned())?;
    let hole = SOURCE_HOLE.as_bytes();
    let at = provenance
        .windows(hole.len())
        .position(|window| window == hole)
        .ok_or_else(|| "a kept Rust package lost its source".to_owned())?;
    provenance[at..at + hole.len()].copy_from_slice(source.as_bytes());
    Ok(package::Package { files })
}

/// The files of one package, by their bundle-relative paths: its
/// `package.json` and each file the renderer wrote.
/// The same bytes as [`Manifest::to_file_bytes`](package::Manifest::to_file_bytes), given the program's
/// canonical file bytes (`Program::to_file_bytes`) already computed: the
/// rest of the manifest is written canonically around a unique hole and
/// the program's canonical payload is spliced into it. The canonical
/// writer is one recursive function with keys in byte order, so a nested
/// program is written exactly as the program alone; the splice changes no
/// byte (`a_spliced_manifest_is_the_canonical_manifest`). It lives here, outside
/// the Rust renderer's sources, so the renderer's recorded digest (§17.16)
/// does not move.
///
/// # Errors
///
/// As [`Manifest::to_file_bytes`](package::Manifest::to_file_bytes), and when `program_bytes` is not a
/// canonical file (no final LF) or the hole is not unique.
fn manifest_file_bytes(manifest: &Manifest, program_bytes: &[u8]) -> Result<Vec<u8>, String> {
    use crate::artifact::canonical_json::Json;
    const HOLE: &str = "lexlean-manifest-program-hole-5c1e0b7d93a24f68";
    let shell = Manifest {
        spec: manifest.spec.clone(),
        name: manifest.name.clone(),
        version: manifest.version.clone(),
        profile: manifest.profile.clone(),
        program: crate::calculus::Program {
            spec: manifest.program.spec.clone(),
            adts: Vec::new(),
            functions: Vec::new(),
        },
        exports: manifest.exports.clone(),
        sources: manifest.sources.clone(),
        effects: manifest.effects.clone(),
        entry: manifest.entry.clone(),
    };
    let text = serde_json::to_string(&shell)
        .map_err(|error| format!("package manifest does not serialize: {error}"))?;
    let mut json = Json::parse_unbounded(text.as_bytes())
        .map_err(|error| format!("package manifest is not canonical JSON: {error}"))?;
    let Json::Obj(members) = &mut json else {
        return Err("package manifest is not an object".to_owned());
    };
    members.insert("program".to_owned(), Json::Str(HOLE.to_owned()));
    let canonical = json.to_canonical_string();
    let quoted = format!("\"{HOLE}\"");
    if canonical.matches(&quoted).count() != 1 {
        return Err("package manifest: the program's hole is not unique".to_owned());
    }
    let payload = program_bytes
        .strip_suffix(b"\n")
        .ok_or_else(|| "package manifest: the program bytes lack their final LF".to_owned())?;
    let payload = std::str::from_utf8(payload)
        .map_err(|_| "package manifest: the program bytes are not UTF-8".to_owned())?;
    let mut out = canonical.replacen(&quoted, payload, 1);
    out.push('\n');
    Ok(out.into_bytes())
}

fn package_entries(
    directory: &str,
    manifest: &Manifest,
    program_bytes: &[u8],
    rendered: package::Package,
) -> Result<Vec<(String, Vec<u8>)>, LexLeanError> {
    // The program's canonical bytes were computed once per root (`plan`);
    // the manifest splices them rather than writing the program again.
    let manifest_bytes = manifest_file_bytes(manifest, program_bytes)
        .map_err(|reason| internal(format!("package manifest: {reason}")))?;
    // Decision 11 (2026-12-04): Rust keeps `package.json`; every other
    // language names LexLean's manifest `lexlean-package.json`, leaving its
    // native manifest's name to its own tools.
    let manifest_name = if crate::calculus::rust::Profile::named(&manifest.profile).is_some() {
        "package.json"
    } else {
        "lexlean-package.json"
    };
    let mut entries = vec![(format!("{directory}/{manifest_name}"), manifest_bytes)];
    for (relative, bytes) in rendered.files {
        entries.push((format!("{directory}/{relative}"), bytes));
    }
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(entries)
}

/// The packages a request names, rendered and not certified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Projection {
    /// The project's source identity.
    pub source_id: Kappa,
    /// The project's semantic identity.
    pub semantic_id: Kappa,
    /// Each package file by its bundle-relative path, in path order.
    pub files: Vec<(String, Vec<u8>)>,
}

impl Projection {
    /// The canonical `lexlean/production-projection/1` document: the two
    /// identities, `certified` false, and each file with its length, its
    /// label and its text.
    ///
    /// # Errors
    ///
    /// A package file that is not UTF-8, which no renderer writes.
    pub fn document(&self) -> Result<Vec<u8>, LexLeanError> {
        let mut files = Vec::new();
        for (path, bytes) in &self.files {
            let text = String::from_utf8(bytes.clone())
                .map_err(|_| internal(format!("projected file {path} is not UTF-8")))?;
            files.push(Json::object(vec![
                ("byte_length", Json::from_usize(bytes.len())),
                ("kappa", Json::Str(Kappa::of(bytes).label())),
                ("path", Json::Str(path.clone())),
                ("text", Json::Str(text)),
            ]));
        }
        Ok(Json::object(vec![
            ("certified", Json::Bool(false)),
            ("files", Json::Arr(files)),
            ("semantic_id", Json::Str(self.semantic_id.label())),
            ("source_id", Json::Str(self.source_id.label())),
            (
                "spec",
                Json::Str("lexlean/production-projection/1".to_owned()),
            ),
        ])
        .to_file_bytes())
    }
}

/// Render the packages `request` names, as `build` would publish them, and
/// certify nothing: no Lean runs, no certificate is generated or checked,
/// the request's evidence is not read, and nothing is written. The bytes are
/// those of `build`'s packages, which are fixed before its verification
/// begins; that they are certified is `build`'s to establish.
///
/// It needs no `production-data` (§8.4), so a check-only build answers it.
///
/// # Errors
///
/// Those of `check`, and `LLC0201` to `LLC0204` and `LLB6005` as `build`
/// reports them.
pub fn project(engine: &Engine, request: &ProductionRequest) -> Result<Projection, LexLeanError> {
    engine.bound("production", project_inner(engine, request))
}

fn project_inner(engine: &Engine, request: &ProductionRequest) -> Result<Projection, LexLeanError> {
    request.validate()?;
    let plan = plan(engine, request, false)?;
    let mut files = Vec::new();
    for planned in plan.planned {
        for (target, manifest, rendered, _) in planned.packages {
            let directory = format!("packages/{}/{}", target.id, planned.request.package.name);
            files.extend(package_entries(
                &directory,
                &manifest,
                &planned.program_bytes,
                rendered,
            )?);
        }
    }
    files.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(Projection {
        source_id: plan.source_id,
        semantic_id: plan.semantic_id,
        files,
    })
}

#[allow(clippy::too_many_lines)]
fn build_inner(
    engine: &Engine,
    request: &ProductionRequest,
) -> Result<ProductionOutput, LexLeanError> {
    request.validate()?;
    crate::production::preserve::require_library().map_err(LexLeanError::from_diagnostic)?;
    let project = &engine.project;
    let Plan {
        planned,
        lock_kappa,
        ..
    } = plan(engine, request, true)?;
    // The bundle's area is confined before verification spends its time: a
    // symlinked area is refused here, not after Lean has run (§25.1).
    project
        .confined_creatable(&format!("{}/{BUNDLE_AREA}", project.config.build_root))
        .map_err(LexLeanError::from_diagnostic)?;

    // The unchanged verification pipeline (§22), over the same selection.
    let verified = engine.verify(VerifyRequest {
        selection: Selection::Entrypoints,
    })?;
    // A project edited while it was being exported is stale, not exported.
    let lock_after =
        crate::lock::read_lock_bytes(project).map_err(LexLeanError::from_diagnostic)?;
    let (checked_source, checked_semantic) = {
        let (again, _) = engine.checked(&Selection::Entrypoints)?;
        (again.source_id, again.semantic_id)
    };
    if verified.source_id != checked_source
        || verified.semantic_id != checked_semantic
        || Kappa::of(&lock_after) != lock_kappa
        || request
            .expect
            .source_id
            .is_some_and(|pinned| pinned != verified.source_id)
        || request
            .expect
            .semantic_id
            .is_some_and(|pinned| pinned != verified.semantic_id)
    {
        return Err(stale("the project changed while it was being exported"));
    }

    let read_verified = |relative: &str| -> Result<Vec<u8>, LexLeanError> {
        std::fs::read(verified.root.join(relative).as_std_path()).map_err(|io_error| {
            internal(format!(
                "the verified directory has no `{relative}`: {io_error}"
            ))
        })
    };
    let attestation_bytes = read_verified("attestation.json")?;
    let compiler_input_bytes = read_verified("production/compiler-input.json")?;
    let preservation_bytes = read_verified("preserve/preservation.json")?;
    let preservation = parse_preservation(&preservation_bytes).map_err(internal)?;

    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut add = |path: String, bytes: Vec<u8>| -> FileDigest {
        let digest = file_digest(path.clone(), &bytes);
        files.push((path, bytes));
        digest
    };
    let attestation = add("evidence/attestation.json".to_owned(), attestation_bytes);
    let compiler_input = add(
        "evidence/compiler-input.json".to_owned(),
        compiler_input_bytes,
    );
    let preservation_file = add("evidence/preservation.json".to_owned(), preservation_bytes);

    let mut roots = Vec::new();
    for plan in planned {
        let (index, preserved) = preservation
            .roots
            .iter()
            .enumerate()
            .find(|(_, preserved)| preserved.root == plan.request.root)
            .ok_or_else(|| internal(format!("`{}` was not certified", plan.request.root)))?;
        let program_bytes = read_verified(&format!("preserve/program/R{index}.json"))?;
        if program_bytes != plan.program_bytes {
            return Err(internal(format!(
                "root `{}`: the verified program differs from the one the request was checked against",
                plan.request.root
            )));
        }
        let program = add(format!("evidence/program/R{index}.json"), program_bytes);
        // Certificates A, B and E are kernel-term data, recorded in the
        // authoring notation (SPEC.md §17.17).
        let a_path = crate::production::preserve::notation_path(&preserved.module);
        let certificate_a = CertificateRef {
            role: CertificateRole::A,
            module: preserved.module.clone(),
            theorem: preserved.theorem.clone(),
            file: add(
                format!("evidence/certificates/{a_path}"),
                read_verified(&format!("preserve/{a_path}"))?,
            ),
        };
        let mut outputs = Vec::new();
        for (target, manifest, rendered, effects) in plan.packages {
            let rendering = preserved
                .renderings
                .iter()
                .find(|rendering| rendering.target == target.id)
                .ok_or_else(|| {
                    internal(format!(
                        "root `{}` has no certified rendering in {}",
                        plan.request.root, target.id
                    ))
                })?;
            if rendering.entry.function != plan.entry {
                return Err(internal(format!(
                    "root `{}`: preservation.json records entry {}, the lowering {}",
                    plan.request.root, rendering.entry.function, plan.entry
                )));
            }
            let crate_bytes = read_verified(&format!("preserve/crate/R{index}.{}.rs", target.id))?;
            let library = rendered
                .files
                .get("src/lib.rs")
                .ok_or_else(|| internal("a package without src/lib.rs"))?;
            if !library.starts_with(&crate_bytes) {
                return Err(internal(format!(
                    "root `{}`: the package for {} does not begin with the certified crate",
                    plan.request.root, target.id
                )));
            }
            let krate = add(
                format!("evidence/crate/R{index}.{}.rs", target.id),
                crate_bytes,
            );
            let mut certificates = vec![certificate_a.clone()];
            for (role, module, theorem) in [
                (CertificateRole::B, &rendering.module, &rendering.theorem),
                (
                    CertificateRole::E,
                    &rendering.composed.module,
                    &rendering.composed.theorem,
                ),
            ] {
                let path = crate::production::preserve::notation_path(module);
                certificates.push(CertificateRef {
                    role,
                    module: module.clone(),
                    theorem: theorem.clone(),
                    file: add(
                        format!("evidence/certificates/{path}"),
                        read_verified(&format!("preserve/{path}"))?,
                    ),
                });
            }
            let directory = format!("packages/{}/{}", target.id, plan.request.package.name);
            let mut package_files = Vec::new();
            for (path, bytes) in
                package_entries(&directory, &manifest, &plan.program_bytes, rendered)?
            {
                package_files.push(add(path, bytes));
            }
            outputs.push(TargetOutput {
                target,
                package: PackageOutput {
                    name: plan.request.package.name.clone(),
                    version: plan.request.package.version.clone(),
                    directory,
                    export: EXPORT_NAME.to_owned(),
                    files: package_files,
                },
                krate,
                entry: Entry {
                    function: rendering.entry.function,
                    symbol: rendering.entry.symbol.clone(),
                },
                certification: Certification {
                    status: CertificationStatus::KernelChecked,
                    axioms: preservation.library.axioms.clone(),
                    certificates,
                },
                effects,
            });
        }
        let optimality = match plan.evidence {
            None => Optimality::NotClaimed,
            Some(evidence) => Optimality::Gnaf(Box::new(GnafOptimality {
                certificate_id: evidence.certificate_id,
                universe_id: evidence.universe_id,
                request: add(
                    format!("evidence/gnaf/R{index}/request.json"),
                    evidence.request_bytes,
                ),
                certificate: add(
                    format!("evidence/gnaf/R{index}/certificate.json"),
                    evidence.certificate_bytes,
                ),
                verdict: evidence.verdict,
            })),
        };
        roots.push(RootOutput {
            root: plan.request.root.clone(),
            index: index as u64,
            program,
            optimality,
            outputs,
        });
    }
    let mut result = ProductionResult {
        spec: RESULT_SPEC.to_owned(),
        result_id: Kappa::ZERO,
        compiler: CompilerBinding {
            version: crate::COMPILER_VERSION.to_owned(),
            semantics: crate::compiler_semantics_id_for(crate::LANGUAGE_1_2),
            lean_toolchain: crate::LEAN_TOOLCHAIN.to_owned(),
        },
        source: SourceBinding {
            source_id: verified.source_id,
            semantic_id: verified.semantic_id,
            lock_kappa,
        },
        verification: VerificationBinding {
            build_id: verified.build_id,
            attestation_id: verified.attestation_id,
            attestation,
            compiler_input,
            preservation: preservation_file,
        },
        roots,
    };
    result.result_id = result.recomputed_id();
    files.push((RESULT_FILE.to_owned(), result.to_json()));
    files.sort_by(|left, right| left.0.cmp(&right.0));
    // The bundle states exactly what it holds; replay is the check.
    replay_files(&files)?;
    let guard = acquire_lock(project)?;
    publish_tree(project, BUNDLE_AREA, result.result_id.hex(), &files, &guard)?;
    drop(guard);
    Ok(ProductionOutput {
        bundle: Utf8PathBuf::from(format!(
            "{}/{BUNDLE_AREA}/{}",
            project.config.build_root,
            result.result_id.hex().to_owned()
        )),
        result,
    })
}

// ---------------------------------------------------------------------------
// Replay
// ---------------------------------------------------------------------------

/// The closed replay statuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReplayStatus {
    /// Every identity, digest, binding, re-rendered package, target
    /// descriptor, and certificate verdict agrees. Lean was not run: this is
    /// never `kernel-checked`.
    BindingsVerified,
}

/// What a replay established (`lexlean/production-replay/2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayReport {
    /// Exactly [`REPLAY_SPEC`].
    pub spec: String,
    /// The replayed result.
    pub result_id: Kappa,
    /// The status.
    pub status: ReplayStatus,
    /// The number of outputs replayed.
    pub outputs: u64,
    /// The stages not re-run: [`NOT_RECHECKED`].
    pub not_rechecked: Vec<String>,
}

fn replay_error(message: impl Into<String>) -> LexLeanError {
    LexLeanError::from_diagnostic(Diagnostic::new(code!("LLV7102"), message))
}

/// Replay a published bundle without the source, Lean, or the network.
///
/// # Errors
///
/// `LLS8001` for a symlink or special file in the bundle, `LLV7102` for any
/// disagreement, and `LLV7010` for an unreadable file.
pub fn verify_artifact(bundle: &Utf8Path) -> Result<ReplayReport, LexLeanError> {
    replay_files(&collect_bundle(bundle)?)
}

fn collect_bundle(bundle: &Utf8Path) -> Result<Vec<(String, Vec<u8>)>, LexLeanError> {
    let security =
        |message: String| LexLeanError::from_diagnostic(Diagnostic::new(code!("LLS8001"), message));
    let metadata = std::fs::symlink_metadata(bundle.as_std_path()).map_err(|io_error| {
        LexLeanError::from_diagnostic(Diagnostic::new(
            code!("LLV7010"),
            format!("{bundle}: {io_error}"),
        ))
    })?;
    if !metadata.is_dir() {
        return Err(security(format!("{bundle} is not a directory")));
    }
    let mut files = Vec::new();
    for entry in walkdir::WalkDir::new(bundle.as_std_path()).follow_links(false) {
        let entry = entry.map_err(|error| {
            LexLeanError::from_diagnostic(Diagnostic::new(code!("LLV7010"), error.to_string()))
        })?;
        let relative_path = entry
            .path()
            .strip_prefix(bundle.as_std_path())
            .map_err(|error| replay_error(format!("bundle path is outside its root: {error}")))?;
        let kind = entry.file_type();
        if kind.is_symlink() {
            return Err(security(format!(
                "`{}` in the bundle is a symlink",
                relative_path.display()
            )));
        }
        if !kind.is_dir() && !kind.is_file() {
            return Err(security(format!(
                "`{}` in the bundle is a special file",
                relative_path.display()
            )));
        }
        // Only actual path separators become `/`: on Unix a backslash
        // belongs to its filename and must not alias a different file.
        let relative = relative_path
            .components()
            .map(|component| {
                component
                    .as_os_str()
                    .to_str()
                    .ok_or_else(|| replay_error("a bundle filename is not valid UTF-8"))
            })
            .collect::<Result<Vec<_>, _>>()?
            .join("/");
        if kind.is_dir() {
            continue;
        }
        let bytes = std::fs::read(entry.path()).map_err(|io_error| {
            LexLeanError::from_diagnostic(Diagnostic::new(
                code!("LLV7010"),
                format!("`{relative}`: {io_error}"),
            ))
        })?;
        files.push((relative, bytes));
    }
    files.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(files)
}

#[allow(clippy::too_many_lines)]
fn replay_files(files: &[(String, Vec<u8>)]) -> Result<ReplayReport, LexLeanError> {
    let mut by_path: BTreeMap<&str, &[u8]> = BTreeMap::new();
    for (path, bytes) in files {
        if by_path.insert(path.as_str(), bytes.as_slice()).is_some() {
            return Err(replay_error(format!(
                "the bundle inventory contains duplicate path `{path}`"
            )));
        }
    }
    let result_bytes = by_path
        .get(RESULT_FILE)
        .ok_or_else(|| replay_error("the bundle has no result.json"))?;
    Json::parse(result_bytes).map_err(|error| replay_error(format!("result.json: {error}")))?;
    let result: ProductionResult = serde_json::from_slice(result_bytes)
        .map_err(|error| replay_error(format!("result.json: {error}")))?;
    if result.spec != RESULT_SPEC {
        return Err(replay_error(format!(
            "result.json has spec `{}`, expected `{RESULT_SPEC}`",
            result.spec
        )));
    }
    if result.to_json() != *result_bytes {
        return Err(replay_error(
            "result.json is not in canonical serialization",
        ));
    }
    let recomputed = result.recomputed_id();
    if recomputed != result.result_id {
        return Err(replay_error(format!(
            "result.json states result {}, its content hashes to {recomputed}",
            result.result_id
        )));
    }
    let this_compiler = crate::compiler_semantics_id_for(crate::LANGUAGE_1_2);
    if result.compiler.semantics != this_compiler
        || result.compiler.lean_toolchain != crate::LEAN_TOOLCHAIN
    {
        return Err(replay_error(format!(
            "the result was produced by compiler semantics {} under {}; this compiler is {this_compiler} under {}, and replay needs the producing compiler",
            result.compiler.semantics,
            result.compiler.lean_toolchain,
            crate::LEAN_TOOLCHAIN
        )));
    }

    // Every file the result states, and no other.
    let mut stated: BTreeSet<String> = BTreeSet::new();
    stated.insert(RESULT_FILE.to_owned());
    let mut check = |digest: &FileDigest| -> Result<&[u8], LexLeanError> {
        let bytes = by_path
            .get(digest.path.as_str())
            .copied()
            .ok_or_else(|| replay_error(format!("the bundle has no `{}`", digest.path)))?;
        if bytes.len() as u64 != digest.byte_length || Kappa::of(bytes) != digest.kappa {
            return Err(replay_error(format!(
                "`{}` does not have the length and κ-label the result states",
                digest.path
            )));
        }
        stated.insert(digest.path.clone());
        Ok(bytes)
    };

    let attestation =
        attestation_facts(check(&result.verification.attestation)?).map_err(replay_error)?;
    let compiler_input = check(&result.verification.compiler_input)?;
    let preservation_bytes = check(&result.verification.preservation)?;
    let bind = |what: &str, holds: bool| -> Result<(), LexLeanError> {
        if holds {
            Ok(())
        } else {
            Err(replay_error(format!("{what} disagrees with the bundle")))
        }
    };
    bind(
        "the attestation ID",
        attestation.attestation_id == result.verification.attestation_id,
    )?;
    bind(
        "the compiler version",
        attestation.compiler_version == result.compiler.version,
    )?;
    bind(
        "the compiler semantics",
        attestation.compiler_semantics == result.compiler.semantics,
    )?;
    bind(
        "the source ID",
        attestation.source_id == result.source.source_id,
    )?;
    bind(
        "the semantic ID",
        attestation.semantic_id == result.source.semantic_id,
    )?;
    bind(
        "the build ID",
        attestation.build_id == result.verification.build_id,
    )?;
    bind(
        "the compiler input the attestation binds",
        attestation.compiler_input == (compiler_input.len() as u64, Kappa::of(compiler_input)),
    )?;
    require_compiler_input_identity(compiler_input).map_err(replay_error)?;
    bind(
        "the preservation record the attestation binds",
        attestation.preservation
            == (
                preservation_bytes.len() as u64,
                Kappa::of(preservation_bytes),
            ),
    )?;
    let preservation = parse_preservation(preservation_bytes).map_err(replay_error)?;
    let descriptors: BTreeMap<String, TargetDescriptor> = targets()?
        .into_iter()
        .map(|descriptor| (descriptor.id.clone(), descriptor))
        .collect();
    let semantic_hex = result.source.semantic_id.label();

    if !strictly_ascending(&result.roots, |root| root.root.clone()) || result.roots.is_empty() {
        return Err(replay_error(
            "the result's roots are not strictly ascending",
        ));
    }
    let mut outputs = 0u64;
    for root in &result.roots {
        let preserved = usize::try_from(root.index)
            .ok()
            .and_then(|index| preservation.roots.get(index))
            .filter(|preserved| preserved.root == root.root)
            .ok_or_else(|| {
                replay_error(format!(
                    "the preservation record has no root `{}` at R{}",
                    root.root, root.index
                ))
            })?;
        bind(
            &format!("root `{}`'s program path", root.root),
            root.program.path == format!("evidence/program/R{}.json", root.index),
        )?;
        let program_bytes = check(&root.program)?;
        bind(
            &format!("root `{}`'s program digest", root.root),
            (preserved.program.byte_length, preserved.program.kappa)
                == (program_bytes.len() as u64, Kappa::of(program_bytes)),
        )?;
        let program = Program::parse(program_bytes)
            .map_err(|reason| replay_error(format!("root `{}`: {reason}", root.root)))?;
        if program.to_file_bytes() != program_bytes {
            return Err(replay_error(format!(
                "root `{}`: the program is not canonical",
                root.root
            )));
        }
        match &root.optimality {
            Optimality::NotClaimed => {}
            Optimality::Gnaf(gnaf) => {
                let request_bytes = check(&gnaf.request)?.to_vec();
                let certificate_bytes = check(&gnaf.certificate)?.to_vec();
                let rechecked = check_gnaf(
                    &root.root,
                    &program,
                    request_bytes,
                    certificate_bytes,
                    gnaf.certificate_id,
                )
                .map_err(|error| replay_error(format!("root `{}`: {error}", root.root)))?;
                bind(
                    &format!("root `{}`'s GNAF universe", root.root),
                    rechecked.universe_id == gnaf.universe_id,
                )?;
                bind(
                    &format!("root `{}`'s GNAF verdict", root.root),
                    rechecked.verdict == gnaf.verdict,
                )?;
            }
        }
        if root.outputs.is_empty()
            || !strictly_ascending(&root.outputs, |output| output.target.id.clone())
        {
            return Err(replay_error(format!(
                "root `{}`: outputs are empty or not strictly ascending",
                root.root
            )));
        }
        for output in &root.outputs {
            outputs += 1;
            let target = &output.target.id;
            let descriptor = descriptors
                .get(target)
                .ok_or_else(|| replay_error(format!("`{target}` is not a registered target")))?;
            bind(
                &format!("root `{}`'s {target} descriptor digest", root.root),
                descriptor.digest == output.target.digest,
            )?;
            let rendering = preserved
                .renderings
                .iter()
                .find(|rendering| rendering.target == *target)
                .ok_or_else(|| {
                    replay_error(format!(
                        "root `{}` has no certified rendering in {target}",
                        root.root
                    ))
                })?;
            bind(
                &format!("root `{}`'s {target} entry", root.root),
                rendering.entry.function == output.entry.function
                    && rendering.entry.symbol == output.entry.symbol
                    && output.entry.symbol == format!("f{}", output.entry.function),
            )?;
            bind(
                &format!("root `{}`'s {target} crate path", root.root),
                output.krate.path == format!("evidence/crate/R{}.{target}.rs", root.index),
            )?;
            let crate_bytes = check(&output.krate)?;
            bind(
                &format!("root `{}`'s {target} crate digest", root.root),
                (rendering.krate.byte_length, rendering.krate.kappa)
                    == (crate_bytes.len() as u64, Kappa::of(crate_bytes)),
            )?;
            // The certification is recomputed, never read: the record of
            // the certificates is what the attestation binds.
            bind(
                &format!("root `{}`'s {target} certification status", root.root),
                output.certification.status == CertificationStatus::KernelChecked
                    && output.certification.axioms == preservation.library.axioms,
            )?;
            let expected: [(CertificateRole, &str, &str, u64, Kappa); 3] = [
                (
                    CertificateRole::A,
                    &preserved.module,
                    &preserved.theorem,
                    preserved.byte_length,
                    preserved.kappa,
                ),
                (
                    CertificateRole::B,
                    &rendering.module,
                    &rendering.theorem,
                    rendering.byte_length,
                    rendering.kappa,
                ),
                (
                    CertificateRole::E,
                    &rendering.composed.module,
                    &rendering.composed.theorem,
                    rendering.composed.byte_length,
                    rendering.composed.kappa,
                ),
            ];
            if output.certification.certificates.len() != expected.len() {
                return Err(replay_error(format!(
                    "root `{}`'s {target} certification does not state certificates A, B, and E",
                    root.root
                )));
            }
            for (stated_certificate, (role, module, theorem, length, sha)) in
                output.certification.certificates.iter().zip(expected)
            {
                bind(
                    &format!("root `{}`'s {target} certificate {role:?}", root.root),
                    stated_certificate.role == role
                        && stated_certificate.module == module
                        && stated_certificate.theorem == theorem
                        && stated_certificate.file.path
                            == format!(
                                "evidence/certificates/{}",
                                crate::production::preserve::notation_path(module)
                            )
                        && (
                            stated_certificate.file.byte_length,
                            stated_certificate.file.kappa,
                        ) == (length, sha),
                )?;
                check(&stated_certificate.file)?;
            }
            // The package is re-rendered from its manifest and must be the
            // bundled package, exporting only the recorded entry.
            let package = &output.package;
            let directory = format!("packages/{target}/{}", package.name);
            bind(
                &format!("root `{}`'s {target} package directory", root.root),
                package.directory == directory && package.export == EXPORT_NAME,
            )?;
            let mut package_bytes: BTreeMap<String, &[u8]> = BTreeMap::new();
            for file in &package.files {
                let relative = file
                    .path
                    .strip_prefix(&format!("{directory}/"))
                    .ok_or_else(|| replay_error(format!("`{}` is outside its package", file.path)))?
                    .to_owned();
                package_bytes.insert(relative, check(file)?);
            }
            let manifest_bytes = package_bytes
                .get("package.json")
                .ok_or_else(|| replay_error(format!("{directory} has no package.json")))?;
            let manifest = Manifest::parse(manifest_bytes)
                .map_err(|reason| replay_error(format!("{directory}: {reason}")))?;
            let expected_manifest = manifest_for(
                &PackageName {
                    name: package.name.clone(),
                    version: package.version.clone(),
                },
                target,
                &program,
                output.entry.function,
                result.source.semantic_id,
                output.effects.clone(),
            )
            .map_err(|reason| replay_error(format!("{directory}: {reason}")))?;
            bind(
                &format!("{directory}'s manifest"),
                manifest == expected_manifest
                    && manifest.sources == vec![semantic_hex.clone()]
                    && expected_manifest.to_file_bytes().ok().as_deref() == Some(*manifest_bytes),
            )?;
            let rendered = package::package(&manifest)
                .map_err(|reason| replay_error(format!("{directory}: {reason}")))?;
            let rendered_names: BTreeSet<&str> = rendered
                .files
                .keys()
                .map(String::as_str)
                .chain(["package.json"])
                .collect();
            let bundled_names: BTreeSet<&str> = package_bytes.keys().map(String::as_str).collect();
            bind(
                &format!("{directory}'s file set"),
                rendered_names == bundled_names,
            )?;
            for (relative, bytes) in &rendered.files {
                bind(
                    &format!("{directory}/{relative}"),
                    package_bytes.get(relative).copied() == Some(bytes.as_slice()),
                )?;
            }
            let library = rendered
                .files
                .get("src/lib.rs")
                .ok_or_else(|| replay_error(format!("{directory} renders no src/lib.rs")))?;
            bind(
                &format!("{directory}/src/lib.rs as the certified crate"),
                library.starts_with(crate_bytes),
            )?;
        }
    }
    let present: BTreeSet<String> = by_path.keys().map(|path| (*path).to_owned()).collect();
    if let Some(extra) = present.difference(&stated).next() {
        return Err(replay_error(format!(
            "the bundle holds `{extra}`, which the result does not state"
        )));
    }
    Ok(ReplayReport {
        spec: REPLAY_SPEC.to_owned(),
        result_id: result.result_id,
        status: ReplayStatus::BindingsVerified,
        outputs,
        not_rechecked: NOT_RECHECKED
            .iter()
            .map(|stage| (*stage).to_owned())
            .collect(),
    })
}

impl ReplayReport {
    /// The canonical file bytes.
    #[must_use]
    pub fn to_json(&self) -> Vec<u8> {
        canonical_bytes(self)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{attestation_facts, collect_bundle, replay_files, require_compiler_input_identity};
    use crate::artifact::canonical_json::Json;
    use crate::artifact::content_id::{attestation_id, Kappa};
    use camino::Utf8Path;

    fn compiler_with_version(version: Json) -> Json {
        Json::object(vec![
            ("version", version),
            (
                "compiler_semantics",
                Json::Str(Kappa::of(b"compiler semantics fixture").label()),
            ),
        ])
    }

    fn hashed_attestation(mut body: BTreeMap<String, Json>) -> Vec<u8> {
        body.remove("attestation_id");
        let id = attestation_id(&Json::Obj(body.clone()).to_canonical_string());
        body.insert("attestation_id".to_owned(), Json::Str(id.label()));
        Json::Obj(body).to_file_bytes()
    }

    fn attestation_with_compiler(compiler: Option<Json>) -> Vec<u8> {
        let digest = Kappa::of(b"attestation fixture").label();
        let row = || {
            Json::object(vec![
                ("byte_length", Json::Int(1)),
                ("kappa", Json::Str(digest.clone())),
            ])
        };
        let mut fields = vec![
            ("spec", Json::Str("lexlean/attestation/4".to_owned())),
            ("status", Json::Str("verified".to_owned())),
            ("source_id", Json::Str(digest.clone())),
            ("semantic_id", Json::Str(digest.clone())),
            ("build_id", Json::Str(digest.clone())),
            ("compiler_input", row()),
            ("preservation", row()),
            (
                "toolchain",
                Json::object(vec![
                    (
                        "lean",
                        Json::object(vec![(
                            "version_output",
                            Json::Str("Lean (version 4.32.2, release)".to_owned()),
                        )]),
                    ),
                    (
                        "lake",
                        Json::object(vec![(
                            "version_output",
                            Json::Str("Lake version 5.0.0 (Lean version 4.32.2)".to_owned()),
                        )]),
                    ),
                ]),
            ),
        ];
        if let Some(compiler) = compiler {
            fields.push(("lexlean", compiler));
        }
        hashed_attestation(
            fields
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
        )
    }

    fn edited_attestation(path: &[&str], value: Option<Json>) -> Vec<u8> {
        let bytes =
            attestation_with_compiler(Some(compiler_with_version(Json::Str("0.0.1".to_owned()))));
        let Json::Obj(mut body) = Json::parse(&bytes).expect("fixture JSON") else {
            panic!("fixture object");
        };
        let (field, parents) = path.split_last().expect("a field path");
        let mut object = &mut body;
        for parent in parents {
            let Some(Json::Obj(child)) = object.get_mut(*parent) else {
                panic!("fixture object {parent}");
            };
            object = child;
        }
        if let Some(value) = value {
            object.insert((*field).to_owned(), value);
        } else {
            object.remove(*field);
        }
        hashed_attestation(body)
    }

    #[test]
    fn attestation_facts_refuses_missing_compiler_version() {
        for compiler in [None, Some(Json::object(Vec::new()))] {
            assert!(
                attestation_facts(&attestation_with_compiler(compiler)).is_err(),
                "a hash-correct attestation must state its producing compiler version"
            );
        }
    }

    #[test]
    fn attestation_facts_refuses_non_string_compiler_version() {
        let compiler = compiler_with_version(Json::Int(1));
        assert!(
            attestation_facts(&attestation_with_compiler(Some(compiler))).is_err(),
            "a hash-correct attestation's producing compiler version must be a string"
        );
    }

    #[test]
    fn attestation_facts_refuses_empty_compiler_version() {
        let compiler = compiler_with_version(Json::Str(String::new()));
        assert!(
            attestation_facts(&attestation_with_compiler(Some(compiler))).is_err(),
            "a hash-correct attestation's producing compiler version must not be empty"
        );
    }

    #[test]
    fn attestation_facts_accepts_a_producing_compiler_version() {
        let compiler = compiler_with_version(Json::Str("0.0.1".to_owned()));
        let facts = attestation_facts(&attestation_with_compiler(Some(compiler)))
            .expect("the producing version may differ from this compiler's version");
        assert_eq!(facts.compiler_version, "0.0.1");
    }

    #[test]
    fn attestation_facts_refuses_missing_or_malformed_compiler_semantics() {
        for value in [
            None,
            Some(Json::Int(1)),
            Some(Json::Str(String::new())),
            Some(Json::Str("not a digest".to_owned())),
            Some(Json::Str("A".repeat(64))),
        ] {
            let bytes = edited_attestation(&["lexlean", "compiler_semantics"], value.clone());
            assert!(
                attestation_facts(&bytes).is_err(),
                "a hash-correct attestation needs a compiler-semantics digest: {value:?}"
            );
        }
    }

    #[test]
    fn attestation_facts_refuses_missing_or_malformed_verification_envelope() {
        for (field, wrong) in [("spec", "lexlean/attestation/3"), ("status", "unverified")] {
            for value in [None, Some(Json::Int(1)), Some(Json::Str(wrong.to_owned()))] {
                let bytes = edited_attestation(&[field], value.clone());
                assert!(
                    attestation_facts(&bytes).is_err(),
                    "a hash-correct attestation needs its verification envelope: {field} = {value:?}"
                );
            }
        }
    }

    #[test]
    fn attestation_facts_refuses_missing_or_malformed_toolchain_facts() {
        let paths: &[&[&str]] = &[
            &["toolchain"],
            &["toolchain", "lean"],
            &["toolchain", "lake"],
            &["toolchain", "lean", "version_output"],
            &["toolchain", "lake", "version_output"],
        ];
        for path in paths {
            for value in [None, Some(Json::Int(1)), Some(Json::object(Vec::new()))] {
                let bytes = edited_attestation(path, value.clone());
                assert!(
                    attestation_facts(&bytes).is_err(),
                    "a hash-correct attestation needs toolchain facts: {path:?} = {value:?}"
                );
            }
        }
    }

    #[test]
    fn attestation_facts_refuses_foreign_or_colliding_lean_versions() {
        for (tool, banner) in [
            ("lean", ""),
            ("lean", "unrecognized banner 4.32.2"),
            ("lean", "Lean (version 4.32.1, release)"),
            ("lean", "Lean (version 4.32.20, release)"),
            ("lean", "Lean (version 4.32.10, release)"),
            ("lean", "Lean (version 4.32.2-rc1, release)"),
            ("lean", "Lean (version 4.31.0, built with 4.32.2)"),
            ("lean", "Lean (version 4.32.2, release"),
            ("lean", "Lean (version 4.32.2, release)\nextra output"),
            ("lake", ""),
            ("lake", "unrecognized banner 4.32.2"),
            ("lake", "Lake version 5.0.0 (Lean version 4.32.1)"),
            ("lake", "Lake version 5.0.0 (Lean version 4.32.20)"),
            ("lake", "Lake version 5.0.0 (Lean version 4.32.10)"),
            ("lake", "Lake version 5.0.0 (Lean version 4.32.2-rc1)"),
            ("lake", "Lake version 4.32.2 (Lean version 4.31.0)"),
            ("lake", "Lake version 5.0.0 (Lean version 4.32.2"),
            (
                "lake",
                "Lake version 5.0.0 (Lean version 4.32.2)\nextra output",
            ),
        ] {
            let bytes = edited_attestation(
                &["toolchain", tool, "version_output"],
                Some(Json::Str(banner.to_owned())),
            );
            assert!(
                attestation_facts(&bytes).is_err(),
                "a hash-correct attestation needs the pinned Lean version: {tool}: {banner:?}"
            );
        }
    }

    #[test]
    fn compiler_input_identity_refuses_missing_malformed_or_foreign_facts() {
        for value in [
            serde_json::json!({}),
            serde_json::json!([{"version": crate::LEAN_VERSION, "githash": crate::LEAN_GITHASH}]),
            serde_json::json!({"lean": [crate::LEAN_VERSION, crate::LEAN_GITHASH]}),
            serde_json::json!({"lean": 1}),
            serde_json::json!({"lean": {"version": crate::LEAN_VERSION}}),
            serde_json::json!({"lean": {"githash": crate::LEAN_GITHASH}}),
            serde_json::json!({"lean": {"version": 1, "githash": crate::LEAN_GITHASH}}),
            serde_json::json!({"lean": {"version": crate::LEAN_VERSION, "githash": 1}}),
            serde_json::json!({"lean": {"version": "4.32.10", "githash": crate::LEAN_GITHASH}}),
            serde_json::json!({"lean": {"version": crate::LEAN_VERSION, "githash": "0".repeat(40)}}),
        ] {
            let bytes = serde_json::to_vec(&value).expect("JSON");
            assert!(
                require_compiler_input_identity(&bytes).is_err(),
                "a compiler input needs the pinned Lean identity: {value}"
            );
        }
        let version = serde_json::to_string(crate::LEAN_VERSION).expect("JSON string");
        let githash = serde_json::to_string(crate::LEAN_GITHASH).expect("JSON string");
        let lean = format!("{{\"version\":{version},\"githash\":{githash}}}");
        for bytes in [
            format!("{{\"lean\":{lean}}} null"),
            format!("{{\"lean\":{lean},\"lean\":{lean}}}"),
            format!("{{\"lean\":{{\"version\":{version},\"version\":{version},\"githash\":{githash}}}}}"),
            format!("{{\"lean\":{{\"version\":{version},\"githash\":{githash},\"githash\":{githash}}}}}"),
        ] {
            assert!(
                require_compiler_input_identity(bytes.as_bytes()).is_err(),
                "a compiler input needs one unambiguous Lean identity: {bytes}"
            );
        }
    }

    #[test]
    fn compiler_input_identity_skips_deep_payloads_before_and_after_lean() {
        let lean = serde_json::json!({
            "version": crate::LEAN_VERSION,
            "githash": crate::LEAN_GITHASH,
        })
        .to_string();
        for depth in [129, 257, 2048] {
            let nested = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
            for bytes in [
                format!("{{\"payload\":{nested},\"lean\":{lean}}}"),
                format!("{{\"lean\":{lean},\"payload\":{nested}}}"),
            ] {
                require_compiler_input_identity(bytes.as_bytes())
                    .expect("reading the identity does not impose a payload nesting limit");
            }
        }
    }

    fn literal_backslashes() -> bool {
        if std::path::Path::new("evidence\\attestation.json")
            .components()
            .count()
            == 1
        {
            true
        } else {
            eprintln!("bundle inventory: this host treats backslashes as path separators; literal-backslash assertions did not run (§8.3)");
            false
        }
    }

    #[test]
    fn bundle_collection_preserves_literal_backslash_filenames() {
        let directory = tempfile::tempdir().expect("tempdir");
        let bundle = Utf8Path::from_path(directory.path()).expect("UTF-8 tempdir");
        std::fs::create_dir(bundle.join("evidence")).expect("mkdir");
        std::fs::write(bundle.join("evidence/attestation.json"), b"canonical").expect("write");
        assert_eq!(
            collect_bundle(bundle).expect("collect"),
            [(
                "evidence/attestation.json".to_owned(),
                b"canonical".to_vec()
            )]
        );
        if literal_backslashes() {
            std::fs::write(bundle.join("evidence\\attestation.json"), b"alias").expect("write");
            assert_eq!(
                collect_bundle(bundle).expect("collect"),
                [
                    (
                        "evidence/attestation.json".to_owned(),
                        b"canonical".to_vec()
                    ),
                    ("evidence\\attestation.json".to_owned(), b"alias".to_vec()),
                ]
            );
        }
    }

    #[test]
    fn bundle_collection_does_not_restore_a_moved_canonical_filename() {
        let directory = tempfile::tempdir().expect("tempdir");
        let bundle = Utf8Path::from_path(directory.path()).expect("UTF-8 tempdir");
        std::fs::create_dir(bundle.join("evidence")).expect("mkdir");
        let canonical = bundle.join("evidence/attestation.json");
        std::fs::write(&canonical, b"canonical").expect("write");
        assert_eq!(collect_bundle(bundle).expect("collect").len(), 1);
        if literal_backslashes() {
            std::fs::rename(&canonical, bundle.join("evidence\\attestation.json")).expect("rename");
            assert_eq!(
                collect_bundle(bundle).expect("collect"),
                [(
                    "evidence\\attestation.json".to_owned(),
                    b"canonical".to_vec()
                )]
            );
        }
    }

    #[test]
    fn bundle_collection_refuses_non_utf8_filenames() {
        let directory = tempfile::tempdir().expect("tempdir");
        let bundle = Utf8Path::from_path(directory.path()).expect("UTF-8 tempdir");
        std::fs::write(bundle.join("canonical.json"), b"canonical").expect("write");
        assert_eq!(collect_bundle(bundle).expect("collect").len(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;

            let invalid = std::ffi::OsStr::from_bytes(b"invalid\xff.json");
            if std::fs::write(directory.path().join(invalid), b"invalid").is_ok() {
                let error = collect_bundle(bundle).expect_err("non-UTF-8 filenames are refused");
                assert_eq!(error.diagnostics[0].code.as_str(), "LLV7102");
                assert!(error.diagnostics[0].message.contains("UTF-8"));
                return;
            }
        }
        eprintln!("bundle inventory: this host's filesystem refuses non-UTF-8 filenames; only the portable assertions ran (§8.3)");
    }

    #[test]
    fn replay_inventory_refuses_duplicate_paths_before_reading_the_result() {
        let files = vec![
            ("evidence/attestation.json".to_owned(), b"same".to_vec()),
            ("evidence/attestation.json".to_owned(), b"same".to_vec()),
        ];
        let error = replay_files(&files).expect_err("duplicate inventory paths are refused");
        assert_eq!(error.diagnostics[0].code.as_str(), "LLV7102");
        assert!(error.diagnostics[0].message.contains("duplicate"));
        assert!(error.diagnostics[0]
            .message
            .contains("evidence/attestation.json"));
    }
}

pub mod generated;

/// The fuel a run of a production root is given: steps of the reference
/// interpreter (§17.14).
pub const RUN_FUEL: u64 = 1 << 34;

/// What a run of a production root on byte arguments computed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// The project's source identity.
    pub source_id: Kappa,
    /// The project's semantic identity.
    pub semantic_id: Kappa,
    /// The bytes the root returned.
    pub bytes: Vec<u8>,
    /// The interpreter steps the run charged.
    pub steps: u64,
}

/// Run the production root `root` (its full name, as an eligibility report
/// states it) on `arguments`, each a `Bytes` value, with the reference
/// interpreter: the evaluator the fixture theorems confirm against
/// `TargetSemantics.eval` (§17.14). The root must be eligible, as for
/// `production build`, and must return `Bytes`.
///
/// Nothing is certified and nothing is written: this is the meaning of the
/// projection computed directly, for a host that wants a generator's bytes
/// now and the certified package later.
///
/// # Errors
///
/// `LLC0202` when `root` is not a production root of the entrypoint
/// closure, and `LLC0001` when the run is stuck, exhausts its fuel,
/// overflows, or returns something that is not `Bytes`.
pub fn run(engine: &Engine, root: &str, arguments: &[Vec<u8>]) -> Result<Run, LexLeanError> {
    engine.bound("production", run_inner(engine, root, arguments))
}

fn run_inner(engine: &Engine, root: &str, arguments: &[Vec<u8>]) -> Result<Run, LexLeanError> {
    use crate::calculus::{Outcome, Value};
    let project = &engine.project;
    let shared = engine.checked_shared(&Selection::Entrypoints)?;
    let (checked, _lock) = &*shared;
    // The lowered program is a function of the checked project, the root
    // and the limits, and what a run returns is a function of the program
    // and the arguments: a kept process keeps both (`generated`).
    let kept = crate::production::lower::kept_root(
        checked.semantic_id,
        root,
        &project.config.limits,
        || {
            let linked = crate::production::lower::linked_modules(checked);
            let all_roots =
                crate::production::lower::roots(checked).map_err(LexLeanError::from_diagnostic)?;
            let Some(found) = all_roots.iter().find(|row| row.report.root == root) else {
                return Err(LexLeanError::from_diagnostic(Diagnostic::new(
                    code!("LLC0202"),
                    format!(
                        "`{root}` is not a production root of the project's entrypoint closure"
                    ),
                )));
            };
            crate::production::lower::lower_root(
                &linked,
                &found.module,
                &found.name,
                found.report,
                &project.config.limits,
            )
            .map_err(LexLeanError::from_diagnostic)
        },
    )?;
    if let Some((bytes, steps)) = generated::ran(&kept.program_kappa, arguments) {
        return Ok(Run {
            source_id: checked.source_id,
            semantic_id: checked.semantic_id,
            bytes,
            steps,
        });
    }
    let lowered = &kept.lowered;
    let values: Vec<Value> = arguments
        .iter()
        .map(|bytes| Value::Bytes { hex: hex_of(bytes) })
        .collect();
    let refused = |what: String| {
        LexLeanError::from_diagnostic(Diagnostic::new(
            code!("LLC0001"),
            format!("root `{root}`: {what}"),
        ))
    };
    generated::interpreted();
    match run_deep(&lowered.program, lowered.entry(), &values) {
        Outcome::Value {
            value: Value::Bytes { hex },
            steps,
        } => {
            let bytes =
                bytes_of(&hex).ok_or_else(|| refused("the result is not hex".to_owned()))?;
            generated::keep(&kept.program_kappa, arguments, &bytes, steps);
            Ok(Run {
                source_id: checked.source_id,
                semantic_id: checked.semantic_id,
                bytes,
                steps,
            })
        }
        Outcome::Value { .. } => Err(refused("the result is not `Bytes`".to_owned())),
        Outcome::Overflow { steps } => Err(refused(format!("overflow after {steps} steps"))),
        Outcome::Stuck => Err(refused(
            "the run is stuck: the arguments do not fit the root's parameters".to_owned(),
        )),
        Outcome::Exhausted => Err(refused(format!("the run spent its {RUN_FUEL} steps"))),
    }
}

/// The stack a run is given where the host has threads. The reference
/// interpreter recurses on the host stack once per nested evaluation, so a
/// generator that recurses over its seed needs stack in proportion to the
/// seed: Verdant's SVG generator overflows the 8 MiB main stack at a seed of
/// 4 KiB. The size is reserved address space, committed only as it is used.
pub const RUN_STACK_BYTES: usize = 4 << 30;

fn run_deep(
    program: &Program,
    entry: u64,
    values: &[crate::calculus::Value],
) -> crate::calculus::Outcome {
    #[cfg(not(target_family = "wasm"))]
    {
        let ran = std::thread::scope(|scope| {
            std::thread::Builder::new()
                .name("lexlean-run".to_owned())
                .stack_size(RUN_STACK_BYTES)
                .spawn_scoped(scope, || {
                    crate::calculus::interp::run(program, RUN_FUEL, entry, values)
                })
                .map(|handle| handle.join())
        });
        match ran {
            Ok(Ok(outcome)) => return outcome,
            // No thread could be made: run on this one.
            Err(_) => {}
            Ok(Err(panic)) => std::panic::resume_unwind(panic),
        }
    }
    crate::calculus::interp::run(program, RUN_FUEL, entry, values)
}

fn hex_of(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Bytes from hex, or `None`.
#[must_use]
pub fn bytes_of(hex: &str) -> Option<Vec<u8>> {
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok())
        .collect()
}

#[cfg(test)]
mod splice_tests {
    use super::manifest_file_bytes;
    use crate::calculus::rust::package::{Errors, Export, Manifest, Passing, MANIFEST_SPEC};

    /// Splicing the program's canonical bytes into a manifest gives exactly
    /// the bytes the canonical writer gives the whole manifest, on every
    /// fixture program and with and without an entry.
    #[test]
    fn a_spliced_manifest_is_the_canonical_manifest() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let mut compared = 0;
        for (name, fixture) in crate::calculus::fixtures(&dir).expect("fixtures") {
            for entry in [None, Some("run".to_owned())] {
                let manifest = Manifest {
                    spec: MANIFEST_SPEC.to_owned(),
                    name: "fixture".to_owned(),
                    version: "0.1.0".to_owned(),
                    profile: "rust-std".to_owned(),
                    program: fixture.program.clone(),
                    exports: vec![Export {
                        function: fixture.entry,
                        name: "run".to_owned(),
                        parameters: vec![Passing::Own; 1],
                        errors: Errors::None,
                    }],
                    sources: vec![
                        "blake3:0000000000000000000000000000000000000000000000000000000000000000"
                            .to_owned(),
                    ],
                    effects: vec!["overflow".to_owned()],
                    entry: entry.clone(),
                };
                let whole = manifest.to_file_bytes().expect("serializes");
                let spliced = manifest_file_bytes(&manifest, &fixture.program.to_file_bytes())
                    .expect("splices");
                assert_eq!(whole, spliced, "{name}: a spliced manifest differs");
                compared += 1;
            }
        }
        assert!(compared > 200, "too few manifests compared: {compared}");
    }

    /// A package taken from the one kept for the same program is, byte for
    /// byte and file for file, the package the renderer writes directly: on
    /// every fixture program rust-std renders with this export (and the same
    /// refusal on every other), for the source it was
    /// first rendered with and for another one.
    #[test]
    fn a_kept_rust_package_is_the_direct_package() {
        use crate::artifact::content_id::Kappa;
        use crate::calculus::rust::package;
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let mut compared = 0;
        for (name, fixture) in crate::calculus::fixtures(&dir).expect("fixtures") {
            let program_kappa = Kappa::of(&fixture.program.to_file_bytes());
            for source in [
                "blake3:1111111111111111111111111111111111111111111111111111111111111111",
                "blake3:2222222222222222222222222222222222222222222222222222222222222222",
                "blake3:1111111111111111111111111111111111111111111111111111111111111111",
            ] {
                let manifest = Manifest {
                    spec: MANIFEST_SPEC.to_owned(),
                    name: "fixture".to_owned(),
                    version: "0.1.0".to_owned(),
                    profile: "rust-std".to_owned(),
                    program: fixture.program.clone(),
                    exports: vec![Export {
                        function: fixture.entry,
                        name: "run".to_owned(),
                        parameters: vec![Passing::Own; 1],
                        errors: Errors::None,
                    }],
                    sources: vec![source.to_owned()],
                    effects: vec!["overflow".to_owned()],
                    entry: None,
                };
                let direct = package::package(&manifest);
                let kept = super::kept_rust_package(&manifest, program_kappa);
                match (direct, kept) {
                    (Ok(direct), Ok(kept)) => {
                        assert_eq!(direct.files, kept.files, "{name}: a kept package differs");
                        compared += 1;
                    }
                    (Err(direct), Err(kept)) => {
                        assert_eq!(direct, kept, "{name}: a kept refusal differs");
                    }
                    (direct, kept) => panic!(
                        "{name}: one path renders and the other refuses: {:?} / {:?}",
                        direct.map(|_| ()),
                        kept.map(|_| ())
                    ),
                }
            }
        }
        // Most fixtures are refused for this one-parameter export, by both
        // paths alike; the ones that render are the comparison.
        assert!(compared >= 20, "too few packages compared: {compared}");
    }
}

#[cfg(test)]
mod kept_root_tests {
    use super::*;

    fn copy_tree(from: &std::path::Path, to: &std::path::Path) {
        for entry in std::fs::read_dir(from).expect("a directory") {
            let entry = entry.expect("an entry");
            let target = to.join(entry.file_name());
            if entry.file_type().expect("a type").is_dir() {
                std::fs::create_dir_all(&target).expect("a directory");
                copy_tree(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), &target).expect("a copy");
            }
        }
    }

    #[test]
    fn a_second_plan_of_one_root_does_not_lower_it_again() {
        let temp = tempfile::tempdir().expect("a temporary directory");
        copy_tree(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/production"),
            temp.path(),
        );
        let config = Utf8PathBuf::from_path_buf(temp.path().join("lexlean.toml")).expect("UTF-8");
        // The example's lock may be stale on a branch whose compiler semantics
        // moved before CI relocks it; lock the copy, as `lexlean lock` would.
        Engine::load(&config)
            .expect("the example loads")
            .lock(crate::api::LockRequest {
                check_only: false,
                allow_network: false,
            })
            .expect("the copy locks");
        let engine = Engine::load(&config).expect("the example loads");
        let shared = engine
            .checked_shared(&Selection::Entrypoints)
            .expect("the example checks");
        let (checked, _) = &*shared;
        let roots = crate::production::lower::roots(checked).expect("roots");
        let root = roots.first().expect("a production root");
        let target = root
            .report
            .targets
            .first()
            .expect("a target")
            .target
            .clone();
        let digest = targets()
            .expect("the descriptors")
            .into_iter()
            .find(|descriptor| descriptor.id == target)
            .expect("a registered target")
            .digest;
        let request = ProductionRequest {
            spec: REQUEST_SPEC.to_owned(),
            roots: vec![RootRequest {
                root: root.report.root.clone(),
                package: PackageName {
                    name: "kept_root".to_owned(),
                    version: "0.1.0".to_owned(),
                },
                targets: vec![TargetRef { id: target, digest }],
            }],
            expect: Expectation::default(),
            evidence: Vec::new(),
        };
        crate::production::lower::forget_kept_roots();
        let before = crate::production::lower::roots_lowered();
        let first = plan(&engine, &request, false).expect("a plan");
        let once = crate::production::lower::roots_lowered();
        let second = plan(&engine, &request, false).expect("a plan");
        let twice = crate::production::lower::roots_lowered();
        assert_eq!(once - before, 1, "the first plan lowers the root");
        assert_eq!(twice - once, 0, "the second plan lowers nothing");
        assert_eq!(
            first.planned[0].program_bytes, second.planned[0].program_bytes,
            "and plans the same program"
        );
        assert!(crate::production::lower::kept_roots_weight() > 0);
        crate::production::lower::forget_kept_roots();
    }
}
