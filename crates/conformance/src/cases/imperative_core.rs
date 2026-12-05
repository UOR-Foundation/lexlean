//! Â§17.24: the imperative core, the language modules printed from it, the
//! per-function print cache, and the `ts-std` target (`IC-01`..`IC-04`,
//! `PD-11`, `CL-41`).

use std::collections::BTreeSet;

use lexlean::calculus::imperative::{self, Atom, CoreProgram, Stmt};
use lexlean::calculus::language::{Language, Printer};
use lexlean::calculus::{fixtures, interp, ts, Fixture, Outcome};

use crate::support::{self, P};

fn all_fixtures() -> Vec<(String, Fixture)> {
    fixtures(support::repo_root().join("compiler/fixtures").as_std_path())
        .expect("the committed fixtures")
        .into_iter()
        .collect()
}

fn walk(block: &[Stmt], visit: &mut dyn FnMut(&Stmt)) {
    for stmt in block {
        visit(stmt);
        match stmt {
            Stmt::Cond {
                then_block,
                else_block,
                ..
            } => {
                walk(then_block, visit);
                walk(else_block, visit);
            }
            Stmt::Switch { arms, .. } => {
                for arm in arms {
                    walk(&arm.body, visit);
                }
            }
            Stmt::Let { .. }
            | Stmt::Next { .. }
            | Stmt::Ret { .. }
            | Stmt::Give { .. }
            | Stmt::Unreachable => {}
        }
    }
}

/// `IC-01`: every fixture lowers, passes the checker, and observes what the
/// calculus observes.
fn core_agrees() {
    let (mut compared, mut lowered) = (0, 0);
    for (name, fixture) in all_fixtures() {
        let core = imperative::lower(&fixture.program)
            .unwrap_or_else(|reason| panic!("IC-01: {name} does not lower: {reason}"));
        imperative::check(&core).unwrap_or_else(|reason| panic!("IC-01: {name}: {reason}"));
        lowered += 1;
        let calculus = interp::run(
            &fixture.program,
            fixture.fuel,
            fixture.entry,
            &fixture.arguments,
        );
        let observed = imperative::run(&core, 10_000_000, fixture.entry, &fixture.arguments);
        match (&calculus, &observed) {
            (Outcome::Value { value: a, .. }, Outcome::Value { value: b, .. }) => {
                assert_eq!(a, b, "IC-01: {name}: the core observes another value");
                compared += 1;
            }
            (Outcome::Overflow { .. }, Outcome::Overflow { .. }) => compared += 1,
            (Outcome::Stuck | Outcome::Exhausted, _) => {}
            _ => panic!("IC-01: {name}: calculus {calculus:?}, core {observed:?}"),
        }
    }
    assert!(
        lowered > 100 && compared > 100,
        "IC-01: too few fixtures ({lowered} lowered, {compared} compared)"
    );
}

/// `IC-02`: last reads, drop sets of heap locals, and one record per ADT.
fn liveness_and_storage() {
    let mut lasts = 0;
    for (name, fixture) in all_fixtures() {
        let core: CoreProgram = imperative::lower(&fixture.program).expect("lowers");
        assert_eq!(
            core.records.len(),
            fixture.program.adts.len(),
            "IC-02: {name}: one record per ADT"
        );
        for (record, adt) in core.records.iter().zip(&fixture.program.adts) {
            let counts: Vec<usize> = adt.constructors.iter().map(Vec::len).collect();
            assert_eq!(record.fields, counts, "IC-02: {name}: field counts");
            assert_eq!(
                record.indirect.iter().map(Vec::len).collect::<Vec<_>>(),
                counts,
                "IC-02: {name}: indirect bits"
            );
        }
        for function in &core.functions {
            let mut types = std::collections::BTreeMap::new();
            for (local, ty) in &function.parameters {
                types.insert(*local, ty.clone());
            }
            walk(&function.body, &mut |stmt| match stmt {
                Stmt::Let {
                    name: local, ty, ..
                } => {
                    types.insert(*local, ty.clone());
                }
                Stmt::Cond {
                    join: Some((local, ty)),
                    ..
                }
                | Stmt::Switch {
                    join: Some((local, ty)),
                    ..
                } => {
                    types.insert(*local, ty.clone());
                }
                _ => {}
            });
            walk(&function.body, &mut |stmt| {
                if let Stmt::Switch { arms, .. } = stmt {
                    for arm in arms {
                        for (local, ty) in &arm.binders {
                            types.insert(*local, ty.clone());
                        }
                    }
                }
            });
            let heap = |local: &u64| types.get(local).is_some_and(|ty| core.heap(ty));
            assert!(
                function.entry_drops.iter().all(heap),
                "IC-02: {name}: an entry drop is not a heap local"
            );
            // A function that names a heap type anywhere, a literal operand
            // included, holds heap storage.
            let mut names_heap =
                types.values().any(|ty| core.heap(ty)) || core.heap(&function.result);
            imperative::visit_atoms(&function.body, &mut |atom| {
                if let Atom::Lit { ty, .. } = atom {
                    names_heap |= core.heap(ty);
                }
            });
            assert_eq!(
                function.heap, names_heap,
                "IC-02: {name}: a function's heap bit"
            );
            walk(&function.body, &mut |stmt| match stmt {
                Stmt::Ret {
                    atom: Atom::Var { last, .. },
                } => {
                    assert!(
                        *last,
                        "IC-02: {name}: a returned local is not its last read"
                    );
                    lasts += 1;
                }
                Stmt::Let {
                    drops,
                    overflow_drops,
                    ..
                } => {
                    assert!(
                        drops.iter().chain(overflow_drops).all(heap),
                        "IC-02: {name}: a let drops a local that is not heap"
                    );
                }
                Stmt::Cond {
                    then_drops,
                    else_drops,
                    ..
                } => {
                    assert!(
                        then_drops.iter().chain(else_drops).all(heap),
                        "IC-02: {name}: a branch drops a local that is not heap"
                    );
                }
                Stmt::Switch { arms, .. } => {
                    for arm in arms {
                        assert!(
                            arm.drops.iter().all(heap),
                            "IC-02: {name}: an arm drops a local that is not heap"
                        );
                    }
                }
                _ => {}
            });
        }
    }
    assert!(lasts > 100, "IC-02: too few returned locals: {lasts}");
}

/// `IC-03`: the generic printer over the `ts-std` module is the hand-written
/// printer, byte for byte.
fn generic_printer() {
    let language = Language::embedded_ts().expect("the ts-std language module");
    let mut same = 0;
    for (name, fixture) in all_fixtures() {
        let Ok(reference) =
            ts::render_reference(&fixture.program, fixture.entry, "run", "blake3:ic")
        else {
            continue;
        };
        let core = imperative::lower(&fixture.program).expect("lowers");
        let generic = Printer::new(language, &core)
            .module(&fixture.program, fixture.entry, "run", "blake3:ic")
            .expect("prints");
        assert_eq!(
            generic, reference,
            "IC-03: {name}: the generic printer differs"
        );
        same += 1;
    }
    assert!(same > 100, "IC-03: too few fixtures rendered: {same}");
}

/// `IC-04`: the cache and its provenance.
fn print_cache() {
    let language = Language::embedded_ts().expect("the ts-std language module");
    let (mut printed, mut with_records) = (0, 0);
    for (name, fixture) in all_fixtures() {
        let mut core = imperative::lower(&fixture.program).expect("lowers");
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
        assert_eq!(first, second, "IC-04: {name}: a second print differs");
        assert_eq!(spans, again, "IC-04: {name}: provenance differs");
        assert_eq!(
            spans.len(),
            core.functions.len(),
            "IC-04: {name}: one range per function"
        );
        for span in &spans {
            assert!(
                first[span.start..span.end].starts_with("function f"),
                "IC-04: {name}: a range is not a function"
            );
        }
        printed += 1;
        if !core.records.is_empty() {
            core.records[0].heap = !core.records[0].heap;
            let (_, changed) = Printer::new(language, &core)
                .module_with_provenance(&fixture.program, fixture.entry, "run", "k")
                .expect("prints");
            let before: BTreeSet<_> = spans.iter().map(|span| span.function).collect();
            assert!(
                changed.iter().all(|span| !before.contains(&span.function)),
                "IC-04: {name}: a changed record left a key"
            );
            with_records += 1;
        }
    }
    assert!(
        printed > 100 && with_records > 5,
        "IC-04: too few fixtures ({printed}, {with_records} with records)"
    );
}

/// `PD-11`: the registry row, its descriptor, and the refused build.
pub fn ts_std_registry() {
    let targets = lexlean::api::production::targets().expect("descriptors");
    let ts_std = targets
        .iter()
        .find(|target| target.id == "ts-std")
        .expect("PD-11: the registry declares ts-std");
    assert!(ts_std.allocation, "PD-11: ts-std allocates");
    assert_eq!(
        (ts_std.natural_bits, ts_std.integer_bits),
        (64, 64),
        "PD-11: 64-bit widths"
    );
    assert_eq!(
        ts_std.runtime,
        ts::runtime_kappa(),
        "PD-11: the runtime's Îº-label"
    );
    assert_eq!(
        ts_std.renderer,
        // One recipe for every language (the printer, the lowering, the
        // target's own sources and its language module), computed once.
        lexlean::calculus::language::language_target("ts-std")
            .expect("PD-11: ts-std is a language target")
            .kappas()
            .expect("PD-11: the descriptor's digests")
            .1,
        "PD-11: the renderer's Îº-label"
    );
    let project = P::copy_example("production");
    project.write_raw("request.json", &request(&targets, &["ts-std"]));
    let (code, _, stderr) = project.cli(&["production", "build", "--request", "request.json"]);
    assert_ne!(code, 0, "PD-11: production build of ts-std is refused");
    assert!(
        stderr.contains("LLC0203"),
        "PD-11: the refusal is LLC0203: {stderr}"
    );
}

fn request(targets: &[lexlean::api::production::TargetDescriptor], ids: &[&str]) -> String {
    let pins: Vec<String> = ids
        .iter()
        .map(|id| {
            let digest = targets
                .iter()
                .find(|target| target.id == *id)
                .expect("a registered target")
                .digest;
            format!("{{\"digest\":\"{digest}\",\"id\":\"{id}\"}}")
        })
        .collect();
    let roots: Vec<String> = ["checkedSum", "halvings", "headOr", "quadruple", "shapeArea", "sumAll"]
        .iter()
        .map(|root| {
            let package = root.chars().flat_map(|c| if c.is_uppercase() { vec!['_', c.to_ascii_lowercase()] } else { vec![c] }).collect::<String>();
            format!("{{\"package\":{{\"name\":\"{package}\",\"version\":\"0.1.0\"}},\"root\":\"Production.Main.{root}\",\"targets\":[{}]}}", pins.join(","))
        })
        .collect();
    format!(
        "{{\"roots\":[{}],\"spec\":\"lexlean/production-request/2\"}}\n",
        roots.join(",")
    )
}

/// `CL-41`: the projection of `ts-std` and the manifests.
pub fn ts_std_projection() {
    let targets = lexlean::api::production::targets().expect("descriptors");
    let project = P::copy_example("production");
    project.write_raw("request.json", &request(&targets, &["rust-std", "ts-std"]));
    let (code, stdout, stderr) =
        project.cli(&["production", "project", "--request", "request.json"]);
    assert_eq!(code, 0, "CL-41: the projection answers: {stderr}");
    let projection: serde_json::Value =
        serde_json::from_str(&stdout).expect("CL-41: the projection is JSON");
    let files = projection["files"].as_array().expect("files");
    let text = |path: &str| {
        files
            .iter()
            .find(|file| file["path"] == path)
            .and_then(|file| file["text"].as_str())
            .map(str::to_owned)
    };
    for package in [
        "checked_sum",
        "halvings",
        "head_or",
        "quadruple",
        "shape_area",
        "sum_all",
    ] {
        let ts_dir = format!("packages/ts-std/{package}");
        let npm: serde_json::Value = serde_json::from_str(
            &text(&format!("{ts_dir}/package.json")).expect("CL-41: npm's manifest"),
        )
        .expect("JSON");
        assert_eq!(
            (npm["type"].as_str(), npm["private"].as_bool()),
            (Some("module"), Some(true)),
            "CL-41: {package}: an ES module, private"
        );
        assert!(
            npm.get("dependencies").is_none(),
            "CL-41: {package}: no dependencies"
        );
        let module = text(&format!("{ts_dir}/src/index.ts")).expect("CL-41: the module");
        assert!(
            module.starts_with("// LexLean ts-std rendering"),
            "CL-41: {package}: the module's header"
        );
        assert!(
            module.contains("export function run("),
            "CL-41: {package}: the export"
        );
        // The provenance: canonical, of this target's descriptor, and naming
        // each other file by the κ-label of the bytes written.
        let written = text(&format!("{ts_dir}/provenance.json")).expect("CL-41: the provenance");
        let provenance: serde_json::Value = serde_json::from_str(&written).expect("JSON");
        let canonical = lexlean::artifact::canonical_json::Json::parse(written.as_bytes())
            .expect("CL-41: canonical JSON")
            .to_file_bytes();
        assert_eq!(
            written.as_bytes(),
            canonical.as_slice(),
            "CL-41: {package}: the provenance is not canonical"
        );
        let descriptor = targets
            .iter()
            .find(|target| target.id == "ts-std")
            .expect("CL-41: the ts-std descriptor");
        assert_eq!(
            (
                provenance["spec"].as_str(),
                provenance["target"].as_str(),
                provenance["certified"].as_bool(),
                provenance["runtime"].as_str(),
                provenance["renderer"].as_str(),
            ),
            (
                Some("lexlean/ts-provenance/1"),
                Some("ts-std"),
                Some(false),
                Some(descriptor.runtime.label().as_str()),
                Some(descriptor.renderer.label().as_str()),
            ),
            "CL-41: {package}: the provenance's target"
        );
        let stated = provenance["files"].as_object().expect("CL-41: files");
        assert_eq!(stated.len(), 2, "CL-41: {package}: the provenance's files");
        for path in ["package.json", "src/index.ts"] {
            let bytes = text(&format!("{ts_dir}/{path}")).expect("CL-41: a stated file");
            assert_eq!(
                stated[path].as_str(),
                Some(
                    lexlean::artifact::content_id::Kappa::of(bytes.as_bytes())
                        .label()
                        .as_str()
                ),
                "CL-41: {package}: {path} is not the file its provenance names"
            );
        }
        let rust_dir = format!("packages/rust-std/{package}");
        assert!(
            text(&format!("{rust_dir}/lexlean-package.json")).is_none(),
            "CL-41: {package}: Rust keeps its layout"
        );
        for manifest_path in [
            format!("{ts_dir}/lexlean-package.json"),
            format!("{rust_dir}/package.json"),
        ] {
            let written = text(&manifest_path).unwrap_or_else(|| panic!("CL-41: {manifest_path}"));
            let manifest: lexlean::calculus::rust::package::Manifest =
                serde_json::from_str(&written).expect("CL-41: a package manifest");
            let canonical = manifest.to_file_bytes().expect("serializes");
            assert_eq!(
                written.as_bytes(),
                canonical.as_slice(),
                "CL-41: {manifest_path} is not the canonical manifest"
            );
        }
    }
}

pub fn run(id: &str) {
    match id {
        "IC-01" => core_agrees(),
        "IC-02" => liveness_and_storage(),
        "IC-03" => generic_printer(),
        "IC-04" => print_cache(),
        other => panic!("no imperative-core case is wired for {other}"),
    }
}
