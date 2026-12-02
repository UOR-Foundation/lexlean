//! The production export harness (SPEC.md §24.7): the committed applications
//! and expected packages under `tests/production-export/`, the exports the
//! `production-export` suite shares, and the GNAF evidence built around a
//! production root. `cargo xtask check-production-export` reports the same
//! comparison `conformance_px_01` enforces, and `--write` is the only path
//! that rewrites the expected packages.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use camino::{Utf8Path, Utf8PathBuf};
use lexlean::api::production::{ProductionOutput, ReplayReport};
use lexlean::Kappa;

use crate::production_consumer::{self, AppEvidence, Application};
use crate::support::{self, P};

/// The examples the consumer exports.
pub const EXAMPLES: [&str; 2] = ["production", "production-coverage"];

/// The standard library (§17.22), exported as the examples are.
pub const STDLIB: &str = "stdlib";

/// The bootstrap project (§17.23), exported as the examples are.
pub const BOOTSTRAP: &str = "bootstrap";

/// The helpdesk application (`EX-09`), whose project imports three source
/// packages and so is exported from a copy of its workspace.
pub const HELPDESK: &str = "helpdesk";

/// Every project the consumer exports: the examples, the standard library,
/// the bootstrap project, and the helpdesk application, whose packages
/// `check-production-export` compares.
pub const EXPORTED: [&str; 5] = [
    "production",
    "production-coverage",
    STDLIB,
    BOOTSTRAP,
    HELPDESK,
];

/// The root the GNAF evidence is built for, and where it is written.
pub const GNAF_ROOT: &str = "Production.Main.sumAll";
/// The project-relative GNAF request path.
pub const GNAF_REQUEST: &str = "evidence/sum.request.json";
/// The project-relative GNAF certificate path.
pub const GNAF_CERTIFICATE: &str = "evidence/sum.certificate.json";

/// The committed directory of one example's application and packages.
#[must_use]
pub fn fixture_dir(example: &str) -> Utf8PathBuf {
    support::repo_root()
        .join("tests/production-export")
        .join(example)
}

/// The committed application of one example.
///
/// # Panics
///
/// When `roots.json` is missing or malformed.
#[must_use]
pub fn application(example: &str) -> Application {
    let path = fixture_dir(example).join("roots.json");
    serde_json::from_slice(&std::fs::read(path.as_std_path()).expect("roots.json"))
        .expect("roots.json is an application")
}

/// GNAF evidence for a production root: a request whose reference program is
/// the root's lowered program, whose plans compute the same function, and a
/// certificate the host checker certifies.
pub struct Gnaf {
    /// The request's bytes.
    pub request: Vec<u8>,
    /// The certificate's bytes.
    pub certificate: Vec<u8>,
    /// The certificate's identity.
    pub certificate_id: Kappa,
    /// The verdict the checker gives it.
    pub verdict: serde_json::Value,
}

/// The lowered program of one production root of `project`.
///
/// # Panics
///
/// When the root is not a production root or does not lower.
#[must_use]
pub fn lowered_program(project: &P, root: &str) -> lexlean::calculus::Program {
    let checked = support::checked_project(project);
    let linked = lexlean::production::lower::linked_modules(&checked);
    let roots = lexlean::production::lower::roots(&checked).expect("roots");
    let found = roots
        .iter()
        .find(|candidate| candidate.report.root == root)
        .unwrap_or_else(|| panic!("`{root}` is a production root"));
    lexlean::production::lower::lower_root(
        &linked,
        &found.module,
        &found.name,
        found.report,
        &support::limits(project),
    )
    .expect("the root lowers")
    .program
}

/// Build GNAF evidence around `sumAll`: the committed `argmin-complete`
/// request with its reference replaced by the root's lowered program, its
/// domain by lists of naturals, and its two plans by the root's own summing
/// function; the certificate measures every system and bounds the universe
/// by the argmin the host model computes.
///
/// # Panics
///
/// When the template is missing or the host model refuses the request.
#[must_use]
pub fn gnaf_evidence(project: &P) -> Gnaf {
    use lexlean::gnaf::certification::{self, Certificate, Premise, Route};
    let program = lowered_program(project, GNAF_ROOT);
    let template: serde_json::Value = serde_json::from_slice(
        &std::fs::read(
            support::repo_root()
                .join("compiler/gnaf/argmin-complete.json")
                .as_std_path(),
        )
        .expect("the committed GNAF fixture"),
    )
    .expect("fixture JSON");
    let mut request = template["request"].clone();
    let reference = serde_json::to_value(&program).expect("program JSON");
    let summing = reference["functions"][1].clone();
    let nats = |values: &[u64]| {
        serde_json::json!({
            "kind": "list",
            "items": values.iter().map(|value| serde_json::json!({"kind": "nat", "value": value.to_string()})).collect::<Vec<_>>(),
        })
    };
    request["reference"] = reference;
    request["domain"] = serde_json::json!([
        nats(&[7]),
        nats(&[3, 4]),
        nats(&[1, 2, 3, 4, 5, 6]),
        nats(&[]),
    ]);
    request["carrier"]["result"] = serde_json::json!({"kind": "nat"});
    request["carrier"]["plans"] = serde_json::json!([
        {"function": summing.clone(), "prepares": []},
        {"function": summing, "prepares": []},
    ]);
    // The template is a generated fixture, which a regeneration may still be
    // rewriting; the request form is the compiler's, not the template's.
    request["spec"] = serde_json::json!(lexlean::gnaf::REQUEST_SPEC);
    request["universe"] = serde_json::json!(format!("blake3:{}", "0".repeat(64)));
    let mut parsed: lexlean::gnaf::Request =
        serde_json::from_value(request).expect("a request value");
    parsed.universe = lexlean::gnaf::universe_id(&parsed).expect("universe");
    let request_bytes = canonical(&parsed);
    let loaded = lexlean::gnaf::load(&request_bytes).expect("the request is valid");
    let (members, steps) = match lexlean::gnaf::answer(&loaded).expect("an answer") {
        lexlean::gnaf::Answer::Argmin { members, steps } => (members, steps),
        other => panic!("the sum universe has an argmin: {other:?}"),
    };
    let systems = match &loaded.carrier {
        carrier @ lexlean::gnaf::Carrier::Grammar { .. } => lexlean::gnaf::expand(carrier).len(),
        other => panic!("a grammar carrier: {other:?}"),
    };
    let certificate = Certificate {
        spec: "lexlean/gnaf-certificate/2".to_owned(),
        verifier: "lexlean/gnaf-certification/1".to_owned(),
        universe: loaded.universe,
        objective: loaded.objective,
        claim: loaded.claim.clone(),
        scope: loaded.scope,
        route: Route::LowerBound {
            bound: steps,
            attainers: members,
        },
        premises: vec![Premise::Measured; systems],
    };
    let certificate_bytes = canonical(&certificate);
    let certificate_id = certification::certificate_id(&certificate).expect("identity");
    let verdict = certification::check(&loaded, &certificate).expect("a verdict");
    assert!(
        matches!(verdict, certification::Verdict::Certified { .. }),
        "the sum certificate is certified: {verdict:?}"
    );
    Gnaf {
        request: request_bytes,
        certificate: certificate_bytes,
        certificate_id,
        verdict: serde_json::to_value(&verdict).expect("verdict JSON"),
    }
}

/// Canonical JSON file bytes of a serializable value.
///
/// # Panics
///
/// When the value has no canonical JSON form.
#[must_use]
pub fn canonical<T: serde::Serialize>(value: &T) -> Vec<u8> {
    lexlean::artifact::canonical_json::Json::parse(
        serde_json::to_string(value).expect("serializes").as_bytes(),
    )
    .expect("canonical")
    .to_file_bytes()
}

/// One example exported by the consumer.
pub struct Exported {
    /// The project copy.
    pub project: P,
    /// The build's output.
    pub output: ProductionOutput,
    /// The replay of the published bundle.
    pub report: ReplayReport,
    /// The GNAF evidence offered, for the example that carries one.
    pub gnaf: Option<Gnaf>,
}

impl Exported {
    /// The absolute bundle directory.
    #[must_use]
    pub fn bundle(&self) -> Utf8PathBuf {
        self.project.root.join(&self.output.bundle)
    }

    /// The verified directory retained beside the export's production area.
    #[must_use]
    pub fn verified_root(&self) -> Utf8PathBuf {
        self.bundle()
            .parent()
            .and_then(Utf8Path::parent)
            .expect("a production bundle is below its build root's production area")
            .join("verified")
            .join(self.output.result.verification.attestation_id.hex())
    }
}

/// Export one example through the public consumer, with GNAF evidence for
/// `sumAll` in `examples/production`.
///
/// # Errors
///
/// The contract's failure, as text.
pub fn export(example: &str) -> Result<Exported, String> {
    // The export reads the environment (the toolchain, `PATH`), which a case
    // that sets it for a moment must not change under it.
    let _environment = support::env_shared();
    let project = match example {
        STDLIB => P::stdlib(),
        BOOTSTRAP => P::bootstrap(),
        HELPDESK => P::workspace_project(
            "examples/helpdesk",
            &["examples/helpdesk", "std-models", "std-reasoning", "stdlib"],
        ),
        _ => P::copy_example(example),
    };
    let gnaf = (example == "production").then(|| gnaf_evidence(&project));
    let mut evidence = Vec::new();
    if let Some(gnaf) = &gnaf {
        project.write(
            GNAF_REQUEST,
            std::str::from_utf8(&gnaf.request).expect("utf8"),
        );
        project.write(
            GNAF_CERTIFICATE,
            std::str::from_utf8(&gnaf.certificate).expect("utf8"),
        );
        evidence.push(AppEvidence {
            root: GNAF_ROOT.to_owned(),
            request: GNAF_REQUEST.to_owned(),
            certificate: GNAF_CERTIFICATE.to_owned(),
            certificate_id: gnaf.certificate_id,
        });
    }
    // Preserve the interrupted-run cleanup assertion that SP-05's former
    // independent verification established through `support::verify_ok`.
    let stale = project
        .root
        .join(".lexlean/verified/.staging-interrupted-export");
    std::fs::create_dir_all(stale.join("inner").as_std_path()).expect("stale staging");
    std::fs::write(
        stale.join("inner/Leftover.lean").as_std_path(),
        "-- left behind",
    )
    .expect("stale staging file");
    let (output, report) = production_consumer::export(
        &project.root.join("lexlean.toml"),
        &application(example),
        &evidence,
    )
    .map_err(|error| format!("{example}: {:?}", error.diagnostics))?;
    assert!(
        !stale.as_std_path().exists(),
        "{stale}: the staging directory of an interrupted run is removed by the next verify"
    );
    Ok(Exported {
        project,
        output,
        report,
        gnaf,
    })
}

/// The consumer's export of one example, shared by the suite's cases.
///
/// # Panics
///
/// When the example does not export.
#[must_use]
pub fn exported(example: &str) -> &'static Exported {
    static PRODUCTION: OnceLock<Exported> = OnceLock::new();
    static COVERAGE: OnceLock<Exported> = OnceLock::new();
    static STANDARD: OnceLock<Exported> = OnceLock::new();
    static BOOT: OnceLock<Exported> = OnceLock::new();
    static DESK: OnceLock<Exported> = OnceLock::new();
    let cell = match example {
        "production" => &PRODUCTION,
        "production-coverage" => &COVERAGE,
        STDLIB => &STANDARD,
        BOOTSTRAP => &BOOT,
        HELPDESK => &DESK,
        other => panic!("`{other}` is not an exported example"),
    };
    cell.get_or_init(|| {
        // In a CI run that exports the bootstrap project once (SPEC.md §9.4),
        // the job's harness takes that export instead of running it again.
        if example == BOOTSTRAP {
            if let Some(directory) = std::env::var(crate::export_custody::VARIABLE)
                .ok()
                .filter(|value| !value.is_empty())
            {
                return crate::export_custody::take(Utf8Path::new(&directory))
                    .unwrap_or_else(|reason| panic!("§9.4: the run's bootstrap export: {reason}"));
            }
        }
        export(example).unwrap_or_else(|reason| panic!("{reason}"))
    })
}

/// Every file under `root`, by `/`-separated relative path.
#[must_use]
pub fn tree(root: &Utf8Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    for entry in walkdir::WalkDir::new(root.as_std_path())
        .into_iter()
        .flatten()
    {
        if entry.file_type().is_file() {
            let relative = entry
                .path()
                .strip_prefix(root.as_std_path())
                .expect("under root")
                .to_string_lossy()
                .replace('\\', "/");
            out.insert(relative, std::fs::read(entry.path()).expect("read"));
        }
    }
    out
}

/// Every difference between one export's packages and the committed expected
/// packages of `example`, one line each.
#[must_use]
pub fn differences(example: &str, exported: &Exported) -> Vec<String> {
    let packages = tree(&exported.bundle().join("packages"));
    let expected = tree(&fixture_dir(example).join("packages"));
    let mut unmet = Vec::new();
    for (relative, bytes) in &packages {
        match expected.get(relative) {
            Some(committed) if committed == bytes => {}
            Some(_) => unmet.push(format!("{example}: packages/{relative} differs")),
            None => unmet.push(format!("{example}: packages/{relative} is not committed")),
        }
    }
    for relative in expected.keys() {
        if !packages.contains_key(relative) {
            unmet.push(format!("{example}: packages/{relative} was not exported"));
        }
    }
    unmet
}

/// CI-18: refuse the bootstrap export before the writer delivers it when its
/// certificate records are not this export's, or a part of a certificate is
/// beyond BS-07's budget. It reads only the records the writer has just made
/// and replayed: no cached measurement and no second export.
///
/// # Errors
///
/// The first stale binding or BS-07 refusal, as text.
pub fn preflight_bootstrap(exported: &Exported) -> Result<(), String> {
    let result = &exported.output.result;
    // Staleness is judged by the identities the result itself binds, the
    // ones regeneration's tree determines: the records are the result's own
    // content, the result is the bundle just replayed, and it was made by
    // this compiler from this tree's lock.
    let content = result.recomputed_id();
    if content != result.result_id {
        return Err(format!(
            "CI-18: stale certificate evidence: the records identify result {content}, not {}",
            result.result_id
        ));
    }
    if exported.report.result_id != result.result_id {
        return Err(format!(
            "CI-18: stale certificate evidence: the replay of this export names result {}, the records are of {}",
            exported.report.result_id, result.result_id
        ));
    }
    let compiler = lexlean::compiler_semantics_id_for(lexlean::LANGUAGE_1_2);
    if result.compiler.semantics != compiler {
        return Err(format!(
            "CI-18: stale certificate evidence: the records are of compiler {}, this tree's is {compiler}",
            result.compiler.semantics
        ));
    }
    let lock_path = exported.project.root.join("lexlean.lock");
    let lock =
        std::fs::read(lock_path.as_std_path()).map_err(|error| format!("{lock_path}: {error}"))?;
    let lock = Kappa::of(&lock);
    if result.source.lock_kappa != lock {
        return Err(format!(
            "CI-18: stale certificate evidence: the records bind lock {}, this tree's is {lock}",
            result.source.lock_kappa
        ));
    }
    crate::cases::check_bs07_certificate_budget(result)
}

/// Replace `expected_root` with the packages of one export. The bootstrap
/// export passes [`preflight_bootstrap`] first, so a refused set writes none
/// of its packages and the writer fails before its tree can be delivered and
/// a whole qualification run allocated.
fn write_expected(
    example: &str,
    exported: &Exported,
    expected_root: &Utf8Path,
) -> Result<(), String> {
    if example == BOOTSTRAP {
        preflight_bootstrap(exported)?;
    }
    let packages = tree(&exported.bundle().join("packages"));
    let _ = std::fs::remove_dir_all(expected_root.as_std_path());
    for (relative, bytes) in &packages {
        let path = expected_root.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent").as_std_path())
            .map_err(|error| error.to_string())?;
        std::fs::write(path.as_std_path(), bytes).map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Compare every exported package with the committed expected packages, or
/// with `write`, replace the expected packages with the exported ones.
///
/// # Errors
///
/// Every difference, the export's failure, or the writer's CI-18 refusal.
pub fn check(write: bool) -> Result<(), String> {
    let mut unmet = Vec::new();
    for example in EXPORTED {
        let exported = export(example)?;
        if write {
            write_expected(example, &exported, &fixture_dir(example).join("packages"))?;
            continue;
        }
        unmet.extend(differences(example, &exported));
    }
    if unmet.is_empty() {
        Ok(())
    } else {
        Err(unmet.join("\n"))
    }
}

/// A bootstrap export shaped like the real one, for exercising the writer
/// without a production export: one `rust-std` output per root of the
/// committed `roots.json`, each with certificates A, B and E, a replay that
/// names the result, and a lock the result binds.
#[cfg(test)]
pub(crate) mod fixture {
    use lexlean::api::production::{
        CertificateRef, CertificateRole, Certification, CertificationStatus, CompilerBinding,
        Entry, FileDigest, Optimality, PackageOutput, ProductionOutput, ProductionResult,
        ReplayReport, ReplayStatus, RootOutput, SourceBinding, TargetOutput, TargetRef,
        VerificationBinding, EXPORT_NAME, REPLAY_SPEC, RESULT_SPEC,
    };
    use lexlean::Kappa;

    use super::{application, Exported, BOOTSTRAP};
    use crate::support::P;

    /// The largest part `CalculusCheck.siteTrees` measured in #650.
    pub(crate) const SITE_TREES_PART: u64 = 3_478_027;

    const LOCK: &str = "# the bootstrap lock of this tree\n";

    fn file(path: &str, byte_length: u64) -> FileDigest {
        FileDigest {
            path: path.to_owned(),
            byte_length,
            kappa: Kappa::of(path.as_bytes()),
        }
    }

    /// The certificate B part of `root`: the measured size for the typing
    /// root, a large part for the other budgeted roots, a small one elsewhere.
    fn part(root: &str) -> u64 {
        if root == "LexLeanBoot.CalculusCheck.siteTrees" {
            SITE_TREES_PART
        } else if root.starts_with("LexLeanBoot.RustLower.") {
            2_000_000
        } else {
            200_000
        }
    }

    /// The result of the committed bootstrap application, identified.
    pub(crate) fn result() -> ProductionResult {
        let roots = application(BOOTSTRAP)
            .roots
            .iter()
            .enumerate()
            .map(|(index, root)| {
                let certificate = |role, letter: &str, byte_length| CertificateRef {
                    role,
                    module: format!("Cert{letter}{index}"),
                    theorem: format!("cert{letter}{index}"),
                    file: file(
                        &format!("evidence/certificates/{}/{letter}.lean", root.name),
                        byte_length,
                    ),
                };
                RootOutput {
                    root: root.root.clone(),
                    index: index as u64,
                    program: file(&format!("programs/{}.json", root.name), 4_096),
                    optimality: Optimality::NotClaimed,
                    outputs: vec![TargetOutput {
                        target: TargetRef {
                            id: "rust-std".to_owned(),
                            digest: Kappa::of(b"rust-std"),
                        },
                        package: PackageOutput {
                            name: root.name.clone(),
                            version: root.version.clone(),
                            directory: format!("packages/rust-std/{}", root.name),
                            export: EXPORT_NAME.to_owned(),
                            files: Vec::new(),
                        },
                        krate: file(&format!("crates/{}.json", root.name), 8_192),
                        entry: Entry {
                            function: 0,
                            symbol: "f0".to_owned(),
                        },
                        certification: Certification {
                            status: CertificationStatus::KernelChecked,
                            axioms: Vec::new(),
                            certificates: vec![
                                certificate(CertificateRole::A, "A", 150_000),
                                certificate(CertificateRole::B, "B", part(&root.root)),
                                certificate(CertificateRole::E, "E", 20_000),
                            ],
                        },
                        effects: Vec::new(),
                    }],
                }
            })
            .collect();
        let mut result = ProductionResult {
            spec: RESULT_SPEC.to_owned(),
            result_id: Kappa::ZERO,
            compiler: CompilerBinding {
                version: env!("CARGO_PKG_VERSION").to_owned(),
                semantics: lexlean::compiler_semantics_id_for(lexlean::LANGUAGE_1_2),
                lean_toolchain: lexlean::LEAN_TOOLCHAIN.to_owned(),
            },
            source: SourceBinding {
                source_id: Kappa::of(b"source"),
                semantic_id: Kappa::of(b"semantic"),
                lock_kappa: Kappa::of(LOCK.as_bytes()),
            },
            verification: VerificationBinding {
                build_id: Kappa::of(b"build"),
                attestation_id: Kappa::of(b"attestation"),
                attestation: file("evidence/attestation.json", 1_024),
                compiler_input: file("evidence/compiler-input.json", 1_024),
                preservation: file("evidence/preservation.json", 1_024),
            },
            roots,
        };
        result.result_id = result.recomputed_id();
        result
    }

    /// An export of `result` with a package per root, replayed and locked.
    pub(crate) fn exported(result: ProductionResult) -> Exported {
        let project = P::empty();
        std::fs::write(project.root.join("lexlean.lock").as_std_path(), LOCK).expect("lock");
        for root in &result.roots {
            let directory = project
                .root
                .join("bundle/packages/rust-std")
                .join(root.root.rsplit('.').next().expect("a name"));
            std::fs::create_dir_all(directory.as_std_path()).expect("package directory");
            std::fs::write(directory.join("package.json").as_std_path(), &root.root)
                .expect("package");
        }
        let report = ReplayReport {
            spec: REPLAY_SPEC.to_owned(),
            result_id: result.result_id,
            status: ReplayStatus::BindingsVerified,
            outputs: result.roots.len() as u64,
            not_rechecked: Vec::new(),
        };
        Exported {
            project,
            output: ProductionOutput {
                result,
                bundle: "bundle".into(),
            },
            report,
            gnaf: None,
        }
    }
}

#[cfg(test)]
mod ci18_writer_tests {
    use super::fixture::{self, SITE_TREES_PART};
    use super::{tree, write_expected, Exported, BOOTSTRAP};
    use lexlean::api::production::ProductionResult;
    use lexlean::Kappa;

    const BUDGET: u64 = 3_538_944;
    const SITE_TREES: &str = "LexLeanBoot.CalculusCheck.siteTrees";
    const DEAD: &str = "LexLeanBoot.RustLower.deadFunctions";
    const LOWER_TYPES: &str = "LexLeanBoot.RustLower.lowerTypes";
    const SENTINEL: &str = "rust-std/committed/package.json";

    fn certificate_b<'a>(result: &'a mut ProductionResult, root: &str) -> &'a mut u64 {
        &mut result
            .roots
            .iter_mut()
            .find(|candidate| candidate.root == root)
            .expect("the root")
            .outputs[0]
            .certification
            .certificates[1]
            .file
            .byte_length
    }

    fn identified(mut result: ProductionResult) -> ProductionResult {
        result.result_id = result.recomputed_id();
        result
    }

    /// The writer over `exported`, into committed packages holding one
    /// sentinel: on refusal the committed packages must be untouched.
    fn write(exported: &Exported) -> (Result<(), String>, Vec<String>) {
        let committed = tempfile::tempdir().expect("tempdir");
        let root = camino::Utf8Path::from_path(committed.path())
            .expect("utf8")
            .to_owned();
        std::fs::create_dir_all(root.join("rust-std/committed").as_std_path()).expect("dir");
        std::fs::write(root.join(SENTINEL).as_std_path(), b"committed").expect("sentinel");
        let outcome = write_expected(BOOTSTRAP, exported, &root);
        (outcome, tree(&root).into_keys().collect())
    }

    fn refused(exported: &Exported, expected: &str) {
        let (outcome, files) = write(exported);
        eprintln!("CI-18 plant: {outcome:?}");
        assert_eq!(outcome, Err(expected.to_owned()));
        assert_eq!(
            files,
            vec![SENTINEL.to_owned()],
            "a refused set writes nothing"
        );
    }

    #[test]
    fn ci18_writer_accepts_a_passing_set() {
        let result = fixture::result();
        let roots = result.roots.len();
        let (outcome, files) = write(&fixture::exported(result));
        assert_eq!(outcome, Ok(()));
        assert_eq!(files.len(), roots, "the committed packages are replaced");
        assert!(!files.contains(&SENTINEL.to_owned()));
    }

    #[test]
    fn ci18_writer_budget_boundary() {
        let mut result = fixture::result();
        *certificate_b(&mut result, SITE_TREES) = BUDGET;
        let (outcome, _) = write(&fixture::exported(identified(result.clone())));
        assert_eq!(outcome, Ok(()), "a part exactly at the budget is accepted");
        *certificate_b(&mut result, SITE_TREES) = BUDGET + 1;
        refused(
            &fixture::exported(identified(result)),
            &format!("BS-07: {SITE_TREES}: a certificate part of {} bytes is beyond {BUDGET}, the measured budget of SPEC.md §17.16", BUDGET + 1),
        );
    }

    #[test]
    fn ci18_writer_refuses_missing_duplicate_and_empty_records() {
        let mut missing = fixture::result();
        missing.roots.retain(|root| root.root != LOWER_TYPES);
        refused(
            &fixture::exported(identified(missing)),
            &format!("BS-07: missing certificate root {LOWER_TYPES}"),
        );
        let mut duplicate = fixture::result();
        let again = duplicate
            .roots
            .iter()
            .find(|root| root.root == DEAD)
            .cloned();
        duplicate.roots.push(again.expect("the root"));
        refused(
            &fixture::exported(identified(duplicate)),
            &format!("BS-07: duplicate certificate root {DEAD}"),
        );
        let mut empty = fixture::result();
        for root in &mut empty.roots {
            if root.root == DEAD {
                root.outputs[0].certification.certificates.clear();
            }
        }
        refused(
            &fixture::exported(identified(empty)),
            &format!("BS-07: {DEAD}: missing certified output"),
        );
        let mut zero = fixture::result();
        *certificate_b(&mut zero, DEAD) = 0;
        refused(
            &fixture::exported(identified(zero)),
            &format!("BS-07: {DEAD}: missing or empty certificate part"),
        );
    }

    #[test]
    fn ci18_writer_refuses_stale_certificate_evidence() {
        // Records altered after the export: the result no longer identifies
        // them, even though the part is within the budget.
        let fresh = fixture::result();
        let mut edited = fresh.clone();
        *certificate_b(&mut edited, SITE_TREES) = SITE_TREES_PART - 1;
        refused(
            &fixture::exported(edited.clone()),
            &format!(
                "CI-18: stale certificate evidence: the records identify result {}, not {}",
                edited.recomputed_id(),
                fresh.result_id
            ),
        );
        // Records of another export than the one the writer replayed.
        let mut other = fixture::exported(fresh.clone());
        other.report.result_id = Kappa::of(b"an earlier export");
        refused(
            &other,
            &format!(
                "CI-18: stale certificate evidence: the replay of this export names result {}, the records are of {}",
                Kappa::of(b"an earlier export"),
                fresh.result_id
            ),
        );
        // Records of another compiler identity.
        let mut compiler = fresh.clone();
        compiler.compiler.semantics = Kappa::of(b"another compiler");
        let compiler = identified(compiler);
        refused(
            &fixture::exported(compiler),
            &format!(
                "CI-18: stale certificate evidence: the records are of compiler {}, this tree's is {}",
                Kappa::of(b"another compiler"),
                lexlean::compiler_semantics_id_for(lexlean::LANGUAGE_1_2)
            ),
        );
        // Records of another tree's lock.
        let another = fixture::exported(fresh.clone());
        std::fs::write(
            another.project.root.join("lexlean.lock").as_std_path(),
            "# another tree's lock\n",
        )
        .expect("lock");
        refused(
            &another,
            &format!(
                "CI-18: stale certificate evidence: the records bind lock {}, this tree's is {}",
                fresh.source.lock_kappa,
                Kappa::of(b"# another tree's lock\n")
            ),
        );
    }
}
