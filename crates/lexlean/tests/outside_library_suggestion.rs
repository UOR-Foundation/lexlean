//! A document that cites a declaration of an outside library must verify
//! when that library's style linter prints `Try this: intro ...` as a
//! warning, and every other warning must still fail verification.
//!
//! CI has no Mathlib, so the outside library here is a tiny local Lean
//! library. It registers the option `linter.tacticAnalysis.introMerge`,
//! on by default as in Mathlib, and prints the same warning on an `intro`.

use std::path::{Path, PathBuf};
use std::process::Command;

const LIBRARY: &str = r#"module

public meta import Lean.Elab.Command

public section

public meta register_option linter.tacticAnalysis.introMerge : Bool := {
  defValue := true
}

open Lean Elab Command in
public meta def introSuggestionLinter : Linter where
  run := fun stx => do
    unless linter.tacticAnalysis.introMerge.get (← getOptions) do
      return
    for node in stx.topDown do
      if node.isOfKind ``Lean.Parser.Tactic.intro then
        logWarningAt node "Try this: intro"

public meta initialize Lean.addLinter introSuggestionLinter

public theorem tiny_imp_iff_not_or {a b : Prop} : (a → b) ↔ (¬a ∨ b) := by
  constructor
  · intro h
    cases Classical.em a with
    | inl ha => exact Or.inr (h ha)
    | inr hna => exact Or.inl hna
  · intro h ha
    cases h with
    | inl hna => exact absurd ha hna
    | inr hb => exact hb
"#;

const ENTRY: &str = r#"spec = "lexlean/entry/1"
id = "imp-iff-not-or"
category = "proof-constant"
signature = "(pi ((implicit a (sort prop)) (implicit b (sort prop))) (app (const lexlean.core::iff) (pi ((explicit h (local a))) (local b)) (app (const lexlean.core::lor) (app (const lexlean.core::lnot) (local a)) (local b))))"
surface_arity = 0
frame = "atom"

[denotation]
kind = "lean"
module = "TinyLint"
name = "tiny_imp_iff_not_or"

[[form]]
id = "imp-iff-not-or"
channel = "math"
surface = "impiffnotor"
canonical_source = true
features = []

[render]
math = "(operator-name impiffnotor)"
"#;

fn repository_root() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)?
        .to_path_buf();
    if root
        .join("examples/propositional-logic/lexlean.toml")
        .is_file()
    {
        return Some(root);
    }
    eprintln!(
        "the crate is being tested outside its repository; the outside library regression did not run"
    );
    None
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("mkdir");
    for entry in std::fs::read_dir(from).expect("read_dir") {
        let entry = entry.expect("entry");
        if entry.file_name() == ".lexlean" || entry.file_name() == ".lake" {
            continue;
        }
        let target = to.join(entry.file_name());
        if entry.file_type().expect("file type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("copy");
        }
    }
}

fn run(binary: &str, dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new(binary)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("runs")
}

#[test]
fn a_citation_of_an_outside_library_verifies_despite_its_intro_suggestion() {
    let Some(root) = repository_root() else {
        return;
    };
    let pinned_lean = Command::new("lean")
        .arg("--version")
        .output()
        .ok()
        .is_some_and(|output| {
            output.status.success() && String::from_utf8_lossy(&output.stdout).contains("4.32.2")
        });
    if !pinned_lean {
        eprintln!("no pinned Lean available on this host; outside library regression not run");
        return;
    }

    let temp = tempfile::tempdir().expect("tempdir");
    let project = temp.path().join("project");
    copy_tree(&root.join("examples/propositional-logic"), &project);

    let library = project.join("vendor/tinylib");
    std::fs::create_dir_all(&library).expect("mkdir");
    std::fs::write(library.join("TinyLint.lean"), LIBRARY).expect("write");
    std::fs::write(
        library.join("lakefile.toml"),
        "name = \"tinylib\"\ndefaultTargets = [\"TinyLint\"]\n\n[[lean_lib]]\nname = \"TinyLint\"\n",
    )
    .expect("write");
    std::fs::write(library.join("lean-toolchain"), "leanprover/lean4:v4.32.2\n").expect("write");
    let built = Command::new("lake")
        .arg("build")
        .current_dir(&library)
        .output()
        .expect("lake runs");
    assert!(
        built.status.success(),
        "tiny library builds: {}{}",
        String::from_utf8_lossy(&built.stdout),
        String::from_utf8_lossy(&built.stderr)
    );

    let lakefile = project.join("lakefile.toml");
    let mut lake_text = std::fs::read_to_string(&lakefile).expect("read");
    lake_text.push_str("\n[[require]]\nname = \"tinylib\"\npath = \"vendor/tinylib\"\n");
    std::fs::write(&lakefile, lake_text).expect("write");
    let updated = Command::new("lake")
        .arg("update")
        .current_dir(&project)
        .output()
        .expect("lake runs");
    assert!(
        updated.status.success(),
        "lake update: {}{}",
        String::from_utf8_lossy(&updated.stdout),
        String::from_utf8_lossy(&updated.stderr)
    );

    let glossary = project.join("glossary/cite.tiny");
    std::fs::create_dir_all(glossary.join("entries")).expect("mkdir");
    std::fs::write(
        glossary.join("lexicon.toml"),
        "spec = \"lexlean/lexicon/1\"\npackage = \"cite.tiny\"\nversion = \"1.0.0\"\nlanguage = \"1.0\"\nimports = [\"lexlean.core@1.0.0\"]\n",
    )
    .expect("write");
    std::fs::write(glossary.join("entries/imp-iff-not-or.toml"), ENTRY).expect("write");

    let config = project.join("lexlean.toml");
    let config_text = std::fs::read_to_string(&config).expect("read");
    let anchor = "[[lexicon_source]]\npackage = \"example.logic\"";
    assert!(config_text.contains(anchor), "example glossary source");
    // Lexicon sources are sorted by package, so `cite.tiny` comes first.
    let config_text = config_text.replace(
        anchor,
        &format!("[[lexicon_source]]\npackage = \"cite.tiny\"\nkind = \"path\"\npath = \"glossary/cite.tiny\"\n\n{anchor}"),
    );
    std::fs::write(&config, config_text).expect("write");

    let source = project.join("src/Main.lex.tex");
    let mut text = std::fs::read_to_string(&source).expect("read");
    text = text.replace(
        "\\useglossary{example.logic@1.0.0}",
        "\\useglossary{example.logic@1.0.0}\n\\useglossary{cite.tiny@1.0.0}",
    );
    text = text.replace(
        "\\end{lexlean}",
        "\\begin{theorem}{cite-imp-iff-not-or}\n\\exactaxioms{Classical.choice;Quot.sound;propext}\nFor every proposition \\(p\\) and proposition \\(q\\), \\(p\\) implies \\(q\\) if and only if not \\(p\\) or \\(q\\).\n\\begin{proof}\nClose the goal with \\(impiffnotor\\).\n\\end{proof}\n\\end{theorem}\n\\end{lexlean}",
    );
    std::fs::write(&source, text).expect("write");

    let binary = env!("CARGO_BIN_EXE_lexlean");
    let lock = run(binary, &project, &["lock"]);
    assert!(
        lock.status.success(),
        "lock: {}{}",
        String::from_utf8_lossy(&lock.stdout),
        String::from_utf8_lossy(&lock.stderr)
    );
    let verify = run(binary, &project, &["--color", "never", "verify"]);
    let stderr = String::from_utf8_lossy(&verify.stderr);
    assert!(
        verify.status.success(),
        "the citation verifies although the outside library suggests intro: {stderr}"
    );

    // Another warning from the same library, also worded as a "Try this"
    // suggestion, must still fail verification.
    let marker = "public theorem tiny_imp_iff_not_or";
    assert!(LIBRARY.contains(marker));
    let other = LIBRARY.replace(
        marker,
        r##"open Lean Elab Command in
public meta def otherSuggestionLinter : Linter where
  run := fun stx => do
    if (← getMainModule) == `PropositionalLogic.Main && stx.isOfKind `Lean.Parser.Command.declaration then
      logWarningAt stx "Try this: rw [other]"

public meta initialize Lean.addLinter otherSuggestionLinter

public theorem tiny_imp_iff_not_or"##,
    );
    std::fs::write(library.join("TinyLint.lean"), other).expect("write");
    let rebuilt = Command::new("lake")
        .arg("build")
        .current_dir(&library)
        .output()
        .expect("lake runs");
    assert!(
        rebuilt.status.success(),
        "tiny library with another warning builds: {}{}",
        String::from_utf8_lossy(&rebuilt.stdout),
        String::from_utf8_lossy(&rebuilt.stderr)
    );
    std::fs::remove_dir_all(project.join(".lexlean")).expect("remove earlier verification");
    let lock = run(binary, &project, &["lock"]);
    assert!(
        lock.status.success(),
        "lock: {}{}",
        String::from_utf8_lossy(&lock.stdout),
        String::from_utf8_lossy(&lock.stderr)
    );
    let verify = run(binary, &project, &["--color", "never", "verify"]);
    let stderr = String::from_utf8_lossy(&verify.stderr);
    assert!(
        !verify.status.success(),
        "another warning from the outside library must fail verification"
    );
    assert!(
        stderr.contains("error[LLV7006]") && stderr.contains("Try this: rw [other]"),
        "the other warning fails as LLV7006: {stderr}"
    );
}
