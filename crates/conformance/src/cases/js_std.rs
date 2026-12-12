//! The `js-std` target (§17.13, §24.7): its registry row and descriptor
//! (`PD-16`), and its projection with the example's theorems and the
//! full-calculus differential on Node.js (`CL-56`). JavaScript is a language
//! module over the imperative core, printed by the generic printer; it is
//! projected uncertified, so what Node.js shows here is evidence, not proof.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::process::Command;

use lexlean::calculus::language::{Language, Printer};
use lexlean::calculus::{js, Outcome, OrderingValue, Ty, Value};

use crate::support::{self, P};

/// The six roots of `examples/production` and their package names.
const ROOTS: [(&str, &str); 6] = [
    ("Production.Main.checkedSum", "checked_sum"),
    ("Production.Main.halvings", "halvings"),
    ("Production.Main.headOr", "head_or"),
    ("Production.Main.quadruple", "quadruple"),
    ("Production.Main.shapeArea", "shape_area"),
    ("Production.Main.sumAll", "sum_all"),
];

/// What prints a value of a projected module in the form [`canon`] writes.
/// JavaScript does not tell a natural from a fixed width at run time, so the
/// form is structural: a number by its digits, an option, a result and a
/// record by their constructor's index and fields.
const SHOW: &str = r#"
const lexleanShow = (x) => {
  if (x === OVERFLOW) return "overflow";
  if (x === undefined) return "unit";
  if (typeof x === "boolean") return String(x);
  if (typeof x === "bigint" || typeof x === "number") return "n:" + String(x);
  if (typeof x === "string") { let o = "s:"; for (const ch of x) o += ch.codePointAt(0).toString(16) + "."; return o; }
  if (x instanceof Uint8Array) return "b:" + Array.from(x, (b) => b.toString(16).padStart(2, "0")).join("");
  if (Array.isArray(x)) return "(" + lexleanShow(x[0]) + "," + lexleanShow(x[1]) + ")";
  if (x === null || "h" in x) { let o = "["; for (let y = x; y !== null; y = y.t) o += lexleanShow(y.h) + ","; return o + "]"; }
  if ("fn" in x) return "closure";
  let o = "rec" + x.c + "(";
  for (let i = 0; ("f" + i) in x; i++) o += lexleanShow(x["f" + i]) + ",";
  return o + ")";
};
"#;

/// The example's own `decide{}` theorems and boundary cases, run on its
/// projected packages: each line prints `name ok` or `name FAILED`.
const THEOREMS: &str = r#"
import { run as checkedSum } from "./checked_sum/src/index.js";
import { run as halvings } from "./halvings/src/index.js";
import { run as headOr } from "./head_or/src/index.js";
import { run as quadruple } from "./quadruple/src/index.js";
import { run as shapeArea } from "./shape_area/src/index.js";
import { run as sumAll } from "./sum_all/src/index.js";
const OVERFLOW = Symbol.for("lexlean.overflow");
const list = (...xs) => xs.reduceRight((t, h) => Object.freeze({ h, t }), null);
const refused = (f) => { try { f(); return false; } catch (e) { return e instanceof TypeError; } };
const deep = () => {
  let values = null;
  for (let i = 0; i < 3000000; i++) values = Object.freeze({ h: 1n, t: values });
  try { sumAll(values); return false; } catch (e) { return e instanceof RangeError; }
};
const checks = [
  ["quadruple_three", quadruple(3n) === 12n],
  ["sum_three", sumAll(list(1n, 2n, 3n)) === 6n],
  ["area_square", shapeArea(3n, 3n) === 9n],
  ["checked_sum_none", checkedSum(4294967295, 1).c === 0],
  ["checked_sum_some", ((r) => r.c === 1 && r.f0 === 5)(checkedSum(2, 3))],
  ["shape_area_overflow", shapeArea(4294967296n, 4294967296n) === OVERFLOW],
  ["quadruple_overflow", quadruple(9223372036854775808n) === OVERFLOW],
  ["halvings_loop", halvings(1000000n) === 500000n],
  ["sum_all_recursion_abort", deep()],
  ["sum_all_overflow", sumAll(list(18446744073709551615n, 1n)) === OVERFLOW],
  ["head_or_empty", headOr(null) === 0n],
  ["head_or_first", headOr(list(7n)) === 7n],
  ["quadruple_refuses_a_number", refused(() => quadruple(3))],
  ["quadruple_refuses_a_negative", refused(() => quadruple(-1n))],
  ["checked_sum_refuses_a_bigint", refused(() => checkedSum(2n, 3))],
  ["sum_all_refuses_a_bad_cell", refused(() => sumAll(Object.freeze({ h: 1n })))],
];
for (const [name, ok] of checks) console.log(name + (ok ? " ok" : " FAILED"));
"#;

/// Node.js: the gate runs the projected modules on a real engine, and a host
/// without one fails rather than passing unexercised.
fn node(directory: &std::path::Path, script: &str) -> String {
    let output = Command::new("node")
        .arg(script)
        .current_dir(directory)
        .output()
        .unwrap_or_else(|error| panic!("js-std's gate needs `node` on the PATH: {error}"));
    let stdout = String::from_utf8(output.stdout).expect("utf8");
    assert!(
        output.status.success(),
        "node {script}: {stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

/// A value in the form `SHOW` prints.
fn canon(value: &Value, out: &mut String) {
    let record = |tag: usize, fields: &[&Value], out: &mut String| {
        let _ = write!(out, "rec{tag}(");
        for field in fields {
            canon(field, out);
            out.push(',');
        }
        out.push(')');
    };
    match value {
        Value::Unit => out.push_str("unit"),
        Value::Bool { value } => {
            let _ = write!(out, "{value}");
        }
        Value::Nat { value }
        | Value::U64 { value }
        | Value::Int { value }
        | Value::I64 { value }
        | Value::U8 { value }
        | Value::U16 { value }
        | Value::U32 { value }
        | Value::I8 { value }
        | Value::I16 { value }
        | Value::I32 { value } => {
            let _ = write!(out, "n:{value}");
        }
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
            OrderingValue::Lt => "n:-1",
            OrderingValue::Eq => "n:0",
            OrderingValue::Gt => "n:1",
        }),
        Value::None => record(0, &[], out),
        Value::Some { value } => record(1, &[value], out),
        Value::Ok { value } => record(0, &[value], out),
        Value::Error { value } => record(1, &[value], out),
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
        Value::Closure { .. } => out.push_str("closure"),
        Value::Adt {
            constructor,
            fields,
        } => {
            let fields: Vec<&Value> = fields.iter().collect();
            record(*constructor as usize, &fields, out);
        }
    }
}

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

/// `PD-16`: the registry row, its descriptor, eligibility equal to
/// `rust-std`'s, and the refused build.
pub(crate) fn registry() {
    let rows = lexlean::production::registry().expect("the embedded production registry");
    let row = rows
        .targets
        .get(js::TARGET)
        .expect("PD-16: the registry declares js-std");
    let rust = rows.targets.get("rust-std").expect("rust-std");
    assert_eq!(
        (row.allocation, row.natural_bits, row.integer_bits),
        (true, 64, 64),
        "PD-16: js-std allocates, with 64-bit representations"
    );
    assert_eq!(
        (row.allocation, row.natural_bits, row.integer_bits),
        (rust.allocation, rust.natural_bits, rust.integer_bits),
        "PD-16: js-std admits what rust-std admits"
    );

    let descriptors = lexlean::api::production::targets().expect("the descriptors");
    let descriptor = descriptors
        .iter()
        .find(|d| d.id == js::TARGET)
        .expect("PD-16: a js-std descriptor");
    let language = Language::embedded(js::LANGUAGE_PATH).expect("the js-std language module");
    let mut runtime = language.runtime().join("\n");
    runtime.push('\n');
    assert_eq!(
        descriptor.runtime,
        lexlean::artifact::content_id::Kappa::of(runtime.as_bytes()),
        "PD-16: the runtime is the language module's"
    );
    assert_eq!(
        descriptor.renderer,
        js::descriptor_kappas().expect("the digests").1,
        "PD-16: the renderer"
    );
    let ts = descriptors
        .iter()
        .find(|d| d.id == "ts-std")
        .expect("ts-std");
    assert_ne!(
        (descriptor.runtime, descriptor.renderer),
        (ts.runtime, ts.renderer),
        "PD-16: a runtime and a renderer of its own"
    );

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
        let (Some(js_row), Some(rust_row)) = (rows.get(js::TARGET), rows.get("rust-std")) else {
            panic!("PD-16: {} declares js-std and rust-std", root["root"]);
        };
        let strip = |row: &serde_json::Value| {
            let mut row = row.clone();
            row.as_object_mut().expect("a row").remove("target");
            row
        };
        assert_eq!(
            strip(js_row),
            strip(rust_row),
            "PD-16: {}: eligible exactly as on rust-std",
            root["root"]
        );
        compared += 1;
    }
    assert_eq!(compared, ROOTS.len(), "PD-16: every root compared");

    project.write_raw("request.json", &request(&ROOTS[3..4], &[js::TARGET]));
    let _guard = support::env_shared();
    let (code, _, stderr) = project.cli(&["production", "build", "--request", "request.json"]);
    assert_ne!(code, 0, "PD-16: build refuses js-std");
    assert!(stderr.contains("LLC0203"), "PD-16: {stderr}");
}

/// Every committed calculus fixture rendered on `js-std` and run on Node.js:
/// each whose interpreter outcome is a value (closures aside) or overflow
/// gives that outcome, and an argument outside its type is refused.
#[allow(clippy::too_many_lines)]
fn differential() {
    let dir = support::repo_root().join("compiler/fixtures");
    let fixtures = lexlean::calculus::fixtures(dir.as_std_path()).expect("the fixtures");
    let language = Language::embedded(js::LANGUAGE_PATH).expect("the js-std language module");
    let work = tempfile::tempdir().expect("tempdir");
    let mut main = String::from(
        "import { Worker, isMainThread } from \"node:worker_threads\";\n\
         if (isMainThread) {\n  new Worker(new URL(import.meta.url), { resourceLimits: { stackSizeMb: 1024 } });\n} else {\n",
    );
    let mut expected: BTreeMap<String, String> = BTreeMap::new();
    let mut refusals: Vec<&str> = Vec::new();
    let mut observable = 0;
    for (index, (name, fixture)) in fixtures.iter().enumerate() {
        let label =
            lexlean::artifact::content_id::Kappa::of(&fixture.program.to_file_bytes()).label();
        let rendered = js::render(&fixture.program, fixture.entry, "run", &label);
        let ts = lexlean::calculus::ts::render(&fixture.program, fixture.entry, "run", &label);
        let mut text = match (rendered, ts) {
            (Ok(text), _) => text,
            (Err(_), Err(_)) => continue,
            (Err(reason), Ok(_)) => {
                panic!("CL-56: {name} renders on ts-std but not on js-std: {reason}")
            }
        };
        let core = lexlean::calculus::imperative::lower(&fixture.program).expect("lowers");
        let printer = Printer::new(language, &core);
        let types = &fixture.program.functions[fixture.entry as usize].types;
        let literals: Vec<String> = fixture
            .arguments
            .iter()
            .zip(types)
            .map(|(value, ty)| {
                printer
                    .literal_text(value, ty)
                    .unwrap_or_else(|reason| panic!("CL-56: {name}: an argument: {reason}"))
            })
            .collect();
        text.push_str(SHOW);
        let _ = writeln!(
            text,
            "export const lexleanCase = () => {{ try {{ return lexleanShow(run({})); }} catch (e) {{ return \"threw \" + e; }} }};",
            literals.join(", ")
        );
        let module = format!("fx{index}.mjs");
        for (kind, bad) in [("text", "\"\\uD800\""), ("record", "Object.freeze({ c: 1000000 })")] {
            let at = types.iter().position(|ty| match kind {
                "text" => matches!(ty, Ty::String),
                _ => matches!(ty, Ty::Adt { .. }),
            });
            if let (Some(at), false) = (at, refusals.contains(&kind)) {
                let mut arguments = literals.clone();
                arguments[at] = bad.to_owned();
                let _ = writeln!(
                    text,
                    "export const lexleanRefusal = () => {{ try {{ run({}); return \"accepted\"; }} catch (e) {{ return e instanceof TypeError ? \"refused\" : \"threw \" + e; }} }};",
                    arguments.join(", ")
                );
                let _ = writeln!(
                    main,
                    "  console.log(\"refusal:{kind}\\t\" + (await import(\"./{module}\")).lexleanRefusal());"
                );
                expected.insert(format!("refusal:{kind}"), "refused".to_owned());
                refusals.push(kind);
            }
        }
        std::fs::write(work.path().join(&module), text).expect("a module");
        let want = match &fixture.expected {
            Outcome::Value { value, .. } => {
                let mut text = String::new();
                canon(value, &mut text);
                (!text.contains("closure")).then_some(text)
            }
            Outcome::Overflow { .. } => Some("overflow".to_owned()),
            Outcome::Stuck | Outcome::Exhausted => None,
        };
        if let Some(want) = want {
            observable += 1;
            let _ = writeln!(
                main,
                "  console.log(\"{name}\\t\" + (await import(\"./{module}\")).lexleanCase());"
            );
            expected.insert(name.clone(), want);
        }
    }
    main.push_str("}\n");
    assert!(
        observable >= 100,
        "CL-56: too few observable fixtures: {observable}"
    );
    assert_eq!(
        refusals.len(),
        2,
        "CL-56: a fixture takes a text and one takes a record: {refusals:?}"
    );
    std::fs::write(work.path().join("main.mjs"), main).expect("the main module");
    let printed = node(work.path(), "main.mjs");
    let mut equal = 0;
    let mut differ = Vec::new();
    for line in printed.lines() {
        let (name, got) = line.split_once('\t').expect("a harness line");
        let want = expected
            .remove(name)
            .unwrap_or_else(|| panic!("CL-56: an unexpected line {line}"));
        if got == want {
            equal += 1;
        } else {
            differ.push(format!("{name}: {got}, the interpreter gives {want}"));
        }
    }
    assert!(differ.is_empty(), "CL-56: {}", differ.join("\n"));
    assert!(expected.is_empty(), "CL-56: no line for {expected:?}");
    assert_eq!(
        equal,
        observable + refusals.len(),
        "CL-56: every observable fixture equals the interpreter"
    );
}

/// `CL-56`: the projection, its packages, the example's theorems on Node.js,
/// and the differential.
#[allow(clippy::too_many_lines)]
pub(crate) fn projection() {
    differential();

    let project = P::copy_example("production");
    project.write_raw("request.json", &request(&ROOTS, &[js::TARGET]));
    let run = || {
        let _guard = support::env_shared();
        project.cli(&["production", "project", "--request", "request.json"])
    };
    let first = run();
    assert_eq!(first.0, 0, "CL-56: the projection answers: {}", first.2);
    assert_eq!(first, run(), "CL-56: a second projection gives the same bytes");
    let projection: serde_json::Value =
        serde_json::from_str(&first.1).expect("CL-56: the projection is JSON");
    let files = projection["files"].as_array().expect("files");
    let work = tempfile::tempdir().expect("tempdir");
    for (_, package) in ROOTS {
        let prefix = format!("packages/{}/{package}/", js::TARGET);
        let mut held: Vec<String> = Vec::new();
        for file in files {
            let path = file["path"].as_str().expect("a path");
            let Some(inner) = path.strip_prefix(&prefix) else {
                continue;
            };
            held.push(inner.to_owned());
            let text = file["text"].as_str().expect("a text file");
            let target = work.path().join(package).join(inner);
            std::fs::create_dir_all(target.parent().expect("a parent")).expect("a directory");
            std::fs::write(target, text).expect("a file");
        }
        held.sort();
        assert_eq!(
            held,
            ["lexlean-package.json", "package.json", "src/index.js"],
            "CL-56: {package}: the package's files"
        );
        let read = |inner: &str| {
            std::fs::read_to_string(work.path().join(package).join(inner)).expect("a file")
        };
        let npm: serde_json::Value = serde_json::from_str(&read("package.json")).expect("JSON");
        assert_eq!(
            (
                npm["type"].as_str(),
                npm["private"].as_bool(),
                npm["exports"].as_str()
            ),
            (Some("module"), Some(true), Some("./src/index.js")),
            "CL-56: {package}: a private ES module"
        );
        assert!(
            npm.get("dependencies").is_none(),
            "CL-56: {package}: no dependencies"
        );
        let manifest = read("lexlean-package.json");
        let parsed: lexlean::calculus::rust::package::Manifest =
            serde_json::from_str(&manifest).expect("CL-56: LexLean's manifest");
        assert_eq!(parsed.spec, "lexlean/js-package/1", "CL-56: {package}");
        assert_eq!(
            manifest.as_bytes(),
            parsed.to_file_bytes().expect("serializes").as_slice(),
            "CL-56: {package}: the canonical manifest"
        );
        let module = read("src/index.js");
        assert!(
            module.starts_with("// LexLean js-std rendering (uncertified) of the program "),
            "CL-56: {package}: the module's header"
        );
        assert!(
            module.contains("export function run("),
            "CL-56: {package}: the export"
        );
    }
    std::fs::write(work.path().join("theorems.mjs"), THEOREMS).expect("the theorems");
    let printed = node(work.path(), "theorems.mjs");
    let lines: Vec<&str> = printed.lines().collect();
    assert_eq!(lines.len(), 16, "CL-56: every check printed: {printed}");
    assert!(
        lines.iter().all(|line| line.ends_with(" ok")),
        "CL-56: {printed}"
    );

    // The language's text is the module's data: js.rs holds none of it.
    let source = include_str!("../../../lexlean/src/calculus/js.rs");
    let language = Language::embedded(js::LANGUAGE_PATH).expect("the js-std language module");
    for line in language.runtime() {
        assert!(
            line.len() < 12 || !source.contains(line.as_str()),
            "CL-56: js.rs holds the runtime line {line}"
        );
    }
    assert!(
        !source.contains("export function"),
        "CL-56: js.rs holds JavaScript text"
    );
}
