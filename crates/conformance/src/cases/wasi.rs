//! The `cli-api` suite, `check` on WASI: CL-25 (SPEC.md §8.3), the
//! commands that print one document on either host: CL-26 to CL-29, and
//! `serve`: CL-30, CL-35, CL-36, CL-37, CL-39.
//!
//! The executable is built for `wasm32-wasip1` from this tree and run by
//! Node's `node:wasi`, a WASI host over the real file system, so a project
//! is read through the same paths, confinement checks, and file identities
//! as on the native host. The native side is `lexlean::cli::run`, the
//! function `main` calls, as the fixture runner runs it (§28.2).

use std::process::Command;

use camino::{Utf8Path, Utf8PathBuf};

use crate::fixtures;
use crate::support::{self, P};

const TARGET: &str = "wasm32-wasip1";

/// The WASI host: the module, the directory it sees as `/`, then the
/// arguments after `lexlean`. The project is the root of the instance's file
/// system because a WASI program starts in `/` and LexLean looks for
/// `lexlean.toml` from where it starts (§23.2). The environment is empty, as
/// it is for a native run that sets nothing (§25.4).
const HOST: &str = r#"import { readFile } from "node:fs/promises";
import { WASI } from "node:wasi";
const [module, root, ...args] = process.argv.slice(2);
const wasi = new WASI({
  version: "preview1",
  args: ["lexlean", ...args],
  env: {},
  preopens: { "/": root },
  returnOnExit: true,
});
const instance = await WebAssembly.instantiate(
  await WebAssembly.compile(await readFile(module)),
  wasi.getImportObject(),
);
process.exitCode = wasi.start(instance);
"#;

/// What one run produced: the exit code, stdout, and stderr.
type Run = (i32, String, String);

/// Is there a WASI host and the pinned toolchain's standard library for the
/// target? On the normative host both must be present (`rust-toolchain.toml`
/// names the target, and CI installs Node's `node:wasi` with the runner); on
/// any other host the case says it did not run, never passes vacuously.
fn wasi_backed(id: &str) -> bool {
    let node = Command::new("node")
        .args(["--input-type=module", "-e", "await import('node:wasi')"])
        .output()
        .is_ok_and(|output| output.status.success());
    let target = Command::new("rustc")
        .args(["--print", "target-libdir", "--target", TARGET])
        .current_dir(support::repo_root().as_std_path())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .is_some_and(|dir| Utf8Path::new(dir.trim()).is_dir());
    if node && target {
        return true;
    }
    assert!(
        !support::normative_host(),
        "{id}: the normative host (Linux x86-64) must have `node` with `node:wasi` (found: {node}) and the pinned toolchain's {TARGET} standard library (found: {target}); this case never passes vacuously here (§8.3)"
    );
    eprintln!(
        "{id}: no WASI host or no {TARGET} standard library on this host; nothing was run (§8.3)"
    );
    false
}

/// Build the executable for the target from this tree. It is the release
/// profile the executable ships with, in the workspace's target directory,
/// where nothing else builds for this target.
fn build() -> Utf8PathBuf {
    let target_dir = std::env::var("CARGO_TARGET_DIR")
        .map_or_else(|_| support::repo_root().join("target"), Utf8PathBuf::from);
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = Command::new(cargo)
        .args([
            "build",
            "--locked",
            "--release",
            "--target",
            TARGET,
            "-p",
            "lexlean",
            "--bin",
            "lexlean",
        ])
        .current_dir(support::repo_root().as_std_path())
        .output()
        .expect("cargo runs");
    assert!(
        output.status.success(),
        "CL-25: lexlean does not build for {TARGET}:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let module = target_dir.join(TARGET).join("release/lexlean.wasm");
    assert!(module.is_file(), "CL-25: {module} was built");
    module
}

/// Run the module on `root` under the WASI host.
fn wasi(module: &Utf8Path, host: &Utf8Path, root: &Utf8Path, arguments: &[&str]) -> Run {
    // Node 22 collects garbage inside its fast call of WASI's
    // `path_filestat_get` and dies with SIGSEGV on a language-1.2 project;
    // the ordinary call path does not.
    let output = Command::new("node")
        .args(["--no-warnings", "--no-turbo-fast-api-calls"])
        .arg(host.as_str())
        .arg(module.as_str())
        .arg(root.as_str())
        .args(arguments)
        .output()
        .expect("node runs");
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// Run the executable natively on `root`, holding the environment lock as
/// the fixture runner does.
fn native(root: &Utf8Path, arguments: &[&str]) -> Run {
    let _guard = support::env_shared();
    support::cli_in(root, arguments)
}

/// A run with the project's own location written as `$PROJECT`: the native
/// run sees its temporary directory, the instance sees `/`.
fn normalized((exit, stdout, stderr): Run, root: &str) -> Run {
    let root = root.trim_end_matches('/');
    let replace = |text: &str| {
        if root.is_empty() {
            text.replace("\"/", "\"$PROJECT/")
        } else {
            text.replace(root, "$PROJECT")
        }
    };
    (exit, replace(&stdout), replace(&stderr))
}

/// A copy of `source` for one side of a comparison, symlinks kept.
fn copy(source: &Utf8Path) -> P {
    let project = P::empty();
    fixtures::copy_tree_preserving_links(source.as_std_path(), project.root.as_std_path())
        .expect("the project copies");
    for generated in [".lexlean", "expected"] {
        let path = project.root.join(generated);
        if path.is_dir() {
            std::fs::remove_dir_all(path.as_std_path()).expect("remove a generated directory");
        }
    }
    project
}

/// One project to check on both hosts: its source and the `check` arguments.
struct Subject {
    name: String,
    source: Utf8PathBuf,
    args: Vec<String>,
}

/// Every single-step `check` fixture that needs no toolchain, overlay, or
/// environment of its own, and every example project.
fn subjects() -> Vec<Subject> {
    let root = support::repo_root();
    let mut subjects = Vec::new();
    for dir in fixtures::discover(&root) {
        let case = fixtures::load_case(&dir).expect("a fixture loads");
        let [invocation] = case.invocations.as_slice() else {
            continue;
        };
        if invocation.command != "check"
            || !case.environment.is_empty()
            || dir.join("toolchain").exists()
            || dir.join("overlay").exists()
        {
            continue;
        }
        subjects.push(Subject {
            name: dir.strip_prefix(&root).unwrap_or(&dir).to_string(),
            source: dir.join("project"),
            args: invocation.args.clone(),
        });
    }
    let fixtures = subjects.len();
    assert!(
        fixtures >= 100,
        "CL-25: {fixtures} check fixtures were found"
    );
    let mut examples: Vec<Utf8PathBuf> = std::fs::read_dir(root.join("examples").as_std_path())
        .expect("examples")
        .flatten()
        .filter(|entry| entry.path().join("lexlean.toml").is_file())
        .filter_map(|entry| Utf8PathBuf::from_path_buf(entry.path()).ok())
        .collect();
    examples.sort();
    for source in examples {
        subjects.push(Subject {
            name: source.strip_prefix(&root).unwrap_or(&source).to_string(),
            source,
            args: Vec::new(),
        });
    }
    assert!(subjects.len() > fixtures, "CL-25: the examples were found");
    subjects
}

/// Check `subject` on both hosts and report any difference.
fn compare(module: &Utf8Path, host: &Utf8Path, subject: &Subject) -> Option<String> {
    let mut arguments = vec!["--diagnostic-format", "json", "check"];
    arguments.extend(subject.args.iter().map(String::as_str));
    let left = copy(&subject.source);
    let right = copy(&subject.source);
    let on_native = normalized(native(&left.root, &arguments), left.root.as_str());
    let on_wasi = normalized(wasi(module, host, &right.root, &arguments), "/");
    (on_native != on_wasi).then(|| {
        format!(
            "{}: native exit {} stdout {} stderr {}\n  wasi exit {} stdout {} stderr {}",
            subject.name, on_native.0, on_native.1, on_native.2, on_wasi.0, on_wasi.1, on_wasi.2
        )
    })
}

/// CL-25.
pub(crate) fn cli() {
    if !wasi_backed("CL-25") {
        return;
    }
    let module = build();
    let scratch = tempfile::Builder::new()
        .prefix("lexlean-wasi-host-")
        .tempdir()
        .expect("tempdir");
    let host = Utf8PathBuf::from_path_buf(scratch.path().join("host.mjs")).expect("utf8 path");
    std::fs::write(host.as_std_path(), HOST).expect("write the host");

    // The same exit code, command result, and diagnostics on every project.
    let subjects = subjects();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let differences = std::sync::Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(8);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                let at = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(subject) = subjects.get(at) else {
                    break;
                };
                if let Some(difference) = compare(&module, &host, subject) {
                    differences
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .push(difference);
                }
            });
        }
    });
    let differences = differences
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    assert!(
        differences.is_empty(),
        "CL-25: {} of {} projects differ between the native and the WASI executable:\n{}",
        differences.len(),
        subjects.len(),
        differences.join("\n")
    );
    eprintln!(
        "CL-25: {} projects agree between the native and the WASI executable",
        subjects.len()
    );

    // Two names of one file are refused on WASI too (§25.1): WASI reports the
    // device and inode that tell them apart.
    let example = support::repo_root().join("examples/nat-add-zero");
    let linked = |project: &P| {
        std::fs::hard_link(
            project.root.join("src/Main.lex.tex").as_std_path(),
            project.root.join("src/Twin.lex.tex").as_std_path(),
        )
        .expect("a hard link");
    };
    let left = copy(&example);
    let right = copy(&example);
    linked(&left);
    linked(&right);
    let arguments = ["--diagnostic-format", "json", "check"];
    let on_native = normalized(native(&left.root, &arguments), left.root.as_str());
    let on_wasi = normalized(wasi(&module, &host, &right.root, &arguments), "/");
    assert!(
        on_native.1.contains("LLC0104") && on_native.1.contains("are the same file"),
        "CL-25: the native executable refuses a hard-linked module: {on_native:?}"
    );
    assert_eq!(on_wasi, on_native, "CL-25: a hard-linked module on WASI");

    // A command that changes the project is refused before it touches it:
    // WASI has no file lock (§21.8).
    let project = copy(&example);
    let before = support::file_set(&project.root);
    let (exit, stdout, stderr) = wasi(
        &module,
        &host,
        &project.root,
        &["--diagnostic-format", "json", "fmt"],
    );
    assert_eq!(exit, 3, "CL-25: fmt on WASI exits 3: {stdout}{stderr}");
    assert!(
        stdout.contains("LLV7010") && stdout.contains("this host has no file lock"),
        "CL-25: fmt on WASI is refused with LLV7010: {stdout}{stderr}"
    );
    assert_eq!(
        support::file_set(&project.root),
        before,
        "CL-25: a refused fmt leaves the project as it was"
    );

    // The depth the linked stack hosts is enforced as on every host: input
    // within it checks as it does natively, and input beyond it is LLS8002,
    // never a trap, however deep the project allows (§8.3, §25.5).
    let hosted = lexlean::config::Limits {
        max_scope_depth: u64::MAX,
        ..support::limits_of(&P::example())
    };
    let hosted = usize::try_from(hosted.compile_stack_plan().effective_max_scope_depth)
        .expect("the native plan hosts a depth");
    assert!(
        hosted > 1024,
        "CL-25: the native host hosts more than WASI's 1,024"
    );
    for (nesting, refused) in [(1000, false), (1040, true)] {
        let project = copy(&example);
        let nested = format!("{}n{}", "(".repeat(nesting), ")".repeat(nesting));
        for (file, from, to) in [
            (
                "lexlean.toml",
                "max_scope_depth = 1024".to_owned(),
                "max_scope_depth = 100000000".to_owned(),
            ),
            (
                "src/Main.lex.tex",
                r"\(n + 0 = n\)".to_owned(),
                format!(r"\({nested} + 0 = n\)"),
            ),
        ] {
            let path = project.root.join(file);
            let text = std::fs::read_to_string(path.as_std_path()).expect("a project file");
            assert!(text.contains(&from), "CL-25: {file} holds {from}");
            std::fs::write(path.as_std_path(), text.replace(&from, &to)).expect("edit");
        }
        let locked = native(&project.root, &["lock"]);
        assert_eq!(
            locked.0, 0,
            "CL-25: the deep project locks natively: {locked:?}"
        );
        let arguments = ["--diagnostic-format", "json", "check"];
        let on_native = normalized(native(&project.root, &arguments), project.root.as_str());
        let on_wasi = normalized(wasi(&module, &host, &project.root, &arguments), "/");
        assert_eq!(
            on_native.0, 0,
            "CL-25: nesting {nesting} checks natively: {on_native:?}"
        );
        if refused {
            assert_eq!(
                on_wasi.0, 4,
                "CL-25: nesting {nesting} on WASI exits 4: {on_wasi:?}"
            );
            assert!(
                on_wasi.1.contains("LLS8002") && on_wasi.1.contains("max_scope_depth exceeded"),
                "CL-25: nesting {nesting} on WASI is LLS8002: {on_wasi:?}"
            );
        } else {
            assert_eq!(on_wasi, on_native, "CL-25: nesting {nesting} on WASI");
        }
    }
}

/// The example projects that check: every directory of `examples/` with a
/// `lexlean.toml` whose native `check` exits 0.
fn checking_examples() -> Vec<Utf8PathBuf> {
    let root = support::repo_root();
    let mut examples: Vec<Utf8PathBuf> = std::fs::read_dir(root.join("examples").as_std_path())
        .expect("examples")
        .flatten()
        .filter(|entry| entry.path().join("lexlean.toml").is_file())
        .filter_map(|entry| Utf8PathBuf::from_path_buf(entry.path()).ok())
        .collect();
    examples.sort();
    examples
        .into_iter()
        .filter(|source| native(&copy(source).root, &["check"]).0 == 0)
        .collect()
}

/// CL-26.
pub(crate) fn snapshot() {
    let examples = checking_examples();
    assert!(
        examples.len() >= 3,
        "CL-26: {} example projects check",
        examples.len()
    );
    let mut native_bytes = Vec::new();
    for source in &examples {
        let project = copy(source);
        let before = support::file_set(&project.root);
        // Human mode: stdout is exactly the snapshot's canonical file bytes,
        // the bytes the public API serializes, and nothing else.
        let (exit, stdout, stderr) = native(&project.root, &["snapshot"]);
        assert_eq!(exit, 0, "CL-26: {source}: snapshot exits 0: {stderr}");
        assert!(
            stderr.is_empty(),
            "CL-26: {source}: nothing on stderr: {stderr}"
        );
        let engine = project.engine();
        let expected = engine
            .snapshot(lexlean::api::CheckRequest {
                selection: lexlean::api::Selection::Entrypoints,
            })
            .expect("the snapshot of a project that checks");
        assert_eq!(
            stdout.as_bytes(),
            expected.canonical_bytes().as_slice(),
            "CL-26: {source}: stdout is the snapshot's canonical bytes"
        );
        assert_eq!(
            lexlean::artifact::content_id::Kappa::of(stdout.as_bytes()),
            expected.snapshot_id(),
            "CL-26: {source}: the snapshot ID is the κ-label of stdout"
        );
        // The same IDs `check` reports, and the selection's own spec.
        let (_, checked, _) = native(&project.root, &["--diagnostic-format", "json", "check"]);
        let checked: serde_json::Value = serde_json::from_str(&checked).expect("check JSON");
        let document: serde_json::Value = serde_json::from_str(&stdout).expect("snapshot JSON");
        assert_eq!(
            document["semantic_id"], checked["semantic_id"],
            "CL-26: {source}: semantic ID"
        );
        assert_eq!(
            document["source_id"], checked["source_id"],
            "CL-26: {source}: source ID"
        );
        assert_eq!(
            document["spec"],
            serde_json::Value::from(lexlean::artifact::snapshot::snapshot_spec(
                expected.language()
            )),
            "CL-26: {source}: the snapshot spec of the project's language"
        );
        // JSON mode: one command result, as `check` reports it, under `snapshot`.
        let (exit, result, _) = native(&project.root, &["--diagnostic-format", "json", "snapshot"]);
        let result: serde_json::Value = serde_json::from_str(&result).expect("command result");
        assert_eq!(exit, 0, "CL-26: {source}: json snapshot exits 0");
        assert_eq!(
            result["command"], "snapshot",
            "CL-26: {source}: the command result names snapshot"
        );
        assert_eq!(
            result["semantic_id"], checked["semantic_id"],
            "CL-26: {source}: json semantic ID"
        );
        assert_eq!(
            result["modules"], checked["modules"],
            "CL-26: {source}: json modules"
        );
        // It reads the project and writes nothing, like `check`.
        assert_eq!(
            support::file_set(&project.root),
            before,
            "CL-26: {source}: nothing is written"
        );
        native_bytes.push((source.clone(), stdout));
    }

    // A project `check` refuses gives no snapshot: the same exit code and
    // diagnostics, and nothing on stdout in human mode.
    let refused = copy(&support::repo_root().join("examples/nat-add-zero"));
    std::fs::write(
        refused.root.join("src/Main.lex.tex").as_std_path(),
        "\\begin{lexlean}{Main}\n",
    )
    .expect("write a broken module");
    let (check_exit, check_json, _) =
        native(&refused.root, &["--diagnostic-format", "json", "check"]);
    let (exit, stdout, stderr) = native(&refused.root, &["snapshot"]);
    assert_ne!(
        check_exit, 0,
        "CL-26: the broken module is refused by check"
    );
    assert_eq!(
        exit, check_exit,
        "CL-26: snapshot exits as check does on a refused project"
    );
    assert!(
        stdout.is_empty(),
        "CL-26: a refused project prints no snapshot: {stdout}"
    );
    assert!(
        !stderr.is_empty(),
        "CL-26: a refused project's diagnostics are on stderr"
    );
    let (_, json, _) = native(&refused.root, &["--diagnostic-format", "json", "snapshot"]);
    let json: serde_json::Value = serde_json::from_str(&json).expect("command result");
    let check_json: serde_json::Value = serde_json::from_str(&check_json).expect("command result");
    assert_eq!(
        json["diagnostics"], check_json["diagnostics"],
        "CL-26: the same diagnostics as check"
    );

    // On WASI the snapshot is the same bytes: it holds no path or host data
    // (§24.1), so a browser worker gets what the native executable prints.
    if !wasi_backed("CL-26") {
        return;
    }
    let module = build();
    let scratch = tempfile::Builder::new()
        .prefix("lexlean-wasi-snapshot-")
        .tempdir()
        .expect("tempdir");
    let host = Utf8PathBuf::from_path_buf(scratch.path().join("host.mjs")).expect("utf8 path");
    std::fs::write(host.as_std_path(), HOST).expect("write the host");
    for (source, bytes) in &native_bytes {
        let project = copy(source);
        let (exit, stdout, stderr) = wasi(&module, &host, &project.root, &["snapshot"]);
        assert_eq!(
            exit, 0,
            "CL-26: {source}: snapshot on WASI exits 0: {stderr}"
        );
        assert!(
            stdout == *bytes,
            "CL-26: {source}: the WASI snapshot is the native snapshot, byte for byte"
        );
    }
    eprintln!(
        "CL-26: {} snapshots agree between the native and the WASI executable",
        native_bytes.len()
    );
}

/// The Lean module names a generated Lean text imports.
fn lean_imports(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| {
            line.strip_prefix("public import ")
                .or_else(|| line.strip_prefix("import "))
                .map(str::trim)
        })
        .collect()
}

/// CL-27.
#[allow(clippy::too_many_lines)]
pub(crate) fn lean_modules() {
    use lexlean::artifact::content_id::Kappa;

    let examples = checking_examples();
    assert!(
        examples.len() >= 3,
        "CL-27: {} example projects check",
        examples.len()
    );
    let mut native_bytes = Vec::new();
    let mut runtime_seen = false;
    for source in &examples {
        let project = copy(source);
        let before = support::file_set(&project.root);
        // Human mode: one canonical document and nothing else; nothing is
        // written, so no lock is taken and no build root is made.
        let (exit, stdout, stderr) = native(&project.root, &["lean-modules"]);
        assert_eq!(exit, 0, "CL-27: {source}: lean-modules exits 0: {stderr}");
        assert!(
            stderr.is_empty(),
            "CL-27: {source}: nothing on stderr: {stderr}"
        );
        assert_eq!(
            support::file_set(&project.root),
            before,
            "CL-27: {source}: nothing is written"
        );
        let document: serde_json::Value = serde_json::from_str(&stdout).expect("document JSON");
        assert_eq!(
            lexlean::artifact::canonical_json::Json::parse(stdout.as_bytes())
                .expect("canonical JSON")
                .to_file_bytes(),
            stdout.as_bytes(),
            "CL-27: {source}: the document is canonical JSON"
        );
        assert_eq!(
            document["spec"], "lexlean/lean-modules/1",
            "CL-27: {source}"
        );

        // What `build` publishes for the same selection: the same build ID,
        // and for each Lean output of its manifest exactly the bytes and the
        // module the document gives, and the toolchain and compiler it pins.
        let (exit, built, stderr) =
            native(&project.root, &["--diagnostic-format", "json", "build"]);
        assert_eq!(exit, 0, "CL-27: {source}: build exits 0: {stderr}");
        let built: serde_json::Value = serde_json::from_str(&built).expect("build result");
        assert_eq!(
            document["build_id"], built["build_id"],
            "CL-27: {source}: the build ID build publishes"
        );
        let build_dir = project
            .root
            .join(built["artifacts"][0].as_str().expect("the build directory"));
        let manifest: serde_json::Value = serde_json::from_slice(
            &std::fs::read(build_dir.join("manifest.json").as_std_path()).expect("manifest"),
        )
        .expect("manifest JSON");
        for key in [
            "language",
            "lean_toolchain",
            "compiler",
            "source_id",
            "semantic_id",
        ] {
            assert_eq!(
                document[key], manifest[key],
                "CL-27: {source}: `{key}` is the manifest's"
            );
        }
        let rows = document["modules"].as_array().expect("modules");
        let project_rows: Vec<&serde_json::Value> =
            rows.iter().filter(|row| row["kind"] == "project").collect();
        let lean_outputs: Vec<&serde_json::Value> = manifest["outputs"]
            .as_array()
            .expect("outputs")
            .iter()
            .filter(|row| row["kind"] == "lean")
            .collect();
        assert_eq!(
            project_rows.len(),
            lean_outputs.len(),
            "CL-27: {source}: one project row per Lean file build writes"
        );
        for row in &project_rows {
            let lean_module = row["lean_module"].as_str().expect("lean_module");
            let path = format!("modules/{}.lean", lean_module.replace('.', "/"));
            let written =
                std::fs::read(build_dir.join(&path).as_std_path()).expect("the built Lean file");
            let text = row["text"].as_str().expect("text");
            assert!(
                text.as_bytes() == written.as_slice(),
                "CL-27: {source}: {lean_module} is the bytes build writes at {path}"
            );
            let output = lean_outputs
                .iter()
                .find(|output| output["path"] == path.as_str())
                .unwrap_or_else(|| panic!("CL-27: {source}: the manifest lists {path}"));
            assert_eq!(output["kappa"], row["kappa"], "CL-27: {source}: {path}");
            let module = row["module"].as_str().expect("module");
            assert!(
                manifest["modules"]
                    .as_array()
                    .expect("manifest modules")
                    .iter()
                    .any(|m| m["module"] == module && m["lean_module"] == lean_module),
                "CL-27: {source}: {module} is {lean_module} in the manifest"
            );
        }
        // The shipped modules are the compiler's own, and every module comes
        // after every module of the document it imports.
        for (index, row) in rows.iter().enumerate() {
            let lean_module = row["lean_module"].as_str().expect("lean_module");
            let text = row["text"].as_str().expect("text");
            assert_eq!(
                row["kappa"].as_str().expect("kappa"),
                Kappa::of(text.as_bytes()).label(),
                "CL-27: {source}: {lean_module}'s digest"
            );
            match row["kind"].as_str().expect("kind") {
                "project" => {}
                "runtime" => {
                    runtime_seen = true;
                    let shipped = lexlean::backend::runtime::modules()
                        .expect("the runtime")
                        .iter()
                        .find(|module| module.name == lean_module)
                        .unwrap_or_else(|| panic!("CL-27: {lean_module} is a runtime module"));
                    assert!(shipped.text == text, "CL-27: {source}: {lean_module}");
                }
                "text-laws" => assert_eq!(
                    lexlean::text_laws::lean_text(lean_module).expect("a text-laws module"),
                    text,
                    "CL-27: {source}: {lean_module}"
                ),
                other => panic!("CL-27: {source}: kind `{other}`"),
            }
            for import in lean_imports(text) {
                if let Some(at) = rows.iter().position(|other| other["lean_module"] == import) {
                    assert!(
                        at < index,
                        "CL-27: {source}: {import} precedes {lean_module}, which imports it"
                    );
                }
            }
        }

        // JSON mode: one command result with check's IDs and the build ID.
        let fresh = copy(source);
        let (_, checked, _) = native(&fresh.root, &["--diagnostic-format", "json", "check"]);
        let checked: serde_json::Value = serde_json::from_str(&checked).expect("check JSON");
        let (exit, result, _) = native(
            &fresh.root,
            &["--diagnostic-format", "json", "lean-modules"],
        );
        let result: serde_json::Value = serde_json::from_str(&result).expect("command result");
        assert_eq!(exit, 0, "CL-27: {source}: json lean-modules exits 0");
        assert_eq!(result["command"], "lean-modules", "CL-27: {source}");
        for key in ["source_id", "semantic_id", "modules"] {
            assert_eq!(result[key], checked[key], "CL-27: {source}: json `{key}`");
        }
        assert_eq!(
            result["build_id"], document["build_id"],
            "CL-27: {source}: json build ID"
        );
        assert_eq!(
            result["artifacts"],
            serde_json::json!([]),
            "CL-27: {source}: no artifact is named"
        );
        native_bytes.push((source.clone(), stdout));
    }
    assert!(
        runtime_seen,
        "CL-27: some example imports the runtime, so its modules are compared"
    );

    // A project `check` refuses prints no document: the same exit code and
    // diagnostics, and nothing on stdout in human mode.
    let refused = copy(&support::repo_root().join("examples/nat-add-zero"));
    std::fs::write(
        refused.root.join("src/Main.lex.tex").as_std_path(),
        "\\begin{lexlean}{Main}\n",
    )
    .expect("write a broken module");
    let (check_exit, check_json, _) =
        native(&refused.root, &["--diagnostic-format", "json", "check"]);
    let (exit, stdout, stderr) = native(&refused.root, &["lean-modules"]);
    assert_ne!(
        check_exit, 0,
        "CL-27: the broken module is refused by check"
    );
    assert_eq!(exit, check_exit, "CL-27: lean-modules exits as check does");
    assert!(
        stdout.is_empty(),
        "CL-27: a refused project prints nothing: {stdout}"
    );
    assert!(!stderr.is_empty(), "CL-27: its diagnostics are on stderr");
    let (_, json, _) = native(
        &refused.root,
        &["--diagnostic-format", "json", "lean-modules"],
    );
    let json: serde_json::Value = serde_json::from_str(&json).expect("command result");
    let check_json: serde_json::Value = serde_json::from_str(&check_json).expect("command result");
    assert_eq!(
        json["diagnostics"], check_json["diagnostics"],
        "CL-27: the same diagnostics as check"
    );

    // On WASI, where `build` is refused for want of a lock, the same bytes:
    // the document holds no path or host data.
    if !wasi_backed("CL-27") {
        return;
    }
    let module = build();
    let scratch = tempfile::Builder::new()
        .prefix("lexlean-wasi-lean-modules-")
        .tempdir()
        .expect("tempdir");
    let host = Utf8PathBuf::from_path_buf(scratch.path().join("host.mjs")).expect("utf8 path");
    std::fs::write(host.as_std_path(), HOST).expect("write the host");
    for (source, bytes) in &native_bytes {
        let project = copy(source);
        let before = support::file_set(&project.root);
        let (exit, stdout, stderr) = wasi(&module, &host, &project.root, &["lean-modules"]);
        assert_eq!(
            exit, 0,
            "CL-27: {source}: lean-modules on WASI exits 0: {stderr}"
        );
        assert!(
            stdout == *bytes,
            "CL-27: {source}: the WASI document is the native document, byte for byte"
        );
        assert_eq!(
            support::file_set(&project.root),
            before,
            "CL-27: {source}: nothing is written on WASI"
        );
        // `build` stays refused there, so this command is the way to the
        // bytes it would publish.
        let (exit, _, _) = wasi(&module, &host, &project.root, &["build"]);
        assert_eq!(exit, 3, "CL-27: {source}: build is refused on WASI");
    }
    eprintln!(
        "CL-27: {} documents agree between the native and the WASI executable",
        native_bytes.len()
    );
}

/// The policy rows a verification attests for a `lexlean/lean-modules/1`
/// document, in its order: one per entry, a model's members in its place, a
/// `core` entry only when the attestation holds it (stage 11 skips a core
/// name the audit does not report). Each is `(rule, name, kind, axioms)`.
fn attested_rows(document: &serde_json::Value) -> Vec<(String, String, String, serde_json::Value)> {
    // The stage reads the project's modules in module order, then the
    // runtime modules; the document lists them in elaboration order.
    let mut modules: Vec<&serde_json::Value> = document["modules"]
        .as_array()
        .expect("modules")
        .iter()
        .filter(|module| module["kind"] == "project")
        .collect();
    modules.sort_by_key(|module| module["module"].as_str().unwrap_or_default().to_owned());
    modules.extend(
        document["modules"]
            .as_array()
            .expect("modules")
            .iter()
            .filter(|module| module["kind"] == "runtime"),
    );
    let mut rows = Vec::new();
    for module in modules {
        for policy in module["axiom_policies"].as_array().expect("axiom_policies") {
            let rule = policy["rule"].as_str().expect("rule").to_owned();
            let axioms = policy["axioms"].clone();
            if rule == "model" {
                for member in policy["members"].as_array().expect("members") {
                    rows.push((
                        rule.clone(),
                        member.as_str().expect("member").to_owned(),
                        "allow".to_owned(),
                        axioms.clone(),
                    ));
                }
            } else {
                rows.push((
                    rule,
                    policy["declaration"]
                        .as_str()
                        .expect("declaration")
                        .to_owned(),
                    policy["kind"].as_str().expect("kind").to_owned(),
                    axioms,
                ));
            }
        }
    }
    rows
}

/// CL-28.
pub(crate) fn lean_module_policies() {
    let root = support::repo_root();
    let mut rules: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    // Without Lean: the table of every example that checks names every rule
    // in the shape a host reads, and a model names the members it governs.
    for source in checking_examples() {
        let project = copy(&source);
        let (exit, stdout, stderr) = native(&project.root, &["lean-modules"]);
        assert_eq!(exit, 0, "CL-28: {source}: {stderr}");
        let document: serde_json::Value = serde_json::from_str(&stdout).expect("document");
        for module in document["modules"].as_array().expect("modules") {
            let policies = module["axiom_policies"].as_array().expect("axiom_policies");
            if module["kind"] == "text-laws" {
                assert!(
                    policies.is_empty(),
                    "CL-28: {source}: stage 11 holds no text-laws declaration"
                );
            }
            for policy in policies {
                let rule = policy["rule"].as_str().expect("rule");
                let kind = policy["kind"].as_str().expect("kind");
                assert!(
                    ["none", "allow", "exact"].contains(&kind),
                    "CL-28: {source}: kind {kind}"
                );
                let axioms = policy["axioms"].as_array().expect("axioms");
                if kind == "none" {
                    assert!(axioms.is_empty(), "CL-28: {source}: {policy}");
                }
                match rule {
                    "document" | "core" | "semantic" => assert!(policy.get("members").is_none()),
                    // A model that generates nothing governs no member, and
                    // then its union is empty.
                    "model" => assert!(
                        policy["members"].is_array(),
                        "CL-28: {source}: a model names the declarations it governs"
                    ),
                    "runtime" => {
                        assert_eq!(
                            kind, "exact",
                            "CL-28: {source}: a runtime declaration is exact"
                        );
                        assert_eq!(module["kind"], "runtime", "CL-28: {source}");
                    }
                    other => panic!("CL-28: {source}: rule `{other}`"),
                }
                rules.insert(rule.to_owned());
            }
        }
    }
    for rule in ["document", "core", "semantic", "model", "runtime"] {
        assert!(
            rules.contains(rule),
            "CL-28: some example has a `{rule}` entry"
        );
    }

    // With Lean: what `verify` attests is exactly the table, row for row in
    // its order, on examples that between them use every rule but `core`,
    // whose rule is the document rule but for an unreported name.
    for name in ["peano-arithmetic", "list-induction", "models"] {
        let project = copy(&root.join("examples").join(name));
        let (exit, stdout, stderr) = native(&project.root, &["lean-modules"]);
        assert_eq!(exit, 0, "CL-28: {name}: {stderr}");
        let document: serde_json::Value = serde_json::from_str(&stdout).expect("document");
        let Some(verified) = support::verify_ok_backed("CL-28", &project) else {
            return;
        };
        let attestation: serde_json::Value = serde_json::from_slice(
            &std::fs::read(verified.root.join("attestation.json").as_std_path())
                .expect("attestation"),
        )
        .expect("attestation JSON");
        let attested: Vec<(String, String, serde_json::Value)> = attestation["declarations"]
            .as_array()
            .expect("declarations")
            .iter()
            .map(|row| {
                (
                    row["name"].as_str().expect("name").to_owned(),
                    row["policy"]["kind"].as_str().expect("kind").to_owned(),
                    row["policy"]["axioms"].clone(),
                )
            })
            .collect();
        let names: std::collections::BTreeSet<&str> =
            attested.iter().map(|row| row.0.as_str()).collect();
        let expected: Vec<(String, String, serde_json::Value)> = attested_rows(&document)
            .into_iter()
            .filter(|(rule, name, _, _)| rule != "core" || names.contains(name.as_str()))
            .map(|(_, name, kind, axioms)| (name, kind, axioms))
            .collect();
        assert!(!expected.is_empty(), "CL-28: {name} has policies");
        assert_eq!(
            attested.len(),
            expected.len(),
            "CL-28: {name}: verify attests one row per printed row"
        );
        for (index, (attested, printed)) in attested.iter().zip(&expected).enumerate() {
            assert_eq!(
                attested, printed,
                "CL-28: {name}: row {index}: verify attests the printed row"
            );
        }
        eprintln!(
            "CL-28: {name}: {} attested rows are the printed table",
            attested.len()
        );
    }
}

/// CL-29.
#[allow(clippy::too_many_lines)]
pub(crate) fn production_project() {
    use lexlean::api::production::{
        Evidence, EvidenceKind, Expectation, PackageName, ProductionRequest, RootRequest,
    };
    use lexlean::artifact::content_id::Kappa;

    // The document is held against the certified bundle, and certifying needs
    // the pinned Lean: a platform-bound host without it has nothing to compare
    // with, and says so (§8.3).
    if !support::lean_backed("CL-29") {
        return;
    }

    // The certified bundle of the production example, and the request that
    // names each of its packages and offers no evidence.
    let exported = crate::production_export::exported("production");
    let result = &exported.output.result;
    let bundle = exported.bundle();
    let request = ProductionRequest {
        spec: "lexlean/production-request/2".to_owned(),
        roots: result
            .roots
            .iter()
            .map(|root| RootRequest {
                root: root.root.clone(),
                package: PackageName {
                    name: root.outputs[0].package.name.clone(),
                    version: root.outputs[0].package.version.clone(),
                },
                targets: root
                    .outputs
                    .iter()
                    .map(|output| output.target.clone())
                    .collect(),
            })
            .collect(),
        expect: Expectation::default(),
        evidence: Vec::new(),
    };
    let certified: std::collections::BTreeMap<String, Vec<u8>> =
        crate::production_export::tree(&bundle.join("packages"))
            .into_iter()
            .map(|(path, bytes)| (format!("packages/{path}"), bytes))
            .collect();
    assert!(
        certified.len() >= 4,
        "CL-29: the bundle holds {} package files",
        certified.len()
    );

    let project = P::copy_example("production");
    let text = |request: &ProductionRequest| {
        String::from_utf8(request.to_json()).expect("a request is UTF-8")
    };
    project.write("project.json", &text(&request));
    // Evidence the command must not read: a path that leaves the project,
    // which `build` refuses before it does anything else.
    let mut with_evidence = request.clone();
    with_evidence.evidence = vec![Evidence {
        root: request.roots[0].root.clone(),
        kind: EvidenceKind::Gnaf,
        request: "../outside.json".to_owned(),
        certificate: "../outside.json".to_owned(),
        certificate_id: Kappa::of(b"x"),
    }];
    project.write("with-evidence.json", &text(&with_evidence));
    let mut unknown = request.clone();
    unknown.roots[0].root = "Production.Main.absent".to_owned();
    unknown.roots.truncate(1);
    project.write("unknown-root.json", &text(&unknown));
    project.write(
        "malformed.json",
        "{\"spec\":\"lexlean/production-request/2\",\"roots\":[],\"lean\":1}",
    );
    let before = support::file_set(&project.root);

    // Human mode: one canonical document, nothing on stderr, nothing written.
    let (exit, document, stderr) = native(
        &project.root,
        &["production", "project", "--request", "project.json"],
    );
    assert_eq!(exit, 0, "CL-29: production project exits 0: {stderr}");
    assert!(stderr.is_empty(), "CL-29: nothing on stderr: {stderr}");
    assert_eq!(
        support::file_set(&project.root),
        before,
        "CL-29: nothing is written, so no lock is taken and no build root is made"
    );
    assert_eq!(
        lexlean::artifact::canonical_json::Json::parse(document.as_bytes())
            .expect("canonical JSON")
            .to_file_bytes(),
        document.as_bytes(),
        "CL-29: the document is canonical JSON"
    );
    let parsed: serde_json::Value = serde_json::from_str(&document).expect("document JSON");
    assert_eq!(parsed["spec"], "lexlean/production-projection/1", "CL-29");
    assert_eq!(parsed["certified"], false, "CL-29: it certifies nothing");
    assert_eq!(
        parsed["source_id"],
        result.source.source_id.label(),
        "CL-29: the source ID of the certified result"
    );
    assert_eq!(
        parsed["semantic_id"],
        result.source.semantic_id.label(),
        "CL-29: the semantic ID of the certified result"
    );
    // Each file is the one `build` published, and there is no other.
    let files = parsed["files"].as_array().expect("files");
    let mut paths = Vec::new();
    for file in files {
        let path = file["path"].as_str().expect("path").to_owned();
        let text = file["text"].as_str().expect("text").as_bytes();
        let published = certified
            .get(&path)
            .unwrap_or_else(|| panic!("CL-29: {path} is not a file of the certified bundle"));
        assert!(
            published.as_slice() == text,
            "CL-29: {path} is byte for byte the file production build publishes"
        );
        assert_eq!(
            file["kappa"],
            Kappa::of(text).label(),
            "CL-29: {path}: the label of its text"
        );
        assert_eq!(
            file["byte_length"].as_u64(),
            Some(text.len() as u64),
            "CL-29: {path}: its length"
        );
        paths.push(path);
    }
    assert_eq!(
        paths,
        certified.keys().cloned().collect::<Vec<_>>(),
        "CL-29: every package file of the bundle, in path order"
    );

    // The request's evidence is not read: the same document.
    let (exit, again, stderr) = native(
        &project.root,
        &["production", "project", "--request", "with-evidence.json"],
    );
    assert_eq!(exit, 0, "CL-29: evidence is not read: {stderr}");
    assert_eq!(again, document, "CL-29: evidence changes no byte");

    // JSON mode: one command result that lists the paths and the two IDs.
    let (exit, stdout, _) = native(
        &project.root,
        &[
            "--diagnostic-format",
            "json",
            "production",
            "project",
            "--request",
            "project.json",
        ],
    );
    assert_eq!(exit, 0, "CL-29: JSON mode exits 0");
    let outcome: serde_json::Value = serde_json::from_str(&stdout).expect("command result");
    assert_eq!(outcome["command"], "production", "CL-29");
    assert_eq!(outcome["success"], true, "CL-29");
    assert_eq!(
        outcome["artifacts"]
            .as_array()
            .expect("artifacts")
            .iter()
            .map(|path| path.as_str().expect("path").to_owned())
            .collect::<Vec<_>>(),
        paths,
        "CL-29: the command result lists the projected paths"
    );
    assert_eq!(outcome["source_id"], parsed["source_id"], "CL-29");
    assert_eq!(outcome["semantic_id"], parsed["semantic_id"], "CL-29");
    assert!(
        outcome["build_id"].is_null() && outcome["attestation_id"].is_null(),
        "CL-29: no build and no attestation is claimed"
    );

    // Refusals: the code `build` gives, the exit code of its class, and no
    // document.
    for (file, code) in [
        ("unknown-root.json", "LLC0202"),
        ("malformed.json", "LLC0201"),
    ] {
        let (exit, stdout, stderr) =
            native(&project.root, &["production", "project", "--request", file]);
        assert_eq!(exit, 2, "CL-29: {file} is a usage refusal: {stderr}");
        assert!(stdout.is_empty(), "CL-29: {file}: no document: {stdout}");
        assert!(stderr.contains(code), "CL-29: {file}: {code}: {stderr}");
    }
    assert_eq!(
        support::file_set(&project.root),
        before,
        "CL-29: a refusal writes nothing either"
    );

    // The same document from the executable built for wasm32-wasip1.
    if !wasi_backed("CL-29") {
        return;
    }
    let module = build();
    // A host that only checks and projects sets no file's times, so the
    // module asks no host for that call.
    let wasm = std::fs::read(module.as_std_path()).expect("the module reads");
    let call = b"fd_filestat_set_times";
    assert!(
        !wasm.windows(call.len()).any(|window| window == call),
        "CL-29: the module imports no `fd_filestat_set_times`"
    );
    let scratch = tempfile::Builder::new()
        .prefix("lexlean-wasi-host-")
        .tempdir()
        .expect("tempdir");
    let host = Utf8PathBuf::from_path_buf(scratch.path().join("host.mjs")).expect("utf8 path");
    std::fs::write(host.as_std_path(), HOST).expect("write the host");
    let (exit, hosted, stderr) = wasi(
        &module,
        &host,
        &project.root,
        &["production", "project", "--request", "project.json"],
    );
    assert_eq!(exit, 0, "CL-29: the WASI host exits 0: {stderr}");
    assert!(
        hosted == document,
        "CL-29: the WASI host prints the document the native host prints"
    );
    assert_eq!(
        support::file_set(&project.root),
        before,
        "CL-29: the WASI host writes nothing"
    );
}

/// The media types of `serve`'s facets (SPEC.md §23.4).
const RESULT: &str = "application/vnd.lexlean.command-result+json";
const SNAPSHOT: &str = "application/vnd.lexlean.semantic-snapshot+json";
const LEAN_MODULES: &str = "application/vnd.lexlean.lean-modules+json";
const FACETS: &str = "application/vnd.lexlean.serve-facets+json";

/// A module `check` refuses.
const BROKEN: &str = "\\begin{lexlean}{Main}\n";

/// A WASI host that keeps one instance and enters it once for each request:
/// the first time through `_start`, then through the export `__main_void`.
/// Its stdin and stdout are files, so a call reads the request appended
/// since the last one, then the end of input, and returns. The steps are a
/// JSON array of `{edits: [[path, text]], request}`; it prints the exports,
/// then for each step what the call returned and the lines it wrote.
const KEPT_HOST: &str = r#"import { readFile } from "node:fs/promises";
import { appendFileSync, mkdirSync, openSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { WASI } from "node:wasi";
const [module, root, scratch, stepsPath] = process.argv.slice(2);
const steps = JSON.parse(readFileSync(stepsPath, "utf8"));
const inPath = join(scratch, "stdin"), outPath = join(scratch, "stdout");
writeFileSync(inPath, "");
writeFileSync(outPath, "");
const wasi = new WASI({
  version: "preview1",
  args: ["lexlean", "serve"],
  env: {},
  preopens: { "/": root },
  returnOnExit: true,
  stdin: openSync(inPath, "r"),
  stdout: openSync(outPath, "a"),
});
const imports = wasi.getImportObject();
let exits = 0;
const exit = imports.wasi_snapshot_preview1.proc_exit;
imports.wasi_snapshot_preview1.proc_exit = (code) => {
  exits += 1;
  return exit(code);
};
const instance = await WebAssembly.instantiate(
  await WebAssembly.compile(await readFile(module)),
  imports,
);
const report = { exports: Object.keys(instance.exports).sort(), calls: [] };
let seen = 0;
for (const [at, step] of steps.entries()) {
  for (const [path, text] of step.edits) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), text);
  }
  appendFileSync(inPath, step.request);
  const returned = at === 0 ? wasi.start(instance) : instance.exports.__main_void();
  const lines = readFileSync(outPath, "utf8").split("\n").filter((line) => line.length > 0);
  report.calls.push({ returned, exits, lines: lines.slice(seen), pages: instance.exports.memory.buffer.byteLength / 65536 });
  seen = lines.length;
}
process.stdout.write(JSON.stringify(report));
"#;

/// The κ-label of every file beneath `root`, by its `/`-separated path: what
/// a host tells `serve` its files hold.
fn labels(root: &Utf8Path) -> std::collections::BTreeMap<String, String> {
    support::file_set(root)
        .into_iter()
        .map(|relative| {
            let bytes = std::fs::read(root.join(&relative).as_std_path()).expect("a project file");
            (
                relative,
                lexlean::artifact::content_id::Kappa::of(&bytes).label(),
            )
        })
        .collect()
}

/// A request line of `serve`.
fn serve_request(
    files: &std::collections::BTreeMap<String, String>,
    media_types: &[&str],
    params: &serde_json::Value,
    id: &str,
) -> String {
    let mut line = serde_json::json!({
        "spec": "lexlean/serve-request/1",
        "files": files,
        "media_types": media_types,
        "params": params,
        "id": id,
    })
    .to_string();
    line.push('\n');
    line
}

/// The requests of `serve` handed over one line at a time. A step runs when
/// the line at its index is asked for: `serve` asks for a line only after it
/// has answered the one before it.
struct Lines<'a> {
    lines: std::vec::IntoIter<String>,
    served: usize,
    steps: Vec<(usize, Box<dyn FnOnce() + 'a>)>,
}

impl std::io::Read for Lines<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        while let Some(at) = self.steps.iter().position(|(at, _)| *at == self.served) {
            (self.steps.remove(at).1)();
        }
        let Some(line) = self.lines.next() else {
            return Ok(0);
        };
        self.served += 1;
        assert!(line.len() <= buffer.len(), "a request fits the buffer");
        buffer[..line.len()].copy_from_slice(line.as_bytes());
        Ok(line.len())
    }
}

/// Run `serve` natively on `root` over `lines`, running each step before the
/// line at its index is read, and return its exit code and its answer lines.
fn serve_native<'a>(
    root: &Utf8Path,
    lines: Vec<String>,
    steps: Vec<(usize, Box<dyn FnOnce() + 'a>)>,
) -> (i32, Vec<String>) {
    let _guard = support::env_shared();
    let mut requests = std::io::BufReader::with_capacity(
        1 << 20,
        Lines {
            lines: lines.into_iter(),
            served: 0,
            steps,
        },
    );
    let mut stdout = Vec::new();
    let exit = lexlean::cli::serve(root, &mut requests, &mut stdout);
    let stdout = String::from_utf8(stdout).expect("serve writes UTF-8");
    assert!(
        stdout.is_empty() || stdout.ends_with('\n'),
        "serve: every answer ends its line"
    );
    (exit, stdout.lines().map(str::to_owned).collect())
}

/// One request answered natively by a `serve` of its own.
fn serve_one(root: &Utf8Path, line: &str) -> String {
    let (exit, mut answers) = serve_native(root, vec![line.to_owned()], Vec::new());
    assert_eq!(exit, 0, "serve: the end of the requests ends serve with 0");
    assert_eq!(answers.len(), 1, "serve: one answer line for one request");
    answers.remove(0)
}

/// One answer line of `serve`, held to its form: canonical JSON of the
/// answer's spec, with every body under its own κ-label.
fn serve_answer(id: &str, line: &str) -> serde_json::Value {
    use lexlean::artifact::content_id::Kappa;
    let json = lexlean::artifact::canonical_json::Json::parse(line.as_bytes())
        .expect("an answer line is JSON");
    assert_eq!(
        json.to_canonical_string(),
        line,
        "{id}: an answer line is canonical JSON"
    );
    let value: serde_json::Value = serde_json::from_str(line).expect("an answer line is JSON");
    assert_eq!(value["spec"], "lexlean/serve-answer/1", "{id}: the spec");
    let known = [
        "compiler",
        "elaborations",
        "facets",
        "id",
        "listed",
        "mismatches",
        "modules",
        "read",
        "refused",
        "request",
        "spec",
        "timing",
    ];
    for member in value.as_object().expect("an answer is an object").keys() {
        assert!(
            known.contains(&member.as_str()),
            "{id}: `{member}` is a member of an answer"
        );
    }
    assert!(
        value["compiler"]
            .as_str()
            .is_some_and(|name| name.starts_with("lexlean ")),
        "{id}: the answer names the compiler: {line}"
    );
    let labelled = |part: &serde_json::Value| {
        let body = part["body"].as_str().expect("a body");
        assert_eq!(
            part["kappa"],
            Kappa::of(body.as_bytes()).label(),
            "{id}: kappa is the κ-label of the body"
        );
    };
    for facet in value["facets"].as_array().expect("the facets") {
        // A generated body is the generator's bytes, which state no spec:
        // its label is the label of those bytes, as text or as hex.
        if matches!(
            facet["spec"].as_str(),
            Some("lexlean/generated/1" | "lexlean/generator-facets/1")
        ) {
            let bytes = match (facet["body"].as_str(), facet["body_hex"].as_str()) {
                (Some(body), None) => body.as_bytes().to_vec(),
                (None, Some(hex)) => {
                    lexlean::api::production::bytes_of(hex).expect("{id}: body_hex is hex")
                }
                _ => {
                    assert_eq!(
                        facet["refused"], true,
                        "{id}: a generated facet with no body is refused"
                    );
                    continue;
                }
            };
            assert_eq!(
                facet["kappa"],
                Kappa::of(&bytes).label(),
                "{id}: kappa is the κ-label of the generated bytes"
            );
            continue;
        }
        if facet.get("body").is_some() {
            labelled(facet);
            let stated: serde_json::Value =
                serde_json::from_str(facet["body"].as_str().expect("a body")).expect("a body");
            assert_eq!(
                facet["spec"], stated["spec"],
                "{id}: a facet's spec is the one its body states"
            );
        } else {
            assert_eq!(
                facet["refused"], true,
                "{id}: a facet with no body is refused"
            );
        }
    }
    if let Some(refused) = value.get("refused") {
        labelled(refused);
    }
    if let Some(request) = value.get("request") {
        assert!(
            Kappa::parse(request.as_str().expect("a label")).is_ok(),
            "{id}: the question's label is a κ-label"
        );
    }
    value
}

/// Run the read loop of `serve` under the WASI host on `root`, with `input`
/// as its stdin.
fn serve_wasi(module: &Utf8Path, host: &Utf8Path, root: &Utf8Path, input: &str) -> Run {
    use std::io::Write as _;
    let mut child = Command::new("node")
        .args(["--no-warnings", "--no-turbo-fast-api-calls"])
        .arg(host.as_str())
        .arg(module.as_str())
        .arg(root.as_str())
        .arg("serve")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("node runs");
    child
        .stdin
        .take()
        .expect("a piped stdin")
        .write_all(input.as_bytes())
        .expect("the requests are written");
    let output = child.wait_with_output().expect("node ends");
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// A scratch directory holding the WASI host of the separate runs.
fn serve_host(prefix: &str) -> (tempfile::TempDir, Utf8PathBuf) {
    let scratch = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir()
        .expect("tempdir");
    let host = Utf8PathBuf::from_path_buf(scratch.path().join("host.mjs")).expect("utf8 path");
    std::fs::write(host.as_std_path(), HOST).expect("write the host");
    (scratch, host)
}

/// CL-30.
#[allow(clippy::too_many_lines)]
pub(crate) fn serve() {
    let example = support::repo_root().join("examples/nat-add-zero");
    let project = copy(&example);
    let before = support::file_set(&project.root);
    let files = labels(&project.root);
    let entrypoints = serde_json::json!({});

    // Each facet's body is what the separate command prints, byte for byte,
    // under its own κ-label and the spec it states.
    let all_three = serve_request(&files, &[RESULT, SNAPSHOT, LEAN_MODULES], &entrypoints, "a");
    let line = serve_one(&project.root, &all_three);
    let answer = serve_answer("CL-30", &line);
    let separate = [
        native(&project.root, &["--diagnostic-format", "json", "check"]),
        native(&project.root, &["snapshot"]),
        native(&project.root, &["lean-modules"]),
    ];
    let facets = answer["facets"].as_array().expect("the facets");
    assert_eq!(facets.len(), 3, "CL-30: one facet for each media type");
    for ((facet, media_type), run) in facets
        .iter()
        .zip([RESULT, SNAPSHOT, LEAN_MODULES])
        .zip(&separate)
    {
        assert_eq!(run.0, 0, "CL-30: the example checks: {run:?}");
        assert_eq!(
            facet["media_type"], media_type,
            "CL-30: the facets keep the request's order"
        );
        assert!(
            facet["body"].as_str() == Some(run.1.as_str()),
            "CL-30: the body of {media_type} is the stdout of the separate command"
        );
    }
    assert_eq!(answer["id"], "a", "CL-30: the id is echoed");
    assert_eq!(
        answer["elaborations"], 1,
        "CL-30: the facets of one request share one check"
    );
    assert_eq!(
        answer["mismatches"],
        serde_json::json!([]),
        "CL-30: no mismatch"
    );
    assert!(answer.get("refused").is_none(), "CL-30: nothing is refused");
    assert_eq!(
        answer["modules"],
        serde_json::json!([{
            "module": "Main",
            "path": "src/Main.lex.tex",
            "reused": false,
            "source": files["src/Main.lex.tex"],
        }]),
        "CL-30: each module read, with the label of its file"
    );

    // The selection is a parameter.
    for (params, arguments) in [
        (
            serde_json::json!({"selection": "entrypoints"}),
            &["check"][..],
        ),
        (
            serde_json::json!({"selection": "all"}),
            &["check", "--all"][..],
        ),
        (
            serde_json::json!({"selection": ["src/Main.lex.tex"]}),
            &["check", "src/Main.lex.tex"][..],
        ),
        (
            serde_json::json!({"project": "lexlean.toml"}),
            &["check"][..],
        ),
    ] {
        let line = serve_one(
            &project.root,
            &serve_request(&files, &[RESULT], &params, "p"),
        );
        let answer = serve_answer("CL-30", &line);
        let mut separate = vec!["--diagnostic-format", "json"];
        separate.extend_from_slice(arguments);
        assert!(
            answer["facets"][0]["body"].as_str()
                == Some(native(&project.root, &separate).1.as_str()),
            "CL-30: {params}: the body is the stdout of {arguments:?}"
        );
    }

    // An empty `media_types` lists what is on offer.
    let line = serve_one(
        &project.root,
        &serve_request(&files, &[], &entrypoints, "l"),
    );
    let listing = serve_answer("CL-30", &line);
    assert_eq!(
        listing["elaborations"], 0,
        "CL-30: a listing checks nothing"
    );
    assert_eq!(
        listing["facets"][0]["media_type"], FACETS,
        "CL-30: the listing's media type"
    );
    let offered: serde_json::Value =
        serde_json::from_str(listing["facets"][0]["body"].as_str().expect("a body")).expect("JSON");
    assert_eq!(
        offered["spec"], "lexlean/serve-facets/1",
        "CL-30: the listing's spec"
    );
    let offered: Vec<&str> = offered["facets"]
        .as_array()
        .expect("the facets on offer")
        .iter()
        .map(|facet| facet["media_type"].as_str().expect("a media type"))
        .collect();
    assert_eq!(
        offered,
        [RESULT, SNAPSHOT, LEAN_MODULES, PROJECTION],
        "CL-30: the listing names every facet"
    );
    for (facet, media_type) in facets.iter().zip(&offered) {
        assert_eq!(
            facet["media_type"], *media_type,
            "CL-30: a listed facet is answered"
        );
    }
    assert_eq!(
        support::file_set(&project.root),
        before,
        "CL-30: serve writes nothing"
    );

    // A refused project is an answer: a facet that has no body says so, and
    // the refusal is stated once, as the diagnostics facet states it.
    let refused_project = copy(&example);
    std::fs::write(
        refused_project.root.join("src/Main.lex.tex").as_std_path(),
        BROKEN,
    )
    .expect("break the module");
    let refused_files = labels(&refused_project.root);
    let diagnostics = native(
        &refused_project.root,
        &["--diagnostic-format", "json", "check"],
    );
    assert_ne!(diagnostics.0, 0, "CL-30: check refuses the broken module");
    for (media_types, elaborations) in [(&[SNAPSHOT][..], 1), (&[RESULT, SNAPSHOT][..], 1)] {
        let line = serve_one(
            &refused_project.root,
            &serve_request(&refused_files, media_types, &entrypoints, "r"),
        );
        let answer = serve_answer("CL-30", &line);
        let snapshot = answer["facets"]
            .as_array()
            .expect("the facets")
            .iter()
            .find(|facet| facet["media_type"] == SNAPSHOT)
            .expect("the snapshot facet");
        assert_eq!(
            *snapshot,
            serde_json::json!({"media_type": SNAPSHOT, "refused": true}),
            "CL-30: a refused project has no snapshot"
        );
        assert!(
            answer["refused"]["body"].as_str() == Some(diagnostics.1.as_str()),
            "CL-30: the refusal is the command result of check"
        );
        assert_eq!(
            answer["elaborations"], elaborations,
            "CL-30: {media_types:?}: the elaborations a refusal costs"
        );
    }

    // A line that is no request is answered as a usage error of `serve`, and
    // the process goes on.
    let mut unknown_member: serde_json::Value = serde_json::from_str(&all_three).expect("JSON");
    unknown_member["keep"] = serde_json::json!(true);
    let mut supply: serde_json::Value = serde_json::from_str(&all_three).expect("JSON");
    supply["supply"] = serde_json::json!({});
    let mut bad_label: serde_json::Value = serde_json::from_str(&all_three).expect("JSON");
    bad_label["files"]["lexlean.toml"] = serde_json::json!("sha256:00");
    let mut bad_param: serde_json::Value = serde_json::from_str(&all_three).expect("JSON");
    bad_param["params"] = serde_json::json!({"depth": "1"});
    let mut lines = vec![
        "check\n".to_owned(),
        "[\"--diagnostic-format\",\"json\",\"check\"]\n".to_owned(),
        "{}\n".to_owned(),
        "\n".to_owned(),
        format!("{unknown_member}\n"),
        format!("{supply}\n"),
        format!("{bad_label}\n"),
        format!("{bad_param}\n"),
        serve_request(&files, &["text/plain"], &entrypoints, "x"),
        serve_request(&files, &[RESULT, RESULT], &entrypoints, "x"),
    ];
    let bad = lines.len();
    lines.push(all_three.clone());
    let (exit, answers) = serve_native(&project.root, lines.clone(), Vec::new());
    assert_eq!(exit, 0, "CL-30: a refused line does not end serve");
    assert_eq!(
        answers.len(),
        bad + 1,
        "CL-30: one answer line for each line"
    );
    for answer in &answers[..bad] {
        let answer = serve_answer("CL-30", answer);
        let result: serde_json::Value =
            serde_json::from_str(answer["refused"]["body"].as_str().expect("a body"))
                .expect("JSON");
        assert_eq!(
            result["command"], "serve",
            "CL-30: a refused line is serve's own result"
        );
        assert_eq!(
            result["exit_code"], 2,
            "CL-30: a refused line is a usage error"
        );
        assert_eq!(
            result["diagnostics"][0]["code"], "LLC0001",
            "CL-30: a refused line is LLC0001"
        );
        assert_eq!(
            answer["facets"],
            serde_json::json!([]),
            "CL-30: a refused line has no facet"
        );
        assert!(
            answer.get("request").is_none(),
            "CL-30: a refused line asks no question"
        );
    }
    assert_eq!(
        answers[bad],
        line_of(&project.root, &all_three),
        "CL-30: the request after refused lines"
    );
    assert_eq!(
        support::file_set(&project.root),
        before,
        "CL-30: refused lines write nothing"
    );

    // The executable built for wasm32-wasip1 answers the same lines with the
    // same bytes.
    if !wasi_backed("CL-30") {
        return;
    }
    let module = build();
    let (_scratch, host) = serve_host("lexlean-wasi-serve-");
    let on_wasi = copy(&example);
    let before = support::file_set(&on_wasi.root);
    let (exit, stdout, stderr) = serve_wasi(&module, &host, &on_wasi.root, &lines.concat());
    assert_eq!(exit, 0, "CL-30: serve on WASI exits 0: {stderr}");
    assert!(
        stderr.is_empty(),
        "CL-30: serve on WASI writes no stderr: {stderr}"
    );
    let on_wasi_answers: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        on_wasi_answers,
        answers.iter().map(String::as_str).collect::<Vec<_>>(),
        "CL-30: the WASI answers are the native answers, byte for byte"
    );
    assert_eq!(
        support::file_set(&on_wasi.root),
        before,
        "CL-30: serve on WASI writes nothing"
    );
    eprintln!(
        "CL-30: {} lines are answered alike natively and on WASI, and every body is its command's stdout",
        lines.len()
    );
}

/// The answer a `serve` of its own gives one request.
fn line_of(root: &Utf8Path, request: &str) -> String {
    serve_one(root, request)
}

/// A file the compiler looks for is part of the question whether it is
/// there or not: with `path` removed the question of `params` on `root` has
/// another label, and with it back it has its first label and answer.
fn appearing(root: &Utf8Path, params: &serde_json::Value, path: &str) {
    let ask = || {
        let request = serve_request(&labels(root), &[RESULT], params, "appearing");
        let answer = serve_answer("CL-35", &serve_one(root, &request));
        assert_eq!(
            answer["mismatches"],
            serde_json::json!([]),
            "CL-35: {path}: the request names what the files hold"
        );
        answer
    };
    let base = ask();
    let file = root.join(path);
    let bytes = std::fs::read(file.as_std_path()).unwrap_or_else(|error| panic!("{path}: {error}"));
    std::fs::remove_file(file.as_std_path()).expect("remove the file");
    let without = ask();
    assert_ne!(
        without["request"], base["request"],
        "CL-35: {path}: a file the compiler looks for and does not find is another question"
    );
    std::fs::write(file.as_std_path(), &bytes).expect("restore the file");
    assert_eq!(
        ask(),
        base,
        "CL-35: {path}: when the file appears the question and the answer are the first"
    );
}

/// CL-35.
#[allow(clippy::too_many_lines)]
pub(crate) fn serve_labels() {
    let example = support::repo_root().join("examples/nat-add-zero");
    let project = copy(&example);
    let main = project.root.join("src/Main.lex.tex");
    let original = std::fs::read_to_string(main.as_std_path()).expect("the module");
    let entrypoints = serde_json::json!({"selection": "entrypoints"});
    let ask = |files: &std::collections::BTreeMap<String, String>,
               params: &serde_json::Value,
               id: &str| {
        serve_answer(
            "CL-35",
            &serve_one(&project.root, &serve_request(files, &[RESULT], params, id)),
        )
    };
    let without_id = |mut answer: serde_json::Value| {
        answer.as_object_mut().expect("an answer").remove("id");
        answer
    };
    let files = labels(&project.root);
    let base = ask(&files, &entrypoints, "base");
    let label = base["request"]
        .as_str()
        .expect("the question's label")
        .to_owned();

    // The answer states what it was computed over: every path the compiler
    // read, with the label of its bytes, or looked for, and the module paths
    // it found. Every module row is a row of it, and a host that holds the
    // same labels holds the same answer.
    let read = base["read"].as_object().expect("the read map");
    for path in [
        "lexlean.toml",
        "lexlean.lock",
        "lean-toolchain",
        "src/Main.lex.tex",
    ] {
        assert_eq!(
            read[path], files[path],
            "CL-35: {path} was read, and its label is the file's"
        );
    }
    assert_eq!(
        read["src"], "present",
        "CL-35: a path looked for and found is present"
    );
    for module in base["modules"].as_array().expect("the modules") {
        assert_eq!(
            read[module["path"].as_str().expect("a path")],
            module["source"],
            "CL-35: a module's source is its row of the read map"
        );
    }
    assert_eq!(
        base["listed"],
        serde_json::json!(["src/Main.lex.tex"]),
        "CL-35: the module paths found beneath the source roots"
    );

    // The id is in no label.
    assert_eq!(
        without_id(ask(&files, &entrypoints, "again")),
        without_id(base.clone()),
        "CL-35: the same question under another id has the same answer"
    );

    // Only what the compiler read is in the label: a file it does not read
    // may change, appear, or be named and absent.
    std::fs::create_dir_all(project.root.join("notes").as_std_path()).expect("a directory");
    std::fs::write(project.root.join("notes/todo.md").as_std_path(), "one\n").expect("a note");
    let with_note = labels(&project.root);
    assert_ne!(with_note, files, "CL-35: the host's map holds the note");
    assert_eq!(
        without_id(ask(&with_note, &entrypoints, "note")),
        without_id(base.clone()),
        "CL-35: a file the compiler does not read does not change the answer"
    );
    std::fs::write(project.root.join("notes/todo.md").as_std_path(), "two\n").expect("a note");
    assert_eq!(
        without_id(ask(&with_note, &entrypoints, "stale note")),
        without_id(base.clone()),
        "CL-35: nor does a stale label of such a file"
    );
    let mut superset = files.clone();
    superset.insert(
        "node_modules/absent.js".to_owned(),
        lexlean::artifact::content_id::Kappa::of(b"absent").label(),
    );
    assert_eq!(
        without_id(ask(&superset, &entrypoints, "superset")),
        without_id(base.clone()),
        "CL-35: nor does a path the request names and the directory lacks"
    );

    // The parameters are in the label.
    let all = ask(&files, &serde_json::json!({"selection": "all"}), "all");
    assert_ne!(
        all["request"], base["request"],
        "CL-35: another selection is another question"
    );

    // A module beneath a source root that the selection does not reach is
    // not read, and it is in the label: the walk of the roots found it.
    std::fs::write(
        project.root.join("src/Unreached.lex.tex").as_std_path(),
        &original,
    )
    .expect("a second module");
    let listed = ask(&labels(&project.root), &entrypoints, "listed");
    assert_ne!(
        listed["request"], base["request"],
        "CL-35: a module the walk finds changes the question"
    );
    assert_eq!(
        listed["modules"], base["modules"],
        "CL-35: the module the selection does not reach is not read"
    );
    std::fs::remove_file(project.root.join("src/Unreached.lex.tex").as_std_path())
        .expect("remove the second module");
    assert_eq!(
        ask(&files, &entrypoints, "back")["request"],
        base["request"],
        "CL-35: without it the question is the first one"
    );

    // A file the compiler reads whose bytes are not the label named is a
    // mismatch, by path, with the label given and the label found; no facet
    // is answered. A path the request does not name has no given label.
    std::fs::write(main.as_std_path(), BROKEN).expect("change the module");
    let changed = labels(&project.root);
    let stale = ask(&files, &entrypoints, "stale");
    assert_eq!(
        stale["mismatches"],
        serde_json::json!([{
            "path": "src/Main.lex.tex",
            "given": files["src/Main.lex.tex"],
            "found": changed["src/Main.lex.tex"],
        }]),
        "CL-35: the mismatch names the path, the label given, and the label found"
    );
    assert_eq!(
        stale["facets"],
        serde_json::json!([]),
        "CL-35: a mismatch answers no facet"
    );
    assert!(
        stale.get("request").is_none(),
        "CL-35: a mismatch asks no question"
    );
    assert_eq!(
        stale["read"]["src/Main.lex.tex"], changed["src/Main.lex.tex"],
        "CL-35: an answer with a mismatch still states what was read"
    );
    let mut unnamed = changed.clone();
    unnamed.remove("lexlean.lock");
    assert_eq!(
        ask(&unnamed, &entrypoints, "unnamed")["mismatches"],
        serde_json::json!([{"path": "lexlean.lock", "found": changed["lexlean.lock"]}]),
        "CL-35: a file read and not named is a mismatch with no given label"
    );

    // With the labels right, the changed module is another question, and the
    // module row carries the new label of its source.
    let after = ask(&changed, &entrypoints, "changed");
    assert_ne!(
        after["request"], base["request"],
        "CL-35: a changed module is another question"
    );
    assert_eq!(
        after["modules"][0]["source"], changed["src/Main.lex.tex"],
        "CL-35: the module's source label is its file's"
    );
    assert_ne!(
        after["facets"][0]["body"], base["facets"][0]["body"],
        "CL-35: and it has another body"
    );
    std::fs::write(main.as_std_path(), &original).expect("restore the module");
    assert_eq!(
        without_id(ask(&files, &entrypoints, "restored")),
        without_id(base.clone()),
        "CL-35: the first bytes again are the first question and the first answer"
    );

    // A file that is looked for and absent is part of the question: without
    // its lock the project is refused under one label, and with the lock back
    // the question is the first one. A path the request names that the
    // compiler looked for and did not find is a mismatch with no label found.
    let lock = project.root.join("lexlean.lock");
    let lock_bytes = std::fs::read(lock.as_std_path()).expect("the lock");
    std::fs::remove_file(lock.as_std_path()).expect("remove the lock");
    let unlocked = ask(&labels(&project.root), &entrypoints, "unlocked");
    let result: serde_json::Value =
        serde_json::from_str(unlocked["facets"][0]["body"].as_str().expect("a body"))
            .expect("a command result");
    assert_ne!(
        result["exit_code"], 0,
        "CL-35: without its lock the project is refused"
    );
    assert_ne!(
        unlocked["request"], base["request"],
        "CL-35: an absent file the compiler looked for is another question"
    );
    assert_eq!(
        unlocked["read"]["lexlean.lock"], "absent",
        "CL-35: the read map says the lock was looked for and is absent"
    );
    // A span is counted from 1: the start of a file is line 1, column 1.
    let primary = &result["diagnostics"][0]["primary"];
    assert_eq!(
        (
            &primary["byte_start"],
            &primary["line_start"],
            &primary["column_start"]
        ),
        (
            &serde_json::json!(0),
            &serde_json::json!(1),
            &serde_json::json!(1)
        ),
        "CL-35: a diagnostic at the start of a file is at byte 0, line 1, column 1: {primary}"
    );
    assert_eq!(
        ask(&files, &entrypoints, "named")["mismatches"],
        serde_json::json!([{"path": "lexlean.lock", "given": files["lexlean.lock"]}]),
        "CL-35: a path named and looked for in vain is a mismatch with no label found"
    );
    std::fs::write(lock.as_std_path(), &lock_bytes).expect("restore the lock");
    assert_eq!(
        without_id(ask(&files, &entrypoints, "relocked")),
        without_id(base.clone()),
        "CL-35: with the file back the question and the answer are the first"
    );

    // So it is for every kind of file the compiler looks for: the project
    // configuration, the lock, each workspace pin, an entry module, the
    // manifest and an entry of a lexicon package, a model artifact, and, for
    // a project that declares source packages, the workspace file and the
    // configuration of a package.
    let none = serde_json::json!({});
    for path in [
        "lexlean.toml",
        "lexlean.lock",
        "lean-toolchain",
        "lakefile.toml",
        "lake-manifest.json",
        "src/Main.lex.tex",
    ] {
        appearing(&project.root, &none, path);
    }
    let lexicon = copy(&support::repo_root().join("examples/language-1.2"));
    for path in [
        "glossary/languagetwelve.titles/lexicon.toml",
        "glossary/languagetwelve.titles/entries/main.toml",
    ] {
        appearing(&lexicon.root, &none, path);
    }
    let models = copy(&support::repo_root().join("examples/models"));
    appearing(&models.root, &none, "artifacts/banner.bin");
    let member = P::example_with_packages("helpdesk");
    let workspace = member
        .root
        .parent()
        .and_then(Utf8Path::parent)
        .expect("the workspace root")
        .to_owned();
    let in_workspace = serde_json::json!({"project": "examples/helpdesk/lexlean.toml"});
    let package = labels(&workspace)
        .into_keys()
        .find(|path| path.ends_with("/lexlean.toml") && !path.starts_with("examples/"))
        .expect("a source package of helpdesk");
    for path in ["lexlean-workspace.toml", package.as_str()] {
        appearing(&workspace, &in_workspace, path);
    }

    // The label does not depend on the host: the executable built for
    // wasm32-wasip1 gives the same question the same label.
    if !wasi_backed("CL-35") {
        return;
    }
    let module = build();
    let (_scratch, host) = serve_host("lexlean-wasi-labels-");
    let on_wasi = copy(&example);
    let request = serve_request(&labels(&on_wasi.root), &[RESULT], &entrypoints, "base");
    let (exit, stdout, stderr) = serve_wasi(&module, &host, &on_wasi.root, &request);
    assert_eq!(exit, 0, "CL-35: serve on WASI exits 0: {stderr}");
    let answer = serve_answer("CL-35", stdout.trim_end_matches('\n'));
    assert_eq!(
        answer["request"].as_str(),
        Some(label.as_str()),
        "CL-35: the question has the same label on WASI"
    );
    assert_eq!(answer, base, "CL-35: and the same answer");
    eprintln!("CL-35: the label of a question is that of what was read, natively and on WASI");
}

/// The steps of the planted run of CL-36 that send a line that is no
/// request instead of a request: the first, so the first call of a kept
/// instance is a refusal, and one after a refused project.
const NO_REQUEST: [usize; 2] = [0, 3];

/// The planted run of CL-36: each step's edits as `(path, text)`, made
/// before its request.
fn planted() -> Vec<Vec<(&'static str, String)>> {
    let main = std::fs::read_to_string(
        support::repo_root()
            .join("examples/nat-add-zero/src/Main.lex.tex")
            .as_std_path(),
    )
    .expect("the module");
    vec![
        Vec::new(),
        Vec::new(),
        vec![("src/Main.lex.tex", BROKEN.to_owned())],
        Vec::new(),
        vec![(
            "notes/todo.md",
            "a file the compiler does not read\n".to_owned(),
        )],
        vec![("src/Main.lex.tex", main.clone())],
        vec![("src/Second.lex.tex", main.replace("{Main}", "{Second}"))],
        vec![("src/Main.lex.tex", format!("{main}\n"))],
        vec![
            ("src/Main.lex.tex", main.clone()),
            ("notes/todo.md", "changed\n".to_owned()),
        ],
        Vec::new(),
    ]
}

/// Make one step's edits beneath `root`.
fn edit(root: &Utf8Path, edits: &[(&'static str, String)]) {
    for (path, text) in edits {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().expect("a parent").as_std_path())
            .expect("a directory");
        std::fs::write(path.as_std_path(), text).expect("an edit");
    }
}

/// CL-36.
#[allow(clippy::too_many_lines)]
pub(crate) fn serve_history() {
    let example = support::repo_root().join("examples/nat-add-zero");
    let run = planted();
    let media_types = [RESULT, SNAPSHOT];
    let params = serde_json::json!({"selection": "all"});

    // The requests of the run: at each step, what the host's files hold.
    let scratch = copy(&example);
    let requests: Vec<String> = run
        .iter()
        .enumerate()
        .map(|(at, edits)| {
            edit(&scratch.root, edits);
            if NO_REQUEST.contains(&at) {
                "{\"spec\":\"lexlean/serve-request/0\"}\n".to_owned()
            } else {
                serve_request(
                    &labels(&scratch.root),
                    &media_types,
                    &params,
                    &at.to_string(),
                )
            }
        })
        .collect();

    // A process of its own for each step is the measure: it has no history.
    let fresh_project = copy(&example);
    let fresh: Vec<String> = run
        .iter()
        .zip(&requests)
        .map(|(edits, request)| {
            edit(&fresh_project.root, edits);
            serve_one(&fresh_project.root, request)
        })
        .collect();
    let mut refused = 0_usize;
    let mut questions = std::collections::BTreeSet::new();
    for (at, line) in fresh.iter().enumerate() {
        let answer = serve_answer("CL-36", line);
        assert_eq!(
            answer["mismatches"],
            serde_json::json!([]),
            "CL-36: step {at}: the request names what the files hold"
        );
        refused += usize::from(answer.get("refused").is_some());
        if NO_REQUEST.contains(&at) {
            assert!(
                answer.get("request").is_none() && answer.get("refused").is_some(),
                "CL-36: step {at}: a line that is no request is a refusal"
            );
            continue;
        }
        assert_eq!(
            answer["id"],
            at.to_string(),
            "CL-36: step {at}: the id is echoed"
        );
        questions.insert(answer["request"].as_str().expect("a label").to_owned());
    }
    assert!(
        refused >= 1 && refused < run.len(),
        "CL-36: the run has refused steps and steps that check: {refused}"
    );
    assert!(
        questions.len() >= 3 && questions.len() < run.len(),
        "CL-36: the run asks different questions and asks some again: {}",
        questions.len()
    );

    // One process kept across the whole run gives the same bytes at each step.
    let kept_project = copy(&example);
    let steps: Vec<(usize, Box<dyn FnOnce()>)> = run
        .iter()
        .enumerate()
        .map(|(at, edits)| {
            let root = kept_project.root.clone();
            let edits = edits.clone();
            let step: Box<dyn FnOnce()> = Box::new(move || edit(&root, &edits));
            (at, step)
        })
        .collect();
    let (exit, kept) = serve_native(&kept_project.root, requests.clone(), steps);
    assert_eq!(exit, 0, "CL-36: the kept process ends with 0");
    assert_eq!(
        kept, fresh,
        "CL-36: a kept process answers as fresh ones do"
    );
    // Steps that ask one question have one answer but for the id.
    let by_question = |lines: &[String]| -> std::collections::BTreeMap<String, serde_json::Value> {
        lines
            .iter()
            .filter(|line| line.contains("\"request\":"))
            .map(|line| {
                let mut answer: serde_json::Value = serde_json::from_str(line).expect("JSON");
                answer.as_object_mut().expect("an answer").remove("id");
                (
                    answer["request"].as_str().expect("a label").to_owned(),
                    answer,
                )
            })
            .collect()
    };
    for line in kept.iter().filter(|line| line.contains("\"request\":")) {
        let mut answer: serde_json::Value = serde_json::from_str(line).expect("JSON");
        answer.as_object_mut().expect("an answer").remove("id");
        assert_eq!(
            by_question(&kept)[answer["request"].as_str().expect("a label")],
            answer,
            "CL-36: one question has one answer"
        );
    }

    // On WASI a host that cannot wait on stdin keeps the instance and enters
    // it once for each request: `_start` first, then the export
    // `__main_void`, each call reading what is waiting and returning.
    if !wasi_backed("CL-36") {
        return;
    }
    let module = build();
    let (scratch, host) = serve_host("lexlean-wasi-history-");
    let kept_host = Utf8PathBuf::from_path_buf(scratch.path().join("kept.mjs")).expect("utf8 path");
    std::fs::write(kept_host.as_std_path(), KEPT_HOST).expect("write the kept host");
    let steps_path =
        Utf8PathBuf::from_path_buf(scratch.path().join("steps.json")).expect("utf8 path");
    let steps: Vec<serde_json::Value> = run
        .iter()
        .zip(&requests)
        .map(|(edits, request)| serde_json::json!({"edits": edits, "request": request}))
        .collect();
    std::fs::write(
        steps_path.as_std_path(),
        serde_json::Value::from(steps).to_string(),
    )
    .expect("write the steps");
    let kept_project = copy(&example);
    let output = Command::new("node")
        .args(["--no-warnings", "--no-turbo-fast-api-calls"])
        .arg(kept_host.as_str())
        .arg(module.as_str())
        .arg(kept_project.root.as_str())
        .arg(scratch.path())
        .arg(steps_path.as_str())
        .output()
        .expect("node runs");
    assert!(
        output.status.success(),
        "CL-36: the kept instance runs: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("the report");
    let exports: Vec<&str> = report["exports"]
        .as_array()
        .expect("the exports")
        .iter()
        .map(|name| name.as_str().expect("a name"))
        .collect();
    for name in ["__main_void", "_start", "memory"] {
        assert!(
            exports.contains(&name),
            "CL-36: the module exports {name}: {exports:?}"
        );
    }
    let calls = report["calls"].as_array().expect("the calls");
    assert_eq!(calls.len(), run.len(), "CL-36: one call for each request");
    for (at, (call, expected)) in calls.iter().zip(&fresh).enumerate() {
        assert_eq!(
            call["returned"], 0,
            "CL-36: call {at} returns 0, and does not exit or trap"
        );
        assert_eq!(
            call["exits"], 0,
            "CL-36: no call up to call {at} called proc_exit"
        );
        assert_eq!(
            call["lines"],
            serde_json::json!([expected]),
            "CL-36: call {at} of the kept instance writes the one answer a fresh process gives"
        );
    }
    eprintln!(
        "CL-36: the kept instance holds {} pages after its second call and {} after its last",
        calls[1]["pages"],
        calls[run.len() - 1]["pages"]
    );
    // A fresh instance for each step, reading its request from a pipe.
    let fresh_project = copy(&example);
    for (at, ((edits, request), expected)) in run.iter().zip(&requests).zip(&fresh).enumerate() {
        edit(&fresh_project.root, edits);
        let (exit, stdout, stderr) = serve_wasi(&module, &host, &fresh_project.root, request);
        assert_eq!(
            exit, 0,
            "CL-36: step {at}: a fresh instance exits 0: {stderr}"
        );
        assert_eq!(
            stdout.trim_end_matches('\n'),
            expected,
            "CL-36: step {at}: a fresh WASI instance answers as the native process does"
        );
    }
    eprintln!(
        "CL-36: {} steps are answered alike by fresh processes, one kept process, fresh WASI instances, and one kept WASI instance entered once for each",
        run.len()
    );
}

/// The media type of `serve`'s projection facet.
const PROJECTION: &str = "application/vnd.lexlean.production-projection+json";

/// A production request for two roots of the production example, one for
/// both Rust targets and one for `rust-std` alone, with no evidence.
fn projection_request(roots: &[(&str, &str, &[&str])]) -> String {
    use lexlean::api::production::{
        targets, Expectation, PackageName, ProductionRequest, RootRequest, TargetRef,
    };
    let descriptors = targets().expect("the registered targets");
    let request = ProductionRequest {
        spec: "lexlean/production-request/2".to_owned(),
        roots: roots
            .iter()
            .map(|(root, package, ids)| RootRequest {
                root: (*root).to_owned(),
                package: PackageName {
                    name: (*package).to_owned(),
                    version: "0.1.0".to_owned(),
                },
                targets: ids
                    .iter()
                    .map(|id| {
                        let descriptor = descriptors
                            .iter()
                            .find(|descriptor| descriptor.id == *id)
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
    };
    String::from_utf8(request.to_json()).expect("a request is UTF-8")
}

/// CL-37.
#[allow(clippy::too_many_lines)]
pub(crate) fn serve_projection() {
    let example = support::repo_root().join("examples/production");
    let project = copy(&example);
    let two = projection_request(&[
        (
            "Production.Main.quadruple",
            "quadruple",
            &["rust-core", "rust-std"],
        ),
        ("Production.Main.sumAll", "sum_all", &["rust-std"]),
    ]);
    let inline = |request: &str| {
        serde_json::json!({
            "request": serde_json::from_str::<serde_json::Value>(request).expect("a request")
        })
    };
    // The separate command reads its request from a file outside the
    // project, so the project holds only what `serve` is asked about.
    let outside = tempfile::tempdir().expect("tempdir");
    let projected_by = |request: &str| {
        let file = outside.path().join("request.json");
        std::fs::write(&file, request).expect("write the request");
        native(
            &project.root,
            &[
                "production",
                "project",
                "--request",
                file.to_str().expect("a UTF-8 path"),
            ],
        )
    };
    let before = support::file_set(&project.root);
    let files = labels(&project.root);
    let params = inline(&two);
    let projected = projected_by(&two);
    assert_eq!(projected.0, 0, "CL-37: the example projects: {projected:?}");

    // The facet's body is what `production project` prints for the same
    // request, byte for byte; the request is a parameter, so it is part of
    // the question and no file of the project.
    let answer = serve_answer(
        "CL-37",
        &serve_one(
            &project.root,
            &serve_request(&files, &[PROJECTION], &params, "p"),
        ),
    );
    let facets = answer["facets"].as_array().expect("the facets");
    assert_eq!(facets.len(), 1, "CL-37: one facet");
    assert_eq!(facets[0]["media_type"], PROJECTION, "CL-37");
    assert_eq!(
        facets[0]["spec"], "lexlean/production-projection/1",
        "CL-37: the facet states the projection's spec"
    );
    assert!(
        facets[0]["body"].as_str() == Some(projected.1.as_str()),
        "CL-37: the body is the stdout of production project"
    );
    let document: serde_json::Value =
        serde_json::from_str(&projected.1).expect("the projection document");
    let paths: Vec<&str> = document["files"]
        .as_array()
        .expect("files")
        .iter()
        .map(|file| file["path"].as_str().expect("a path"))
        .collect();
    let mut sorted = paths.clone();
    sorted.sort_unstable();
    assert_eq!(
        paths, sorted,
        "CL-37: the projected files are in path order"
    );
    assert_eq!(answer["mismatches"], serde_json::json!([]), "CL-37");
    assert!(answer.get("refused").is_none(), "CL-37: nothing is refused");
    assert!(
        answer.get("timing").is_none(),
        "CL-37: no times unless they are asked for"
    );
    let label = answer["request"].as_str().expect("a label").to_owned();

    // With the diagnostics in the same request: both facets, in order, from
    // one check of the project.
    let both = serve_answer(
        "CL-37",
        &serve_one(
            &project.root,
            &serve_request(&files, &[RESULT, PROJECTION], &params, "q"),
        ),
    );
    let facets = both["facets"].as_array().expect("the facets");
    assert_eq!(facets.len(), 2, "CL-37: two facets");
    assert_eq!(
        facets[0]["media_type"], RESULT,
        "CL-37: in the request's order"
    );
    assert!(
        facets[1]["body"].as_str() == Some(projected.1.as_str()),
        "CL-37: the projection beside the diagnostics is the same document"
    );
    assert_eq!(
        both["elaborations"], 1,
        "CL-37: the diagnostics and the projection share one check"
    );

    // Times are given when asked for, one row for each facet, and are no
    // part of the question.
    let mut timed: serde_json::Value =
        serde_json::from_str(&serve_request(&files, &[RESULT, PROJECTION], &params, "q"))
            .expect("a request");
    timed["timing"] = serde_json::json!(true);
    let timed = serve_answer("CL-37", &serve_one(&project.root, &format!("{timed}\n")));
    let rows = timed["timing"].as_array().expect("the times");
    assert_eq!(rows.len(), 2, "CL-37: one time for each facet");
    // The same question was asked before, so its check may be kept (CL-38):
    // at most the first facet checks, and the second never does.
    assert!(
        rows[0]["checks"].as_u64() <= Some(1),
        "CL-37: the first facet checks at most once"
    );
    assert_eq!(rows[1]["checks"], 0, "CL-37: the second reuses that check");
    assert!(rows.iter().all(|row| row["ms"].as_u64().is_some()), "CL-37");
    assert_eq!(
        timed["request"], both["request"],
        "CL-37: asking for times does not change the question"
    );

    // Another request is another question, answered with what that request
    // projects.
    let one = projection_request(&[("Production.Main.sumAll", "sum_all", &["rust-std"])]);
    let other = serve_answer(
        "CL-37",
        &serve_one(
            &project.root,
            &serve_request(&files, &[PROJECTION], &inline(&one), "r"),
        ),
    );
    assert_ne!(
        other["request"].as_str(),
        Some(label.as_str()),
        "CL-37: another request changes the question's label"
    );
    assert!(
        other["facets"][0]["body"].as_str() == Some(projected_by(&one).1.as_str()),
        "CL-37: and the answer is what that request projects"
    );

    // A module that appears where the compiler looks is another question:
    // an answer held for the project without it no longer holds.
    project.write(
        "src/Appeared.lex.tex",
        &std::fs::read_to_string(example.join("src/Kernel.lex.tex").as_std_path())
            .expect("a module")
            .replace("Kernel", "Appeared"),
    );
    let appeared = serve_answer(
        "CL-37",
        &serve_one(
            &project.root,
            &serve_request(&labels(&project.root), &[PROJECTION], &params, "a"),
        ),
    );
    assert_ne!(
        appeared["request"].as_str(),
        Some(label.as_str()),
        "CL-37: a module that appears changes the question"
    );
    std::fs::remove_file(project.root.join("src/Appeared.lex.tex").as_std_path()).expect("remove");
    let again = serve_answer(
        "CL-37",
        &serve_one(
            &project.root,
            &serve_request(&files, &[PROJECTION], &params, "p"),
        ),
    );
    assert_eq!(
        again, answer,
        "CL-37: and its removal gives the first answer"
    );

    // A request the project cannot meet is a refused facet, stated as the
    // projection's own command result, and the call still answers.
    let unknown = projection_request(&[("Production.Main.absent", "absent", &["rust-std"])]);
    let refused = serve_answer(
        "CL-37",
        &serve_one(
            &project.root,
            &serve_request(&files, &[PROJECTION], &inline(&unknown), "u"),
        ),
    );
    assert_eq!(
        refused["facets"][0]["refused"], true,
        "CL-37: the projection of an unknown root is refused"
    );
    let result: serde_json::Value =
        serde_json::from_str(refused["refused"]["body"].as_str().expect("a body"))
            .expect("a command result");
    assert_eq!(
        result["command"], "production",
        "CL-37: the refusal is the projection's command result"
    );
    assert_eq!(
        result["diagnostics"][0]["code"], "LLC0202",
        "CL-37: an unknown root is LLC0202"
    );

    // `params.request` and the projection facet go together, and the
    // request is an object.
    for (media_types, params) in [
        (&[PROJECTION][..], serde_json::json!({})),
        (&[RESULT][..], params.clone()),
        (
            &[PROJECTION][..],
            serde_json::json!({"request": "request.json"}),
        ),
    ] {
        let answer = serve_answer(
            "CL-37",
            &serve_one(
                &project.root,
                &serve_request(&files, media_types, &params, "x"),
            ),
        );
        let result: serde_json::Value =
            serde_json::from_str(answer["refused"]["body"].as_str().expect("a body"))
                .expect("a command result");
        assert_eq!(
            result["diagnostics"][0]["code"], "LLC0001",
            "CL-37: {media_types:?} with {params} is not a request"
        );
    }
    assert_eq!(
        support::file_set(&project.root),
        before,
        "CL-37: serve writes nothing"
    );

    // The same question has the same answer on WASI.
    if !wasi_backed("CL-37") {
        return;
    }
    let module = build();
    let (_scratch, host) = serve_host("lexlean-wasi-projection-");
    let on_wasi = copy(&example);
    let request = serve_request(&labels(&on_wasi.root), &[PROJECTION], &params, "p");
    let (exit, stdout, stderr) = serve_wasi(&module, &host, &on_wasi.root, &request);
    assert_eq!(exit, 0, "CL-37: serve on WASI exits 0: {stderr}");
    assert_eq!(
        serve_answer("CL-37", stdout.trim_end_matches('\n')),
        answer,
        "CL-37: the WASI instance gives the same answer"
    );
    eprintln!("CL-37: the projection facet is production project's document, natively and on WASI");
}

/// The states of the production example a kept `serve` is asked about in
/// CL-38, each as the files that differ from the example: the example, the
/// example again, `Main` broken, a module that appears beneath the source
/// root, and a configuration with a comment added.
fn kept_check_state(example: &Utf8Path, state: usize) -> Vec<(String, String)> {
    let read = |path: &str| {
        std::fs::read_to_string(example.join(path).as_std_path()).expect("an example file")
    };
    match state {
        0 | 1 => Vec::new(),
        2 => vec![("src/Main.lex.tex".to_owned(), BROKEN.to_owned())],
        3 => vec![(
            "src/Appeared.lex.tex".to_owned(),
            read("src/Kernel.lex.tex").replace("Kernel", "Appeared"),
        )],
        _ => vec![(
            "lexlean.toml".to_owned(),
            format!("{}# kept\n", read("lexlean.toml")),
        )],
    }
}

/// CL-38.
#[allow(clippy::too_many_lines)]
pub(crate) fn serve_kept_check() {
    let example = support::repo_root().join("examples/production");
    let states = 5;
    let timed = |files: &std::collections::BTreeMap<String, String>| {
        let mut line: serde_json::Value = serde_json::from_str(&serve_request(
            files,
            &[RESULT],
            &serde_json::json!({}),
            "k",
        ))
        .expect("a request");
        line["timing"] = serde_json::json!(true);
        format!("{line}\n")
    };
    let without_timing = |line: &str| {
        let mut answer = serve_answer("CL-38", line);
        let object = answer.as_object_mut().expect("an answer");
        let timing = object.remove("timing");
        (answer, timing)
    };

    // Each state asked of a process of its own: the answer every kept
    // process must give.
    let mut lines = Vec::new();
    let mut fresh = Vec::new();
    for state in 0..states {
        let project = copy(&example);
        for (path, text) in kept_check_state(&example, state) {
            std::fs::write(project.root.join(&path).as_std_path(), text).expect("write");
        }
        let line = timed(&labels(&project.root));
        fresh.push(without_timing(&serve_one(&project.root, &line)).0);
        lines.push(line);
    }

    // One process kept across the states, the files changed between
    // requests as the states differ.
    let kept_project = copy(&example);
    let root = kept_project.root.clone();
    let restore = |root: &Utf8Path, path: &str| {
        let original = example.join(path);
        if original.as_std_path().exists() {
            std::fs::copy(original.as_std_path(), root.join(path).as_std_path()).expect("restore");
        } else {
            std::fs::remove_file(root.join(path).as_std_path()).expect("remove");
        }
    };
    let steps: Vec<(usize, Box<dyn FnOnce() + '_>)> = (1..states)
        .map(|state| {
            let root = root.clone();
            let before = kept_check_state(&example, state - 1);
            let now = kept_check_state(&example, state);
            let step: Box<dyn FnOnce() + '_> = Box::new(move || {
                for (path, _) in &before {
                    restore(&root, path);
                }
                for (path, text) in &now {
                    std::fs::write(root.join(path).as_std_path(), text).expect("write");
                }
            });
            (state, step)
        })
        .collect();
    let (exit, kept) = serve_native(&kept_project.root, lines, steps);
    assert_eq!(exit, 0, "CL-38: the kept process ends with 0");
    assert_eq!(kept.len(), states, "CL-38: one answer for each request");
    let checks = |timing: &Option<serde_json::Value>| {
        timing.as_ref().expect("times were asked for")[0]["checks"]
            .as_u64()
            .expect("a count")
    };
    for (state, line) in kept.iter().enumerate() {
        let (answer, timing) = without_timing(line);
        assert_eq!(
            answer, fresh[state],
            "CL-38: state {state}: a kept process answers as a process of its own does"
        );
        if state < 4 {
            assert_eq!(
                answer["elaborations"], 1,
                "CL-38: state {state}: the answer counts the check it is computed from"
            );
        }
        let made = checks(&timing);
        match state {
            1 => assert_eq!(made, 0, "CL-38: the repeated request makes no check"),
            0 | 2 | 3 => assert_eq!(made, 1, "CL-38: state {state} is checked"),
            _ => assert!(made <= 1, "CL-38: state {state}: at most one check"),
        }
    }
    eprintln!("CL-38: a kept check is used again only while what it read holds");
}

/// The examples CL-31 and CL-32 run on: languages 1.0, 1.1, and 1.2, one
/// module and many, with and without semantic modules.
const STDOUT_EXAMPLES: [&str; 5] = [
    "nat-add-zero",
    "peano-arithmetic",
    "semantic-1.1",
    "language-1.2",
    "models",
];

/// Every file beneath `root` with its bytes.
fn file_bytes(root: &Utf8Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    support::file_set(root)
        .into_iter()
        .map(|relative| {
            let bytes = std::fs::read(root.join(&relative).as_std_path()).expect("a project file");
            (relative, bytes)
        })
        .collect()
}

/// A WASI host script in a scratch directory.
fn wasi_host(prefix: &str) -> (tempfile::TempDir, Utf8PathBuf) {
    let scratch = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir()
        .expect("tempdir");
    let host = Utf8PathBuf::from_path_buf(scratch.path().join("host.mjs")).expect("utf8 path");
    std::fs::write(host.as_std_path(), HOST).expect("write the host");
    (scratch, host)
}

/// A copy of nat-add-zero whose module is not canonical: CRLF line ends and
/// a surplus final line end, which `fmt` rewrites and `check` refuses.
fn uncanonical() -> P {
    let project = copy(&support::repo_root().join("examples/nat-add-zero"));
    let main = project.root.join("src/Main.lex.tex");
    let text = std::fs::read_to_string(main.as_std_path()).expect("the module");
    std::fs::write(
        main.as_std_path(),
        format!("{}\r\n", text.replace('\n', "\r\n")),
    )
    .expect("write the module");
    project
}

/// CL-31.
#[allow(clippy::too_many_lines)]
pub(crate) fn fmt_stdout() {
    use lexlean::artifact::content_id::Kappa;
    let root = support::repo_root();
    let mut subjects: Vec<(String, P)> = STDOUT_EXAMPLES
        .iter()
        .map(|name| ((*name).to_owned(), copy(&root.join("examples").join(name))))
        .collect();
    subjects.push(("nat-add-zero with CRLF".to_owned(), uncanonical()));
    let mut native_bytes: Vec<(String, String)> = Vec::new();
    let mut rewritten = 0_usize;
    for (name, project) in &subjects {
        let before = file_bytes(&project.root);
        // Human mode: one canonical document and nothing else, and no file
        // of the project is touched.
        let (exit, stdout, stderr) = native(&project.root, &["fmt", "--stdout"]);
        assert_eq!(exit, 0, "CL-31: {name}: fmt --stdout exits 0: {stderr}");
        assert!(
            stderr.is_empty(),
            "CL-31: {name}: nothing on stderr: {stderr}"
        );
        assert_eq!(
            file_bytes(&project.root),
            before,
            "CL-31: {name}: fmt --stdout writes nothing"
        );
        let json = lexlean::artifact::canonical_json::Json::parse(stdout.as_bytes())
            .expect("the document is JSON");
        assert_eq!(
            String::from_utf8(json.to_file_bytes()).expect("utf8"),
            stdout,
            "CL-31: {name}: the document is canonical JSON"
        );
        let document: serde_json::Value = serde_json::from_str(&stdout).expect("the document");
        assert_eq!(
            document["spec"], "lexlean/formatted-source/1",
            "CL-31: {name}: the spec"
        );
        // JSON mode: one command result named fmt with the same modules.
        let (exit, result, _) = native(
            &project.root,
            &["--diagnostic-format", "json", "fmt", "--stdout"],
        );
        assert_eq!(exit, 0, "CL-31: {name}: json fmt --stdout exits 0");
        let result: serde_json::Value = serde_json::from_str(&result).expect("command result");
        assert_eq!(
            result["command"], "fmt",
            "CL-31: {name}: the command result"
        );
        let rows = document["modules"].as_array().expect("the modules");
        assert!(!rows.is_empty(), "CL-31: {name}: the document has modules");
        let names: Vec<&serde_json::Value> = rows.iter().map(|row| &row["module"]).collect();
        assert_eq!(
            serde_json::Value::from(names.into_iter().cloned().collect::<Vec<_>>()),
            result["modules"],
            "CL-31: {name}: the modules of the command result, in module order"
        );
        // `fmt` on the same project then writes exactly the printed text.
        let formatted = native(&project.root, &["fmt"]);
        assert_eq!(formatted.0, 0, "CL-31: {name}: fmt exits 0: {formatted:?}");
        for row in rows {
            let path = row["path"].as_str().expect("a path");
            let text = row["text"].as_str().expect("a text");
            let written = std::fs::read(project.root.join(path).as_std_path()).expect("the file");
            assert!(
                written == text.as_bytes(),
                "CL-31: {name}: {path}: the printed text is the bytes fmt writes"
            );
            assert_eq!(
                row["kappa"],
                Kappa::of(text.as_bytes()).label(),
                "CL-31: {name}: {path}: kappa is the κ-label of the text"
            );
            let already = before[path] == text.as_bytes();
            assert_eq!(
                row["canonical"], already,
                "CL-31: {name}: {path}: canonical says whether the file held the text"
            );
            rewritten += usize::from(!already);
        }
        native_bytes.push((name.clone(), stdout));
    }
    assert_eq!(
        rewritten, 1,
        "CL-31: the examples are canonical and the CRLF module is not"
    );

    // A project `fmt` refuses prints no document: the exit code and
    // diagnostics of `fmt` on a twin of it.
    let broken = |project: &P| {
        std::fs::write(
            project.root.join("src/Main.lex.tex").as_std_path(),
            "\\begin{lexlean}{Main}\n",
        )
        .expect("write a broken module");
    };
    let example = root.join("examples/nat-add-zero");
    let (left, right) = (copy(&example), copy(&example));
    broken(&left);
    broken(&right);
    let refused = native(
        &left.root,
        &["--diagnostic-format", "json", "fmt", "--stdout"],
    );
    let by_fmt = native(&right.root, &["--diagnostic-format", "json", "fmt"]);
    assert_ne!(by_fmt.0, 0, "CL-31: fmt refuses the broken module");
    assert_eq!(
        normalized(refused, left.root.as_str()),
        normalized(by_fmt, right.root.as_str()),
        "CL-31: fmt --stdout refuses as fmt does"
    );
    let (exit, stdout, stderr) = native(&left.root, &["fmt", "--stdout"]);
    assert_ne!(exit, 0, "CL-31: the refusal in human mode");
    assert!(
        stdout.is_empty() && !stderr.is_empty(),
        "CL-31: a refused project prints no document"
    );
    let (exit, _, stderr) = native(&example, &["fmt", "--stdout", "--check"]);
    assert_eq!(exit, 2, "CL-31: --stdout with --check is a usage error");
    assert!(stderr.contains("LLC0001"), "CL-31: LLC0001: {stderr}");

    // On WASI, where `fmt` is refused, `fmt --stdout` prints the same bytes
    // and writes nothing.
    if !wasi_backed("CL-31") {
        return;
    }
    let module = build();
    let (_scratch, host) = wasi_host("lexlean-wasi-fmt-");
    for (name, bytes) in &native_bytes {
        let project = if STDOUT_EXAMPLES.contains(&name.as_str()) {
            copy(&root.join("examples").join(name))
        } else {
            uncanonical()
        };
        let before = &file_bytes(&project.root);
        let (exit, stdout, stderr) = wasi(&module, &host, &project.root, &["fmt", "--stdout"]);
        assert_eq!(
            exit, 0,
            "CL-31: {name}: fmt --stdout on WASI exits 0: {stderr}"
        );
        assert!(
            stdout == *bytes,
            "CL-31: {name}: the WASI document is the native document, byte for byte"
        );
        assert_eq!(
            file_bytes(&project.root),
            *before,
            "CL-31: {name}: fmt --stdout on WASI writes nothing"
        );
    }
    eprintln!(
        "CL-31: {} projects print the text fmt writes, natively and on WASI",
        native_bytes.len()
    );
}

/// CL-32.
#[allow(clippy::too_many_lines)]
pub(crate) fn build_stdout() {
    use lexlean::artifact::content_id::Kappa;
    let root = support::repo_root();
    let mut native_bytes: Vec<(String, String, String)> = Vec::new();
    let mut kinds_seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for name in STDOUT_EXAMPLES {
        let source = root.join("examples").join(name);
        let project = copy(&source);
        let before = file_bytes(&project.root);
        // Human mode: one canonical document and nothing else, no lock and
        // no build root.
        let (exit, stdout, stderr) = native(&project.root, &["build", "--stdout"]);
        assert_eq!(exit, 0, "CL-32: {name}: build --stdout exits 0: {stderr}");
        assert!(
            stderr.is_empty(),
            "CL-32: {name}: nothing on stderr: {stderr}"
        );
        assert_eq!(
            file_bytes(&project.root),
            before,
            "CL-32: {name}: build --stdout writes nothing"
        );
        let json = lexlean::artifact::canonical_json::Json::parse(stdout.as_bytes())
            .expect("the document is JSON");
        assert_eq!(
            String::from_utf8(json.to_file_bytes()).expect("utf8"),
            stdout,
            "CL-32: {name}: the document is canonical JSON"
        );
        let document: serde_json::Value = serde_json::from_str(&stdout).expect("the document");
        assert_eq!(
            document["spec"], "lexlean/build-files/1",
            "CL-32: {name}: the spec"
        );
        // JSON mode: check's IDs and the build ID, and no artifact.
        let (exit, result, _) = native(
            &project.root,
            &["--diagnostic-format", "json", "build", "--stdout"],
        );
        assert_eq!(exit, 0, "CL-32: {name}: json build --stdout exits 0");
        let result: serde_json::Value = serde_json::from_str(&result).expect("command result");
        assert_eq!(
            result["command"], "build",
            "CL-32: {name}: the command result"
        );
        assert_eq!(
            result["artifacts"],
            serde_json::json!([]),
            "CL-32: {name}: no artifact is named"
        );
        // Only the kinds asked for, in the order of the whole document.
        let (exit, selected, stderr) = native(
            &project.root,
            &[
                "build",
                "--stdout",
                "--kind",
                "map",
                "--kind",
                "declarations",
            ],
        );
        assert_eq!(exit, 0, "CL-32: {name}: --kind exits 0: {stderr}");
        let selected: serde_json::Value = serde_json::from_str(&selected).expect("the document");
        let rows = document["files"].as_array().expect("the files");
        let wanted: Vec<serde_json::Value> = rows
            .iter()
            .filter(|row| row["kind"] == "map" || row["kind"] == "declarations")
            .cloned()
            .collect();
        assert!(
            !wanted.is_empty(),
            "CL-32: {name}: the build has source maps"
        );
        assert_eq!(
            selected["files"],
            serde_json::Value::from(wanted),
            "CL-32: {name}: --kind selects exactly those rows"
        );
        assert_eq!(
            selected["build_id"], document["build_id"],
            "CL-32: {name}: the build ID does not depend on the kinds printed"
        );
        assert_eq!(
            file_bytes(&project.root),
            before,
            "CL-32: {name}: nothing is written by any of them"
        );

        // `build` on the same project then publishes exactly those files
        // under that build ID: the manifest's output rows, byte for byte.
        let (exit, built, _) = native(&project.root, &["--diagnostic-format", "json", "build"]);
        assert_eq!(exit, 0, "CL-32: {name}: build exits 0: {built}");
        let built: serde_json::Value = serde_json::from_str(&built).expect("command result");
        for id in ["source_id", "semantic_id", "build_id"] {
            assert_eq!(
                document[id], built[id],
                "CL-32: {name}: {id} of the document"
            );
            assert_eq!(
                result[id], built[id],
                "CL-32: {name}: {id} of the command result"
            );
        }
        let directory = project
            .root
            .join(built["artifacts"][0].as_str().expect("the build directory"));
        let manifest: serde_json::Value = serde_json::from_slice(
            &std::fs::read(directory.join("manifest.json").as_std_path()).expect("the manifest"),
        )
        .expect("the manifest is JSON");
        let outputs = manifest["outputs"].as_array().expect("the output rows");
        assert_eq!(
            rows.len(),
            outputs.len(),
            "CL-32: {name}: one file for each output row of the manifest"
        );
        for (row, output) in rows.iter().zip(outputs) {
            let path = row["path"].as_str().expect("a path");
            let text = row["text"].as_str().expect("a text");
            for member in ["kind", "path", "byte_length", "kappa"] {
                assert_eq!(
                    row[member], output[member],
                    "CL-32: {name}: {path}: {member} is the manifest row's"
                );
            }
            let published = std::fs::read(directory.join(path).as_std_path()).expect("the file");
            assert!(
                published == text.as_bytes(),
                "CL-32: {name}: {path}: the printed text is the file build publishes"
            );
            assert_eq!(
                row["kappa"],
                Kappa::of(text.as_bytes()).label(),
                "CL-32: {name}: {path}: kappa is the κ-label of the text"
            );
            kinds_seen.insert(row["kind"].as_str().expect("a kind").to_owned());
        }
        native_bytes.push((name.to_owned(), source.to_string(), stdout));
    }
    for kind in [
        "declarations",
        "map",
        "lean",
        "tex",
        "coverage",
        "lexicon-closure",
    ] {
        assert!(
            kinds_seen.contains(kind),
            "CL-32: the examples print a file of kind {kind}: {kinds_seen:?}"
        );
    }

    // A kind the manifest does not have, and --kind without --stdout, are
    // usage errors; a project `check` refuses prints no document.
    let example = copy(&root.join("examples/nat-add-zero"));
    let before = file_bytes(&example.root);
    for arguments in [
        &["build", "--stdout", "--kind", "source-map"][..],
        &["build", "--kind", "map"][..],
    ] {
        let (exit, stdout, stderr) = native(&example.root, arguments);
        assert_eq!(exit, 2, "CL-32: {arguments:?} is a usage error: {stderr}");
        assert!(
            stdout.is_empty() && stderr.contains("LLC0001"),
            "CL-32: {arguments:?} is LLC0001: {stdout}{stderr}"
        );
    }
    assert_eq!(
        file_bytes(&example.root),
        before,
        "CL-32: a usage error writes nothing"
    );
    std::fs::write(
        example.root.join("src/Main.lex.tex").as_std_path(),
        "\\begin{lexlean}{Main}\n",
    )
    .expect("write a broken module");
    let checked = native(&example.root, &["--diagnostic-format", "json", "check"]);
    let refused = native(
        &example.root,
        &["--diagnostic-format", "json", "build", "--stdout"],
    );
    assert_ne!(checked.0, 0, "CL-32: check refuses the broken module");
    assert_eq!(
        refused.0, checked.0,
        "CL-32: build --stdout exits as check does"
    );
    let checked: serde_json::Value = serde_json::from_str(&checked.1).expect("command result");
    let refused: serde_json::Value = serde_json::from_str(&refused.1).expect("command result");
    assert_eq!(
        refused["diagnostics"], checked["diagnostics"],
        "CL-32: the same diagnostics as check"
    );
    let (_, stdout, _) = native(&example.root, &["build", "--stdout"]);
    assert!(
        stdout.is_empty(),
        "CL-32: a refused project prints no document"
    );

    // On WASI, where `build` is refused, `build --stdout` prints the same
    // bytes and writes nothing.
    if !wasi_backed("CL-32") {
        return;
    }
    let module = build();
    let (_scratch, host) = wasi_host("lexlean-wasi-build-");
    for (name, source, bytes) in &native_bytes {
        let project = copy(Utf8Path::new(source));
        let before = file_bytes(&project.root);
        let (exit, stdout, stderr) = wasi(&module, &host, &project.root, &["build", "--stdout"]);
        assert_eq!(
            exit, 0,
            "CL-32: {name}: build --stdout on WASI exits 0: {stderr}"
        );
        assert!(
            stdout == *bytes,
            "CL-32: {name}: the WASI document is the native document, byte for byte"
        );
        assert_eq!(
            file_bytes(&project.root),
            before,
            "CL-32: {name}: build --stdout on WASI writes nothing"
        );
    }
    let project = copy(&root.join("examples/nat-add-zero"));
    let (exit, stdout, _) = wasi(
        &module,
        &host,
        &project.root,
        &["--diagnostic-format", "json", "build"],
    );
    assert_eq!(exit, 3, "CL-32: build on WASI is still refused: {stdout}");
    assert!(stdout.contains("LLV7010"), "CL-32: with LLV7010: {stdout}");
    eprintln!(
        "CL-32: {} projects print the files build publishes, natively and on WASI",
        native_bytes.len()
    );
}

/// CL-33.
#[allow(clippy::too_many_lines)]
pub(crate) fn explain_diagnostics() {
    let example = support::repo_root().join("examples/nat-add-zero");
    let broken = || {
        let project = copy(&example);
        std::fs::write(
            project.root.join("src/Main.lex.tex").as_std_path(),
            "\\begin{lexlean}{Main}\n",
        )
        .expect("write a broken module");
        project
    };
    let json = ["--diagnostic-format", "json"];
    let with = |rest: &[&'static str]| -> Vec<&'static str> {
        let mut arguments = json.to_vec();
        arguments.push("--explain-diagnostics");
        arguments.extend_from_slice(rest);
        arguments
    };
    let without = |rest: &[&'static str]| -> Vec<&'static str> {
        let mut arguments = json.to_vec();
        arguments.extend_from_slice(rest);
        arguments
    };
    // The result with the option is the result without it plus
    // `explanations`, which holds the `explain` text of exactly the codes
    // the result reports.
    let explained = |project: &P, rest: &[&'static str]| -> (Run, serde_json::Value) {
        let plain = native(&project.root, &without(rest));
        let (exit, stdout, stderr) = native(&project.root, &with(rest));
        assert_eq!(exit, plain.0, "CL-33: {rest:?}: the exit code is unchanged");
        assert_eq!(stderr, plain.2, "CL-33: {rest:?}: stderr is unchanged");
        let canonical = lexlean::artifact::canonical_json::Json::parse(stdout.as_bytes())
            .expect("the result is JSON");
        assert_eq!(
            String::from_utf8(canonical.to_file_bytes()).expect("utf8"),
            stdout,
            "CL-33: {rest:?}: the result is canonical JSON"
        );
        let plain_value: serde_json::Value = serde_json::from_str(&plain.1).expect("a result");
        assert!(
            plain_value.get("explanations").is_none(),
            "CL-33: {rest:?}: no explanations without the option"
        );
        let mut value: serde_json::Value = serde_json::from_str(&stdout).expect("a result");
        let explanations = value
            .as_object_mut()
            .expect("a result is an object")
            .remove("explanations")
            .expect("the result has explanations");
        assert_eq!(
            value, plain_value,
            "CL-33: {rest:?}: every other member is unchanged"
        );
        let codes: std::collections::BTreeSet<String> = value["diagnostics"]
            .as_array()
            .expect("the diagnostics")
            .iter()
            .map(|diagnostic| diagnostic["code"].as_str().expect("a code").to_owned())
            .collect();
        let entries = explanations.as_object().expect("explanations is an object");
        assert_eq!(
            entries
                .keys()
                .cloned()
                .collect::<std::collections::BTreeSet<String>>(),
            codes,
            "CL-33: {rest:?}: one entry for each distinct code reported"
        );
        for (code, text) in entries {
            let (exit, printed, _) = native(&project.root, &["explain", code]);
            assert_eq!(exit, 0, "CL-33: {code} is registered");
            assert_eq!(
                text.as_str().expect("an entry is a string"),
                printed,
                "CL-33: {code}: the entry is the text explain prints"
            );
        }
        ((exit, stdout, stderr), explanations)
    };
    let refused_project = broken();
    let (refused, entries) = explained(&refused_project, &["check"]);
    assert_ne!(refused.0, 0, "CL-33: check refuses the broken module");
    assert!(
        !entries.as_object().expect("an object").is_empty(),
        "CL-33: a refusal is explained"
    );
    let checking_project = copy(&example);
    let (checked, entries) = explained(&checking_project, &["check"]);
    assert_eq!(checked.0, 0, "CL-33: the example checks");
    assert_eq!(
        entries,
        serde_json::json!({}),
        "CL-33: a result that reports nothing explains nothing"
    );
    let (usage, entries) = explained(&checking_project, &["check", "--bogus"]);
    assert_eq!(usage.0, 2, "CL-33: a usage error");
    assert!(
        entries.get("LLC0001").is_some(),
        "CL-33: a usage error is explained: {entries}"
    );
    // The option is global: after the command it reads the same.
    assert_eq!(
        native(
            &refused_project.root,
            &[
                "--diagnostic-format",
                "json",
                "check",
                "--explain-diagnostics"
            ]
        ),
        refused,
        "CL-33: the option after the command"
    );
    // Human mode ignores it.
    for project in [&refused_project, &checking_project] {
        assert_eq!(
            native(
                &project.root,
                &["--color", "never", "--explain-diagnostics", "check"]
            ),
            native(&project.root, &["--color", "never", "check"]),
            "CL-33: human mode is unchanged"
        );
    }

    // The executable built for wasm32-wasip1 prints the same results.
    if !wasi_backed("CL-33") {
        return;
    }
    let module = build();
    let scratch = tempfile::Builder::new()
        .prefix("lexlean-wasi-explain-")
        .tempdir()
        .expect("tempdir");
    let host = Utf8PathBuf::from_path_buf(scratch.path().join("host.mjs")).expect("utf8 path");
    std::fs::write(host.as_std_path(), HOST).expect("write the host");
    for (project, rest, on_native) in [
        (broken(), &["check"][..], &refused),
        (copy(&example), &["check"][..], &checked),
        (copy(&example), &["check", "--bogus"][..], &usage),
    ] {
        let mut arguments = json.to_vec();
        arguments.push("--explain-diagnostics");
        arguments.extend_from_slice(rest);
        assert_eq!(
            normalized(wasi(&module, &host, &project.root, &arguments), "/"),
            *on_native,
            "CL-33: {rest:?} on WASI is the native result"
        );
    }
    eprintln!("CL-33: three results are explained alike natively and on WASI");
}

/// CL-34.
#[allow(clippy::too_many_lines)]
pub(crate) fn lexicon() {
    let root = support::repo_root();
    let example = root.join("examples/nat-add-zero");
    let project = copy(&example);
    let before = support::file_set(&project.root);

    // Human mode: one canonical document and nothing else.
    let (exit, stdout, stderr) = native(&project.root, &["lexicon"]);
    assert_eq!(exit, 0, "CL-34: lexicon exits 0: {stderr}");
    assert!(stderr.is_empty(), "CL-34: nothing on stderr: {stderr}");
    let json = lexlean::artifact::canonical_json::Json::parse(stdout.as_bytes())
        .expect("the document is JSON");
    assert_eq!(
        String::from_utf8(json.to_file_bytes()).expect("utf8"),
        stdout,
        "CL-34: the document is canonical JSON"
    );
    let document: serde_json::Value = serde_json::from_str(&stdout).expect("the document");
    assert_eq!(
        document["spec"], "lexlean/lexicon-entries/1",
        "CL-34: the spec"
    );
    let entries = document["entries"].as_array().expect("the entries");
    let packages = document["packages"].as_array().expect("the packages");
    assert!(
        !entries.is_empty() && !packages.is_empty(),
        "CL-34: the lexicon has packages and entries"
    );
    let ids: Vec<&str> = entries
        .iter()
        .map(|entry| entry["id"].as_str().expect("an ID"))
        .collect();
    for entry in entries {
        assert_eq!(
            entry["id"],
            format!(
                "{}::{}",
                entry["package"].as_str().expect("a package"),
                entry["entry"].as_str().expect("an entry")
            ),
            "CL-34: the qualified ID is the package and the entry"
        );
        assert!(
            packages
                .iter()
                .any(|package| package["id"] == entry["package"]
                    && package["version"] == entry["version"]),
            "CL-34: {}: its package is listed",
            entry["id"]
        );
    }
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "CL-34: no entry is listed twice");
    assert_eq!(
        support::file_set(&project.root),
        before,
        "CL-34: lexicon writes nothing"
    );

    // An entry is what its file states: `add` of the built-in natural numbers.
    let file =
        std::fs::read_to_string(root.join("language/std/nat/entries/add.toml").as_std_path())
            .expect("the entry file");
    for line in [
        "id = \"add\"",
        "category = \"infix-function\"",
        "surface_arity = 2",
        "frame = \"infix\"",
        "precedence = 65",
        "associativity = \"left\"",
        "id = \"plus\"",
        "channel = \"math\"",
        "surface = \"+\"",
        "canonical_source = true",
        "features = []",
    ] {
        assert!(file.contains(line), "CL-34: add.toml states `{line}`");
    }
    let add = entries
        .iter()
        .find(|entry| entry["id"] == "lexlean.std.nat::add")
        .expect("the lexicon of nat-add-zero holds lexlean.std.nat::add");
    for (member, expected) in [
        ("package", serde_json::json!("lexlean.std.nat")),
        ("entry", serde_json::json!("add")),
        ("category", serde_json::json!("infix-function")),
        ("frame", serde_json::json!("infix")),
        ("surface_arity", serde_json::json!(2)),
        ("precedence", serde_json::json!(65)),
        ("associativity", serde_json::json!("left")),
        (
            "forms",
            serde_json::json!([{
                "id": "plus",
                "channel": "math",
                "surface": "+",
                "canonical_source": true,
                "features": [],
            }]),
        ),
    ] {
        assert_eq!(add[member], expected, "CL-34: add: {member}");
    }
    assert!(
        add["signature"]
            .as_str()
            .is_some_and(|text| text.contains("lexlean.std.nat::nat")),
        "CL-34: add states its signature: {add}"
    );

    // The identities are those a build's lexicon closure records.
    let (exit, built, _) = native(&project.root, &["--diagnostic-format", "json", "build"]);
    assert_eq!(exit, 0, "CL-34: the example builds: {built}");
    let built: serde_json::Value = serde_json::from_str(&built).expect("command result");
    let closure: serde_json::Value = serde_json::from_slice(
        &std::fs::read(
            project
                .root
                .join(built["artifacts"][0].as_str().expect("the build directory"))
                .join("lexicons/Main.closure.json")
                .as_std_path(),
        )
        .expect("the closure"),
    )
    .expect("the closure is JSON");
    let mut compared = 0_usize;
    for package in closure["packages"]
        .as_array()
        .expect("the closure's packages")
    {
        let listed = packages
            .iter()
            .find(|row| row["id"] == package["id"])
            .expect("a package of the closure is a package of the lexicon");
        for member in ["version", "manifest_kappa", "tree_kappa"] {
            assert_eq!(
                listed[member], package[member],
                "CL-34: {}: {member} is the closure's",
                package["id"]
            );
        }
        for entry in package["entries"]
            .as_array()
            .expect("the closure's entries")
        {
            let qualified = format!(
                "{}::{}",
                package["id"].as_str().expect("an ID"),
                entry["id"].as_str().expect("an ID")
            );
            let listed = entries
                .iter()
                .find(|row| row["id"] == qualified.as_str())
                .expect("an entry of the closure is an entry of the lexicon");
            assert_eq!(
                listed["category"], entry["category"],
                "CL-34: {qualified}: the category is the closure's"
            );
            assert_eq!(
                listed.get("signature_kappa"),
                entry.get("signature_kappa"),
                "CL-34: {qualified}: the signature's κ-label is the closure's"
            );
            compared += 1;
        }
    }
    assert!(compared > 0, "CL-34: the closure has entries");
    let project = copy(&example);

    // --entry selects by qualified ID; --search by the ID or a form's spelling;
    // together an entry must satisfy both. The packages do not change.
    let select = |arguments: &[&str]| -> serde_json::Value {
        let (exit, stdout, stderr) = native(&project.root, arguments);
        assert_eq!(exit, 0, "CL-34: {arguments:?} exits 0: {stderr}");
        let selected: serde_json::Value = serde_json::from_str(&stdout).expect("the document");
        assert_eq!(
            selected["packages"], document["packages"],
            "CL-34: {arguments:?}: the packages are those of the whole lexicon"
        );
        selected["entries"].clone()
    };
    let matching = |text: &str| -> Vec<serde_json::Value> {
        entries
            .iter()
            .filter(|entry| {
                entry["id"].as_str().expect("an ID").contains(text)
                    || entry["forms"]
                        .as_array()
                        .expect("the forms")
                        .iter()
                        .any(|form| form["surface"].as_str().expect("a surface").contains(text))
            })
            .cloned()
            .collect()
    };
    assert_eq!(
        select(&["lexicon", "--entry", "lexlean.std.nat::add"]),
        serde_json::json!([add]),
        "CL-34: --entry selects exactly that entry"
    );
    for text in ["+", "nat", "zero", "no entry is spelled like this"] {
        let expected = matching(text);
        assert_eq!(
            select(&["lexicon", "--search", text]),
            serde_json::Value::from(expected.clone()),
            "CL-34: --search {text} selects the entries whose ID or a form's surface contains it"
        );
        assert_eq!(
            expected.is_empty(),
            text.starts_with("no entry"),
            "CL-34: --search {text} finds entries exactly when some exist"
        );
    }
    assert_eq!(
        select(&[
            "lexicon",
            "--entry",
            "lexlean.std.nat::add",
            "--search",
            "+"
        ]),
        serde_json::json!([add]),
        "CL-34: --entry and --search together: both hold"
    );
    assert_eq!(
        select(&[
            "lexicon",
            "--entry",
            "lexlean.std.nat::add",
            "--search",
            "zero"
        ]),
        serde_json::json!([]),
        "CL-34: --entry and --search together: one fails"
    );

    // An ID the lexicon does not hold is a usage error; JSON mode prints one
    // command result; a project whose lock check refuses is refused as check
    // refuses it.
    let (exit, stdout, stderr) = native(
        &project.root,
        &["lexicon", "--entry", "lexlean.std.nat::nope"],
    );
    assert_eq!(
        exit, 2,
        "CL-34: an unknown entry is a usage error: {stderr}"
    );
    assert!(
        stdout.is_empty() && stderr.contains("LLC0001"),
        "CL-34: an unknown entry is LLC0001: {stdout}{stderr}"
    );
    let (exit, result, _) = native(&project.root, &["--diagnostic-format", "json", "lexicon"]);
    assert_eq!(exit, 0, "CL-34: json lexicon exits 0");
    let result: serde_json::Value = serde_json::from_str(&result).expect("command result");
    assert_eq!(result["command"], "lexicon", "CL-34: the command result");
    assert_eq!(
        result["success"], true,
        "CL-34: the command result succeeds"
    );
    assert_eq!(
        support::file_set(&project.root),
        support::file_set(&copy(&example).root),
        "CL-34: nothing is written by any of them"
    );
    let unlocked = copy(&example);
    std::fs::remove_file(unlocked.root.join("lexlean.lock").as_std_path())
        .expect("remove the lock");
    let checked = native(&unlocked.root, &["--diagnostic-format", "json", "check"]);
    let refused = native(&unlocked.root, &["--diagnostic-format", "json", "lexicon"]);
    assert_ne!(checked.0, 0, "CL-34: check refuses a project with no lock");
    assert_eq!(refused.0, checked.0, "CL-34: lexicon exits as check does");
    let checked: serde_json::Value = serde_json::from_str(&checked.1).expect("command result");
    let refused: serde_json::Value = serde_json::from_str(&refused.1).expect("command result");
    assert_eq!(
        refused["diagnostics"], checked["diagnostics"],
        "CL-34: the same diagnostics as check"
    );
    let (_, stdout, _) = native(&unlocked.root, &["lexicon"]);
    assert!(
        stdout.is_empty(),
        "CL-34: a refused project prints no document"
    );

    // The executable built for wasm32-wasip1 prints the same bytes.
    if !wasi_backed("CL-34") {
        return;
    }
    let module = build();
    let scratch = tempfile::Builder::new()
        .prefix("lexlean-wasi-lexicon-")
        .tempdir()
        .expect("tempdir");
    let host = Utf8PathBuf::from_path_buf(scratch.path().join("host.mjs")).expect("utf8 path");
    std::fs::write(host.as_std_path(), HOST).expect("write the host");
    let mut agreed = 0_usize;
    for name in ["nat-add-zero", "semantic-1.1", "language-1.2"] {
        let source = root.join("examples").join(name);
        for arguments in [&["lexicon"][..], &["lexicon", "--search", "+"][..]] {
            let on_native = native(&copy(&source).root, arguments);
            assert_eq!(
                on_native.0, 0,
                "CL-34: {name}: {arguments:?} exits 0: {on_native:?}"
            );
            let on_wasi = copy(&source);
            let before = support::file_set(&on_wasi.root);
            assert_eq!(
                wasi(&module, &host, &on_wasi.root, arguments),
                on_native,
                "CL-34: {name}: {arguments:?} on WASI is the native document"
            );
            assert_eq!(
                support::file_set(&on_wasi.root),
                before,
                "CL-34: {name}: lexicon on WASI writes nothing"
            );
            agreed += 1;
        }
    }
    eprintln!("CL-34: {agreed} lexicon documents agree between the native and the WASI executable");
}

/// The generator project of CL-39: one module whose root `facet` routes a
/// media type and a seed to the bytes of that media type, and lists its
/// media types for the empty one.
const GENERATOR_MODULE: &str = r#"\begin{lexlean}{Gen.Router}
\useglossary{lexlean.std.bool@1.2.0}
\useglossary{lexlean.std.nat@1.2.0}
\title{Natural number addition}
\begin{semanticmodule}
definition{
  name: svgType,
  parameters: [],
  result: Bytes,
  body: 0x696d6167652f7376672b786d6c,
  executable: true
}

definition{
  name: binaryType,
  parameters: [],
  result: Bytes,
  body: 0x6170706c69636174696f6e2f6f637465742d73747265616d,
  executable: true
}

definition{
  name: manifest,
  parameters: [],
  result: Bytes,
  body: (prim append (prim append (binaryType) 0x0a : Bytes) (prim append (svgType) 0x0a : Bytes) : Bytes),
  executable: true
}

definition{
  name: svg,
  parameters: [seed : Bytes],
  result: Bytes,
  body: (prim append (prim append 0x3c7376673e seed : Bytes) 0x3c2f7376673e : Bytes),
  executable: true
}

definition{
  name: binary,
  parameters: [seed : Bytes],
  result: Bytes,
  body: (prim append 0xff00 seed : Bytes),
  executable: true
}

definition{
  name: refusal,
  parameters: [mediaType : Bytes],
  result: Bytes,
  body: (prim append 0x726566757365643a20 mediaType : Bytes),
  executable: true
}

definition{
  name: facet,
  parameters: [mediaType : Bytes, seed : Bytes],
  result: Bytes,
  body: (if (prim equal mediaType (svgType) : Bool) then (svg seed) else (if (prim equal mediaType (binaryType) : Bool) then (binary seed) else (if ((prim length mediaType : Nat) =? 0) then (manifest) else (refusal mediaType)))),
  executable: true,
  production: {effects: [allocation], targets: [rust-std]}
}
\end{semanticmodule}
\end{lexlean}
"#;

/// The root of the generator project.
const GENERATOR_ROOT: &str = "Gen.Gen.Router.facet";

/// A fresh generator project, initialized and locked.
fn generator_project() -> P {
    let project = P::empty();
    let made = native(
        &project.root,
        &[
            "init",
            "--name",
            "gen",
            "--module-prefix",
            "Gen",
            project.root.as_str(),
        ],
    );
    assert_eq!(made.0, 0, "CL-39: init: {made:?}");
    std::fs::remove_file(project.root.join("src/Main.lex.tex").as_std_path())
        .expect("remove the initial module");
    project.write("src/Gen/Router.lex.tex", GENERATOR_MODULE);
    let config = std::fs::read_to_string(project.root.join("lexlean.toml").as_std_path())
        .expect("the configuration")
        .replace("language = \"1.0\"", "language = \"1.2\"")
        .replace("src/Main.lex.tex", "src/Gen/Router.lex.tex")
        .replace(
            "[[lexicon_source]]\npackage = \"lexlean.std.nat\"",
            "[[lexicon_source]]\npackage = \"lexlean.std.bool\"\nkind = \"builtin\"\n\n[[lexicon_source]]\npackage = \"lexlean.std.nat\"",
        );
    project.write("lexlean.toml", &config);
    let locked = native(&project.root, &["lock"]);
    assert_eq!(locked.0, 0, "CL-39: lock: {locked:?}");
    project
}

/// Run the CLI natively in `root` and keep its stdout as bytes.
fn native_bytes(root: &Utf8Path, arguments: &[&str]) -> (i32, Vec<u8>, String) {
    let _guard = support::env_shared();
    let mut argv = vec!["lexlean".to_owned()];
    argv.extend(arguments.iter().map(|argument| (*argument).to_owned()));
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit = lexlean::cli::run(&argv, root, &mut stdout, &mut stderr);
    (exit, stdout, String::from_utf8_lossy(&stderr).into_owned())
}

fn hex_of(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The bytes of a generated facet: `body` as UTF-8, or `body_hex`.
fn generated_bytes(facet: &serde_json::Value) -> Vec<u8> {
    if let Some(body) = facet["body"].as_str() {
        assert!(facet.get("body_hex").is_none(), "CL-39: one body");
        return body.as_bytes().to_vec();
    }
    let hex = facet["body_hex"]
        .as_str()
        .expect("CL-39: a body or body_hex");
    assert!(
        std::str::from_utf8(&lexlean::api::production::bytes_of(hex).expect("hex")).is_err(),
        "CL-39: body_hex holds bytes that are not UTF-8"
    );
    lexlean::api::production::bytes_of(hex).expect("hex")
}

/// CL-39.
#[allow(clippy::too_many_lines)]
pub(crate) fn serve_generated() {
    use lexlean::artifact::content_id::Kappa;
    let project = generator_project();
    let files = labels(&project.root);
    let svg = "image/svg+xml";
    let binary = "application/octet-stream";
    let run = |media_type: &str, seed: &[u8]| {
        let media_type = hex_of(media_type.as_bytes());
        let seed = hex_of(seed);
        let ran = native_bytes(
            &project.root,
            &[
                "production",
                "run",
                "--root",
                GENERATOR_ROOT,
                "--argument",
                &media_type,
                "--argument",
                &seed,
            ],
        );
        assert_eq!(ran.0, 0, "CL-39: production run: {:?}", ran.2);
        ran.1
    };
    let params =
        |seed: &[u8]| serde_json::json!({"generator": GENERATOR_ROOT, "seed": hex_of(seed)});

    // `production run` writes the bytes the root returns.
    assert_eq!(run(svg, b"abc"), b"<svg>abc</svg>", "CL-39: the SVG");
    assert_eq!(
        run(binary, b"abc"),
        b"\xff\x00abc",
        "CL-39: the binary bytes"
    );
    assert_eq!(
        run("", b""),
        b"application/octet-stream\nimage/svg+xml\n",
        "CL-39: the router lists its media types for the empty one"
    );
    let seed_file = project.root.join("seed.bin");
    std::fs::write(seed_file.as_std_path(), b"abc").expect("write the seed");
    let from_file = native_bytes(
        &project.root,
        &[
            "production",
            "run",
            "--root",
            GENERATOR_ROOT,
            "--argument",
            &hex_of(svg.as_bytes()),
            "--argument",
            "@seed.bin",
        ],
    );
    assert_eq!(
        from_file.1, b"<svg>abc</svg>",
        "CL-39: `@path` is the file's bytes"
    );
    std::fs::remove_file(seed_file.as_std_path()).expect("remove the seed");
    let not_root = native(
        &project.root,
        &[
            "production",
            "run",
            "--root",
            "Gen.Gen.Router.svg",
            "--argument",
            "",
        ],
    );
    assert_eq!(
        not_root.0, 2,
        "CL-39: a definition that is no root is refused"
    );
    assert!(
        not_root.2.contains("LLC0202"),
        "CL-39: as LLC0202: {}",
        not_root.2
    );

    // Each generated facet is the stdout of `production run`, byte for byte,
    // under the κ-label of those bytes, as text or as hex.
    let answer = serve_answer(
        "CL-39",
        &serve_one(
            &project.root,
            &serve_request(&files, &[svg, binary], &params(b"abc"), "g"),
        ),
    );
    let facets = answer["facets"].as_array().expect("the facets");
    assert_eq!(facets.len(), 2, "CL-39: one facet for each media type");
    for (facet, (media_type, expected)) in facets
        .iter()
        .zip([(svg, run(svg, b"abc")), (binary, run(binary, b"abc"))])
    {
        assert_eq!(
            facet["media_type"], media_type,
            "CL-39: in the request's order"
        );
        assert_eq!(facet["spec"], "lexlean/generated/1", "CL-39: the spec");
        let bytes = generated_bytes(facet);
        assert_eq!(
            bytes, expected,
            "CL-39: the body is the stdout of production run"
        );
        assert_eq!(
            facet["kappa"],
            Kappa::of(&bytes).label(),
            "CL-39: kappa is the κ-label of the bytes"
        );
    }
    assert!(
        facets[1].get("body_hex").is_some(),
        "CL-39: bytes that are not UTF-8 are hex"
    );
    assert!(answer.get("refused").is_none(), "CL-39: nothing is refused");
    let label = answer["request"].as_str().expect("a label").to_owned();

    // The same question has the same label and the same answer; another seed
    // is another question.
    let again = serve_answer(
        "CL-39",
        &serve_one(
            &project.root,
            &serve_request(&files, &[svg, binary], &params(b"abc"), "g"),
        ),
    );
    assert_eq!(again, answer, "CL-39: one question, one answer");
    let other = serve_answer(
        "CL-39",
        &serve_one(
            &project.root,
            &serve_request(&files, &[svg], &params(b"abd"), "h"),
        ),
    );
    assert_ne!(
        other["request"].as_str(),
        Some(label.as_str()),
        "CL-39: the seed is part of the question"
    );
    assert_eq!(
        generated_bytes(&other["facets"][0]),
        b"<svg>abd</svg>",
        "CL-39"
    );

    // A media type the router has no generator for is answered with what the
    // router returns for it: the model's own refusal is a body.
    let unknown = serve_answer(
        "CL-39",
        &serve_one(
            &project.root,
            &serve_request(&files, &["text/plain"], &params(b"abc"), "u"),
        ),
    );
    assert_eq!(
        generated_bytes(&unknown["facets"][0]),
        b"refused: text/plain",
        "CL-39: the router's answer for a media type it lacks"
    );

    // With no media types and a generator, the list of `serve`'s facets is
    // followed by the router's own list.
    let listed = serve_answer(
        "CL-39",
        &serve_one(
            &project.root,
            &serve_request(&files, &[], &params(b""), "l"),
        ),
    );
    let facets = listed["facets"].as_array().expect("the facets");
    assert_eq!(facets.len(), 2, "CL-39: two lists");
    assert_eq!(
        facets[1]["media_type"], "text/vnd.lexlean.generator-facets",
        "CL-39"
    );
    assert_eq!(facets[1]["spec"], "lexlean/generator-facets/1", "CL-39");
    assert_eq!(
        generated_bytes(&facets[1]),
        b"application/octet-stream\nimage/svg+xml\n",
        "CL-39: the router's list"
    );

    // Times, when asked for, carry the interpreter's steps and are no part of
    // the question.
    let mut timed: serde_json::Value =
        serde_json::from_str(&serve_request(&files, &[svg, binary], &params(b"abc"), "g"))
            .expect("a request");
    timed["timing"] = serde_json::json!(true);
    let timed = serve_answer("CL-39", &serve_one(&project.root, &format!("{timed}\n")));
    let rows = timed["timing"].as_array().expect("the times");
    assert_eq!(rows.len(), 2, "CL-39: one time for each generated facet");
    assert!(
        rows.iter()
            .all(|row| row["steps"].as_u64().is_some_and(|steps| steps > 0)),
        "CL-39: each with its steps"
    );
    assert_eq!(
        timed["request"], answer["request"],
        "CL-39: times are no part of the question"
    );

    // A root that is not a production root is a refused facet, stated as the
    // command result of `production run`.
    let refused = serve_answer(
        "CL-39",
        &serve_one(
            &project.root,
            &serve_request(
                &files,
                &[svg],
                &serde_json::json!({"generator": "Gen.Gen.Router.svg", "seed": "616263"}),
                "r",
            ),
        ),
    );
    assert_eq!(
        refused["facets"][0]["refused"], true,
        "CL-39: the facet is refused"
    );
    assert!(
        refused["refused"]["body"]
            .as_str()
            .is_some_and(|body| body.contains("LLC0202")),
        "CL-39: the refusal is production run's: {refused}"
    );

    // A media type `serve` does not offer, without a generator, a generator
    // without a seed, and a seed that is not hex are lines that are no
    // request.
    for (params, why) in [
        (
            serde_json::json!({}),
            "a generated media type needs params.generator",
        ),
        (
            serde_json::json!({"generator": GENERATOR_ROOT}),
            "a generator needs a seed",
        ),
        (
            serde_json::json!({"generator": GENERATOR_ROOT, "seed": "zz"}),
            "the seed is hex",
        ),
    ] {
        let line = serve_answer(
            "CL-39",
            &serve_one(&project.root, &serve_request(&files, &[svg], &params, "x")),
        );
        assert!(line.get("request").is_none(), "CL-39: {why}: no question");
        assert!(
            line["refused"]["body"]
                .as_str()
                .is_some_and(|body| body.contains("LLC0001")),
            "CL-39: {why}: refused as LLC0001"
        );
    }

    // The same questions have the same answers on WASI, where a run has no
    // thread of its own and takes the instance's one stack.
    if !wasi_backed("CL-39") {
        return;
    }
    let module = build();
    let (_scratch, host) = serve_host("lexlean-wasi-generated-");
    let on_wasi = generator_project();
    let files = labels(&on_wasi.root);
    let mut timed_request: serde_json::Value =
        serde_json::from_str(&serve_request(&files, &[svg, binary], &params(b"abc"), "g"))
            .expect("a request");
    timed_request["timing"] = serde_json::json!(true);
    let input = [
        serve_request(&files, &[svg, binary], &params(b"abc"), "g"),
        serve_request(&files, &[], &params(b""), "l"),
        serve_request(
            &files,
            &[svg],
            &serde_json::json!({"generator": "Gen.Gen.Router.svg", "seed": "616263"}),
            "r",
        ),
        format!(
            "{timed_request}
"
        ),
    ]
    .concat();
    let (exit, stdout, stderr) = serve_wasi(&module, &host, &on_wasi.root, &input);
    assert_eq!(exit, 0, "CL-39: serve on WASI exits 0: {stderr}");
    let answers: Vec<serde_json::Value> = stdout
        .lines()
        .map(|line| serve_answer("CL-39", line))
        .collect();
    assert_eq!(answers.len(), 4, "CL-39: one answer for each request");
    assert_eq!(answers[0], answer, "CL-39: WASI gives the same bodies");
    assert_eq!(answers[1], listed, "CL-39: and the same lists");
    assert_eq!(answers[2], refused, "CL-39: and the same refusal");
    let steps = |answer: &serde_json::Value| -> Vec<Option<u64>> {
        answer["timing"]
            .as_array()
            .expect("the times")
            .iter()
            .map(|row| row["steps"].as_u64())
            .collect()
    };
    assert_eq!(
        steps(&answers[3]),
        steps(&timed),
        "CL-39: a run charges the same steps on both hosts"
    );
    std::fs::write(on_wasi.root.join("seed.bin").as_std_path(), b"abc").expect("write the seed");
    let ran = wasi(
        &module,
        &host,
        &on_wasi.root,
        &[
            "production",
            "run",
            "--root",
            GENERATOR_ROOT,
            "--argument",
            &hex_of(svg.as_bytes()),
            "--argument",
            "@seed.bin",
        ],
    );
    assert_eq!(ran.0, 0, "CL-39: production run on WASI: {}", ran.2);
    assert_eq!(
        ran.1, "<svg>abc</svg>",
        "CL-39: production run on WASI writes the same bytes"
    );
    eprintln!("CL-39: generated bodies are production run's bytes, natively and on WASI");
}

/// The states of the models example a kept `serve` is asked about in CL-40,
/// each as the files that differ from the example. Its modules link in the
/// order `Ledger`, `Flows`, `Glyphs`, `Recognizer`, `Triage`, `Session`,
/// `Policy`, `Pipeline`, `Main`: the example, the example again, the last
/// module edited, the first edited, a module `Zeta` that `Main` imports
/// added beside it, `Zeta` removed again, a limit of the configuration
/// changed (which leaves the lock stale), `Main` refused while it links,
/// and the first edited once more.
fn prefix_state(example: &Utf8Path, state: usize) -> Vec<(String, String)> {
    let read = |path: &str| {
        std::fs::read_to_string(example.join(path).as_std_path()).expect("an example file")
    };
    let probe = |path: &str, definition: &str| {
        (
            path.to_owned(),
            read(path).replacen(
                "\\end{semanticmodule}",
                &format!("{definition}\n\\end{{semanticmodule}}"),
                1,
            ),
        )
    };
    let main = |definition: &str| probe("src/Main.lex.tex", definition);
    let ledger = || {
        probe(
            "src/Ledger.lex.tex",
            "\ndefinition{name: LedgerProbe, parameters: [s : Nat], result: Prop, body: (s <= 1)}",
        )
    };
    match state {
        0 | 1 => Vec::new(),
        2 => vec![main(
            "\ndefinition{name: MainProbe, parameters: [s : Nat], result: Prop, body: (s <= 2)}",
        )],
        3 | 5 | 8 => vec![ledger()],
        4 => vec![
            ledger(),
            (
                "src/Zeta.lex.tex".to_owned(),
                "\\begin{lexlean}{Zeta}\n\\useglossary{lexlean.std.nat@1.2.0}\n\\useglossary{models.titles@1.0.0}\n\\title{Session windows}\n\\begin{semanticmodule}\ndefinition{name: ZetaCapped, parameters: [s : Nat], result: Prop, body: (s <= 3)}\n\\end{semanticmodule}\n\\end{lexlean}\n".to_owned(),
            ),
            (
                "src/Main.lex.tex".to_owned(),
                read("src/Main.lex.tex")
                    .replacen("\\importmodule{Flows}\n", "\\importmodule{Flows}\n\\importmodule{Zeta}\n", 1),
            ),
        ],
        6 => vec![
            ledger(),
            (
                "lexlean.toml".to_owned(),
                read("lexlean.toml").replacen(
                    "max_diagnostics = 256",
                    "max_diagnostics = 255",
                    1,
                ),
            ),
        ],
        _ => vec![
            ledger(),
            main("\ndefinition{name: MainRefused, parameters: [s : Nat], result: Prop, body: (s <= absent)}"),
        ],
    }
}

/// CL-40.
#[allow(clippy::too_many_lines)]
pub(crate) fn serve_prefix_reuse() {
    let example = support::repo_root().join("examples/models");
    let states = 9;
    let timed = |files: &std::collections::BTreeMap<String, String>| {
        let mut line: serde_json::Value = serde_json::from_str(&serve_request(
            files,
            &[RESULT, SNAPSHOT],
            &serde_json::json!({}),
            "p",
        ))
        .expect("a request");
        line["timing"] = serde_json::json!(true);
        format!("{line}\n")
    };
    let without_timing = |line: &str| {
        let mut answer = serve_answer("CL-40", line);
        let object = answer.as_object_mut().expect("an answer");
        let timing = object.remove("timing");
        (answer, timing)
    };

    // Each state asked of a process of its own: the answer every kept
    // process must give.
    let mut lines = Vec::new();
    let mut fresh = Vec::new();
    for state in 0..states {
        let project = copy(&example);
        for (path, text) in prefix_state(&example, state) {
            std::fs::write(project.root.join(&path).as_std_path(), text).expect("write");
        }
        let line = timed(&labels(&project.root));
        fresh.push(without_timing(&serve_one(&project.root, &line)).0);
        lines.push(line);
    }

    // One process kept across the states, the files changed between
    // requests as the states differ.
    let kept_project = copy(&example);
    let root = kept_project.root.clone();
    let restore = |root: &Utf8Path, path: &str| {
        let original = example.join(path);
        if original.as_std_path().exists() {
            std::fs::copy(original.as_std_path(), root.join(path).as_std_path()).expect("restore");
        } else {
            std::fs::remove_file(root.join(path).as_std_path()).expect("remove");
        }
    };
    let steps: Vec<(usize, Box<dyn FnOnce() + '_>)> = (1..states)
        .map(|state| {
            let root = root.clone();
            let before = prefix_state(&example, state - 1);
            let now = prefix_state(&example, state);
            let step: Box<dyn FnOnce() + '_> = Box::new(move || {
                for (path, _) in &before {
                    restore(&root, path);
                }
                for (path, text) in &now {
                    std::fs::write(root.join(path).as_std_path(), text).expect("write");
                }
            });
            (state, step)
        })
        .collect();
    let (exit, kept) = serve_native(&kept_project.root, lines, steps);
    assert_eq!(exit, 0, "CL-40: the kept process ends with 0");
    assert_eq!(kept.len(), states, "CL-40: one answer for each request");
    let count = |timing: &serde_json::Value, member: &str| {
        timing
            .as_array()
            .expect("a row for each facet")
            .iter()
            .map(|row| row[member].as_u64().expect("a count"))
            .sum::<u64>()
    };
    for (state, line) in kept.iter().enumerate() {
        let (answer, timing) = without_timing(line);
        assert_eq!(
            answer, fresh[state],
            "CL-40: state {state}: a kept process answers as a process of its own does"
        );
        // A refused check is shared as an accepted one is: one check for
        // the request (CL-55).
        let refused = state == 6 || state == 7;
        assert_eq!(
            answer["elaborations"], 1,
            "CL-40: state {state}: the answer counts the checks it is computed from"
        );
        let timing = timing.expect("times were asked for");
        let checks = count(&timing, "checks");
        let linked = count(&timing, "modules_checked");
        let modules = answer["modules"].as_array().expect("modules").len() as u64;
        // The changed configuration no longer matches the lock, which is
        // refused before anything is checked, as a fresh process refuses it.
        assert_eq!(
            checks,
            match state {
                1 | 6 => 0,
                _ => 1,
            },
            "CL-40: state {state}: one check, none for the repeat or the stale lock"
        );
        let expected = match state {
            1 | 6 => 0,
            // The last module in order changed: it alone links again.
            2 | 5 => 1,
            // The first module changed after the last was restored: it, the
            // module that imports it, and the last, which has production
            // roots and reads every module before it (CL-50).
            3 => 3,
            // A module added before the last: it and the last link.
            4 => 2,
            // `Main` links and is refused, and the second facet shares the
            // refusal (CL-55).
            7 => 1,
            // `Main` restored after its refusal: it alone links (CL-53).
            8 => 1,
            // Nothing kept: every module links.
            _ => modules,
        };
        assert_eq!(
            linked, expected,
            "CL-40: state {state}: {expected} of {modules} modules link again: {timing}"
        );
        let result: serde_json::Value =
            serde_json::from_str(answer["facets"][0]["body"].as_str().expect("a body"))
                .expect("a command result");
        assert_eq!(
            result["success"], !refused,
            "CL-40: state {state}: the check succeeds or fails as in a process of its own"
        );
        // The semantic ID of a resumed check, its linked IR spliced from the
        // modules it kept, is the one a process of its own computes.
        if !refused {
            let snapshot = |answer: &serde_json::Value| -> serde_json::Value {
                serde_json::from_str(answer["facets"][1]["body"].as_str().expect("a body"))
                    .expect("a semantic snapshot")
            };
            let semantic_id = snapshot(&answer)["semantic_id"].clone();
            assert!(
                semantic_id.is_string(),
                "CL-40: state {state}: a semantic ID"
            );
            assert_eq!(
                semantic_id,
                snapshot(&fresh[state])["semantic_id"],
                "CL-40: state {state}: the semantic ID of a process of its own"
            );
        }
    }
    eprintln!("CL-40: an edit links again only the modules from the first one changed onward");
}

/// One request a kept `serve` is asked in CL-48.
struct KeptAnswerStep {
    /// The files written before it is asked.
    edits: Vec<(String, String)>,
    /// Whether it asks for the projection beside the check.
    projected: bool,
    /// Whether its answer is one kept before.
    kept: bool,
}

/// The requests a kept `serve` is asked in CL-48, in order.
fn kept_answer_steps(example: &Utf8Path) -> Vec<KeptAnswerStep> {
    let read = |path: &str| {
        std::fs::read_to_string(example.join(path).as_std_path()).expect("an example file")
    };
    let step = |edits: Vec<(String, String)>, projected: bool, kept: bool| KeptAnswerStep {
        edits,
        projected,
        kept,
    };
    let main = "src/Main.lex.tex".to_owned();
    vec![
        step(Vec::new(), true, false),
        step(Vec::new(), true, true),
        // A refusal is an answer, and is kept as one.
        step(vec![(main.clone(), BROKEN.to_owned())], true, false),
        step(Vec::new(), true, true),
        step(vec![(main, read("src/Main.lex.tex"))], true, false),
        // Another question, and the first one again: both are kept.
        step(Vec::new(), false, false),
        step(Vec::new(), true, true),
        // A module appears beneath the source roots.
        step(
            vec![(
                "src/Appeared.lex.tex".to_owned(),
                read("src/Kernel.lex.tex").replace("Kernel", "Appeared"),
            )],
            true,
            false,
        ),
        step(Vec::new(), true, true),
        // The configuration changes.
        step(
            vec![(
                "lexlean.toml".to_owned(),
                format!("{}# kept\n", read("lexlean.toml")),
            )],
            true,
            false,
        ),
        step(Vec::new(), true, true),
    ]
}

/// CL-48.
#[allow(clippy::too_many_lines)]
pub(crate) fn serve_kept_answers() {
    let example = support::repo_root().join("examples/production");
    let steps = kept_answer_steps(&example);
    let params = serde_json::json!({
        "request": serde_json::from_str::<serde_json::Value>(&projection_request(&[(
            "Production.Main.sumAll",
            "sum_all",
            &["rust-std"],
        )]))
        .expect("a request")
    });
    let timed = |files: &std::collections::BTreeMap<String, String>, projected: bool| {
        let line = if projected {
            serve_request(files, &[RESULT, PROJECTION], &params, "a")
        } else {
            serve_request(files, &[RESULT], &serde_json::json!({}), "a")
        };
        let mut line: serde_json::Value = serde_json::from_str(&line).expect("a request");
        line["timing"] = serde_json::json!(true);
        format!("{line}\n")
    };
    let without_timing = |line: &str| {
        let mut answer = serve_answer("CL-48", line);
        let timing = answer
            .as_object_mut()
            .expect("an answer")
            .remove("timing")
            .expect("times were asked for");
        (answer, timing)
    };
    let write = |root: &Utf8Path, edits: &[(String, String)]| {
        for (path, text) in edits {
            std::fs::write(root.join(path).as_std_path(), text).expect("write");
        }
    };
    // Whether every body of an answer was taken from one kept before.
    let kept_rows = |timing: &serde_json::Value| -> Vec<bool> {
        timing
            .as_array()
            .expect("a row for each facet")
            .iter()
            .map(|row| row["kept"].as_bool().expect("`kept` is a boolean"))
            .collect()
    };

    // Each request asked of a process of its own, over the files as they
    // are when it is asked: the answer every kept process must give.
    let mut lines = Vec::new();
    let mut fresh = Vec::new();
    for at in 0..steps.len() {
        let project = copy(&example);
        for step in &steps[..=at] {
            write(&project.root, &step.edits);
        }
        let line = timed(&labels(&project.root), steps[at].projected);
        let (answer, timing) = without_timing(&serve_one(&project.root, &line));
        assert!(
            kept_rows(&timing).iter().all(|kept| !kept),
            "CL-48: request {at}: a process of its own has kept nothing"
        );
        fresh.push(answer);
        lines.push(line);
    }
    assert_ne!(fresh[0], fresh[2], "CL-48: the refusal is another answer");
    assert_ne!(fresh[4], fresh[7], "CL-48: the listing is in the answer");

    // One process kept across the requests.
    let kept_project = copy(&example);
    let root = kept_project.root.clone();
    let edits: Vec<(usize, Box<dyn FnOnce() + '_>)> = steps
        .iter()
        .enumerate()
        .map(|(at, step)| {
            let root = root.clone();
            let edit: Box<dyn FnOnce() + '_> = Box::new(move || write(&root, &step.edits));
            (at, edit)
        })
        .collect();
    let (exit, kept) = serve_native(&kept_project.root, lines.clone(), edits);
    assert_eq!(exit, 0, "CL-48: the kept process ends with 0");
    assert_eq!(
        kept.len(),
        steps.len(),
        "CL-48: one answer for each request"
    );
    let held = |at: usize, line: &str, host: &str| {
        let (answer, timing) = without_timing(line);
        assert_eq!(
            answer, fresh[at],
            "CL-48: request {at}: a kept {host} answers as a process of its own does"
        );
        let rows = kept_rows(&timing);
        assert!(
            rows.iter().all(|kept| *kept == steps[at].kept),
            "CL-48: request {at}: the {host} answers from kept bodies exactly when the question and what it read are those of an answer it kept: {timing}"
        );
        if steps[at].kept {
            let checks: u64 = timing
                .as_array()
                .expect("rows")
                .iter()
                .map(|row| row["checks"].as_u64().expect("a count"))
                .sum();
            assert_eq!(
                checks, 0,
                "CL-48: request {at}: a kept answer makes no check"
            );
        }
    };
    for (at, line) in kept.iter().enumerate() {
        held(at, line, "process");
    }

    // An answer also reads above the directory `serve` runs in: a kept
    // answer does not outlive a change there.
    let outside = copy(&example);
    let nested = outside.root.join("src");
    let above = serde_json::json!({"project": "../lexlean.toml"});
    let ask = |root: &Utf8Path| serve_request(&labels(root), &[RESULT], &above, "o");
    let before = ask(&nested);
    let fresh_before = serve_answer("CL-48", &serve_one(&nested, &before));
    let changed = copy(&example);
    std::fs::write(changed.root.join("lexlean.toml").as_std_path(), "").expect("write");
    let fresh_after = serve_answer(
        "CL-48",
        &serve_one(&changed.root.join("src"), &ask(&changed.root.join("src"))),
    );
    assert_ne!(
        fresh_before, fresh_after,
        "CL-48: the configuration above the working directory is in the answer"
    );
    let config = outside.root.join("lexlean.toml");
    let (exit, answers) = serve_native(
        &nested,
        vec![before.clone(), before.clone(), before],
        vec![(
            2,
            Box::new(|| std::fs::write(config.as_std_path(), "").expect("write")),
        )],
    );
    assert_eq!(exit, 0, "CL-48: the kept process ends with 0");
    for (at, expected) in [&fresh_before, &fresh_before, &fresh_after]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            &serve_answer("CL-48", &answers[at]),
            expected,
            "CL-48: request {at} from a directory beneath the project: a kept process answers as a process of its own does"
        );
    }

    // One kept WASI instance, entered once for each request, and a fresh
    // instance for each.
    if !wasi_backed("CL-48") {
        return;
    }
    let module = build();
    let (scratch, host) = serve_host("lexlean-wasi-kept-answers-");
    let kept_host = Utf8PathBuf::from_path_buf(scratch.path().join("kept.mjs")).expect("utf8 path");
    std::fs::write(kept_host.as_std_path(), KEPT_HOST).expect("write the kept host");
    let steps_path =
        Utf8PathBuf::from_path_buf(scratch.path().join("steps.json")).expect("utf8 path");
    let run: Vec<serde_json::Value> = steps
        .iter()
        .zip(&lines)
        .map(|(step, request)| serde_json::json!({"edits": step.edits, "request": request}))
        .collect();
    std::fs::write(
        steps_path.as_std_path(),
        serde_json::Value::from(run).to_string(),
    )
    .expect("write the steps");
    let on_wasi = copy(&example);
    let output = Command::new("node")
        .args(["--no-warnings", "--no-turbo-fast-api-calls"])
        .arg(kept_host.as_str())
        .arg(module.as_str())
        .arg(on_wasi.root.as_str())
        .arg(scratch.path())
        .arg(steps_path.as_str())
        .output()
        .expect("node runs");
    assert!(
        output.status.success(),
        "CL-48: the kept instance runs: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("the report");
    let calls = report["calls"].as_array().expect("the calls");
    assert_eq!(calls.len(), steps.len(), "CL-48: one call for each request");
    for (at, call) in calls.iter().enumerate() {
        assert_eq!(
            (&call["returned"], &call["exits"]),
            (&serde_json::json!(0), &serde_json::json!(0)),
            "CL-48: call {at} returns 0, and does not exit or trap"
        );
        let written = call["lines"].as_array().expect("the lines");
        assert_eq!(written.len(), 1, "CL-48: call {at} writes one answer");
        held(at, written[0].as_str().expect("a line"), "WASI instance");
    }
    let fresh_project = copy(&example);
    for (at, (step, request)) in steps.iter().zip(&lines).enumerate() {
        write(&fresh_project.root, &step.edits);
        let (exit, stdout, stderr) = serve_wasi(&module, &host, &fresh_project.root, request);
        assert_eq!(
            exit, 0,
            "CL-48: request {at}: a fresh instance exits 0: {stderr}"
        );
        assert_eq!(
            without_timing(stdout.trim_end_matches('\n')).0,
            fresh[at],
            "CL-48: request {at}: a fresh WASI instance answers as the native process does"
        );
    }
    eprintln!(
        "CL-48: {} requests are answered alike by fresh processes, one kept process, fresh WASI instances, and one kept WASI instance; the kept instance holds {} pages after its last call",
        steps.len(),
        calls[steps.len() - 1]["pages"]
    );
}

/// The linear memory a kept WASI instance of `serve` may hold while it
/// answers the check and the projection of a project (§8.3): 224 MiB, in
/// pages of 64 KiB. Measured on the production example: the instance starts
/// at 118 MiB (the 80 MiB WASI stack and 37.6 MiB of embedded data), and its
/// first request takes the language-1.2 compiler-semantics label, whose
/// 47.4 MiB message the certified BLAKE3 package copies whole, 2 x 47.4 MiB
/// in all, for 3419 pages (213.7 MiB); every later request holds the same.
const KEPT_PAGES: u64 = 224 * 16;

/// CL-49.
#[allow(clippy::too_many_lines)]
pub(crate) fn serve_memory_budget() {
    if !wasi_backed("CL-49") {
        return;
    }
    let example = support::repo_root().join("examples/production");
    let params = serde_json::json!({
        "request": serde_json::from_str::<serde_json::Value>(&projection_request(&[(
            "Production.Main.sumAll",
            "sum_all",
            &["rust-std"],
        )]))
        .expect("a request")
    });
    // A save: `Main` with one more definition, a different one each time,
    // and then the same files asked about again.
    let saves = 8;
    let main = std::fs::read_to_string(example.join("src/Main.lex.tex").as_std_path())
        .expect("an example file");
    assert!(
        main.contains("\\end{semanticmodule}"),
        "CL-49: `Main` is a semantic module"
    );
    let saved = |save: usize| {
        main.replacen(
            "\\end{semanticmodule}",
            &format!(
                "\ndefinition{{name: BudgetProbe{save}, parameters: [s : Nat], result: Prop, body: (s <= {save})}}\n\\end{{semanticmodule}}"
            ),
            1,
        )
    };
    // The requests: the example twice, then each save twice. Each is also
    // asked of a process of its own, natively.
    let mut steps: Vec<serde_json::Value> = Vec::new();
    let mut fresh: Vec<String> = Vec::new();
    for at in 0..=saves {
        let project = copy(&example);
        let edits = if at == 0 {
            Vec::new()
        } else {
            let text = saved(at);
            std::fs::write(project.root.join("src/Main.lex.tex").as_std_path(), &text)
                .expect("write");
            vec![("src/Main.lex.tex".to_owned(), text)]
        };
        let line = serve_request(&labels(&project.root), &[RESULT, PROJECTION], &params, "m");
        let answer = serve_one(&project.root, &line);
        let stated = serve_answer("CL-49", &answer);
        assert_eq!(
            stated["facets"].as_array().map(Vec::len),
            Some(2),
            "CL-49: request {at}: the check and the projection are answered: {stated}"
        );
        for edits in [edits, Vec::new()] {
            steps.push(serde_json::json!({"edits": edits, "request": line}));
            fresh.push(answer.clone());
        }
    }

    let module = build();
    let (scratch, _host) = serve_host("lexlean-wasi-budget-");
    let kept_host = Utf8PathBuf::from_path_buf(scratch.path().join("kept.mjs")).expect("utf8 path");
    std::fs::write(kept_host.as_std_path(), KEPT_HOST).expect("write the kept host");
    let steps_path =
        Utf8PathBuf::from_path_buf(scratch.path().join("steps.json")).expect("utf8 path");
    std::fs::write(
        steps_path.as_std_path(),
        serde_json::Value::from(steps).to_string(),
    )
    .expect("write the steps");
    let on_wasi = copy(&example);
    let output = Command::new("node")
        .args(["--no-warnings", "--no-turbo-fast-api-calls"])
        .arg(kept_host.as_str())
        .arg(module.as_str())
        .arg(on_wasi.root.as_str())
        .arg(scratch.path())
        .arg(steps_path.as_str())
        .output()
        .expect("node runs");
    assert!(
        output.status.success(),
        "CL-49: the kept instance runs: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("the report");
    let calls = report["calls"].as_array().expect("the calls");
    assert_eq!(calls.len(), fresh.len(), "CL-49: one call for each request");
    let mut pages: Vec<u64> = Vec::new();
    for (at, (call, expected)) in calls.iter().zip(&fresh).enumerate() {
        assert_eq!(
            (&call["returned"], &call["exits"]),
            (&serde_json::json!(0), &serde_json::json!(0)),
            "CL-49: call {at} returns 0, and does not exit or trap"
        );
        assert_eq!(
            call["lines"],
            serde_json::json!([expected]),
            "CL-49: call {at} of the kept instance writes the one answer a fresh process gives"
        );
        let held = call["pages"].as_u64().expect("a count of pages");
        assert!(
            held <= KEPT_PAGES,
            "CL-49: after call {at} the kept instance holds {held} pages of linear memory, more than the {KEPT_PAGES} of 224 MiB"
        );
        pages.push(held);
    }
    // What the instance holds after the first save and its repeat is what
    // it holds after the last: nothing a save allocates outlives the answers
    // and checks `serve` keeps, which are the most recent few.
    let settled = pages[3];
    let last = pages[pages.len() - 1];
    assert_eq!(
        last, settled,
        "CL-49: the kept instance holds after its last save the pages it held after its first: {pages:?}"
    );
    eprintln!(
        "CL-49: a kept instance holds {} pages after its first answer and {last} after {saves} saves, of {KEPT_PAGES} allowed",
        pages[0]
    );
}

/// The states of the models example a kept `serve` is asked about in CL-50,
/// as the files that differ from the example: the example twice, the body
/// of a definition `Flows` reads changed in `Ledger`, a definition added to
/// `Ledger`, the body of a definition changed in `Glyphs`, a definition
/// added to `Glyphs`, a definition `Policy` reads renamed in `Triage`, the
/// body in `Ledger` again, and a definition added to `Session`.
fn cutoff_state(example: &Utf8Path, state: usize) -> Vec<(String, String)> {
    let read = |path: &str| {
        std::fs::read_to_string(example.join(path).as_std_path()).expect("an example file")
    };
    let replaced = |path: &str, from: &str, to: &str| {
        let text = read(path);
        assert!(text.contains(from), "CL-50: `{path}` holds `{from}`");
        (path.to_owned(), text.replacen(from, to, 1))
    };
    let added = |path: &str, name: &str| {
        replaced(
            path,
            "\\end{semanticmodule}",
            &format!(
                "\ndefinition{{name: {name}, parameters: [s : Nat], result: Prop, body: (s <= 1)}}\n\\end{{semanticmodule}}"
            ),
        )
    };
    let ledger_body = || {
        replaced(
            "src/Ledger.lex.tex",
            "body: (s <=? 100)",
            "body: (s <=? 101)",
        )
    };
    match state {
        0 | 1 => Vec::new(),
        2 | 7 => vec![ledger_body()],
        3 => vec![added("src/Ledger.lex.tex", "LedgerProbe")],
        4 => vec![replaced(
            "src/Glyphs.lex.tex",
            "| Glyph.g0 => 6",
            "| Glyph.g0 => 7",
        )],
        5 => vec![added("src/Glyphs.lex.tex", "GlyphProbe")],
        6 => vec![replaced(
            "src/Triage.lex.tex",
            "name: isRoutine,",
            "name: isRoutineRenamed,",
        )],
        _ => vec![added("src/Session.lex.tex", "SessionProbe")],
    }
}

/// The modules each state of CL-50 links again in one kept process, both
/// facets together: every module once, none for the repeat, `Ledger` and
/// `Main`, which has production roots and reads every module before it;
/// `Ledger`, `Flows`, which imports it, and `Main`; `Ledger` and `Flows`
/// for the definition that went, `Glyphs`, and `Main`; `Glyphs`, the two
/// modules that import it, and `Main`; the modules up to `Policy`, which is
/// refused, that changed, and none for the second facet, which shares the
/// refusal (CL-55); `Ledger`, `Triage`,
/// and `Policy` and the modules after it, `Pipeline` and `Main`, which the
/// refused check did not keep; and `Ledger`, `Session`, `Pipeline`, which
/// imports it, and `Main`.
const CUTOFF_LINKED: [u64; 9] = [9, 0, 2, 3, 4, 4, 4, 5, 4];

/// CL-50.
#[allow(clippy::too_many_lines)]
pub(crate) fn serve_interface_cutoff() {
    let example = support::repo_root().join("examples/models");
    let states = CUTOFF_LINKED.len();
    let timed = |files: &std::collections::BTreeMap<String, String>| {
        let mut line: serde_json::Value = serde_json::from_str(&serve_request(
            files,
            &[RESULT, SNAPSHOT],
            &serde_json::json!({}),
            "c",
        ))
        .expect("a request");
        line["timing"] = serde_json::json!(true);
        format!("{line}\n")
    };
    let without_timing = |line: &str| {
        let mut answer = serve_answer("CL-50", line);
        let timing = answer
            .as_object_mut()
            .expect("an answer")
            .remove("timing")
            .expect("times were asked for");
        (answer, timing)
    };
    let linked = |timing: &serde_json::Value| {
        timing
            .as_array()
            .expect("a row for each facet")
            .iter()
            .map(|row| row["modules_checked"].as_u64().expect("a count"))
            .sum::<u64>()
    };

    // Each state asked of a process of its own: the answer every kept
    // process must give.
    let mut lines = Vec::new();
    let mut fresh = Vec::new();
    for state in 0..states {
        let project = copy(&example);
        for (path, text) in cutoff_state(&example, state) {
            std::fs::write(project.root.join(&path).as_std_path(), text).expect("write");
        }
        let line = timed(&labels(&project.root));
        fresh.push(without_timing(&serve_one(&project.root, &line)).0);
        lines.push(line);
    }
    let refused = |state: usize| state == 6;
    for (state, answer) in fresh.iter().enumerate() {
        let result: serde_json::Value =
            serde_json::from_str(answer["facets"][0]["body"].as_str().expect("a body"))
                .expect("a command result");
        assert_eq!(
            result["success"],
            !refused(state),
            "CL-50: state {state}: the check succeeds, or is refused for the name that went: {result}"
        );
    }
    // The body of a definition is not in what a module that imports it
    // links to: `Flows` is the same module over either body in `Ledger`.
    let module = |answer: &serde_json::Value, name: &str| -> serde_json::Value {
        let snapshot: serde_json::Value =
            serde_json::from_str(answer["facets"][1]["body"].as_str().expect("a body"))
                .expect("a semantic snapshot");
        snapshot["modules"]
            .as_array()
            .expect("the modules")
            .iter()
            .find(|module| module["name"] == name)
            .unwrap_or_else(|| panic!("CL-50: the snapshot holds `{name}`"))
            .clone()
    };
    assert_ne!(
        module(&fresh[0], "Ledger"),
        module(&fresh[2], "Ledger"),
        "CL-50: the body changed `Ledger`"
    );
    assert_eq!(
        module(&fresh[0], "Flows"),
        module(&fresh[2], "Flows"),
        "CL-50: `Flows` is the same module over either body"
    );

    // The files of each state after the one before it: what the state
    // before changed is restored, and what this one changes is written.
    let edits = |state: usize| -> Vec<(String, String)> {
        let mut edits: Vec<(String, String)> = cutoff_state(&example, state - 1)
            .into_iter()
            .map(|(path, _)| {
                let original = std::fs::read_to_string(example.join(&path).as_std_path())
                    .expect("an example file");
                (path, original)
            })
            .collect();
        edits.extend(cutoff_state(&example, state));
        edits
    };
    let held = |state: usize, line: &str, host: &str| {
        let (answer, timing) = without_timing(line);
        assert_eq!(
            answer, fresh[state],
            "CL-50: state {state}: a kept {host} answers as a process of its own does"
        );
        assert_eq!(
            linked(&timing),
            CUTOFF_LINKED[state],
            "CL-50: state {state}: the kept {host} links again only what the edit can have changed: {timing}"
        );
    };

    // One process kept across the states.
    let kept_project = copy(&example);
    let root = kept_project.root.clone();
    let steps: Vec<(usize, Box<dyn FnOnce() + '_>)> = (1..states)
        .map(|state| {
            let root = root.clone();
            let edits = edits(state);
            let step: Box<dyn FnOnce() + '_> = Box::new(move || {
                for (path, text) in &edits {
                    std::fs::write(root.join(path).as_std_path(), text).expect("write");
                }
            });
            (state, step)
        })
        .collect();
    let (exit, kept) = serve_native(&kept_project.root, lines.clone(), steps);
    assert_eq!(exit, 0, "CL-50: the kept process ends with 0");
    assert_eq!(kept.len(), states, "CL-50: one answer for each request");
    for (state, line) in kept.iter().enumerate() {
        held(state, line, "process");
    }

    // One kept WASI instance, entered once for each request.
    if !wasi_backed("CL-50") {
        return;
    }
    let wasm = build();
    let (scratch, _host) = serve_host("lexlean-wasi-cutoff-");
    let kept_host = Utf8PathBuf::from_path_buf(scratch.path().join("kept.mjs")).expect("utf8 path");
    std::fs::write(kept_host.as_std_path(), KEPT_HOST).expect("write the kept host");
    let steps_path =
        Utf8PathBuf::from_path_buf(scratch.path().join("steps.json")).expect("utf8 path");
    let run: Vec<serde_json::Value> = lines
        .iter()
        .enumerate()
        .map(|(state, request)| {
            let edits = if state == 0 { Vec::new() } else { edits(state) };
            serde_json::json!({"edits": edits, "request": request})
        })
        .collect();
    std::fs::write(
        steps_path.as_std_path(),
        serde_json::Value::from(run).to_string(),
    )
    .expect("write the steps");
    let on_wasi = copy(&example);
    let output = Command::new("node")
        .args(["--no-warnings", "--no-turbo-fast-api-calls"])
        .arg(kept_host.as_str())
        .arg(wasm.as_str())
        .arg(on_wasi.root.as_str())
        .arg(scratch.path())
        .arg(steps_path.as_str())
        .output()
        .expect("node runs");
    assert!(
        output.status.success(),
        "CL-50: the kept instance runs: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("the report");
    let calls = report["calls"].as_array().expect("the calls");
    assert_eq!(calls.len(), states, "CL-50: one call for each request");
    for (state, call) in calls.iter().enumerate() {
        assert_eq!(
            (&call["returned"], &call["exits"]),
            (&serde_json::json!(0), &serde_json::json!(0)),
            "CL-50: call {state} returns 0, and does not exit or trap"
        );
        let written = call["lines"].as_array().expect("the lines");
        assert_eq!(written.len(), 1, "CL-50: call {state} writes one answer");
        held(state, written[0].as_str().expect("a line"), "WASI instance");
    }
    eprintln!(
        "CL-50: an edit links again the module it changes, the modules that import it when what they read of it changed, and the modules with production roots after it"
    );
}

/// The states of the models example a kept `serve` is asked about in CL-53,
/// as the files that differ from the example: the example, a body changed
/// in `Ledger` with a name `Main` does not have, the name restored, a name
/// `Glyphs` does not have, and the name restored.
fn refusal_state(example: &Utf8Path, state: usize) -> Vec<(String, String)> {
    let read = |path: &str| {
        std::fs::read_to_string(example.join(path).as_std_path()).expect("an example file")
    };
    let refused = |path: &str, name: &str| {
        (
            path.to_owned(),
            read(path).replacen(
                "\\end{semanticmodule}",
                &format!(
                    "\ndefinition{{name: {name}, parameters: [s : Nat], result: Prop, body: (s <= absent)}}\n\\end{{semanticmodule}}"
                ),
                1,
            ),
        )
    };
    let ledger = || {
        let text = read("src/Ledger.lex.tex");
        assert!(
            text.contains("body: (s <=? 100)"),
            "CL-53: `Ledger` holds the body"
        );
        (
            "src/Ledger.lex.tex".to_owned(),
            text.replacen("body: (s <=? 100)", "body: (s <=? 101)", 1),
        )
    };
    match state {
        1 => vec![ledger(), refused("src/Main.lex.tex", "MainRefused")],
        2 => vec![ledger()],
        3 => vec![ledger(), refused("src/Glyphs.lex.tex", "GlyphRefused")],
        4 => vec![ledger()],
        _ => Vec::new(),
    }
}

/// CL-53.
#[allow(clippy::too_many_lines)]
pub(crate) fn serve_refusal_resume() {
    let example = support::repo_root().join("examples/models");
    let states = 5;
    let timed = |files: &std::collections::BTreeMap<String, String>| {
        let mut line: serde_json::Value = serde_json::from_str(&serve_request(
            files,
            &[RESULT, SNAPSHOT],
            &serde_json::json!({}),
            "r",
        ))
        .expect("a request");
        line["timing"] = serde_json::json!(true);
        format!("{line}\n")
    };
    let without_timing = |line: &str| {
        let mut answer = serve_answer("CL-53", line);
        let timing = answer
            .as_object_mut()
            .expect("an answer")
            .remove("timing")
            .expect("times were asked for");
        (answer, timing)
    };
    // The modules each facet's check linked rather than resumed.
    let linked = |timing: &serde_json::Value| -> Vec<u64> {
        timing
            .as_array()
            .expect("a row for each facet")
            .iter()
            .map(|row| row["modules_checked"].as_u64().expect("a count"))
            .collect()
    };

    // Each state asked of a process of its own.
    let mut lines = Vec::new();
    let mut fresh = Vec::new();
    for state in 0..states {
        let project = copy(&example);
        for (path, text) in refusal_state(&example, state) {
            std::fs::write(project.root.join(&path).as_std_path(), text).expect("write");
        }
        let line = timed(&labels(&project.root));
        let (answer, _) = without_timing(&serve_one(&project.root, &line));
        let result: serde_json::Value =
            serde_json::from_str(answer["facets"][0]["body"].as_str().expect("a body"))
                .expect("a command result");
        assert_eq!(
            result["success"],
            state % 2 == 0,
            "CL-53: state {state}: the check succeeds, or is refused for the missing name"
        );
        fresh.push(answer);
        lines.push(line);
    }

    // The files of each state after the one before it.
    let edits = |state: usize| -> Vec<(String, String)> {
        let mut edits: Vec<(String, String)> = refusal_state(&example, state - 1)
            .into_iter()
            .map(|(path, _)| {
                let original = std::fs::read_to_string(example.join(&path).as_std_path())
                    .expect("an example file");
                (path, original)
            })
            .collect();
        edits.extend(refusal_state(&example, state));
        edits
    };
    let held = |state: usize, line: &str, host: &str| {
        let (answer, timing) = without_timing(line);
        assert_eq!(
            answer, fresh[state],
            "CL-53: state {state}: a kept {host} answers as a process of its own does"
        );
        let rows = linked(&timing);
        match state {
            // `Main` is refused: the second facet shares the refusal and
            // links nothing (CL-55).
            1 => assert_eq!(
                rows.get(1),
                Some(&0),
                "CL-53: the second facet shares the refused check: {timing}"
            ),
            // `Main` restored: only `Main` links.
            2 => assert_eq!(
                rows.iter().sum::<u64>(),
                1,
                "CL-53: the fix links only the module that was refused: {timing}"
            ),
            // `Glyphs` is refused: the second facet shares the refusal.
            3 => assert_eq!(
                rows.get(1),
                Some(&0),
                "CL-53: the second facet shares the refused check: {timing}"
            ),
            _ => {}
        }
    };

    // One process kept across the states.
    let kept_project = copy(&example);
    let root = kept_project.root.clone();
    let steps: Vec<(usize, Box<dyn FnOnce() + '_>)> = (1..states)
        .map(|state| {
            let root = root.clone();
            let edits = edits(state);
            let step: Box<dyn FnOnce() + '_> = Box::new(move || {
                for (path, text) in &edits {
                    std::fs::write(root.join(path).as_std_path(), text).expect("write");
                }
            });
            (state, step)
        })
        .collect();
    let (exit, kept) = serve_native(&kept_project.root, lines.clone(), steps);
    assert_eq!(exit, 0, "CL-53: the kept process ends with 0");
    assert_eq!(kept.len(), states, "CL-53: one answer for each request");
    for (state, line) in kept.iter().enumerate() {
        held(state, line, "process");
    }

    // One kept WASI instance, entered once for each request.
    if !wasi_backed("CL-53") {
        return;
    }
    let wasm = build();
    let (scratch, _host) = serve_host("lexlean-wasi-refusal-");
    let kept_host = Utf8PathBuf::from_path_buf(scratch.path().join("kept.mjs")).expect("utf8 path");
    std::fs::write(kept_host.as_std_path(), KEPT_HOST).expect("write the kept host");
    let steps_path =
        Utf8PathBuf::from_path_buf(scratch.path().join("steps.json")).expect("utf8 path");
    let run: Vec<serde_json::Value> = lines
        .iter()
        .enumerate()
        .map(|(state, request)| {
            let edits = if state == 0 { Vec::new() } else { edits(state) };
            serde_json::json!({"edits": edits, "request": request})
        })
        .collect();
    std::fs::write(
        steps_path.as_std_path(),
        serde_json::Value::from(run).to_string(),
    )
    .expect("write the steps");
    let on_wasi = copy(&example);
    let output = Command::new("node")
        .args(["--no-warnings", "--no-turbo-fast-api-calls"])
        .arg(kept_host.as_str())
        .arg(wasm.as_str())
        .arg(on_wasi.root.as_str())
        .arg(scratch.path())
        .arg(steps_path.as_str())
        .output()
        .expect("node runs");
    assert!(
        output.status.success(),
        "CL-53: the kept instance runs: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("the report");
    let calls = report["calls"].as_array().expect("the calls");
    assert_eq!(calls.len(), states, "CL-53: one call for each request");
    for (state, call) in calls.iter().enumerate() {
        assert_eq!(
            (&call["returned"], &call["exits"]),
            (&serde_json::json!(0), &serde_json::json!(0)),
            "CL-53: call {state} returns 0, and does not exit or trap"
        );
        let written = call["lines"].as_array().expect("the lines");
        assert_eq!(written.len(), 1, "CL-53: call {state} writes one answer");
        held(state, written[0].as_str().expect("a line"), "WASI instance");
    }
    eprintln!(
        "CL-53: a refused check keeps the modules before the one it refused, and the next check resumes them"
    );
}

/// CL-55.
#[allow(clippy::too_many_lines)]
pub(crate) fn serve_refusal_shared() {
    let example = support::repo_root().join("examples/models");
    // The example with `Main` refused for a name it does not have, asked
    // twice, then the example again.
    let main = std::fs::read_to_string(example.join("src/Main.lex.tex").as_std_path())
        .expect("an example file");
    let refused_main = main.replacen(
        "\\end{semanticmodule}",
        "\ndefinition{name: MainRefused, parameters: [s : Nat], result: Prop, body: (s <= absent)}\n\\end{semanticmodule}",
        1,
    );
    assert_ne!(refused_main, main, "CL-55: `Main` is a semantic module");
    let state_main = |state: usize| {
        if state < 2 {
            refused_main.clone()
        } else {
            main.clone()
        }
    };
    let states = 3;
    let timed = |files: &std::collections::BTreeMap<String, String>| {
        let mut line: serde_json::Value = serde_json::from_str(&serve_request(
            files,
            &[RESULT, SNAPSHOT],
            &serde_json::json!({}),
            "s",
        ))
        .expect("a request");
        line["timing"] = serde_json::json!(true);
        format!("{line}\n")
    };
    let without_timing = |line: &str| {
        let mut answer = serve_answer("CL-55", line);
        let timing = answer
            .as_object_mut()
            .expect("an answer")
            .remove("timing")
            .expect("times were asked for");
        (answer, timing)
    };
    let shared =
        |state: usize, answer: &serde_json::Value, timing: &serde_json::Value, host: &str| {
            assert_eq!(
                answer["elaborations"], 1,
                "CL-55: state {state}: a {host} computes the answer from one check"
            );
            if state < 2 {
                let rows = timing.as_array().expect("a row for each facet");
                assert_eq!(
                (&rows[1]["checks"], &rows[1]["modules_checked"]),
                (&serde_json::json!(0), &serde_json::json!(0)),
                "CL-55: state {state}: in a {host} the second facet shares the refusal: {timing}"
            );
            }
        };

    // Each state asked of a process of its own.
    let mut lines = Vec::new();
    let mut fresh = Vec::new();
    for state in 0..states {
        let project = copy(&example);
        std::fs::write(
            project.root.join("src/Main.lex.tex").as_std_path(),
            state_main(state),
        )
        .expect("write");
        let line = timed(&labels(&project.root));
        let (answer, timing) = without_timing(&serve_one(&project.root, &line));
        let result: serde_json::Value =
            serde_json::from_str(answer["facets"][0]["body"].as_str().expect("a body"))
                .expect("a command result");
        assert_eq!(
            result["success"],
            state == 2,
            "CL-55: state {state}: the check is refused for the missing name, then succeeds"
        );
        if state < 2 {
            assert_eq!(
                answer["facets"][1],
                serde_json::json!({"media_type": SNAPSHOT, "refused": true}),
                "CL-55: state {state}: the snapshot facet is refused"
            );
        }
        shared(state, &answer, &timing, "process of its own");
        fresh.push(answer);
        lines.push(line);
    }
    let held = |state: usize, line: &str, host: &str| {
        let (answer, timing) = without_timing(line);
        assert_eq!(
            answer, fresh[state],
            "CL-55: state {state}: a kept {host} answers as a process of its own does"
        );
        shared(state, &answer, &timing, host);
    };
    let edit = |state: usize| vec![("src/Main.lex.tex".to_owned(), state_main(state))];

    // One process kept across the states.
    let kept_project = copy(&example);
    let root = kept_project.root.clone();
    std::fs::write(root.join("src/Main.lex.tex").as_std_path(), state_main(0)).expect("write");
    let steps: Vec<(usize, Box<dyn FnOnce() + '_>)> = (1..states)
        .map(|state| {
            let root = root.clone();
            let edits = edit(state);
            let step: Box<dyn FnOnce() + '_> = Box::new(move || {
                for (path, text) in &edits {
                    std::fs::write(root.join(path).as_std_path(), text).expect("write");
                }
            });
            (state, step)
        })
        .collect();
    let (exit, kept) = serve_native(&kept_project.root, lines.clone(), steps);
    assert_eq!(exit, 0, "CL-55: the kept process ends with 0");
    assert_eq!(kept.len(), states, "CL-55: one answer for each request");
    for (state, line) in kept.iter().enumerate() {
        held(state, line, "process");
    }

    // One kept WASI instance, entered once for each request.
    if !wasi_backed("CL-55") {
        return;
    }
    let wasm = build();
    let (scratch, _host) = serve_host("lexlean-wasi-refusal-shared-");
    let kept_host = Utf8PathBuf::from_path_buf(scratch.path().join("kept.mjs")).expect("utf8 path");
    std::fs::write(kept_host.as_std_path(), KEPT_HOST).expect("write the kept host");
    let steps_path =
        Utf8PathBuf::from_path_buf(scratch.path().join("steps.json")).expect("utf8 path");
    let run: Vec<serde_json::Value> = lines
        .iter()
        .enumerate()
        .map(|(state, request)| serde_json::json!({"edits": edit(state), "request": request}))
        .collect();
    std::fs::write(
        steps_path.as_std_path(),
        serde_json::Value::from(run).to_string(),
    )
    .expect("write the steps");
    let on_wasi = copy(&example);
    let output = Command::new("node")
        .args(["--no-warnings", "--no-turbo-fast-api-calls"])
        .arg(kept_host.as_str())
        .arg(wasm.as_str())
        .arg(on_wasi.root.as_str())
        .arg(scratch.path())
        .arg(steps_path.as_str())
        .output()
        .expect("node runs");
    assert!(
        output.status.success(),
        "CL-55: the kept instance runs: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("the report");
    let calls = report["calls"].as_array().expect("the calls");
    assert_eq!(calls.len(), states, "CL-55: one call for each request");
    for (state, call) in calls.iter().enumerate() {
        assert_eq!(
            (&call["returned"], &call["exits"]),
            (&serde_json::json!(0), &serde_json::json!(0)),
            "CL-55: call {state} returns 0, and does not exit or trap"
        );
        let written = call["lines"].as_array().expect("the lines");
        assert_eq!(written.len(), 1, "CL-55: call {state} writes one answer");
        held(state, written[0].as_str().expect("a line"), "WASI instance");
    }
    eprintln!("CL-55: the facets of a refused request share one check");
}
