//! The `c-core` target (CL-43): the C language module over the imperative
//! core, projected uncertified, held to a no-undefined-behaviour C11 subset by
//! two compilers, the undefined-behaviour sanitizer, a freestanding link, the
//! interpreter's outcomes, and planted defects.

use std::process::Command;

use camino::{Utf8Path, Utf8PathBuf};
use lexlean::calculus::language::{embedded_bytes, Language, Printer, C_PATH};
use lexlean::calculus::{c, fixtures, Adt, Fixture, Outcome, Ty};

use crate::support::{self, P};

const COMPILERS: [&str; 2] = ["gcc", "clang"];
const LEVELS: [&str; 2] = ["-O0", "-O2"];

/// Are gcc and clang here? On the normative host both must be; on any other
/// host the case says it did not run, never passes vacuously (§8.3).
fn c_backed(id: &str) -> bool {
    let found: Vec<bool> = COMPILERS
        .iter()
        .map(|cc| {
            Command::new(cc)
                .arg("--version")
                .output()
                .is_ok_and(|output| output.status.success())
        })
        .collect();
    if found.iter().all(|present| *present) {
        return true;
    }
    assert!(
        !support::normative_host(),
        "{id}: the normative host (Linux x86-64) must have gcc and clang (found: {found:?}); this case never passes vacuously here (§8.3)"
    );
    eprintln!("{id}: no gcc or no clang on this host; nothing was run (§8.3)");
    false
}

fn flags() -> Vec<&'static str> {
    c::FLAGS.split(' ').collect()
}

/// Compiles `sources` with `cc` at `level` under the flags and the
/// undefined-behaviour sanitizer into `out` (an object when `object`).
fn compile(
    cc: &str,
    level: &str,
    sources: &[&Utf8Path],
    include: Option<&Utf8Path>,
    out: &Utf8Path,
    object: bool,
) -> Result<(), String> {
    let mut command = Command::new(cc);
    command
        .args(flags())
        .arg(level)
        .args(["-fsanitize=undefined", "-fno-sanitize-recover=all"]);
    if let Some(dir) = include {
        command.arg("-I").arg(dir.as_str());
    }
    if object {
        command.arg("-c");
    }
    command
        .args(sources.iter().map(|source| source.as_str()))
        .arg("-o")
        .arg(out.as_str());
    let output = command.output().map_err(|error| format!("{cc}: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{cc} {level}: {}",
            String::from_utf8_lossy(&output.stderr)
                .lines()
                .take(6)
                .collect::<Vec<_>>()
                .join("\n")
        ))
    }
}

fn run(binary: &Utf8Path) -> String {
    let output = Command::new(binary.as_str())
        .output()
        .expect("a compiled program runs");
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// A C expression that holds when `a` and `b`, both of `ty`, are equal. It
/// knows the module's field names: harness, not printer.
fn equal(a: &str, b: &str, ty: &Ty, adts: &[Adt]) -> Option<String> {
    Some(match ty {
        Ty::Unit => "1".to_owned(),
        Ty::Bool | Ty::Nat | Ty::Int | Ty::Fixed { .. } | Ty::Ordering => format!("({a} == {b})"),
        Ty::Option { value } => {
            let inner = equal(&format!("{a}.value"), &format!("{b}.value"), value, adts)?;
            format!("({a}.some == {b}.some && (!{a}.some || {inner}))")
        }
        Ty::Result { ok, error } => {
            let o = equal(&format!("{a}.ok"), &format!("{b}.ok"), ok, adts)?;
            let e = equal(&format!("{a}.error"), &format!("{b}.error"), error, adts)?;
            format!("({a}.is_error == {b}.is_error && ({a}.is_error ? {e} : {o}))")
        }
        Ty::Pair { left, right } => {
            let l = equal(&format!("{a}.fst"), &format!("{b}.fst"), left, adts)?;
            let r = equal(&format!("{a}.snd"), &format!("{b}.snd"), right, adts)?;
            format!("({l} && {r})")
        }
        Ty::Adt { index } => {
            let mut cases = String::from("1");
            for (tag, fields) in adts
                .get(usize::try_from(*index).ok()?)?
                .constructors
                .iter()
                .enumerate()
                .rev()
            {
                let mut all = String::from("1");
                for (at, field) in fields.iter().enumerate() {
                    let eq = equal(
                        &format!("{a}.u.c{tag}.f{at}"),
                        &format!("{b}.u.c{tag}.f{at}"),
                        field,
                        adts,
                    )?;
                    all = format!("{all} && {eq}");
                }
                cases = format!("({a}.tag == {tag} ? ({all}) : {cases})");
            }
            format!("({a}.tag == {b}.tag && {cases})")
        }
        Ty::String | Ty::Bytes | Ty::List { .. } | Ty::Fn { .. } => return None,
    })
}

/// A `main` that runs the fixture's arguments through the export `run` and
/// checks its expected outcome; `None` when the outcome is not one C can
/// state (stuck, exhausted, or a value of a type the harness cannot compare).
fn harness(language: &Language, fixture: &Fixture) -> Option<String> {
    let core = c::lower(&fixture.program).ok()?;
    let printer = Printer::new(language, &core);
    let root = fixture
        .program
        .functions
        .get(usize::try_from(fixture.entry).ok()?)?;
    let fallible = core
        .functions
        .get(usize::try_from(fixture.entry).ok()?)?
        .fallible;
    let args: Vec<String> = fixture
        .arguments
        .iter()
        .zip(&root.types)
        .map(|(value, ty)| printer.literal_text(value, ty).ok())
        .collect::<Option<_>>()?;
    let check = match &fixture.expected {
        Outcome::Value { value, .. } => {
            let expected = printer.literal_text(value, &root.result).ok()?;
            let got = if fallible { "r.value.value" } else { "r.value" };
            let eq = equal(
                got,
                &format!("({expected})"),
                &root.result,
                &fixture.program.adts,
            )?;
            if fallible {
                format!("!r.value.overflow && {eq}")
            } else {
                eq
            }
        }
        Outcome::Overflow { .. } if fallible => "r.value.overflow".to_owned(),
        Outcome::Overflow { .. } | Outcome::Stuck | Outcome::Exhausted => return None,
    };
    Some(format!(
        "#include <stdio.h>\nint main(void) {{\n  const run_result r = run({});\n  if (!r.refused && {check}) {{ puts(\"pass\"); return 0; }}\n  puts(\"FAIL\");\n  return 1;\n}}\n",
        args.join(", ")
    ))
}

/// What one module made of the fixtures.
#[derive(Default)]
struct Sweep {
    printed: usize,
    run: usize,
    /// Fixtures that failed: compile errors under the flags, or a wrong outcome.
    failed: Vec<String>,
    refused: Vec<(String, String)>,
}

/// Prints every fixture with `language`, compiles each under the flags with
/// `compilers` at `levels`, and runs those with a checked outcome.
fn sweep(
    language: &Language,
    fixtures: &[(String, Fixture)],
    dir: &Utf8Path,
    compilers: &[&str],
    levels: &[&str],
) -> Sweep {
    let mut out = Sweep::default();
    for (name, fixture) in fixtures {
        let text = match c::render_with(
            language,
            &fixture.program,
            fixture.entry,
            "run",
            "blake3:case",
        ) {
            Ok(text) => text,
            Err(reason) => {
                out.refused.push((name.clone(), reason));
                continue;
            }
        };
        out.printed += 1;
        let main = harness(language, fixture);
        let source = dir.join(format!("{name}.c"));
        std::fs::write(
            &source,
            format!("{text}{}", main.clone().unwrap_or_default()),
        )
        .expect("write the fixture's C");
        let binary = dir.join(name);
        'builds: for cc in compilers {
            for level in levels {
                if let Err(error) = compile(cc, level, &[&source], None, &binary, main.is_none()) {
                    out.failed.push(format!("{name}: {error}"));
                    break 'builds;
                }
                if main.is_some() {
                    let said = run(&binary);
                    if said.trim() != "pass" {
                        out.failed.push(format!(
                            "{name}: {cc} {level}: {}",
                            said.lines().take(3).collect::<Vec<_>>().join(" | ")
                        ));
                        break 'builds;
                    }
                }
            }
        }
        if main.is_some() {
            out.run += 1;
        }
    }
    out
}

/// The production example, which declares `c-core` on its four roots that
/// need no allocation, and the projection of those roots.
fn production_packages(dir: &Utf8Path) -> (P, Vec<(String, String)>) {
    let project = P::copy_example("production");
    let main = project.read_raw("src/Main.lex.tex");
    let declared = main
        .lines()
        .filter(|line| line.contains("production: {") && line.contains("c-core"))
        .count();
    assert_eq!(
        declared, 4,
        "CL-43: the example declares c-core on its four no-allocation roots"
    );
    let (exit, targets, stderr) = project.cli(&["production", "targets"]);
    assert_eq!(exit, 0, "CL-43: production targets: {stderr}");
    let targets: serde_json::Value =
        serde_json::from_str(&targets).expect("the descriptor document");
    let descriptor = targets["targets"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["id"] == c::TARGET))
        .expect("CL-43: the descriptor document lists c-core")
        .clone();
    assert_eq!(
        descriptor["allocation"], false,
        "CL-43: c-core allocates nothing"
    );
    let roots = ["checkedSum", "halvings", "quadruple", "shapeArea"];
    let request = serde_json::json!({
        "spec": "lexlean/production-request/2",
        "roots": roots.iter().map(|root| serde_json::json!({
            "root": format!("Production.Main.{root}"),
            "package": {"name": root.to_lowercase(), "version": "1.0.0"},
            "targets": [{"id": c::TARGET, "digest": descriptor["digest"]}],
        })).collect::<Vec<_>>(),
    });
    project.write("c-core.json", &request.to_string());
    let (exit, first, stderr) = project.cli(&["production", "project", "--request", "c-core.json"]);
    assert_eq!(
        exit, 0,
        "CL-43: production project answers c-core: {stderr}"
    );
    let (_, second, _) = project.cli(&["production", "project", "--request", "c-core.json"]);
    assert_eq!(
        first, second,
        "CL-43: a second projection is the same bytes"
    );
    let document: serde_json::Value =
        serde_json::from_str(&first).expect("the projection document");
    assert_eq!(
        document["certified"], false,
        "CL-43: the projection certifies nothing"
    );
    let files: Vec<(String, String)> = document["files"]
        .as_array()
        .expect("the projection's files")
        .iter()
        .map(|file| {
            (
                file["path"].as_str().unwrap_or_default().to_owned(),
                file["text"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    for root in roots {
        let package = root.to_lowercase();
        for file in [
            format!("src/{package}.c"),
            format!("include/{package}.h"),
            "provenance.json".to_owned(),
            "lexlean-package.json".to_owned(),
        ] {
            assert!(
                files
                    .iter()
                    .any(|(path, _)| path.ends_with(&format!("c-core/{package}/{file}"))),
                "CL-43: package {package} holds {file}"
            );
        }
    }
    for (path, text) in files
        .iter()
        .filter(|(path, _)| path.ends_with("lexlean-package.json"))
    {
        let manifest: serde_json::Value = serde_json::from_str(text).expect("a package manifest");
        assert_eq!(
            manifest["spec"], "lexlean/c-package/1",
            "CL-43: {path} names the C package spec"
        );
    }
    for (path, text) in &files {
        let to = dir.join(path);
        std::fs::create_dir_all(to.parent().expect("a package path has a parent"))
            .expect("a package directory");
        std::fs::write(&to, text).expect("write a package file");
    }
    // `build` certifies no c-core package.
    let (exit, _, stderr) = project.cli(&["production", "build", "--request", "c-core.json"]);
    assert_ne!(exit, 0, "CL-43: production build refuses c-core");
    assert!(
        stderr.contains("cannot certify"),
        "CL-43: the refusal says c-core is projected uncertified only: {stderr}"
    );
    (project, files)
}

/// CL-43.
#[allow(clippy::too_many_lines)]
pub(crate) fn c_core_projection() {
    if !c_backed("CL-43") {
        return;
    }
    let temp = tempfile::Builder::new()
        .prefix("lexlean-c-core-")
        .tempdir()
        .expect("tempdir");
    let dir = Utf8PathBuf::from_path_buf(temp.path().to_path_buf()).expect("utf8 tempdir");
    let all: Vec<(String, Fixture)> =
        fixtures(support::repo_root().join("compiler/fixtures").as_std_path())
            .expect("the fixtures")
            .into_iter()
            .collect();
    let language = Language::embedded_c().expect("the C module");

    // 1. Every fixture: refused only when it needs what c-core has no row
    //    for (the core's heap storage, or a string, bytes or list value, a
    //    literal one included); otherwise warning-free under the flags on both
    //    compilers at both levels, clean under the sanitizer, and equal to the
    //    interpreter wherever its outcome can be stated.
    let base = dir.join("fixtures");
    std::fs::create_dir_all(&base).expect("a sweep directory");
    let swept = sweep(language, &all, &base, &COMPILERS, &LEVELS);
    assert!(
        swept.failed.is_empty(),
        "CL-43: printed fixtures fail:\n{}",
        swept.failed.join("\n")
    );
    for (name, reason) in &swept.refused {
        let program = &all
            .iter()
            .find(|(found, _)| found == name)
            .expect("a refused fixture")
            .1
            .program;
        let heap = lexlean::calculus::imperative::lower(program).is_ok_and(|core| {
            core.functions.iter().any(|f| f.heap) || core.records.iter().any(|r| r.heap)
        });
        let heap_family = [
            "type/string",
            "type/bytes",
            "type/list",
            "lit/string",
            "lit/bytes",
            "lit/nil",
            "lit/cons",
        ]
        .iter()
        .any(|row| reason.contains(&format!("has no row `{row}`")));
        assert!(
            heap || heap_family || reason.contains("holding its own type"),
            "CL-43: {name} is refused although it needs no heap storage, string, bytes or list: {reason}"
        );
    }
    assert!(
        swept.printed >= 40 && swept.run >= 30,
        "CL-43: {} printed, {} run: too few to be evidence",
        swept.printed,
        swept.run
    );
    eprintln!(
        "CL-43: {} fixtures printed, {} run against the interpreter, {} refused for heap storage",
        swept.printed,
        swept.run,
        swept.refused.len()
    );

    // 2. Freestanding: a package's translation unit needs no symbol from
    //    outside it, so it links with no C library.
    for (name, fixture) in &all {
        let Ok(text) = c::render(&fixture.program, fixture.entry, "run", "blake3:case") else {
            continue;
        };
        let source = dir.join("freestanding.c");
        std::fs::write(&source, text).expect("write");
        let object = dir.join("freestanding.o");
        let status = Command::new("gcc")
            .args(flags())
            .args([
                "-O2",
                "-ffreestanding",
                "-nostdlib",
                "-c",
                source.as_str(),
                "-o",
                object.as_str(),
            ])
            .status()
            .expect("gcc runs");
        assert!(status.success(), "CL-43: {name} compiles freestanding");
        let undefined = Command::new("nm")
            .args(["-u", object.as_str()])
            .output()
            .expect("nm runs");
        assert!(
            undefined.stdout.is_empty(),
            "CL-43: {name} needs {}",
            String::from_utf8_lossy(&undefined.stdout)
        );
    }

    // 3. Planted defects, each one row or one runtime line of the module:
    //    each makes some fixture fail.
    let source = std::str::from_utf8(embedded_bytes(C_PATH).expect("embedded")).expect("UTF-8");
    let plants: [(&str, &str, &str); 6] = [
        (
            "a dropped overflow test",
            "\"if (v{name}_r.overflow) return ({result}){{ .overflow = true }};\"",
            "\"(void)v{name}_r.overflow;\"",
        ),
        (
            "nat_mul for nat_add",
            "\"ll_nat_add({a0}, {a1})\"",
            "\"ll_nat_mul({a0}, {a1})\"",
        ),
        (
            "an unguarded signed multiply",
            "\"ll_int_mul({a0}, {a1})\"",
            "\"(ll_r_int64_t){{ .value = {a0} * {a1} }}\"",
        ),
        (
            "a shift without its width guard",
            "\"ll_shift_left_{k}({a0}, {a1})\"",
            "\"({type}){{ .some = true, .value = {a0} << {a1} }}\"",
        ),
        (
            "a narrow multiply without widening",
            "uint64_t p = (uint64_t)a * b;",
            "int p = a * b;",
        ),
        (
            "swapped arms",
            "key := \"test/true\", lines := (cons \"{m}\"",
            "key := \"test/true\", lines := (cons \"!{m}\"",
        ),
    ];
    for (plant, from, to) in plants {
        assert!(
            source.contains(from),
            "CL-43: plant `{plant}`: the module holds no {from:?}"
        );
        let planted =
            Language::decode(&source.replacen(from, to, 1)).expect("a planted module decodes");
        let at = dir.join(plant.replace(' ', "-"));
        std::fs::create_dir_all(&at).expect("a plant directory");
        let swept = sweep(&planted, &all, &at, &COMPILERS, &LEVELS);
        assert!(
            !swept.failed.is_empty(),
            "CL-43: the planted defect `{plant}` is not caught"
        );
        eprintln!(
            "CL-43: planted `{plant}`: {} fixtures fail",
            swept.failed.len()
        );
    }

    // 4. The production example's four no-allocation roots, through
    //    `production project`: header and source build a caller, and the
    //    module's theorems and the width edges hold.
    let packages = dir.join("production");
    let (_project, _files) = production_packages(&packages);
    let root = packages.join("packages").join(c::TARGET);
    let caller = packages.join("caller.c");
    std::fs::write(
        &caller,
        "#include \"checkedsum.h\"\n#include \"halvings.h\"\n#include \"quadruple.h\"\n#include \"shapearea.h\"\n#include <stdio.h>\n\
int main(void) {\n\
  quadruple_run_result q = quadruple_run(3);\n\
  checkedsum_run_result c = checkedsum_run(UINT32_MAX, 1);\n\
  checkedsum_run_result s = checkedsum_run(2, 3);\n\
  shapearea_run_result a = shapearea_run(3, 3);\n\
  shapearea_run_result o = shapearea_run(UINT64_C(4294967296), UINT64_C(4294967296));\n\
  halvings_run_result h = halvings_run(1000000);\n\
  int ok = !q.refused && !q.value.overflow && q.value.value == 12\n\
    && !c.refused && !c.value.some && s.value.some && s.value.value == 5\n\
    && !a.refused && !a.value.overflow && a.value.value == 9 && o.value.overflow\n\
    && !h.refused && !h.value.overflow && h.value.value == 500000;\n\
  puts(ok ? \"pass\" : \"FAIL\");\n  return ok ? 0 : 1;\n}\n",
    )
    .expect("write the caller");
    let mut sources = vec![caller.clone()];
    let mut includes = Vec::new();
    for package in ["checkedsum", "halvings", "quadruple", "shapearea"] {
        sources.push(root.join(package).join("src").join(format!("{package}.c")));
        includes.push(root.join(package).join("include"));
    }
    for cc in COMPILERS {
        for level in LEVELS {
            let binary = packages.join("caller");
            let mut command = Command::new(cc);
            command
                .args(flags())
                .arg(level)
                .args(["-fsanitize=undefined", "-fno-sanitize-recover=all"]);
            for include in &includes {
                command.arg("-I").arg(include.as_str());
            }
            let output = command
                .args(sources.iter().map(|source| source.as_str()))
                .arg("-o")
                .arg(binary.as_str())
                .output()
                .expect("the compiler runs");
            assert!(
                output.status.success(),
                "CL-43: {cc} {level}: the packages and their headers build a caller: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(
                run(&binary).trim(),
                "pass",
                "CL-43: {cc} {level}: the production roots meet their theorems and width edges"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// c-std (CL-46): the same sweep with heap values, under ASan, LeakSanitizer
// and UBSan; the harness releases what it owns, so a reference-count mistake
// in the printed program is a leak or a use after free.
// ---------------------------------------------------------------------------

/// The C name of `ty`, as the module's type rows spell it (harness only).
fn cname(ty: &Ty) -> String {
    match ty {
        Ty::Unit => "ll_unit".to_owned(),
        Ty::Bool => "bool".to_owned(),
        Ty::Ordering => "ll_ord".to_owned(),
        Ty::Nat => "uint64_t".to_owned(),
        Ty::Int => "int64_t".to_owned(),
        Ty::Fixed { width } => {
            let name = width.name();
            format!(
                "{}int{}_t",
                if name.starts_with('u') { "u" } else { "" },
                &name[1..]
            )
        }
        Ty::String => "ll_str".to_owned(),
        Ty::Bytes => "ll_bytes".to_owned(),
        Ty::Option { value } => format!("ll_o_{}", cname(value)),
        Ty::Result { ok, error } => format!("ll_e_{}_{}", cname(ok), cname(error)),
        Ty::Pair { left, right } => format!("ll_p_{}_{}", cname(left), cname(right)),
        Ty::List { element } => format!("ll_l_{}", cname(element)),
        Ty::Adt { index } => format!("A{index}"),
        Ty::Fn { parameters, result } => format!(
            "ll_f{}_{}_{}",
            parameters.len(),
            parameters.iter().map(cname).collect::<Vec<_>>().join("_"),
            cname(result)
        ),
    }
}

/// Emits (once) a C function `eq_<name>(a, b)` comparing two borrowed values
/// of `ty` structurally; `None` for a type with no observable equality.
fn eq_fn(
    ty: &Ty,
    adts: &[Adt],
    defs: &mut Vec<String>,
    done: &mut std::collections::BTreeSet<String>,
) -> Option<String> {
    let name = format!("eq_{}", cname(ty));
    if done.contains(&name) {
        return Some(name);
    }
    let t = cname(ty);
    let body = match ty {
        Ty::Unit => "(void)a; (void)b; return true;".to_owned(),
        Ty::Bool | Ty::Nat | Ty::Int | Ty::Fixed { .. } | Ty::Ordering => "return a == b;".to_owned(),
        Ty::String | Ty::Bytes => "return a->len == b->len && (a->len == 0 || memcmp(a->data, b->data, (size_t)a->len) == 0);".to_owned(),
        Ty::Option { value } => {
            let inner = eq_fn(value, adts, defs, done)?;
            format!("return a.some == b.some && (!a.some || {inner}(a.value, b.value));")
        }
        Ty::Result { ok, error } => {
            let o = eq_fn(ok, adts, defs, done)?;
            let e = eq_fn(error, adts, defs, done)?;
            format!("return a.is_error == b.is_error && (a.is_error ? {e}(a.error, b.error) : {o}(a.ok, b.ok));")
        }
        Ty::Pair { left, right } => {
            let l = eq_fn(left, adts, defs, done)?;
            let r = eq_fn(right, adts, defs, done)?;
            format!("return {l}(a.fst, b.fst) && {r}(a.snd, b.snd);")
        }
        Ty::List { element } => {
            let e = eq_fn(element, adts, defs, done)?;
            format!("for (; a != NULL && b != NULL; a = a->tail, b = b->tail) if (!{e}(a->head, b->head)) return false; return a == b;")
        }
        Ty::Adt { index } => {
            let adt = adts.get(usize::try_from(*index).ok()?)?;
            let mut cases = String::new();
            for (tag, fields) in adt.constructors.iter().enumerate() {
                let mut all = String::from("true");
                for (at, field) in fields.iter().enumerate() {
                    let f = eq_fn(field, adts, defs, done)?;
                    all = format!("{all} && {f}(a.u.c{tag}.f{at}, b.u.c{tag}.f{at})");
                }
                cases.push_str(&format!(" case {tag}: return {all};"));
            }
            format!("if (a.tag != b.tag) return false; switch (a.tag) {{{cases} default: return false; }}")
        }
        Ty::Fn { .. } => return None,
    };
    done.insert(name.clone());
    defs.push(format!("static bool {name}({t} a, {t} b) {{ {body} }}"));
    Some(name)
}

/// The c-std harness: arguments built and released by the caller (the export
/// borrows them), the expected value compared structurally and released, and
/// the owned result released.
fn harness_std(language: &Language, fixture: &Fixture) -> Option<String> {
    let core = c::lower_std(&fixture.program).ok()?;
    let printer = Printer::new(language, &core);
    let entry = usize::try_from(fixture.entry).ok()?;
    let root = fixture.program.functions.get(entry)?;
    let fallible = core.functions.get(entry)?.fallible;
    let adts = &fixture.program.adts;
    let mut defs = Vec::new();
    let mut done = std::collections::BTreeSet::new();
    let mut lines = Vec::new();
    let mut args = Vec::new();
    for (at, (value, ty)) in fixture.arguments.iter().zip(&root.types).enumerate() {
        lines.push(format!(
            "  {} a{at} = {};",
            cname(ty),
            printer.literal_text(value, ty).ok()?
        ));
        args.push(format!("a{at}"));
    }
    lines.push(format!("  const run_result r = run({});", args.join(", ")));
    let result = cname(&root.result);
    let (check, release) = match &fixture.expected {
        Outcome::Value { value, .. } => {
            let eq = eq_fn(&root.result, adts, &mut defs, &mut done)?;
            lines.push(format!(
                "  {result} e = {};",
                printer.literal_text(value, &root.result).ok()?
            ));
            let got = if fallible { "r.value.value" } else { "r.value" };
            let check = if fallible {
                format!("!r.value.overflow && {eq}({got}, e)")
            } else {
                format!("{eq}({got}, e)")
            };
            let release = if fallible {
                format!("  ll_release_{result}(e);\n  if (!r.refused && !r.value.overflow) ll_release_{result}(r.value.value);\n")
            } else {
                format!(
                    "  ll_release_{result}(e);\n  if (!r.refused) ll_release_{result}(r.value);\n"
                )
            };
            (check, release)
        }
        Outcome::Overflow { .. } if fallible => ("r.value.overflow".to_owned(), String::new()),
        Outcome::Overflow { .. } | Outcome::Stuck | Outcome::Exhausted => return None,
    };
    let mut main = String::from("#include <stdio.h>\n#include <string.h>\n");
    for def in &defs {
        main.push_str(def);
        main.push('\n');
    }
    main.push_str("int main(void) {\n");
    for line in &lines {
        main.push_str(line);
        main.push('\n');
    }
    main.push_str(&format!("  const bool ok = !r.refused && ({check});\n"));
    main.push_str(&release);
    for (at, ty) in root.types.iter().enumerate() {
        main.push_str(&format!("  ll_release_{}(a{at});\n", cname(ty)));
    }
    main.push_str("  puts(ok ? \"pass\" : \"FAIL\");\n  return ok ? 0 : 1;\n}\n");
    Some(main)
}

/// Compiles and runs every fixture `c-std` prints under ASan, LeakSanitizer
/// and UBSan; returns the sweep.
fn sweep_std(
    language: &Language,
    fixtures: &[(String, Fixture)],
    dir: &Utf8Path,
    compilers: &[&str],
    levels: &[&str],
) -> Sweep {
    let mut out = Sweep::default();
    for (name, fixture) in fixtures {
        let text = match c::render_std_with(
            language,
            &fixture.program,
            fixture.entry,
            "run",
            "blake3:case",
        ) {
            Ok(text) => text,
            Err(reason) => {
                out.refused.push((name.clone(), reason));
                continue;
            }
        };
        out.printed += 1;
        let main = harness_std(language, fixture);
        let source = dir.join(format!("{name}.c"));
        std::fs::write(
            &source,
            format!("{text}{}", main.clone().unwrap_or_default()),
        )
        .expect("write the fixture's C");
        let binary = dir.join(name);
        'builds: for cc in compilers {
            for level in levels {
                let mut command = Command::new(cc);
                command
                    .args(flags())
                    .arg(level)
                    .args(["-fsanitize=address,undefined", "-fno-sanitize-recover=all"]);
                if main.is_none() {
                    command.arg("-c");
                }
                let output = command
                    .arg(source.as_str())
                    .arg("-o")
                    .arg(binary.as_str())
                    .output()
                    .expect("the compiler runs");
                if !output.status.success() {
                    let error = String::from_utf8_lossy(&output.stderr)
                        .lines()
                        .take(6)
                        .collect::<Vec<_>>()
                        .join("\n");
                    out.failed.push(format!("{name}: {cc} {level}: {error}"));
                    break 'builds;
                }
                if main.is_some() {
                    let ran = Command::new(binary.as_str())
                        .env("ASAN_OPTIONS", "detect_leaks=1")
                        .output()
                        .expect("a compiled program runs");
                    let said = format!(
                        "{}{}",
                        String::from_utf8_lossy(&ran.stdout),
                        String::from_utf8_lossy(&ran.stderr)
                    );
                    if said.trim() != "pass" {
                        out.failed.push(format!(
                            "{name}: {cc} {level}: {}",
                            said.lines().take(4).collect::<Vec<_>>().join(" | ")
                        ));
                        break 'builds;
                    }
                }
            }
        }
        if main.is_some() {
            out.run += 1;
        }
    }
    out
}

/// CL-46.
pub(crate) fn c_std_projection() {
    if !c_backed("CL-46") {
        return;
    }
    let temp = tempfile::Builder::new()
        .prefix("lexlean-c-std-")
        .tempdir()
        .expect("tempdir");
    let dir = Utf8PathBuf::from_path_buf(temp.path().to_path_buf()).expect("utf8 tempdir");
    // LEXLEAN_C_KEEP keeps the printed units for a reader; it changes no verdict.
    let _temp = if std::env::var_os("LEXLEAN_C_KEEP").is_some() {
        eprintln!("CL-46: the printed units are kept in {dir}");
        let _ = temp.keep();
        None
    } else {
        Some(temp)
    };
    let all: Vec<(String, Fixture)> =
        fixtures(support::repo_root().join("compiler/fixtures").as_std_path())
            .expect("the fixtures")
            .into_iter()
            .collect();
    let language = c::std_language().expect("the c-std module");
    let swept = sweep_std(language, &all, &dir, &COMPILERS, &LEVELS);
    assert!(
        swept.failed.is_empty(),
        "CL-46: printed fixtures fail:\n{}",
        swept.failed.join("\n")
    );
    for (name, reason) in &swept.refused {
        assert!(
            reason.contains("holds itself") || reason.contains("holding its own type"),
            "CL-46: {name} is refused for a reason c-std must cover: {reason}"
        );
    }
    eprintln!(
        "CL-46: {} fixtures printed, {} run against the interpreter under ASan, LeakSanitizer and UBSan, {} refused: {:?}",
        swept.printed,
        swept.run,
        swept.refused.len(),
        swept.refused.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>()
    );
    // Planted ownership defects: a release dropped leaks, a retain dropped frees early.
    let source = std::str::from_utf8(
        lexlean::calculus::language::embedded_bytes(c::STD_PATH).expect("embedded"),
    )
    .map_err(|e| e.to_string())
    .expect("the c-std module source");
    for (plant, from, to) in [
        (
            "a release dropped",
            "\"ll_release_{type}(v{name});\"",
            "\"(void)v{name};\"",
        ),
        (
            "a retain dropped",
            "\"ll_retain_{type}(v{name})\"",
            "\"v{name}\"",
        ),
    ] {
        assert!(
            source.contains(from),
            "CL-46: plant `{plant}`: the module holds no {from:?}"
        );
        let planted =
            Language::decode(&source.replacen(from, to, 1)).expect("a planted module decodes");
        let at = dir.join(plant.replace(' ', "-"));
        std::fs::create_dir_all(&at).expect("a plant directory");
        let caught = sweep_std(&planted, &all, &at, &["clang"], &["-O0"]);
        assert!(
            !caught.failed.is_empty(),
            "CL-46: the planted defect `{plant}` is not caught"
        );
        eprintln!(
            "CL-46: planted `{plant}`: {} fixtures fail",
            caught.failed.len()
        );
    }
}
