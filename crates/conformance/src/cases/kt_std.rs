//! The `kt-std` target (§17.13, §24.7): its registry row and descriptor
//! (`PD-15`), and its projection with the full-calculus differential on the
//! JVM (`CL-47`). Kotlin is a language module over the imperative core,
//! printed by the generic printer; it is projected uncertified.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::process::Command;

use lexlean::calculus::{Outcome, OrderingValue, Ty, Value};

use crate::support::{self, P};

/// What prints a value of a rendered file in the form [`canon`] writes: it
/// is spliced into each harness file, in that file's package, because every
/// rendered file carries its own runtime types.
const SHOW: &str = include_str!("kt_std_show.txt");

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
fun list(vararg xs: ULong): sum_all.L<ULong> {
    var out: sum_all.L<ULong> = sum_all.Nil
    for (i in xs.indices.reversed()) out = sum_all.Cons(xs[i], out)
    return out
}
fun deep(): Boolean {
    var values: sum_all.L<ULong> = sum_all.Nil
    for (i in 0 until 3000000) values = sum_all.Cons(1uL, values)
    return try { sum_all.run(values); false } catch (e: StackOverflowError) { true }
}
fun main() {
    val checks = listOf(
        "quadruple_three" to (quadruple.run(3uL) == 12uL),
        "sum_three" to (sum_all.run(list(1uL, 2uL, 3uL)) == 6uL),
        "area_square" to (shape_area.run(3uL, 3uL) == 9uL),
        "checked_sum_none" to (checked_sum.run(4294967295u, 1u).tag == 0),
        "checked_sum_some" to checked_sum.run(2u, 3u).let { it.tag == 1 && it.value == 5u },
        "shape_area_overflow" to (shape_area.run(4294967296uL, 4294967296uL) == null),
        "quadruple_overflow" to (quadruple.run(9223372036854775808uL) == null),
        "halvings_loop" to (halvings.run(1000000uL) == 500000uL),
        "sum_all_recursion_abort" to deep(),
        "sum_all_overflow" to (sum_all.run(list(18446744073709551615uL, 1uL)) == null),
        "head_or_empty" to (head_or.run(head_or.Nil) == 0uL),
        "head_or_first" to (head_or.run(head_or.Cons(7uL, head_or.Nil)) == 7uL),
    )
    for ((name, ok) in checks) println(name + (if (ok) " ok" else " FAILED"))
}
"#;

/// The Kotlin compiler and the JVM: the gate runs on a real compiler, and a
/// host without one fails rather than passing unexercised.
fn tool(name: &str, arguments: &[&str]) -> String {
    let output = Command::new(name)
        .args(arguments)
        .output()
        .unwrap_or_else(|error| panic!("kt-std's gate needs `{name}` on the PATH: {error}"));
    assert!(
        output.status.success(),
        "{name} {arguments:?}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("utf8")
}

/// Compiles `sources` into one jar and runs its `main`, returning what it
/// prints, with the thread stack `stack` when one is given (so a fixture's
/// own recursion fits) and the JVM's default otherwise.
fn compile_and_run(
    directory: &std::path::Path,
    sources: &[String],
    main_class: &str,
    stack: Option<&str>,
) -> String {
    let jar = directory.join("out.jar");
    let jar = jar.to_str().expect("a UTF-8 path");
    let mut arguments: Vec<&str> = sources.iter().map(String::as_str).collect();
    arguments.extend(["-nowarn", "-include-runtime", "-d", jar]);
    tool("kotlinc", &arguments);
    let mut arguments: Vec<&str> = stack.into_iter().collect();
    arguments.extend(["-Xmx1g", "-cp", jar, main_class]);
    run_bounded(directory, &arguments)
}

/// Fixtures per Kotlin compilation in CL-47's differential.
const BATCH: usize = 12;

/// How long the projected program may run: every case here ends in well
/// under a second, so a run past this does not terminate where the
/// interpreter does, and fails rather than holding the machine.
const RUN_LIMIT: std::time::Duration = std::time::Duration::from_secs(120);

/// Runs `java` with `arguments`, killing it at [`RUN_LIMIT`].
fn run_bounded(directory: &std::path::Path, arguments: &[&str]) -> String {
    let out = directory.join("run.out");
    let err = directory.join("run.err");
    let mut child = Command::new("java")
        .args(arguments)
        .stdout(std::fs::File::create(&out).expect("the output file"))
        .stderr(std::fs::File::create(&err).expect("the error file"))
        .spawn()
        .unwrap_or_else(|error| panic!("kt-std's gate needs `java` on the PATH: {error}"));
    let started = std::time::Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("java's status") {
            break status;
        }
        if started.elapsed() > RUN_LIMIT {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "java {arguments:?} ran past {}s: a projected program does not terminate",
                RUN_LIMIT.as_secs()
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    let stdout = std::fs::read_to_string(&out).expect("the output");
    assert!(
        status.success(),
        "java {arguments:?}: {stdout}{}",
        std::fs::read_to_string(&err).unwrap_or_default()
    );
    stdout
}

/// A value in the form the harness's `show` prints it, written from the
/// calculus value alone: nothing of it passes through the rendering.
fn canon(value: &Value, out: &mut String) {
    let number = |class: &str, digits: &str, out: &mut String| {
        let _ = write!(out, "{class}:{digits}");
    };
    match value {
        Value::Unit => out.push_str("unit"),
        Value::Bool { value } => {
            let _ = write!(out, "{value}");
        }
        Value::Nat { value } | Value::U64 { value } => number("ULong", value, out),
        Value::Int { value } | Value::I64 { value } => number("Long", value, out),
        Value::U8 { value } => number("UByte", value, out),
        Value::U16 { value } => number("UShort", value, out),
        Value::U32 { value } => number("UInt", value, out),
        Value::I8 { value } => number("Byte", value, out),
        Value::I16 { value } => number("Short", value, out),
        Value::I32 { value } => number("Int", value, out),
        Value::String { value } => {
            out.push_str("s:");
            for character in value.chars() {
                let _ = write!(out, "{:x}.", u32::from(character));
            }
        }
        Value::Bytes { hex } => {
            let _ = write!(out, "b:{}", hex.to_ascii_lowercase());
        }
        Value::Ordering { value } => out.push_str(match value {
            OrderingValue::Lt => "Int:-1",
            OrderingValue::Eq => "Int:0",
            OrderingValue::Gt => "Int:1",
        }),
        Value::None => out.push_str("none"),
        Value::Some { value } => {
            out.push_str("some(");
            canon(value, out);
            out.push(')');
        }
        Value::Ok { value } => {
            out.push_str("ok(");
            canon(value, out);
            out.push(')');
        }
        Value::Error { value } => {
            out.push_str("err(");
            canon(value, out);
            out.push(')');
        }
        Value::List { items } => {
            out.push('[');
            for item in items {
                canon(item, out);
                out.push(',');
            }
            out.push(']');
        }
        Value::Pair { left, right } => {
            out.push('(');
            canon(left, out);
            out.push(',');
            canon(right, out);
            out.push(')');
        }
        // A closure has no printed form a caller can compare: such an
        // outcome is not observable, as for the other language targets.
        Value::Closure { .. } => out.push_str("closure"),
        Value::Adt {
            constructor,
            fields,
        } => {
            let _ = write!(out, "rec{constructor}(");
            for field in fields {
                canon(field, out);
                out.push(',');
            }
            out.push(')');
        }
    }
}

/// A production request for the example's roots on `targets`.
fn request(roots: &[(&str, &str)], targets: &[&str]) -> String {
    let descriptors = lexlean::api::production::targets().expect("the registered targets");
    let pins: Vec<String> = targets
        .iter()
        .map(|id| {
            let digest = descriptors
                .iter()
                .find(|target| target.id == *id)
                .expect("a registered target")
                .digest;
            format!("{{\"digest\":\"{digest}\",\"id\":\"{id}\"}}")
        })
        .collect();
    let roots: Vec<String> = roots
        .iter()
        .map(|(root, package)| {
            format!(
                "{{\"package\":{{\"name\":\"{package}\",\"version\":\"0.1.0\"}},\"root\":\"{root}\",\"targets\":[{}]}}",
                pins.join(",")
            )
        })
        .collect();
    format!(
        "{{\"roots\":[{}],\"spec\":\"lexlean/production-request/2\"}}\n",
        roots.join(",")
    )
}

/// PD-15.
pub(crate) fn registry() {
    use lexlean::calculus::{kt, language::Language};
    let rows = lexlean::production::registry().expect("the embedded production registry");
    let row = rows
        .targets
        .get("kt-std")
        .expect("PD-15: the registry declares kt-std");
    assert!(row.allocation, "PD-15: kt-std allocates");
    assert_eq!(
        (row.natural_bits, row.integer_bits),
        (64, 64),
        "PD-15: 64-bit representations"
    );
    let rust = rows.targets.get("rust-std").expect("rust-std");
    assert_eq!(
        (row.allocation, row.natural_bits, row.integer_bits),
        (rust.allocation, rust.natural_bits, rust.integer_bits),
        "PD-15: kt-std admits what rust-std admits"
    );

    // The descriptor states the runtime the language module carries and a
    // renderer digest over the printer, the target's module and the module.
    let descriptors = lexlean::api::production::targets().expect("the descriptors");
    let descriptor = descriptors
        .iter()
        .find(|d| d.id == "kt-std")
        .expect("PD-15: a kt-std descriptor");
    let language = Language::embedded(kt::LANGUAGE_PATH).expect("the kt-std language module");
    let mut runtime = language.runtime().join("\n");
    runtime.push('\n');
    assert_eq!(
        descriptor.runtime,
        lexlean::artifact::content_id::Kappa::of(runtime.as_bytes()),
        "PD-15: the runtime"
    );
    assert_eq!(
        descriptor.renderer,
        lexlean::calculus::language::language_target(kt::TARGET)
            .expect("the kt-std row")
            .kappas()
            .expect("the digests")
            .1,
        "PD-15: the renderer"
    );
    assert_ne!(
        descriptor.runtime,
        descriptors
            .iter()
            .find(|d| d.id == "ts-std")
            .expect("ts-std")
            .runtime,
        "PD-15: a runtime of its own"
    );

    // Eligibility: every root's kt-std row is its rust-std row.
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
        let (Some(kt_row), Some(rust_row)) = (rows.get("kt-std"), rows.get("rust-std")) else {
            panic!("PD-15: {} declares kt-std and rust-std", root["root"]);
        };
        let strip = |row: &serde_json::Value| {
            let mut row = row.clone();
            row.as_object_mut().expect("a row").remove("target");
            row
        };
        assert_eq!(
            strip(kt_row),
            strip(rust_row),
            "PD-15: {}: eligible exactly as on rust-std",
            root["root"]
        );
        compared += 1;
    }
    assert_eq!(compared, ROOTS.len(), "PD-15: every root compared");

    // `production build` refuses kt-std before any Lean runs.
    project.write_raw("request.json", &request(&ROOTS[3..4], &["kt-std"]));
    let _guard = support::env_shared();
    let (code, _, stderr) = project.cli(&["production", "build", "--request", "request.json"]);
    assert_ne!(code, 0, "PD-15: build refuses kt-std");
    assert!(
        stderr.contains("LLC0203") && stderr.contains("uncertified"),
        "PD-15: {stderr}"
    );
}

/// The fixture differential of CL-47: every fixture with an observable
/// outcome, rendered on `kt-std`, compiled and run on the JVM, equals the
/// calculus interpreter. It reads no lock, so a defect in the language
/// module is caught by what it prints, not by a stale lock.
#[allow(clippy::too_many_lines)]
fn differential() {
    let dir = support::repo_root().join("compiler/fixtures");
    let fixtures = lexlean::calculus::fixtures(dir.as_std_path()).expect("the fixtures");
    let work = tempfile::tempdir().expect("tempdir");
    // Compiled and run in batches, so the Kotlin compiler stays within its
    // 1 GB heap: one jar and one bounded JVM per batch.
    let mut batches: Vec<(Vec<String>, String)> = Vec::new();
    let mut rendered_count = 0;
    let mut expected: BTreeMap<String, String> = BTreeMap::new();
    let mut refusals: BTreeSet<&str> = BTreeSet::new();
    let mut observable = 0;
    for (index, (name, fixture)) in fixtures.iter().enumerate() {
        let label =
            lexlean::artifact::content_id::Kappa::of(&fixture.program.to_file_bytes()).label();
        let package = format!("fx{index}");
        let rendered =
            lexlean::calculus::kt::render(&fixture.program, fixture.entry, "run", &label, &package);
        let ts = lexlean::calculus::ts::render(&fixture.program, fixture.entry, "run", &label);
        let text = match (rendered, ts) {
            (Ok(text), _) => text,
            (Err(_), Err(_)) => continue,
            (Err(reason), Ok(_)) => {
                panic!("CL-47: {name} renders on ts-std but not on kt-std: {reason}")
            }
        };
        if rendered_count % BATCH == 0 {
            batches.push((Vec::new(), String::from("fun main() {\n")));
        }
        rendered_count += 1;
        let batch = batches.len() - 1;
        let batch_dir = work.path().join(format!("b{batch}"));
        std::fs::create_dir_all(&batch_dir).expect("a batch directory");
        let (sources, main) = batches.last_mut().expect("a batch");
        let types = &fixture.program.functions[fixture.entry as usize].types;
        let literals: Vec<String> = fixture
            .arguments
            .iter()
            .zip(types)
            .map(|(value, ty)| {
                lexlean::calculus::kt::literal(&fixture.program, value, ty)
                    .unwrap_or_else(|reason| panic!("CL-47: {name}: an argument: {reason}"))
            })
            .collect();
        let mut harness = format!(
            "\n// The test's caller, in the projected file, so an argument literal may use its\n// runtime (a text literal outside ASCII calls `cp`).\n{SHOW}fun lexleanCase(): String = try {{ show(run({})) }} catch (e: Throwable) {{ \"threw \" + e }}\n",
            literals.join(", ")
        );
        // An argument outside its type is refused: a text with a lone
        // surrogate, and a record whose tag no constructor has.
        for (kind, bad) in [("text", "\"\\uD800\""), ("record", "Rec(1000000)")] {
            let at = types.iter().position(|ty| match kind {
                "text" => matches!(ty, Ty::String),
                _ => matches!(ty, Ty::Adt { .. }),
            });
            if let (Some(at), false) = (at, refusals.contains(kind)) {
                let mut arguments = literals.clone();
                arguments[at] = bad.to_owned();
                let _ = writeln!(
                    harness,
                    "fun lexleanRefusal(): String = try {{ show(run({})) }} catch (e: IllegalArgumentException) {{ \"refused\" }}",
                    arguments.join(", ")
                );
                let _ = writeln!(main, "    println(\"refusal:{kind}\\t\" + {package}.lexleanRefusal())");
                expected.insert(format!("refusal:{kind}"), "refused".to_owned());
                refusals.insert(kind);
            }
        }
        let want = match &fixture.expected {
            Outcome::Value { value, .. } => {
                let mut text = String::new();
                canon(value, &mut text);
                (!text.contains("closure")).then_some(text)
            }
            Outcome::Overflow { .. } => Some("overflow".to_owned()),
            Outcome::Stuck | Outcome::Exhausted => None,
        };
        let path = batch_dir.join(format!("{package}.kt"));
        std::fs::write(&path, text + &harness).expect("a source file");
        sources.push(path.to_str().expect("a UTF-8 path").to_owned());
        if let Some(want) = want {
            observable += 1;
            let _ = writeln!(main, "    println(\"{name}\\t\" + {package}.lexleanCase())");
            expected.insert(name.clone(), want);
        }
    }
    assert!(
        observable >= 100,
        "CL-47: too few observable fixtures: {observable}"
    );
    assert_eq!(
        refusals.len(),
        2,
        "CL-47: a fixture takes a text and one takes a record: {refusals:?}"
    );
    let mut printed = String::new();
    for (batch, (mut sources, mut main)) in batches.into_iter().enumerate() {
        main.push_str("}\n");
        let batch_dir = work.path().join(format!("b{batch}"));
        let path = batch_dir.join(format!("Batch{batch}.kt"));
        std::fs::write(&path, main).expect("the main file");
        sources.push(path.to_str().expect("a UTF-8 path").to_owned());
        printed.push_str(&compile_and_run(
            &batch_dir,
            &sources,
            &format!("Batch{batch}Kt"),
            Some("-Xss512m"),
        ));
    }
    let mut equal = 0;
    let mut differ = Vec::new();
    for line in printed.lines() {
        let (name, got) = line.split_once('\t').expect("a harness line");
        let want = expected
            .remove(name)
            .unwrap_or_else(|| panic!("CL-47: an unexpected line {line}"));
        if got == want {
            equal += 1;
        } else {
            differ.push(format!("{name}: {got}, the interpreter gives {want}"));
        }
    }
    assert!(differ.is_empty(), "CL-47: {}", differ.join("\n"));
    assert!(expected.is_empty(), "CL-47: no line for {expected:?}");
    assert_eq!(
        equal,
        observable + refusals.len(),
        "CL-47: every observable fixture equals the interpreter"
    );
}

/// CL-47.
#[allow(clippy::too_many_lines)]
pub(crate) fn projection() {
    differential();

    let project = P::copy_example("production");
    project.write_raw("request.json", &request(&ROOTS, &["kt-std"]));
    let run = || {
        let _guard = support::env_shared();
        project.cli(&["production", "project", "--request", "request.json"])
    };
    let first = run();
    assert_eq!(
        first.0, 0,
        "CL-47: the example projects on kt-std: {first:?}"
    );
    let second = run();
    assert_eq!(first.1, second.1, "CL-47: the same bytes on every run");
    let document: serde_json::Value =
        serde_json::from_str(&first.1).expect("the projection is JSON");
    assert_eq!(document["certified"], false, "CL-47: uncertified");

    // Each package holds exactly its three files.
    let out = tempfile::tempdir().expect("tempdir");
    let mut paths: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut sources = Vec::new();
    for file in document["files"].as_array().expect("files") {
        let path = file["path"].as_str().expect("a path");
        let rest = path
            .strip_prefix("packages/kt-std/")
            .expect("CL-47: every file is a kt-std package's");
        let (package, relative) = rest.split_once('/').expect("a package file");
        paths
            .entry(package.to_owned())
            .or_default()
            .insert(relative.to_owned());
        let text = file["text"].as_str().expect("a text");
        let target = out.path().join(rest);
        std::fs::create_dir_all(target.parent().expect("a parent")).expect("a directory");
        std::fs::write(&target, text).expect("a file");
        let manifest = || -> serde_json::Value {
            serde_json::from_str(text).unwrap_or_else(|_| panic!("CL-47: {path} is JSON"))
        };
        if relative == "lexlean-package.json" {
            assert_eq!(
                manifest()["spec"],
                "lexlean/kt-package/1",
                "CL-47: LexLean's manifest"
            );
            assert_eq!(
                manifest()["profile"],
                "kt-std",
                "CL-47: the manifest's target"
            );
        } else if relative == "provenance.json" {
            let provenance = manifest();
            assert_eq!(
                provenance["spec"], "lexlean/kt-provenance/1",
                "CL-47: the provenance"
            );
            assert_eq!(provenance["target"], "kt-std");
            assert_eq!(provenance["certified"], false);
            assert_eq!(provenance["language_version"], "1.9");
        } else {
            assert!(
                text.lines().any(|line| line == format!("package {package}")),
                "CL-47: {path} joins the package {package}"
            );
            sources.push(target.to_str().expect("a UTF-8 path").to_owned());
        }
    }
    for (_, package) in ROOTS {
        let want: BTreeSet<String> = [
            "lexlean-package.json".to_owned(),
            "provenance.json".to_owned(),
            format!("src/commonMain/kotlin/{package}.kt"),
        ]
        .into_iter()
        .collect();
        assert_eq!(paths.get(package), Some(&want), "CL-47: {package}'s files");
    }

    // The example's theorems and boundary cases: the six files compile as
    // one module, each in its own package.
    let script = out.path().join("Theorems.kt");
    std::fs::write(&script, THEOREMS).expect("the script");
    sources.push(script.to_str().expect("a UTF-8 path").to_owned());
    let printed = compile_and_run(out.path(), &sources, "TheoremsKt", None);
    let failed: Vec<&str> = printed
        .lines()
        .filter(|line| !line.ends_with(" ok"))
        .collect();
    assert!(failed.is_empty(), "CL-47: {failed:?}");
    assert_eq!(printed.lines().count(), 12, "CL-47: every check ran");

    // The target's Rust module holds no Kotlin text: the language module does.
    let source = std::fs::read_to_string(
        support::repo_root()
            .join("crates/lexlean/src/calculus/kt.rs")
            .as_std_path(),
    )
    .expect("kt.rs");
    let code: String = source
        .lines()
        .take_while(|line| !line.starts_with("#[cfg(test)]"))
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    for head in ["fun ", "val ", "var ", "when ", "package ", "?: ", "sealed ", "@file"] {
        assert!(
            !code.contains(head),
            "CL-47: kt.rs holds Kotlin text `{head}`"
        );
    }
}
