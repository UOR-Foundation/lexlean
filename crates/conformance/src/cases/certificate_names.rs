//! A certificate is named by its root and its lowered program, and
//! certificate A imports only the root's module closure (SPEC.md §17.17), so
//! the process store (§22.13) answers the compilation and the replay of a
//! certificate an edit leaves unchanged: `SP-35`.
//!
//! The fixture is the production example with one more root, `kernelDouble`,
//! in `Kernel`, which `Main` imports and which imports nothing of the
//! project. The edit changes the body of `Main`'s `halvings` only. After it:
//! `kernelDouble`'s certificates A, B, and E keep their names and their
//! compilations come from the store; every other root of `Main` keeps its
//! names, its certificate B comes from the store, and its A (which imports the
//! edited `Main`) and E (which imports A) are compiled again; `halvings` is
//! renamed and compiled again. A certificate's `leanchecker` replay runs
//! exactly when its compilation runs, and is taken from the store otherwise,
//! under the same full key. A verification of the same edited source with no store
//! publishes the same directory, byte for byte.

use std::collections::{BTreeMap, BTreeSet};

use camino::{Utf8Path, Utf8PathBuf};

use crate::support::{self, P};

/// The root added to `Kernel`, reaching nothing of `Main`.
const KERNEL_ROOT: &str = "\ndefinition{
  name: kernelDouble,
  parameters: [value : Nat],
  result: Nat,
  body: (value + value),
  executable: true,
  production: {effects: [overflow], targets: [rust-core, rust-std]}
}
";

/// The edit: one root's program changes, every other root's does not.
const BEFORE: &str = "(Kernel::countdown number 0)";
const AFTER: &str = "(Kernel::countdown number 1)";

/// One certificate module of a verification: its root and kind.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Named {
    root: String,
    kind: String,
}

/// The certificate modules `preservation.json` states, by module.
fn certificates(verified: &Utf8Path) -> BTreeMap<String, Named> {
    let path = verified.join("preserve/preservation.json");
    let text = std::fs::read_to_string(path.as_std_path())
        .unwrap_or_else(|error| panic!("{path}: {error}"));
    let record: serde_json::Value = serde_json::from_str(&text).expect("preservation.json");
    let mut modules = BTreeMap::new();
    for root in record["roots"].as_array().expect("roots") {
        let name = root["root"].as_str().expect("root").to_owned();
        let mut add = |module: &serde_json::Value, kind: String| {
            modules.insert(
                module.as_str().expect("a module").to_owned(),
                Named {
                    root: name.clone(),
                    kind,
                },
            );
        };
        add(&root["module"], "A".to_owned());
        for rendering in root["renderings"].as_array().expect("renderings") {
            let target = rendering["target"].as_str().expect("target");
            add(&rendering["module"], format!("B {target}"));
            add(&rendering["composed"]["module"], format!("E {target}"));
        }
    }
    modules
}

/// Of each certificate module, whether its compilation ran (`process`) or was
/// taken from the store (`reused`), and the events of its replay.
fn events(telemetry: &Utf8Path) -> BTreeMap<(String, String), BTreeSet<String>> {
    let path = telemetry.join("verify-telemetry.jsonl");
    let text = std::fs::read_to_string(path.as_std_path())
        .unwrap_or_else(|error| panic!("{path}: {error}"));
    let mut seen: BTreeMap<(String, String), BTreeSet<String>> = BTreeMap::new();
    for line in text.lines() {
        let row: serde_json::Value = serde_json::from_str(line).expect("a telemetry line");
        if row["stage"] != "certificates" {
            continue;
        }
        let (Some(event), Some(tool), Some(module)) = (
            row["event"].as_str(),
            row["tool"].as_str(),
            row["module"].as_str(),
        ) else {
            continue;
        };
        seen.entry((module.to_owned(), tool.to_owned()))
            .or_default()
            .insert(event.to_owned());
    }
    seen
}

/// Verify `project` with `store` (or none) and telemetry into `telemetry`,
/// returning the published directory.
fn verify(project: &P, store: Option<&Utf8Path>, telemetry: &Utf8Path) -> Utf8PathBuf {
    std::fs::create_dir_all(telemetry.as_std_path()).expect("telemetry directory");
    support::with_env(
        &[
            ("LEXLEAN_VERIFY_STORE", store.map(Utf8Path::as_str)),
            ("LEXLEAN_CI_TELEMETRY", Some(telemetry.as_str())),
        ],
        || {
            project
                .engine()
                .verify(lexlean::VerifyRequest {
                    selection: lexlean::Selection::Entrypoints,
                })
                .expect("the project verifies with real Lean")
                .root
        },
    )
}

/// The production example with `kernelDouble` in `Kernel`, locked.
fn fixture() -> P {
    let project = P::copy_example("production");
    let kernel = std::fs::read_to_string(project.root.join("src/Kernel.lex.tex").as_std_path())
        .expect("Kernel");
    let anchor = "\\end{semanticmodule}";
    assert!(kernel.contains(anchor), "Kernel ends its semantic module");
    project.write(
        "src/Kernel.lex.tex",
        &kernel.replacen(anchor, &format!("{KERNEL_ROOT}{anchor}"), 1),
    );
    // Only the Rust targets carry certificates.
    let main =
        std::fs::read_to_string(project.root.join("src/Main.lex.tex").as_std_path()).expect("Main");
    project.write("src/Main.lex.tex", &main.replace(", ts-std", ""));
    project.relock();
    project
}

fn edit(project: &P) {
    let main =
        std::fs::read_to_string(project.root.join("src/Main.lex.tex").as_std_path()).expect("Main");
    assert_eq!(
        main.matches(BEFORE).count(),
        1,
        "the edited body is present once"
    );
    project.write("src/Main.lex.tex", &main.replace(BEFORE, AFTER));
    project.relock();
}

/// Every file under `root`, by relative path, with its bytes.
fn tree(root: &Utf8Path) -> BTreeMap<String, Vec<u8>> {
    support::file_set(root)
        .into_iter()
        .map(|path| {
            let bytes = std::fs::read(root.join(&path).as_std_path()).expect("a published file");
            (path, bytes)
        })
        .collect()
}

/// `SP-35`.
///
/// # Panics
///
/// When a certificate is renamed by an edit that leaves its program, or a
/// replay is answered differently from its compilation, or the store changes a
/// published byte.
pub fn run(id: &str) {
    assert_eq!(id, "SP-35");
    if !support::lean_backed(id) {
        return;
    }
    let scratch = tempfile::tempdir().expect("scratch");
    let scratch = Utf8Path::from_path(scratch.path())
        .expect("a UTF-8 path")
        .to_owned();
    let store = scratch.join("store");
    std::fs::create_dir_all(store.as_std_path()).expect("store");

    let project = fixture();
    let before = certificates(&verify(&project, Some(&store), &scratch.join("t0")));
    edit(&project);
    let after_dir = verify(&project, Some(&store), &scratch.join("t1"));
    let after = certificates(&after_dir);
    let seen = events(&scratch.join("t1"));

    let names = |set: &BTreeMap<String, Named>, root: &str| -> BTreeMap<String, String> {
        set.iter()
            .filter(|(_, named)| named.root.ends_with(root))
            .map(|(module, named)| (named.kind.clone(), module.clone()))
            .collect()
    };
    let roots: BTreeSet<String> = after.values().map(|named| named.root.clone()).collect();
    assert!(roots.iter().any(|root| root.ends_with(".kernelDouble")));
    for root in &roots {
        let short = root.rsplit('.').next().expect("a name");
        let (old, new) = (names(&before, short), names(&after, short));
        assert_eq!(old.len(), new.len(), "{root}: the same certificates");
        for (kind, module) in &new {
            let compiled = seen
                .get(&(module.clone(), "lean".to_owned()))
                .unwrap_or_else(|| panic!("{root} {kind}: `{module}` has no compilation"));
            let replayed = seen
                .get(&(module.clone(), "leanchecker".to_owned()))
                .unwrap_or_else(|| panic!("{root} {kind}: `{module}` has no replay"));
            let edited = short == "halvings";
            let kept = !edited && (short == "kernelDouble" || kind.starts_with('B'));
            assert_eq!(
                old[kind] == *module,
                !edited,
                "{root} {kind}: named by its root and program, so renamed exactly when the program changed"
            );
            let expected = if kept { "reused" } else { "process" };
            assert_eq!(
                compiled,
                &BTreeSet::from([expected.to_owned()]),
                "{root} {kind}: `{module}` compiled ({expected} expected)"
            );
            assert_eq!(
                replayed,
                &BTreeSet::from([expected.to_owned()]),
                "{root} {kind}: `{module}` replayed ({expected} expected), as its compilation"
            );
        }
    }

    // The store changes no published byte (§22.13).
    let fresh = fixture();
    edit(&fresh);
    let fresh_dir = verify(&fresh, None, &scratch.join("t2"));
    let (with_store, without) = (tree(&after_dir), tree(&fresh_dir));
    assert_eq!(
        with_store.keys().collect::<Vec<_>>(),
        without.keys().collect::<Vec<_>>(),
        "the same published files with and without the store"
    );
    for (path, bytes) in &with_store {
        assert!(
            without[path] == *bytes,
            "{path}: published differently with the store"
        );
    }
}
