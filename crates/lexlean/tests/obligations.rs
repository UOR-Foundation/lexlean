//! Proof obligations (prototype, proposed CL-45): `lexlean obligations` and
//! the `proof-obligations` facet of `serve` name every declaration of a
//! language-1.2 project by its declaration ID (SPEC.md §21.9), so a host that
//! keeps Lean's kernel's verdict under an ID checks again only what an edit
//! reaches.
//!
//! The kernel itself is not run here: `tooling/proof-obligations/` does that,
//! natively and with the kernel as WebAssembly. This test holds the facet to
//! what makes a kept verdict sound to reuse:
//! - a kept `serve` answers as a process of its own does, byte for byte;
//! - the IDs are the ones `build` publishes, not a second notion;
//! - an edit changes the ID of what was edited and of everything that
//!   reaches it, and no other;
//! - the document carries no verdict.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use camino::{Utf8Path, Utf8PathBuf};

const OBLIGATIONS: &str = "application/vnd.lexlean.proof-obligations+json";

fn repository() -> Option<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .map(Path::to_path_buf)
        .filter(|root| root.join("examples/production/lexlean.toml").is_file())
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    for entry in std::fs::read_dir(from).expect("read_dir") {
        let entry = entry.expect("entry");
        let name = entry.file_name();
        if name == ".lexlean" || name == ".lake" {
            continue;
        }
        let target = to.join(&name);
        if entry.file_type().expect("file type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("copy");
        }
    }
}

/// The κ-label of every file beneath `root`, by its `/`-separated path.
fn labels(root: &Path) -> BTreeMap<String, String> {
    fn walk(root: &Path, directory: &Path, out: &mut BTreeMap<String, String>) {
        for entry in std::fs::read_dir(directory).expect("read_dir") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .expect("beneath the root")
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/");
                let bytes = std::fs::read(&path).expect("a project file");
                out.insert(
                    relative,
                    lexlean::artifact::content_id::Kappa::of(&bytes).label(),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

fn request(root: &Path) -> String {
    let mut line = serde_json::json!({
        "spec": "lexlean/serve-request/1",
        "files": labels(root),
        "media_types": [OBLIGATIONS],
        "params": {"selection": "all"},
    })
    .to_string();
    line.push('\n');
    line
}

/// The requests of `serve` one line at a time; the step at an index runs
/// when that line is asked for, which is after the line before was answered.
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

fn serve<'a>(
    root: &Utf8Path,
    lines: Vec<String>,
    steps: Vec<(usize, Box<dyn FnOnce() + 'a>)>,
) -> Vec<String> {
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
    assert_eq!(exit, 0, "serve ends with 0");
    String::from_utf8(stdout)
        .expect("serve writes UTF-8")
        .lines()
        .map(str::to_owned)
        .collect()
}

fn command(root: &Utf8Path, arguments: &[&str]) -> String {
    let mut all = vec!["lexlean".to_owned()];
    all.extend(arguments.iter().map(|argument| (*argument).to_owned()));
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let exit = lexlean::cli::run(&all, root, &mut stdout, &mut stderr);
    assert_eq!(
        exit,
        0,
        "{arguments:?}: {}",
        String::from_utf8_lossy(&stderr)
    );
    String::from_utf8(stdout).expect("UTF-8")
}

/// The facet's body in an answer line.
fn body(line: &str) -> String {
    let answer: serde_json::Value = serde_json::from_str(line).expect("an answer line is JSON");
    let facets = answer["facets"].as_array().expect("facets");
    assert_eq!(facets.len(), 1, "one facet was asked for: {line}");
    assert_eq!(facets[0]["media_type"], OBLIGATIONS);
    assert_eq!(facets[0]["spec"], "lexlean/proof-obligations/1");
    facets[0]["body"].as_str().expect("a body").to_owned()
}

/// Every obligation of a document: `module/name` to its ID and the
/// `module/name` of each of its references.
fn rows(document: &str) -> BTreeMap<String, (String, BTreeSet<String>)> {
    let document: serde_json::Value = serde_json::from_str(document).expect("a document");
    assert_eq!(document["spec"], "lexlean/proof-obligations/1");
    let mut out = BTreeMap::new();
    let mut ids: BTreeMap<String, String> = BTreeMap::new();
    let mut stated: Vec<(String, String)> = Vec::new();
    for module in document["modules"].as_array().expect("modules") {
        let name = module["module"].as_str().expect("a module name");
        for row in module["obligations"].as_array().expect("obligations") {
            let key = format!("{name}/{}", row["name"].as_str().expect("a name"));
            let id = row["id"].as_str().expect("an ID").to_owned();
            let mut references = BTreeSet::new();
            for reference in row["references"].as_array().expect("references") {
                let target = format!(
                    "{}/{}",
                    reference["module"].as_str().unwrap_or(name),
                    reference["name"].as_str().expect("a reference name")
                );
                stated.push((
                    target.clone(),
                    reference["id"].as_str().expect("an ID").to_owned(),
                ));
                references.insert(target);
            }
            assert!(row["axioms"]["kind"].is_string(), "{key}: its axiom policy");
            assert_eq!(
                row["kind"] == "theorem",
                row["statement_id"].is_string() && row["proof"].is_string(),
                "{key}: a theorem, and only a theorem, has a statement ID and a proof form"
            );
            ids.insert(key.clone(), id.clone());
            out.insert(key, (id, references));
        }
    }
    for (target, id) in stated {
        assert_eq!(ids[&target], id, "a reference states its target's ID");
    }
    out
}

/// What reaches a member of `edited` by reference, the members included.
fn reaching(
    rows: &BTreeMap<String, (String, BTreeSet<String>)>,
    edited: &[&str],
) -> BTreeSet<String> {
    let mut reached: BTreeSet<String> = edited.iter().map(|name| (*name).to_owned()).collect();
    loop {
        let more: Vec<String> = rows
            .iter()
            .filter(|(name, (_, references))| {
                !reached.contains(*name) && references.iter().any(|to| reached.contains(to))
            })
            .map(|(name, _)| name.clone())
            .collect();
        if more.is_empty() {
            return reached;
        }
        reached.extend(more);
    }
}

/// The states asked about, each as the edits that differ from the example
/// and the declarations the edits change: the example, the example again, a
/// theorem's statement, a definition another module's definitions and
/// theorems reach, and the example once more.
const STATES: [(&[(&str, &str, &str)], &[&str]); 5] = [
    (&[], &[]),
    (&[], &[]),
    (
        &[(
            "src/Main.lex.tex",
            "((quadruple 3) = 12)",
            "(12 = (quadruple 3))",
        )],
        &["Main/quadruple_three"],
    ),
    (
        &[(
            "src/Kernel.lex.tex",
            "body: (apply step (apply step value)),",
            "body: (apply step value),",
        )],
        &["Kernel/applyTwice"],
    ),
    (&[], &[]),
];

fn apply(example: &Path, root: &Path, state: usize) {
    for file in ["src/Main.lex.tex", "src/Kernel.lex.tex"] {
        let mut text = std::fs::read_to_string(example.join(file)).expect("an example file");
        for (path, from, to) in STATES[state].0 {
            if *path == file {
                assert!(text.contains(from), "{file} holds `{from}`");
                text = text.replace(from, to);
            }
        }
        std::fs::write(root.join(file), text).expect("write");
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn obligations_are_keyed_by_declaration_id_and_only_the_delta_is_new() {
    let Some(repository) = repository() else {
        eprintln!("the crate is being tested outside its repository; nothing ran");
        return;
    };
    let example = repository.join("examples/production");
    let utf8 = |path: &Path| Utf8PathBuf::from_path_buf(path.to_path_buf()).expect("UTF-8");

    // Each state asked of a process of its own.
    let mut lines = Vec::new();
    let mut fresh = Vec::new();
    for state in 0..STATES.len() {
        let directory = tempfile::tempdir().expect("tempdir");
        let root = directory.path().join("project");
        copy_tree(&example, &root);
        apply(&example, &root, state);
        let line = request(&root);
        let answers = serve(&utf8(&root), vec![line.clone()], Vec::new());
        assert_eq!(answers.len(), 1);
        // The facet's body is what the command prints, byte for byte.
        assert_eq!(
            body(&answers[0]),
            command(&utf8(&root), &["--color", "never", "obligations", "--all"]),
            "state {state}: the facet is the command's stdout"
        );
        if state == 0 {
            // One notion of identity: the IDs `build` publishes (§21.9).
            let built: serde_json::Value = serde_json::from_str(&command(
                &utf8(&root),
                &["build", "--stdout", "--kind", "declarations", "--all"],
            ))
            .expect("the build document");
            let mut published = BTreeMap::new();
            for file in built["files"].as_array().expect("files") {
                let file: serde_json::Value =
                    serde_json::from_str(file["text"].as_str().expect("text")).expect("a file");
                let module = file["module"].as_str().expect("a module").to_owned();
                for row in file["declarations"].as_array().expect("rows") {
                    published.insert(
                        format!("{module}/{}", row["name"].as_str().expect("a name")),
                        row["id"].as_str().expect("an ID").to_owned(),
                    );
                }
            }
            let stated: BTreeMap<String, String> = rows(&body(&answers[0]))
                .into_iter()
                .map(|(name, (id, _))| (name, id))
                .collect();
            assert!(!stated.is_empty(), "the example has obligations");
            assert_eq!(stated, published, "the IDs are the ones build publishes");
        }
        fresh.push(answers[0].clone());
        lines.push(line);
    }

    // One process kept across the states.
    let directory = tempfile::tempdir().expect("tempdir");
    let root = directory.path().join("project");
    copy_tree(&example, &root);
    let steps: Vec<(usize, Box<dyn FnOnce() + '_>)> = (1..STATES.len())
        .map(|state| {
            let (example, root) = (example.clone(), root.clone());
            let step: Box<dyn FnOnce() + '_> = Box::new(move || apply(&example, &root, state));
            (state, step)
        })
        .collect();
    let kept = serve(&utf8(&root), lines, steps);
    assert_eq!(
        kept, fresh,
        "a kept process answers as a process of its own does"
    );

    // A host that keeps a verdict under each ID: what it has to check again.
    let mut judged: BTreeSet<String> = BTreeSet::new();
    let original = rows(&body(&kept[0]));
    for (state, line) in kept.iter().enumerate() {
        let document = body(line);
        assert!(
            !document.contains("verdict") && !document.contains("accepted"),
            "the document carries no verdict"
        );
        let now = rows(&document);
        let unseen: BTreeSet<String> = now
            .iter()
            .filter(|(_, (id, _))| !judged.contains(id))
            .map(|(name, _)| name.clone())
            .collect();
        let moved: BTreeSet<String> = now
            .iter()
            .filter(|(name, (id, _))| original.get(*name).map(|(was, _)| was) != Some(id))
            .map(|(name, _)| name.clone())
            .collect();
        let expected = reaching(&now, STATES[state].1);
        assert_eq!(
            moved, expected,
            "state {state}: the IDs that moved are those of what was edited and of what reaches it"
        );
        match state {
            0 => assert_eq!(unseen.len(), now.len(), "a first save checks everything"),
            2 => assert_eq!(
                unseen,
                BTreeSet::from(["Main/quadruple_three".to_owned()]),
                "a theorem edit checks that theorem again and nothing else"
            ),
            3 => {
                assert_eq!(unseen, expected, "a definition edit checks what reaches it");
                for name in [
                    "Kernel/applyTwice",
                    "Main/quadruple",
                    "Main/quadruple_three",
                ] {
                    assert!(unseen.contains(name), "{name} reaches the edit");
                }
                assert!(
                    !unseen.contains("Main/sum_three") && unseen.len() < now.len(),
                    "what does not reach the edit is not checked again"
                );
            }
            _ => assert!(
                unseen.is_empty(),
                "state {state}: nothing changed, so nothing is checked again"
            ),
        }
        judged.extend(now.into_values().map(|(id, _)| id));
    }
}
