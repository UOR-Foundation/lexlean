//! The `py-std` target (§17.13, §24.7): its registry row and descriptor
//! (`PD-12`), and its projection with the full-calculus differential under
//! CPython (`CL-42`). Python is a language module over the imperative core,
//! printed by the generic printer; it is projected uncertified.

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

use crate::support::{self, P};

/// The CPython driver of the fixture differential.
const DRIVER: &str = include_str!("py_std_driver.py");

/// The six roots of `examples/production` and their package names.
const ROOTS: [(&str, &str); 6] = [
    ("Production.Main.checkedSum", "checked_sum"),
    ("Production.Main.halvings", "halvings"),
    ("Production.Main.headOr", "head_or"),
    ("Production.Main.quadruple", "quadruple"),
    ("Production.Main.shapeArea", "shape_area"),
    ("Production.Main.sumAll", "sum_all"),
];

/// The example's own `decide{}` theorems and boundary cases, run on its
/// projected packages: each line prints `name ok` or `name FAILED`.
const THEOREMS: &str = r#"
import importlib.util, pathlib, sys
base = pathlib.Path(sys.argv[1])
def load(name):
    init = base / name / "src" / name / "__init__.py"
    spec = importlib.util.spec_from_file_location(name, init)
    m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m); return m
cs, sa, qd, hv, su, ho = (load(n) for n in ["checked_sum", "shape_area", "quadruple", "halvings", "sum_all", "head_or"])
def l(*xs):
    out = None
    for x in reversed(xs): out = (x, out)
    return out
def refused(f, *a):
    try: f(*a); return False
    except TypeError: return True
def deep():
    try: su.run(l(*([1] * 20000))); return False
    except RecursionError: return True
checks = {
    "quadruple_three": qd.run(3) == 12,
    "sum_three": su.run(l(1, 2, 3)) == 6,
    "area_square": sa.run(3, 3) == 9,
    "checked_sum_none": cs.run((1 << 32) - 1, 1) == (0,),
    "checked_sum_some": cs.run(2, 3) == (1, 5),
    "shape_area_overflow": sa.run(1 << 32, 1 << 32) is sa.OVERFLOW,
    "halvings_loop": hv.run(10**6) == 500000,
    "sum_all_recursion_abort": deep(),
    "head_or_empty": ho.run(None) == 0,
    "refuses_bool": refused(qd.run, True),
    "refuses_float": refused(qd.run, 3.0),
    "refuses_2_64": refused(qd.run, 1 << 64),
    "refuses_negative": refused(hv.run, -1),
    "refuses_u32_range": refused(cs.run, 1 << 32, 0),
    "refuses_bad_list": refused(su.run, (1, (2, 3))),
}
for name, ok in checks.items(): print(name, "ok" if ok else "FAILED")
"#;

/// `python3`, after checking it is CPython 3.11 or later: the gate runs on
/// the version the target states, and a host without it fails rather than
/// passing unexercised.
fn python() -> &'static str {
    let output = Command::new("python3")
        .args(["-c", "import sys, platform; print(platform.python_implementation(), sys.version_info[0], sys.version_info[1])"])
        .output()
        .expect("py-std's gate needs `python3` on the PATH");
    let text = String::from_utf8(output.stdout).expect("utf8");
    let parts: Vec<&str> = text.split_whitespace().collect();
    assert_eq!(
        parts.first().copied(),
        Some("CPython"),
        "py-std's gate runs on CPython: {text}"
    );
    let version: (u32, u32) = (
        parts[1].parse().expect("major"),
        parts[2].parse().expect("minor"),
    );
    assert!(
        version >= (3, 11),
        "py-std states CPython 3.11 or later; found {text}"
    );
    "python3"
}

fn run_python(arguments: &[&str]) -> String {
    let output = Command::new(python())
        .args(arguments)
        .output()
        .expect("python3 runs");
    assert!(
        output.status.success(),
        "python3 {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("utf8")
}

/// A production request for `roots` on `py-std` (and `rust-std` when asked).
fn request(roots: &[(&str, &str)], targets: &[&str]) -> String {
    use lexlean::api::production::{
        targets as registered, Expectation, PackageName, ProductionRequest, RootRequest, TargetRef,
    };
    let descriptors = registered().expect("the registered targets");
    let json = ProductionRequest {
        spec: "lexlean/production-request/2".to_owned(),
        roots: roots
            .iter()
            .map(|(root, package)| RootRequest {
                root: (*root).to_owned(),
                package: PackageName {
                    name: (*package).to_owned(),
                    version: "0.1.0".to_owned(),
                },
                targets: targets
                    .iter()
                    .map(|id| {
                        let descriptor = descriptors
                            .iter()
                            .find(|d| d.id == *id)
                            .expect("a registered target");
                        TargetRef {
                            id: descriptor.id.clone(),
                            digest: descriptor.digest,
                        }
                    })
                    .collect(),
            })
            .collect(),
        expect: Expectation::default(),
        evidence: Vec::new(),
    }
    .to_json();
    String::from_utf8(json).expect("a request is UTF-8")
}

fn command(project: &P, verb: &str, request: &str) -> (i32, String, String) {
    let outside = tempfile::tempdir().expect("tempdir");
    let file = outside.path().join("request.json");
    std::fs::write(&file, request).expect("write the request");
    let _guard = support::env_shared();
    project.cli(&[
        "production",
        verb,
        "--request",
        file.to_str().expect("a UTF-8 path"),
    ])
}

/// PD-12.
pub(crate) fn registry() {
    use lexlean::calculus::{language::Language, py};
    let rows = lexlean::production::registry().expect("the embedded production registry");
    let row = rows
        .targets
        .get("py-std")
        .expect("PD-12: the registry declares py-std");
    assert!(row.allocation, "PD-12: py-std allocates");
    assert_eq!(
        (row.natural_bits, row.integer_bits),
        (64, 64),
        "PD-12: 64-bit representations"
    );
    let rust = rows.targets.get("rust-std").expect("rust-std");
    assert_eq!(
        (row.allocation, row.natural_bits, row.integer_bits),
        (rust.allocation, rust.natural_bits, rust.integer_bits),
        "PD-12: py-std admits what rust-std admits"
    );

    // The descriptor states the runtime the language module carries and the
    // shared layer's renderer digest: one recipe for every language (the
    // printer, the lowering, the target's own sources and its language module).
    let descriptors = lexlean::api::production::targets().expect("the descriptors");
    let descriptor = descriptors
        .iter()
        .find(|d| d.id == "py-std")
        .expect("PD-12: a py-std descriptor");
    let language = Language::embedded(py::LANGUAGE_PATH).expect("the py-std language module");
    let mut runtime = language.runtime().join("\n");
    runtime.push('\n');
    assert_eq!(
        descriptor.runtime,
        lexlean::artifact::content_id::Kappa::of(runtime.as_bytes()),
        "PD-12: the runtime"
    );
    assert_eq!(
        descriptor.renderer,
        lexlean::calculus::language::language_target("py-std")
            .expect("PD-12: py-std is a language target")
            .kappas()
            .expect("PD-12: the descriptor's digests")
            .1,
        "PD-12: the renderer"
    );
    assert_ne!(
        descriptor.runtime,
        descriptors
            .iter()
            .find(|d| d.id == "ts-std")
            .expect("ts-std")
            .runtime
    );

    // Eligibility: every root's py-std row is its rust-std row.
    let project = P::copy_example("production");
    project.check_ok();
    let built = project.build_ok();
    let build_id = built.build_id.expect("built");
    let report: serde_json::Value = serde_json::from_slice(
        &std::fs::read(
            project
                .build_dir(&build_id)
                .join("production/Production/Main.eligibility.json")
                .as_std_path(),
        )
        .expect("the eligibility report"),
    )
    .expect("JSON");
    let mut compared = 0;
    for root in report["roots"].as_array().expect("roots") {
        let rows: BTreeMap<&str, &serde_json::Value> = root["targets"]
            .as_array()
            .expect("targets")
            .iter()
            .map(|row| (row["target"].as_str().expect("a target"), row))
            .collect();
        let (Some(py_row), Some(rust_row)) = (rows.get("py-std"), rows.get("rust-std")) else {
            panic!("PD-12: {} declares py-std and rust-std", root["root"]);
        };
        let strip = |row: &serde_json::Value| {
            let mut row = row.clone();
            row.as_object_mut().expect("a row").remove("target");
            row
        };
        assert_eq!(
            strip(py_row),
            strip(rust_row),
            "PD-12: {}: eligible exactly as on rust-std",
            root["root"]
        );
        compared += 1;
    }
    assert_eq!(compared, ROOTS.len(), "PD-12: every root compared");

    // `production build` refuses py-std before any Lean runs.
    let refused = command(&project, "build", &request(&ROOTS[3..4], &["py-std"]));
    assert_ne!(refused.0, 0, "PD-12: build refuses py-std");
    assert!(
        refused.2.contains("LLC0203") && refused.2.contains("uncertified"),
        "PD-12: {refused:?}"
    );
}

/// CL-42.
#[allow(clippy::too_many_lines)]
pub(crate) fn projection() {
    python();
    // The full-calculus differential comes first: it reads no lock, so a
    // defect in the language module is caught by what it prints, not by a
    // stale lock.
    // Every fixture with an observable
    // outcome, rendered on py-std and run on CPython, equals the interpreter.
    let dir = support::repo_root().join("compiler/fixtures");
    let fixtures = lexlean::calculus::fixtures(dir.as_std_path()).expect("the fixtures");
    let modules = tempfile::tempdir().expect("tempdir");
    let mut jobs = Vec::new();
    let mut observable = 0;
    for (name, fixture) in &fixtures {
        let label =
            lexlean::artifact::content_id::Kappa::of(&fixture.program.to_file_bytes()).label();
        let rendered =
            lexlean::calculus::py::render(&fixture.program, fixture.entry, "run", &label);
        let ts = lexlean::calculus::ts::render(&fixture.program, fixture.entry, "run", &label);
        let text = match (rendered, ts) {
            (Ok(text), _) => text,
            (Err(_), Err(_)) => continue,
            (Err(reason), Ok(_)) => {
                panic!("CL-42: {name} renders on ts-std but not on py-std: {reason}")
            }
        };
        let module = modules.path().join(format!("{name}.py"));
        std::fs::write(&module, text).expect("a module");
        if matches!(
            fixture.expected,
            lexlean::calculus::Outcome::Value { .. } | lexlean::calculus::Outcome::Overflow { .. }
        ) {
            observable += 1;
        }
        jobs.push(serde_json::json!({
            "name": name,
            "module": module.to_str().expect("a path"),
            "arguments": fixture.arguments,
            "expected": fixture.expected,
        }));
    }
    assert!(
        observable >= 100,
        "CL-42: too few observable fixtures: {observable}"
    );
    let job_file = modules.path().join("jobs.json");
    std::fs::write(&job_file, serde_json::to_vec(&jobs).expect("JSON")).expect("the jobs");
    let driver = modules.path().join("driver.py");
    std::fs::write(&driver, DRIVER).expect("the driver");
    for flags in [&["-I", "-B"][..], &["-I", "-B", "-O"][..]] {
        let mut arguments: Vec<&str> = flags.to_vec();
        arguments.extend([
            driver.to_str().expect("a path"),
            job_file.to_str().expect("a path"),
        ]);
        let printed = run_python(&arguments);
        let mut equal = 0;
        for line in printed.lines() {
            let row: serde_json::Value = serde_json::from_str(line).expect("a driver line");
            match row["result"].as_str() {
                Some("equal") => equal += 1,
                Some("skipped") => {}
                _ => panic!("CL-42 {flags:?}: {row}"),
            }
        }
        assert_eq!(
            equal, observable,
            "CL-42 {flags:?}: every observable fixture equals the interpreter"
        );
    }

    let project = P::copy_example("production");
    let request = request(&ROOTS, &["py-std"]);
    let first = command(&project, "project", &request);
    assert_eq!(
        first.0, 0,
        "CL-42: the example projects on py-std: {first:?}"
    );
    let second = command(&project, "project", &request);
    assert_eq!(first.1, second.1, "CL-42: the same bytes on every run");
    let document: serde_json::Value =
        serde_json::from_str(&first.1).expect("the projection is JSON");
    assert_eq!(document["certified"], false, "CL-42: uncertified");

    // Each package holds exactly its five files.
    let out = tempfile::tempdir().expect("tempdir");
    let mut paths: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for file in document["files"].as_array().expect("files") {
        let path = file["path"].as_str().expect("a path");
        let rest = path
            .strip_prefix("packages/py-std/")
            .expect("CL-42: every file is a py-std package's");
        let (package, relative) = rest.split_once('/').expect("a package file");
        paths
            .entry(package.to_owned())
            .or_default()
            .insert(relative.to_owned());
        let target = out.path().join(rest);
        std::fs::create_dir_all(target.parent().expect("a parent")).expect("a directory");
        std::fs::write(&target, file["text"].as_str().expect("a text")).expect("a file");
        let manifest = |name: &str| -> serde_json::Value {
            serde_json::from_str(file["text"].as_str().expect("a text"))
                .unwrap_or_else(|_| panic!("CL-42: {name} is JSON"))
        };
        if relative == "lexlean-package.json" {
            assert_eq!(
                manifest(path)["spec"],
                "lexlean/py-package/1",
                "CL-42: LexLean's manifest"
            );
            assert_eq!(
                manifest(path)["profile"],
                "py-std",
                "CL-42: the manifest's target"
            );
        }
        if relative == "provenance.json" {
            let provenance = manifest(path);
            assert_eq!(
                provenance["spec"], "lexlean/py-provenance/1",
                "CL-42: the provenance"
            );
            assert_eq!(provenance["target"], "py-std");
            assert_eq!(provenance["certified"], false);
            assert_eq!(provenance["requires_python"], ">=3.11");
        }
    }
    for (_, package) in ROOTS {
        let want: BTreeSet<String> = ["lexlean-package.json", "provenance.json", "pyproject.toml"]
            .into_iter()
            .map(str::to_owned)
            .chain([
                format!("src/{package}/__init__.py"),
                format!("src/{package}/py.typed"),
            ])
            .collect();
        assert_eq!(paths.get(package), Some(&want), "CL-42: {package}'s files");
    }

    // The example's theorems and boundary cases, also under -O.
    let base = out.path().to_str().expect("a UTF-8 path");
    for flags in [&["-I", "-B"][..], &["-I", "-B", "-O"][..]] {
        let script = out.path().join("theorems.py");
        std::fs::write(&script, THEOREMS).expect("the script");
        let mut arguments: Vec<&str> = flags.to_vec();
        arguments.extend([script.to_str().expect("a path"), base]);
        let printed = run_python(&arguments);
        let failed: Vec<&str> = printed
            .lines()
            .filter(|line| !line.ends_with(" ok"))
            .collect();
        assert!(failed.is_empty(), "CL-42 {flags:?}: {failed:?}");
        assert_eq!(printed.lines().count(), 15, "CL-42: every check ran");
    }

    // The target's Rust module holds no Python text: the language module does.
    let source = std::fs::read_to_string(
        support::repo_root()
            .join("crates/lexlean/src/calculus/py.rs")
            .as_std_path(),
    )
    .expect("py.rs");
    let code: String = source
        .lines()
        .take_while(|line| !line.starts_with("#[cfg(test)]"))
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    for head in ["def ", "return ", "import ", "lambda ", "OVERFLOW = "] {
        assert!(
            !code.contains(head),
            "CL-42: py.rs holds Python text `{head}`"
        );
    }
}
