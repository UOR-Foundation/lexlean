//! The `verification` suite: VR-01..VR-25.

use lexlean::{Selection, VerifyRequest};

use crate::support::{self, P};

/// The declaration name before either exact axiom-payload suffix.
fn quoted_name(line: &str) -> String {
    let payload = line.split("info: ").last().unwrap_or(line);
    let body = payload.strip_prefix('\'').unwrap_or(payload);
    body.strip_suffix("' does not depend on any axioms")
        .or_else(|| {
            body.strip_suffix(']')
                .and_then(|body| body.rsplit_once("' depends on axioms: ["))
                .map(|(name, _)| name)
        })
        .unwrap_or("Demo.M.unknown")
        .to_owned()
}

fn process_records(dir: &camino::Utf8Path) -> Vec<serde_json::Value> {
    support::file_set(dir)
        .into_iter()
        .map(|name| {
            serde_json::from_slice(&std::fs::read(dir.join(name).as_std_path()).expect("read"))
                .expect("a process record parses")
        })
        .collect()
}

/// One audit must report every user policy violation before publication (#377).
fn multiple_policy_violations() {
    let _guard = support::env_shared();
    let project = P::example();
    project.edit("lexlean.toml", "language = \"1.0\"", "language = \"1.2\"");
    let source = r#"\begin{lexlean}{Main}
\useglossary{lexlean.std.nat@1.2.0}
\title{Natural number addition}
\begin{semanticmodule}
definition{
  name: first,
  parameters: [xs : (List String)],
  result: String,
  body: (prim join xs "," : String),
  executable: true
}

definition{
  name: second,
  parameters: [xs : (List String)],
  result: String,
  body: (prim join xs ";" : String),
  executable: true
}

definition{
  name: third,
  parameters: [b : Bytes],
  result: (Option String),
  body: (prim utf8_decode b : (Option String)),
  executable: true,
  axioms: [propext]
}
\end{semanticmodule}
\end{lexlean}
"#;
    project.write("src/Main.lex.tex", source);
    project.relock();
    let (exit, json, stderr) = project.cli(&["verify", "--diagnostic-format", "json"]);
    assert_eq!(exit, 1, "{stderr}");
    let json: serde_json::Value = serde_json::from_str(&json).expect("JSON command result");
    let diagnostics = json["diagnostics"].as_array().expect("diagnostics");
    assert_eq!(diagnostics.len(), 3, "every policy failure: {json}");
    for (diagnostic, name) in diagnostics.iter().zip(["first", "second", "third"]) {
        assert_eq!(diagnostic["code"], "LLV7005");
        assert!(diagnostic["message"]
            .as_str()
            .expect("message")
            .contains(&format!(".Main.{name}`")));
        let span = &diagnostic["primary"];
        assert_eq!(span["path"], "src/Main.lex.tex");
        let start = span["byte_start"].as_u64().expect("start") as usize;
        let end = span["byte_end"].as_u64().expect("end") as usize;
        assert!(source[start..end].contains(&format!("name: {name},")));
        assert!(end - start < source.len() / 2);
    }
    assert!(support::file_set(&project.root.join(".lexlean/verified")).is_empty());
}

/// A natural-number model of semantic theorems, for scoped refutation.
fn refutation_source(theorems: &str) -> String {
    format!(
        "\\begin{{lexlean}}{{Main}}\n\\useglossary{{lexlean.std.bool@1.2.0}}\n\\useglossary{{lexlean.std.nat@1.2.0}}\n\\title{{Natural number addition}}\n\\begin{{semanticmodule}}\n{theorems}\\end{{semanticmodule}}\n\\end{{lexlean}}\n"
    )
}

fn closed(name: &str, statement: &str, proof: &str, axioms: &str) -> String {
    format!(
        "theorem{{\n  name: {name},\n  parameters: [],\n  statement: {statement},\n  proof: {proof},\n  axioms: [{axioms}]\n}}\n\n"
    )
}

/// Verify `theorems` through the CLI: the exit code and the diagnostics.
fn verify_theorems(theorems: &str) -> (P, i32, Vec<serde_json::Value>) {
    verify_source("1.2", &refutation_source(theorems))
}

/// Verify a project of `language` whose one module is `source`.
fn verify_source(language: &str, source: &str) -> (P, i32, Vec<serde_json::Value>) {
    let project = P::example();
    project.edit(
        "lexlean.toml",
        "language = \"1.0\"",
        &format!("language = \"{language}\""),
    );
    project.edit(
        "lexlean.toml",
        "\n[[lexicon_source]]\npackage = \"lexlean.std.nat\"",
        "\n[[lexicon_source]]\npackage = \"lexlean.std.bool\"\nkind = \"builtin\"\n\n[[lexicon_source]]\npackage = \"lexlean.std.nat\"",
    );
    project.write("src/Main.lex.tex", source);
    project.relock();
    let (exit, json, stderr) = project.cli(&["verify", "--diagnostic-format", "json"]);
    let json: serde_json::Value =
        serde_json::from_str(&json).unwrap_or_else(|_| panic!("JSON result: {stderr}"));
    let diagnostics = json["diagnostics"].as_array().cloned().unwrap_or_default();
    (project, exit, diagnostics)
}

fn codes(diagnostics: &[serde_json::Value]) -> Vec<&str> {
    diagnostics
        .iter()
        .filter_map(|diagnostic| diagnostic["code"].as_str())
        .collect()
}

fn notes(diagnostic: &serde_json::Value) -> String {
    diagnostic["notes"].to_string()
}

/// VR-24 (SPEC.md §22.14): scoped refutation.
fn scoped_refutation() {
    let _guard = support::env_shared();
    let truth = closed("sum_true", "((2 + 3) = 5)", "decide{}", "");
    let falsehood = closed("sum_false", "((2 + 2) = 5)", "decide{}", "");

    // A true closed claim verifies, and nothing is refuted.
    let (project, exit, diagnostics) = verify_theorems(&truth);
    assert_eq!(exit, 0, "{diagnostics:?}");
    assert!(support::file_set(&project.root.join(".lexlean/refutations")).is_empty());

    // A false closed claim beside a true one is refuted: one LLV7019 at the
    // claim, naming the negation the compiler stated and its attestation,
    // published under refutations/ and never under verified/.
    let (project, exit, diagnostics) = verify_theorems(&format!("{truth}{falsehood}"));
    assert_eq!(exit, 1, "{diagnostics:?}");
    assert_eq!(codes(&diagnostics), vec!["LLV7019"], "{diagnostics:?}");
    let refuted = &diagnostics[0];
    let message = refuted["message"].as_str().expect("message");
    assert!(message.contains("`sum_false` is refuted"), "{message}");
    assert!(message.contains("refutation attestation"), "{message}");
    assert!(
        !message.contains("¬("),
        "the statement is a note: {message}"
    );
    let negation = notes(refuted);
    assert!(
        negation.contains("verified negation: ¬(") && negation.contains("= 5"),
        "{negation}"
    );
    assert!(negation.contains("generated by the compiler"));
    let source = refutation_source(&format!("{truth}{falsehood}"));
    let start = refuted["primary"]["byte_start"].as_u64().expect("start") as usize;
    let claim = source.find("name: sum_false,").expect("the claim");
    let claim = (
        source[..claim].rfind("theorem{").expect("its opening"),
        claim + source[claim..].find("}\n").expect("its close"),
    );
    assert!(
        claim.0 <= start && start < claim.1,
        "the refutation is located at the claim"
    );
    assert!(support::file_set(&project.root.join(".lexlean/verified")).is_empty());
    let refutations = project.root.join(".lexlean/refutations");
    let attestation = support::file_set(&refutations)
        .into_iter()
        .find(|file| file.ends_with("/attestation.json"))
        .map(|file| refutations.join(file))
        .expect("the refutation's attestation");
    let attestation: serde_json::Value =
        serde_json::from_slice(&std::fs::read(attestation.as_std_path()).expect("attestation"))
            .expect("parses");
    let row = attestation["declarations"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|row| {
            row["name"]
                .as_str()
                .is_some_and(|name| name.ends_with(".sum_false"))
        })
        .expect("the negation's row");
    assert_eq!(row["policy"]["kind"].as_str(), Some("allow"), "{row}");

    // An open claim is never refuted, whatever decide or omega report.
    let open = "theorem{\n  name: open_false,\n  parameters: [n : Nat],\n  statement: ((n + 1) = n),\n  proof: decide{},\n  axioms: []\n}\n\n";
    let (_, exit, diagnostics) = verify_theorems(open);
    assert_eq!(exit, 1);
    assert!(!codes(&diagnostics).contains(&"LLV7019"), "{diagnostics:?}");

    // An author's own opposite claim proves nothing about the false one: a
    // tautology beside it verifies, and the refutation still states the
    // compiler's negation of the claim itself.
    let tautology = closed("same_same", "((2 + 2) = (2 + 2))", "decide{}", "");
    let (_, _, diagnostics) = verify_theorems(&format!("{tautology}{falsehood}"));
    assert_eq!(codes(&diagnostics), vec!["LLV7019"], "{diagnostics:?}");
    assert!(diagnostics[0]["message"]
        .as_str()
        .is_some_and(|m| m.contains("`sum_false`")));
}

/// The statement directory of a project: each settled theorem's verdict and
/// block by its short name, and every block by its digest.
struct StatementBlocks {
    settled: std::collections::BTreeMap<String, (String, Vec<u8>)>,
    blocks: std::collections::BTreeMap<String, Vec<u8>>,
}

impl StatementBlocks {
    fn of(project: &P) -> Self {
        use lexlean::artifact::content_id::Kappa;
        let root = project.root.join(".lexlean/statements");
        let mut blocks = std::collections::BTreeMap::new();
        let mut index = None;
        for file in support::file_set(&root) {
            let bytes = std::fs::read(root.join(&file).as_std_path()).expect("a statement file");
            if let Some(name) = file.strip_prefix("blocks/") {
                let digest = Kappa::of(&bytes).hex().to_owned();
                assert_eq!(name, format!("{digest}.block"), "a block's name");
                blocks.insert(digest, bytes);
            } else {
                assert_eq!(file, "index.json", "the only other file");
                index = Some(bytes);
            }
        }
        let index: serde_json::Value =
            serde_json::from_slice(&index.expect("the index")).expect("parses");
        assert_eq!(index["spec"], "lexlean/statements/1");
        assert_eq!(
            index["semantic_id"],
            project.check_ok().semantic_id.label(),
            "the index names the model it is about"
        );
        let mut found = Self {
            settled: std::collections::BTreeMap::new(),
            blocks,
        };
        for row in index["statements"].as_array().expect("rows") {
            let text = |key: &str| row[key].as_str().expect("text").to_owned();
            let named = |key: &str| found.blocks[text(key).trim_start_matches("blake3:")].clone();
            let (name, block, model) = (text("name"), named("block"), named("model"));
            assert!(holds(&block, name.as_bytes()), "{name}");
            assert!(holds(&model, b"lexlean.model/1"), "{name}");
            assert!(found.linked(&block).contains(&&model), "{name}: its model");
            let short = name.rsplit('.').next().expect("a name").to_owned();
            found.settled.insert(short, (text("verdict"), block));
        }
        found
    }

    /// The blocks `block` links.
    fn linked(&self, block: &[u8]) -> Vec<&Vec<u8>> {
        self.blocks
            .iter()
            .filter(|(digest, _)| {
                let digest: Vec<u8> = (0..32)
                    .map(|at| u8::from_str_radix(&digest[2 * at..2 * at + 2], 16).expect("hex"))
                    .collect();
                holds(block, &digest)
            })
            .map(|(_, linked)| linked)
            .collect()
    }
}

fn holds(bytes: &[u8], part: &[u8]) -> bool {
    bytes.windows(part.len()).any(|window| window == part)
}

/// VR-25 (SPEC.md §22.15): a run writes a block for each claim it settled.
fn statement_blocks_of_each_verdict() {
    let _guard = support::env_shared();
    let truth = closed("sum_true", "((2 + 3) = 5)", "decide{}", "");
    let falsehood = closed("sum_false", "((2 + 2) = 5)", "decide{}", "");
    let open = "theorem{\n  name: open_false,\n  parameters: [n : Nat],\n  statement: ((n + 1) = n),\n  proof: decide{},\n  axioms: []\n}\n\n";

    let (project, exit, diagnostics) = verify_theorems(&truth);
    assert_eq!(exit, 0, "{diagnostics:?}");
    let found = StatementBlocks::of(&project);
    assert_eq!(found.settled.len(), 1);
    let (verdict, block) = &found.settled["sum_true"];
    assert_eq!(verdict, "proved");
    let attestation = support::file_set(&project.root.join(".lexlean/verified"))
        .into_iter()
        .find_map(|file| file.strip_suffix("/attestation.json").map(str::to_owned))
        .expect("the attestation");
    assert!(holds(block, format!("blake3:{attestation}").as_bytes()));
    assert!(holds(block, b"((2 + 3) = 5)"));
    assert!(!holds(block, b"diagnostic"));

    // The model the block links names the project's files, and its links lead
    // to their bytes.
    let model = found.linked(block);
    assert_eq!(model.len(), 1, "a proved block links its model alone");
    for named in ["lexlean.model/1", "src/Main.lex.tex", "lean-toolchain"] {
        assert!(holds(model[0], named.as_bytes()), "{named}");
    }
    let sources = found.linked(model[0]);
    assert_eq!(sources.len() + 2, found.blocks.len(), "no block is loose");
    for file in ["lexlean.lock", "src/Main.lex.tex", "lean-toolchain"] {
        let bytes = std::fs::read(project.root.join(file).as_std_path()).expect("a file");
        assert!(sources.iter().any(|source| holds(source, &bytes)), "{file}");
    }

    let declarations = format!("{truth}{falsehood}{open}");
    let (project, exit, diagnostics) = verify_theorems(&declarations);
    assert_eq!(exit, 1, "{diagnostics:?}");
    assert_refuted(&diagnostics, &declarations, "sum_false");
    assert!(
        !serde_json::json!(diagnostics)
            .to_string()
            .contains("statement blocks"),
        "the blocks are no part of the answer: {diagnostics:?}"
    );
    let (again, _, stderr) = project.cli(&["verify"]);
    assert_eq!(again, exit);
    let last = stderr.lines().last().expect("a last line");
    assert_eq!(last, "statement blocks: .lexlean/statements");
    let found = StatementBlocks::of(&project);
    let settled: Vec<&str> = found.settled.keys().map(String::as_str).collect();
    assert_eq!(
        settled,
        ["open_false", "sum_false"],
        "a true claim beside them is not judged"
    );

    let (verdict, block) = &found.settled["open_false"];
    assert_eq!(verdict, "uncertain");
    assert!(holds(block, "∀ (n : Nat), ((n + 1) = n)".as_bytes()));
    assert!(holds(block, b"LLV7002") && !holds(block, b"lexlean_label"));

    let (verdict, block) = &found.settled["sum_false"];
    assert_eq!(verdict, "refuted");
    assert!(holds(block, b"LLV7019") && !holds(block, b"lexlean_label"));
    let linked = found.linked(block);
    assert_eq!(linked.len(), 2, "its model and its refutation");
    let negation = linked
        .into_iter()
        .find(|linked| holds(linked, b"negates"))
        .expect("the negation's block");
    assert!(holds(negation, "¬(((2 + 2) = 5))".as_bytes()));
    assert!(holds(negation, b"proved") && !holds(negation, b"statement_id"));
    assert!(!holds(negation, b"sum_false"), "a negation has no name");
}

/// VR-25: changing only a theorem's proof leaves its claim's text alone, also
/// when the theorem line then writes a parameter as `_name`.
fn a_claims_text_is_not_its_proofs() {
    let _guard = support::env_shared();
    let claim = "∀ (n : Nat) (m : Nat), ((n + 0) = n)";
    let mut lines = std::collections::BTreeSet::new();
    for proof in [
        "reflexivity{}",
        "cases{branches: [{proof: reflexivity{}, binders: [], constructor: zero}, {proof: reflexivity{}, binders: [k], constructor: succ}], scrutinee: m}",
    ] {
        let (project, exit, diagnostics) = verify_theorems(&format!(
            "theorem{{\n  name: add_zero,\n  parameters: [n : Nat, m : Nat],\n  statement: ((n + 0) = n),\n  proof: {proof},\n  axioms: []\n}}\n\n"
        ));
        assert_eq!(exit, 0, "{diagnostics:?}");
        let (verdict, block) = &StatementBlocks::of(&project).settled["add_zero"];
        assert_eq!(verdict, "proved");
        assert!(holds(block, claim.as_bytes()), "{proof}");
        let build = project.root.join(".lexlean/build");
        for file in support::file_set(&build) {
            if file.ends_with(".lean") {
                let text = std::fs::read_to_string(build.join(&file).as_std_path()).expect("text");
                lines.extend(
                    text.lines()
                        .filter(|line| line.starts_with("public theorem add_zero"))
                        .map(str::to_owned),
                );
            }
        }
    }
    assert_eq!(lines.len(), 2, "the two theorem lines differ: {lines:?}");
}

/// VR-25: no statement block exists while a run is still working, so a run
/// stopped halfway leaves none. `lake` is the pinned one, except that it notes
/// what the statement directory holds when it compiles a negation: by then the
/// project's own verification has failed, and its claims have their diagnostics.
fn statement_blocks_come_last() {
    if !support::posix_shell_backed("VR-25") {
        return;
    }
    let noting = support::fake_toolchain(&[(
        "lake",
        "#!/bin/sh\nreal=\"$(dirname \"$(readlink -f \"$(dirname \"$0\")/lean\")\")/lake\"\nif [ \"$1\" = \"env\" ] && [ \"$2\" = \"lean\" ]; then\n  for argument in \"$@\"; do\n    case \"$argument\" in\n      */.lexlean/*/lean-src/*.lean)\n        if grep -qF '¬(' \"$argument\"; then\n          root=\"${argument%%/.lexlean/*}\"\n          find \"$root/.lexlean/statements\" -type f >> \"$root/halfway\" 2>/dev/null\n        fi\n        ;;\n    esac\n  done\nfi\nexec \"$real\" \"$@\"\n",
    )]);
    let home = noting.path().to_string_lossy().into_owned();
    support::with_env(&[("ELAN_HOME", Some(&home))], || {
        let model = closed("sum_false", "((2 + 2) = 5)", "decide{}", "");
        let (project, exit, diagnostics) = verify_theorems(&model);
        assert_eq!(exit, 1, "{diagnostics:?}");
        let halfway = std::fs::read_to_string(project.root.join("halfway").as_std_path())
            .expect("the refutation run was seen");
        assert_eq!(halfway, "", "no block before the run is over");
        assert_eq!(StatementBlocks::of(&project).settled.len(), 1);
    });
}

/// VR-25: a failed verification that writes no block says why in one line,
/// after the diagnostics it gives anyway and with the same exit code.
fn a_failure_without_statement_blocks_says_why() {
    let _guard = support::env_shared();
    let falsehood = closed("sum_false", "((2 + 2) = 5)", "reflexivity{}", "");
    let (project, exit, diagnostics) = verify_theorems(&falsehood);
    assert_eq!(codes(&diagnostics), vec!["LLV7002"], "{diagnostics:?}");
    // A file where the directory goes: the blocks cannot be written.
    let statements = project.root.join(".lexlean/statements");
    std::fs::remove_dir_all(statements.as_std_path()).expect("the first run's blocks");
    std::fs::write(statements.as_std_path(), "").expect("a file in their place");
    let (without, json, _) = project.cli(&["verify", "--diagnostic-format", "json"]);
    let json: serde_json::Value = serde_json::from_str(&json).expect("one result");
    assert_eq!(without, exit);
    assert_eq!(
        json["diagnostics"].as_array(),
        Some(&diagnostics),
        "the same answer with and without blocks"
    );
    let (_, _, stderr) = project.cli(&["verify"]);
    let reasons: Vec<&str> = stderr
        .lines()
        .filter(|line| line.starts_with("no statement blocks: "))
        .collect();
    assert_eq!(reasons.len(), 1, "{stderr}");

    let project = P::example();
    project.edit("src/Main.lex.tex", "natural number", "banana number");
    let (exit, _, stderr) = project.cli(&["verify"]);
    assert_eq!(exit, 1);
    assert!(
        stderr.ends_with("no statement blocks: the run settled no claim\n"),
        "{stderr}"
    );
}

/// VR-25: a run that writes no index leaves none, wherever it stops, and a
/// block that is not what its name says is never overwritten.
fn no_verdict_of_an_earlier_run_looks_current() {
    let _guard = support::env_shared();
    let truth = closed("sum_true", "((2 + 3) = 5)", "decide{}", "");
    let good = || {
        let (project, exit, diagnostics) = verify_theorems(&truth);
        assert_eq!(exit, 0, "{diagnostics:?}");
        let blocks = StatementBlocks::of(&project).blocks;
        (project, blocks)
    };
    let fails = |project: &P, reason: &str| {
        let (exit, _, stderr) = project.cli(&["verify"]);
        assert_eq!(exit, 1, "{stderr}");
        let last = stderr.lines().last().expect("a last line");
        assert!(
            last.starts_with("no statement blocks: ") && last.contains(reason),
            "{stderr}"
        );
    };
    let files = |project: &P| support::file_set(&project.root.join(".lexlean/statements"));

    // The project moves to language 1.1, with a claim Lean rejects.
    let (project, blocks) = good();
    project.edit("lexlean.toml", "language = \"1.2\"", "language = \"1.1\"");
    project.write(
        "src/Main.lex.tex",
        r#"\begin{lexlean}{Main}
\useglossary{lexlean.std.nat@1.1.0}
\title{Natural number addition}
\begin{semanticmodule}
\semanticdata{{"declarations":[{"axioms":[],"kind":"theorem","name":"sum_false","parameters":[],"proof":{"kind":"decide"},"statement":{"kind":"eq","left":{"kind":"add","left":{"kind":"nat","value":"2"},"right":{"kind":"nat","value":"2"}},"right":{"kind":"nat","value":"5"}}}],"spec":"lexlean/semantic-module/1"}}
\end{semanticmodule}
\end{lexlean}
"#,
    );
    project.relock();
    fails(&project, "move it to language 1.2");
    let left = files(&project);
    assert!(!left.contains("index.json"), "{left:?}");
    assert_eq!(left.len(), blocks.len(), "the blocks stay");

    // A source that does not pass `check`.
    let (project, _) = good();
    let source = refutation_source(&truth);
    project.write("src/Main.lex.tex", &source.replace("sum_true", "sum true"));
    fails(&project, "the run settled no claim");
    assert!(!files(&project).contains("index.json"));

    // The next good run writes the index again, over the blocks that stayed.
    project.write("src/Main.lex.tex", &source);
    let (exit, _, stderr) = project.cli(&["verify"]);
    assert_eq!(exit, 0, "{stderr}");
    let found = StatementBlocks::of(&project);
    assert_eq!(found.settled.len(), 1);

    // A changed block: the verdict stands, and nothing vouches for the block.
    let digest = found.blocks.keys().next().expect("a block");
    let block = project
        .root
        .join(format!(".lexlean/statements/blocks/{digest}.block"));
    std::fs::write(block.as_std_path(), "changed").expect("write");
    let (exit, stdout, stderr) = project.cli(&["verify"]);
    assert_eq!(exit, 0, "{stderr}");
    assert!(
        stdout.contains("no statement blocks: ") && stdout.contains("refusing to overwrite"),
        "{stdout}"
    );
    assert!(!files(&project).contains("index.json"));
    let kept = std::fs::read(block.as_std_path()).expect("read");
    assert_eq!(kept, b"changed");
}

/// VR-25: a claim that depends on a declaration Lean rejected is not settled,
/// even when its own proof is rejected too; the claims beside it are.
fn a_claim_on_a_rejected_declaration_has_no_block() {
    let _guard = support::env_shared();
    let recursion = "definition{\n  name: same,\n  parameters: [number : Nat],\n  result: Nat,\n  body: number,\n  axioms: []\n}\n\ntheorem{\n  name: countdown_decreases,\n  parameters: [number : Nat, steps : Nat],\n  statement: (((number <? 2) = false) -> ((prim subtract number 2 : Nat) < number)),\n  proof: simplify{definitions: [same]},\n  axioms: []\n}\n\ndefinition{\n  name: countdown,\n  parameters: [number : Nat, steps : Nat],\n  result: Nat,\n  body: (if (number <? 2) then steps else (countdown (prim subtract number 2 : Nat) (steps + 1))),\n  axioms: [Quot.sound, propext],\n  termination: {evidence: [countdown_decreases], measure: number}\n}\n\n";
    let dependent = closed(
        "countdown_false",
        "((countdown 5 0) = 9)",
        "decide{}",
        "Quot.sound, propext",
    );
    let falsehood = closed("sum_false", "((2 + 2) = 5)", "decide{}", "");
    let model = format!("{recursion}{dependent}{falsehood}");
    let (project, exit, diagnostics) = verify_theorems(&model);
    assert_eq!(exit, 1, "{diagnostics:?}");
    assert_uncertain(&diagnostics, &model, "countdown_false");
    let settled: Vec<(String, String)> = StatementBlocks::of(&project)
        .settled
        .into_iter()
        .map(|(name, (verdict, _))| (name, verdict))
        .collect();
    assert_eq!(
        settled,
        [
            ("countdown_decreases".to_owned(), "uncertain".to_owned()),
            ("sum_false".to_owned(), "refuted".to_owned()),
        ]
    );
}

/// VR-25: a project that uses a source package has no block and is told which
/// package, whether it verifies or fails.
fn a_project_with_a_source_package_has_no_blocks() {
    let _guard = support::env_shared();
    let project = P::package_workspace("lib");
    // The file as it is written: `P::edit` reads a module as data, where the
    // notation's own text is not found.
    let edit = |from: &str, to: &str| {
        let text = project.read_raw("src/Util.lex.tex");
        assert!(
            text.contains(from),
            "src/Util.lex.tex does not contain {from:?}"
        );
        project.write_raw("src/Util.lex.tex", &text.replacen(from, to, 1));
    };
    edit(
        ",\n  production: {effects: [overflow], targets: [rust-core, rust-std]}",
        "",
    );
    project.relock();
    let line = "no statement blocks: the project uses the source package `base`, which a model block cannot hold yet\n";
    let (exit, stdout, stderr) = project.cli(&["verify"]);
    assert_eq!(exit, 0, "{stderr}");
    assert!(stdout.ends_with(line), "{stdout}");
    edit("= 9)", "= 8)");
    let (exit, _, stderr) = project.cli(&["verify"]);
    assert_eq!(exit, 1);
    assert!(
        stderr.contains("LLV7002") && stderr.ends_with(line),
        "{stderr}"
    );
    assert!(support::file_set(&project.root.join(".lexlean/statements")).is_empty());
}

/// VR-25: a claim's text gives every parameter its plain name, so no parameter
/// may share a name the statement reads otherwise. Language 1.2 refuses each
/// such theorem. Language 1.1 takes the last, whose plain text would state
/// another claim, and it has no block.
fn no_parameter_captures_a_name_of_its_claim() {
    let _guard = support::env_shared();
    let total = "definition{\n  name: total,\n  parameters: [n : Nat],\n  result: Nat,\n  body: n,\n  axioms: []\n}\n\n";
    for (before, types, parameters, statement, refused) in [
        (
            "",
            "",
            "n : Nat, n : Nat",
            "(n = n)",
            "duplicate parameter `n`",
        ),
        (
            "",
            "A, A",
            "x : A",
            "(x = x)",
            "duplicate type parameter `A`",
        ),
        ("", "A", "A : Nat", "(A = A)", "also bound as a value"),
        (
            "",
            "A",
            "n : Nat",
            "(forall (A : Nat), (A = A))",
            "also bound as a value",
        ),
        ("", "", "_n : Nat", "(2 = 2)", "invalid binder name `_n`"),
        (
            "",
            "",
            "List : Nat",
            "(2 = 2)",
            "the built-in Lean name `List`",
        ),
        (
            total,
            "",
            "total : Nat",
            "((total 2) = 2)",
            "spelled like the declaration `total`",
        ),
    ] {
        let types = if types.is_empty() {
            String::new()
        } else {
            format!("  type_parameters: [{types}],\n")
        };
        let project = P::example();
        project.edit("lexlean.toml", "language = \"1.0\"", "language = \"1.2\"");
        project.edit(
            "lexlean.toml",
            "\n[[lexicon_source]]\npackage = \"lexlean.std.nat\"",
            "\n[[lexicon_source]]\npackage = \"lexlean.std.bool\"\nkind = \"builtin\"\n\n[[lexicon_source]]\npackage = \"lexlean.std.nat\"",
        );
        project.write(
            "src/Main.lex.tex",
            &refutation_source(&format!(
                "{before}theorem{{\n  name: clash,\n{types}  parameters: [{parameters}],\n  statement: {statement},\n  proof: reflexivity{{}},\n  axioms: []\n}}\n\n"
            )),
        );
        project.relock();
        let (exit, _, stderr) = project.cli(&["check"]);
        assert_eq!(exit, 1, "{parameters}: {stderr}");
        assert!(
            stderr.contains("LLT4001") && stderr.contains(refused),
            "{parameters}: {stderr}"
        );
    }

    let source = r#"\begin{lexlean}{Main}
\useglossary{lexlean.std.nat@1.1.0}
\title{Natural number addition}
\begin{semanticmodule}
\semanticdata{{"declarations":[{"axioms":[],"body":{"kind":"var","name":"n"},"kind":"definition","name":"total","parameters":[{"name":"n","type":{"kind":"nat"}}],"result":{"kind":"nat"}},{"axioms":[],"kind":"theorem","name":"clash","parameters":[{"name":"total","type":{"kind":"nat"}}],"proof":{"kind":"reflexivity"},"statement":{"kind":"eq","left":{"arguments":[{"kind":"nat","value":"2"}],"function":{"name":"total"},"kind":"call"},"right":{"kind":"nat","value":"2"}}}],"spec":"lexlean/semantic-module/1"}}
\end{semanticmodule}
\end{lexlean}
"#;
    let (project, exit, diagnostics) = verify_source("1.1", source);
    assert_eq!(exit, 0, "{diagnostics:?}");
    assert!(support::file_set(&project.root.join(".lexlean/statements")).is_empty());
}

/// VR-25: a project of an earlier language verifies as it did, and is told why
/// it has no statement block.
fn statement_blocks_need_language_1_2() {
    let project = P::example();
    let verified = support::verify_ok(&project);
    let reason = verified.statements.expect_err("no blocks in language 1.0");
    assert!(reason.contains("move it to language 1.2"), "{reason}");
    assert!(support::file_set(&project.root.join(".lexlean/statements")).is_empty());
}

/// The diagnostics located in the declaration `name` of `declarations`.
fn located<'a>(
    diagnostics: &'a [serde_json::Value],
    declarations: &str,
    name: &str,
) -> Vec<&'a serde_json::Value> {
    let source = refutation_source(declarations);
    let at = source
        .find(&format!("name: {name},"))
        .unwrap_or_else(|| panic!("no declaration `{name}`"));
    let start = source[..at].rfind('{').expect("its opening");
    let start = source[..start].rfind('\n').map_or(0, |line| line + 1);
    let end = source[at..]
        .find("}\n\n")
        .map_or(source.len(), |close| at + close);
    diagnostics
        .iter()
        .filter(|diagnostic| {
            diagnostic["primary"]["byte_start"]
                .as_u64()
                .is_some_and(|byte| (start..end).contains(&(byte as usize)))
        })
        .collect()
}

/// `name` is refuted: every diagnostic located in it is one `LLV7019`.
fn assert_refuted(diagnostics: &[serde_json::Value], declarations: &str, name: &str) {
    let found = located(diagnostics, declarations, name);
    assert_eq!(found.len(), 1, "`{name}`: {diagnostics:?}");
    assert_eq!(found[0]["code"], "LLV7019", "`{name}`: {diagnostics:?}");
    assert!(found[0]["message"]
        .as_str()
        .is_some_and(|message| message.contains(&format!("`{name}` is refuted"))));
}

/// `name` is uncertain: it has diagnostics, and each is `LLV7002`.
/// Their notes are returned.
fn assert_uncertain(diagnostics: &[serde_json::Value], declarations: &str, name: &str) -> String {
    let found = located(diagnostics, declarations, name);
    assert!(!found.is_empty(), "`{name}`: {diagnostics:?}");
    for diagnostic in &found {
        assert_eq!(diagnostic["code"], "LLV7002", "`{name}`: {diagnostics:?}");
    }
    found.into_iter().map(notes).collect()
}

/// VR-24: what is said of a claim depends only on the claim and what it
/// depends on. Each project here holds a claim to refute beside a failure
/// that is not its own.
fn refutation_is_per_claim() {
    let _guard = support::env_shared();
    let falsehood = closed("sum_false", "((2 + 2) = 5)", "decide{}", "");
    let second = closed("product_false", "((3 + 3) = 7)", "decide{}", "");
    let open = "theorem{\n  name: open_false,\n  parameters: [n : Nat],\n  statement: ((n + 1) = n),\n  proof: decide{},\n  axioms: []\n}\n\n";
    let fails = |declarations: &str| {
        let (project, exit, diagnostics) = verify_theorems(declarations);
        assert_eq!(exit, 1, "{diagnostics:?}");
        assert!(support::file_set(&project.root.join(".lexlean/verified")).is_empty());
        diagnostics
    };

    // A false closed claim beside a false open one: the first is refuted, and
    // the open one is not, whatever `decide` reports of it.
    let model = format!("{falsehood}{open}");
    let diagnostics = fails(&model);
    assert_refuted(&diagnostics, &model, "sum_false");
    assert_uncertain(&diagnostics, &model, "open_false");

    // Beside a true claim its tactic cannot prove, since it unfolds only a
    // definition the claim does not name: only the false one is refuted.
    let hard = "definition{\n  name: same,\n  parameters: [number : Nat],\n  result: Nat,\n  body: number,\n  axioms: []\n}\n\ntheorem{\n  name: two_less,\n  parameters: [number : Nat],\n  statement: (((number <? 2) = false) -> ((prim subtract number 2 : Nat) < number)),\n  proof: simplify{definitions: [same]},\n  axioms: []\n}\n\n";
    let model = format!("{hard}{falsehood}");
    let diagnostics = fails(&model);
    assert_refuted(&diagnostics, &model, "sum_false");
    assert_uncertain(&diagnostics, &model, "two_less");

    // Two false closed claims beside an unrelated failure: both are refuted.
    let model = format!("{falsehood}{open}{second}");
    let diagnostics = fails(&model);
    assert_refuted(&diagnostics, &model, "sum_false");
    assert_refuted(&diagnostics, &model, "product_false");
    assert_uncertain(&diagnostics, &model, "open_false");

    // A claim whose negation cannot verify, since no procedure
    // decides a statement about every natural number, between two that can
    // be refuted: both are, and the reason given is the claim's own.
    let undecided = closed(
        "undecided",
        "(forall (n : Nat), ((n + 0) = n))",
        "decide{}",
        "",
    );
    let model = format!("{falsehood}{undecided}{second}");
    let diagnostics = fails(&model);
    assert_refuted(&diagnostics, &model, "sum_false");
    assert_refuted(&diagnostics, &model, "product_false");
    let reason = assert_uncertain(&diagnostics, &model, "undecided");
    assert!(
        reason.contains("the negation did not verify: LLV7002, in the negation of `undecided`"),
        "{reason}"
    );

    // A false closed claim that depends on a declaration that fails is not
    // refuted, and the reason names the declaration; a claim beside it that
    // does not depend on it is refuted.
    let recursion = "definition{\n  name: same,\n  parameters: [number : Nat],\n  result: Nat,\n  body: number,\n  axioms: []\n}\n\ntheorem{\n  name: countdown_decreases,\n  parameters: [number : Nat, steps : Nat],\n  statement: (((number <? 2) = false) -> ((prim subtract number 2 : Nat) < number)),\n  proof: simplify{definitions: [same]},\n  axioms: []\n}\n\ndefinition{\n  name: countdown,\n  parameters: [number : Nat, steps : Nat],\n  result: Nat,\n  body: (if (number <? 2) then steps else (countdown (prim subtract number 2 : Nat) (steps + 1))),\n  axioms: [Quot.sound, propext],\n  termination: {evidence: [countdown_decreases], measure: number}\n}\n\n";
    let dependent = closed(
        "countdown_false",
        "((countdown 5 0) = 9)",
        "decide{}",
        "Quot.sound, propext",
    );
    let model = format!("{recursion}{dependent}{falsehood}");
    let diagnostics = fails(&model);
    assert_refuted(&diagnostics, &model, "sum_false");
    let reason = assert_uncertain(&diagnostics, &model, "countdown_false");
    assert!(
        reason.contains("in `countdown_decreases`, which `countdown_false` depends on"),
        "{reason}"
    );

    // The negation is held to `allow` over the claim's axioms: a claim that
    // states axioms its negation does not use is refuted all the same.
    let stated = closed(
        "stated_false",
        "((2 + 2) = 5)",
        "decide{}",
        "Quot.sound, propext",
    );
    let (project, exit, diagnostics) = verify_theorems(&stated);
    assert_eq!(exit, 1, "{diagnostics:?}");
    assert_refuted(&diagnostics, &stated, "stated_false");
    let refutations = project.root.join(".lexlean/refutations");
    let attestation_path = support::file_set(&refutations)
        .into_iter()
        .find(|file| file.ends_with("/attestation.json"))
        .map(|file| refutations.join(file))
        .expect("the refutation's attestation");
    let attestation: serde_json::Value = serde_json::from_slice(
        &std::fs::read(attestation_path.as_std_path()).expect("attestation"),
    )
    .expect("parses");
    // Wherever the file is read, it says it is a refutation and of what: it is
    // no attestation of the claim whose name its row carries.
    assert_eq!(attestation["status"], "refutation");
    let negations = attestation["negations"].as_array().expect("negations");
    assert_eq!(negations.len(), 1, "{negations:?}");
    assert!(negations[0]["name"]
        .as_str()
        .is_some_and(|name| name.ends_with(".stated_false")));
    assert!(negations[0]["statement"]
        .as_str()
        .is_some_and(|statement| statement.starts_with("¬(") && statement.ends_with(')')));
    support::assert_json_file_schema("attestation-v2", &attestation_path);
    // The schema holds the two together: no verified attestation names a
    // negation, and no refutation's leaves them out.
    let schema = support::schema("attestation-v2");
    let mut verified = attestation.clone();
    verified["status"] = serde_json::json!("verified");
    assert!(!crate::schema::validate(&schema, &verified).is_empty());
    let mut unnamed = attestation.clone();
    unnamed.as_object_mut().expect("object").remove("negations");
    assert!(!crate::schema::validate(&schema, &unnamed).is_empty());
    let row = attestation["declarations"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|row| {
            row["name"]
                .as_str()
                .is_some_and(|name| name.ends_with(".stated_false"))
        })
        .expect("the negation's row");
    assert_eq!(row["policy"]["kind"], "allow", "{row}");
    assert_eq!(
        row["policy"]["axioms"],
        serde_json::json!(["Quot.sound", "propext"]),
        "{row}"
    );
    assert_eq!(row["observed"], serde_json::json!([]), "{row}");
}

/// VR-24: a language-1.1 attestation cannot record a refutation, so a false
/// closed claim of a language-1.1 project is rejected and nothing more.
fn refutation_needs_language_1_2() {
    let _guard = support::env_shared();
    let source = r#"\begin{lexlean}{Main}
\useglossary{lexlean.std.nat@1.1.0}
\title{Natural number addition}
\begin{semanticmodule}
\semanticdata{{"declarations":[{"axioms":[],"kind":"theorem","name":"sum_false","parameters":[],"proof":{"kind":"decide"},"statement":{"kind":"eq","left":{"kind":"add","left":{"kind":"nat","value":"2"},"right":{"kind":"nat","value":"2"}},"right":{"kind":"nat","value":"5"}}}],"spec":"lexlean/semantic-module/1"}}
\end{semanticmodule}
\end{lexlean}
"#;
    let (project, exit, diagnostics) = verify_source("1.1", source);
    assert_eq!(exit, 1, "{diagnostics:?}");
    assert!(!diagnostics.is_empty());
    for diagnostic in &diagnostics {
        assert_eq!(diagnostic["code"], "LLV7002", "{diagnostics:?}");
        let notes = notes(diagnostic);
        assert!(
            !notes.contains("uncertain") && !notes.contains("negation"),
            "{notes}"
        );
    }
    assert!(support::file_set(&project.root.join(".lexlean/refutations")).is_empty());
}

/// VR-24: a refutation run that reaches a limit refutes nothing, and the
/// reason given is the limit. `lake` is the pinned one, except that it writes
/// more than `max_child_output_bytes` before it compiles a module that states
/// a negation, so only the refutation run reaches the limit.
fn refutation_reaches_a_limit() {
    if !support::posix_shell_backed("VR-24") {
        return;
    }
    let flooding = support::fake_toolchain(&[(
        "lake",
        "#!/bin/sh\nreal=\"$(dirname \"$(readlink -f \"$(dirname \"$0\")/lean\")\")/lake\"\nif [ \"$1\" = \"env\" ] && [ \"$2\" = \"lean\" ]; then\n  for argument in \"$@\"; do\n    case \"$argument\" in\n      */lean-src/*.lean)\n        if grep -qF '¬(' \"$argument\"; then head -c 16777217 /dev/zero; fi\n        ;;\n    esac\n  done\nfi\nexec \"$real\" \"$@\"\n",
    )]);
    let home = flooding.path().to_string_lossy().into_owned();
    support::with_env(&[("ELAN_HOME", Some(&home))], || {
        let model = closed("sum_false", "((2 + 2) = 5)", "decide{}", "");
        let (project, exit, diagnostics) = verify_theorems(&model);
        assert_eq!(exit, 1, "{diagnostics:?}");
        let reason = assert_uncertain(&diagnostics, &model, "sum_false");
        assert!(
            reason.contains("uncertain: ")
                && reason.contains("the negation did not verify: LLS8002")
                && reason.contains("max_child_output_bytes exceeded"),
            "{reason}"
        );
        for published in ["verified", "refutations"] {
            let root = project.root.join(".lexlean").join(published);
            assert!(
                !support::file_set(&root)
                    .iter()
                    .any(|file| file.ends_with("attestation.json")),
                "{published}"
            );
        }
    });
}

/// VR-24 over a corpus of closed claims, each with its truth: every true side
/// verifies, and the other side of every claim is refuted, so no claim holds
/// on both sides and none is left without an answer.
fn refutation_corpus() {
    let _guard = support::env_shared();
    let corpus: serde_json::Value =
        serde_json::from_str(include_str!("refutation_corpus.json")).expect("the corpus parses");
    let mut sides: Vec<(String, String)> = Vec::new();
    for row in corpus["arithmetic"].as_array().expect("arithmetic claims") {
        let claim = row[0].as_str().expect("a claim").to_owned();
        let opposite = format!("({claim} -> (0 = 1))");
        sides.push(if row[1].as_bool().expect("a truth") {
            (claim, opposite)
        } else {
            (opposite, claim)
        });
    }
    assert_eq!(sides.len(), 60, "the corpus has 60 claims");

    let model = |side: fn(&(String, String)) -> &String| {
        let mut text = String::new();
        for (index, claim) in sides.iter().enumerate() {
            text.push_str(&closed(
                &format!("claim{index}"),
                side(claim),
                "decide{}",
                "",
            ));
        }
        text
    };
    let (project, exit, diagnostics) = verify_theorems(&model(|side| &side.0));
    assert_eq!(exit, 0, "a true claim did not verify: {diagnostics:?}");
    assert!(support::file_set(&project.root.join(".lexlean/refutations")).is_empty());

    let wrong = model(|side| &side.1);
    let (project, exit, diagnostics) = verify_theorems(&wrong);
    assert_eq!(exit, 1);
    assert_eq!(diagnostics.len(), sides.len(), "{diagnostics:?}");
    for index in 0..sides.len() {
        assert_refuted(&diagnostics, &wrong, &format!("claim{index}"));
    }
    assert!(support::file_set(&project.root.join(".lexlean/verified")).is_empty());
}

/// The cases whose assertions need the pinned toolchain (§8.3); every
/// other case is platform independent and runs on every supported host.
const LEAN_BACKED: [&str; 16] = [
    "VR-01", "VR-02", "VR-03", "VR-04", "VR-05", "VR-06", "VR-07", "VR-08", "VR-09", "VR-11",
    "VR-13", "VR-14", "VR-15", "VR-16", "VR-24", "VR-25",
];

pub(crate) fn run(id: &str) {
    // The operational cases (§22.11, §22.12) gate their own Lean-backed halves.
    if matches!(id, "VR-20" | "VR-21" | "VR-22" | "VR-23") {
        super::operational::run(id);
        return;
    }
    if LEAN_BACKED.contains(&id) && !support::lean_backed(id) {
        run_platform_independent(id);
        return;
    }
    match id {
        // §22.1: every stage runs; no suppression option exists.
        "VR-01" => {
            let fixture = support::verified();
            let root = &fixture.outcome.root;
            for evidence in [
                "probe/process.json",
                "audit/output.txt",
                "build-manifest.json",
                "attestation.json",
            ] {
                assert!(
                    root.join(evidence).as_std_path().exists(),
                    "stage evidence `{evidence}` exists"
                );
            }
            assert!(
                support::file_set(&root.join("audit"))
                    .iter()
                    .any(|name| name.ends_with(".process.json")),
                "axiom-audit process evidence exists"
            );
            assert!(
                !support::file_set(&root.join("process/lean")).is_empty(),
                "compilation stage evidence"
            );
            assert!(
                !support::file_set(&root.join("process/leanchecker")).is_empty(),
                "replay stage evidence"
            );
            for forbidden in [
                ["verify", "--skip-audit"],
                ["verify", "--no-replay"],
                ["verify", "--output"],
            ] {
                let (exit, _, _) = fixture.project.cli(&forbidden);
                assert_eq!(exit, 2, "verify rejects {forbidden:?}");
            }
        }
        // §22.2: versions and executable hashes checked and recorded.
        "VR-02" => {
            let attestation = &support::verified().attestation;
            for tool in ["lean", "lake", "leanchecker"] {
                let record = &attestation["toolchain"][tool];
                assert!(
                    record["executable_kappa"].as_str().is_some_and(|label| {
                        lexlean::artifact::content_id::Kappa::parse(label).is_ok()
                    }),
                    "{tool}: executable hash recorded: {attestation}"
                );
            }
            for tool in ["lean", "lake"] {
                assert!(
                    attestation["toolchain"][tool]["version_output"]
                        .as_str()
                        .is_some_and(|version| version.contains("4.32.2")),
                    "{tool}: pinned version recorded"
                );
            }

            // Version substrings and Lake's own version cannot establish the
            // pinned Lean identity; refusal happens before module compilation.
            for (tool, banner) in [
                ("lean", "Lean (version 4.31.0, release)"),
                ("lean", "Lean (version 4.32.1, release)"),
                ("lean", "Lean (version 4.32.20, release)"),
                ("lean", "Lean (version 4.32.10, release)"),
                ("lean", "Lean (version 4.32.2-rc1, release)"),
                ("lean", "Lean (version 4.31.0, built with 4.32.2)"),
                ("lake", "Lake version 5.0.0 (Lean version 4.32.1)"),
                ("lake", "Lake version 5.0.0 (Lean version 4.32.20)"),
                ("lake", "Lake version 5.0.0 (Lean version 4.32.10)"),
                ("lake", "Lake version 5.0.0 (Lean version 4.32.2-rc1)"),
                ("lake", "Lake version 4.32.2 (Lean version 4.31.0)"),
            ] {
                let script = format!("#!/bin/sh\nprintf '%s\\n' '{banner}'\n");
                let lying = support::fake_toolchain(&[(tool, &script)]);
                let fake_path = lying.path().to_string_lossy().into_owned();
                support::with_env(&[("ELAN_HOME", Some(&fake_path))], || {
                    let project = P::example();
                    let error = project.verify_fails_with("LLV7001");
                    assert!(
                        error.diagnostics.iter().any(|diagnostic| {
                            diagnostic.message.contains(&format!("{tool} reports"))
                        }),
                        "the {tool} version fails preflight: {error:?}"
                    );
                });
            }
        }
        // §22.2: the pinned Lake environment, never updating or fetching.
        "VR-03" => {
            let fixture = support::verified();
            let records = process_records(&fixture.outcome.root.join("process/lean"));
            assert!(!records.is_empty());
            for record in &records {
                let argv: Vec<&str> = record["argv"]
                    .as_array()
                    .expect("argv")
                    .iter()
                    .filter_map(|value| value.as_str())
                    .collect();
                assert_eq!(
                    argv.first(),
                    Some(&"env"),
                    "compilation goes through `lake env`: {argv:?}"
                );
                assert!(argv.contains(&"lean"), "lake env lean execution: {argv:?}");
                for forbidden in ["update", "build", "fetch"] {
                    assert!(!argv.contains(&forbidden), "no `{forbidden}`: {argv:?}");
                }
            }
        }
        // §18.8: the unique reserved probe module.
        "VR-04" => {
            let fixture = support::verified();
            let (probe_name, audit_name) =
                lexlean::verify::reserved_module_names(fixture.outcome.semantic_id);
            let probe_files: Vec<String> = support::file_set(&fixture.outcome.root.join("probe"))
                .into_iter()
                .filter(|name| name.ends_with(".lean"))
                .collect();
            assert_eq!(
                probe_files,
                vec![format!("{probe_name}.lean")],
                "exactly the one reserved probe module"
            );
            assert_ne!(probe_name, audit_name, "probe and audit names are distinct");

            // The probe elaborates universe-polymorphic and numeral-bearing
            // interfaces with real Lean: universes are declared through
            // one `universe` command with entry-index prefixes and LSE
            // numerals print with their inferred type ascription (§18.8).
            let project = support::ext_project(support::UNIQUE_MODULE);
            let (probe, record) = support::probe_lean(
                &project,
                &[
                    "test.ext::eqsymm",
                    "test.ext::zeroadd",
                    "lexlean.std.nat::add",
                ],
            );
            assert!(
                probe.text.contains("universe p1u\n"),
                "alpha-renamed universe declaration: {}",
                probe.text
            );
            assert!(
                probe.text.contains("example : {x0 : Type p1u} → {x1 : x0} → {x2 : x0} → (x3 : Eq x1 x2) → Eq x2 x1 := Eq.symm\n"),
                "the universe-polymorphic interface: {}",
                probe.text
            );
            assert!(
                probe.text.contains(
                    "example : (x0 : Nat) → Eq (Nat.add (0 : Nat) x0) x0 := Nat.zero_add\n"
                ),
                "the numeral prints with its inferred ascription: {}",
                probe.text
            );
            assert!(!probe.text.contains(".{"), "no `example.{{u}}` form");
            assert_eq!(
                record.exit_code, 0,
                "the probe elaborates: {}{}",
                record.stdout, record.stderr
            );
            assert!(record.stdout.trim().is_empty() && record.stderr.trim().is_empty());
            assert_eq!(probe.lines.len(), 3, "one example line per probed entry");

            // A mismatching interface fails and the failing Lean line is
            // attributed to its entry.
            let broken = support::ext_project(support::UNIQUE_MODULE);
            broken.edit(
                "lexicons/test-ext/entries/zeroadd.toml",
                "(app (const lexlean.std.nat::add) (nat 0) (local n))",
                "(app (const lexlean.std.nat::add) (local n) (nat 0))",
            );
            broken.relock();
            let (probe, record) =
                support::probe_lean(&broken, &["test.ext::eqsymm", "test.ext::zeroadd"]);
            assert_ne!(record.exit_code, 0, "the wrong interface fails");
            let messages = lexlean::verify::parse_lean_messages(&format!(
                "{}{}",
                record.stdout, record.stderr
            ));
            assert!(!messages.is_empty(), "Lean reported a located error");
            let attributed: Vec<&str> = messages
                .iter()
                .filter_map(|message| probe.entry_at_line(message.line))
                .map(|row| row.entry.as_str())
                .collect();
            assert_eq!(
                attributed,
                vec!["test.ext::zeroadd"],
                "the failing line names its entry"
            );
        }
        // §22.3: topological compilation with one olean per module.
        "VR-05" => {
            let fixture = support::verified();
            let oleans = support::file_set(&fixture.outcome.root.join("oleans"));
            for unit in fixture.outcome.units.values() {
                let expected = format!("{}.olean", unit.lean_module.replace('.', "/"));
                assert!(
                    oleans.contains(&expected),
                    "{}: every verified module has exactly its olean: {oleans:?}",
                    unit.lean_module
                );
            }
            for record in process_records(&fixture.outcome.root.join("process/lean")) {
                let argv = record["argv"].as_array().expect("normalized argv");
                let root = argv
                    .windows(2)
                    .find(|pair| pair[0].as_str() == Some("-R"))
                    .and_then(|pair| pair[1].as_str());
                assert_eq!(
                    root,
                    Some("$STAGING/lean-src"),
                    "Lean receives a stable package root so olean bytes do not encode the random staging path"
                );
            }
            let second_project = support::P::example();
            let second = support::verify_ok(&second_project);
            assert_eq!(
                fixture.outcome.attestation_id, second.attestation_id,
                "same-platform verification is independent of the absolute project and random staging roots"
            );
            for unit in fixture.outcome.units.values() {
                let relative = format!("{}.olean", unit.lean_module.replace('.', "/"));
                assert_eq!(
                    std::fs::read(
                        fixture
                            .outcome
                            .root
                            .join("oleans")
                            .join(&relative)
                            .as_std_path()
                    )
                    .expect("first olean"),
                    std::fs::read(second.root.join("oleans").join(&relative).as_std_path())
                        .expect("second olean"),
                    "{relative} is byte-identical across absolute roots"
                );
            }
        }
        // §22.3: no ilean artifacts anywhere.
        "VR-06" => {
            let fixture = support::verified();
            for file in support::file_set(&fixture.outcome.root) {
                assert!(
                    !file.ends_with(".ilean"),
                    "no ilean requested or kept: {file}"
                );
            }
        }
        // §22.3: any unexpected output fails verification: a clean run has
        // none, and a planted warning on module compilation (exit 0) is
        // LLV7006 with nothing published.
        "VR-07" => {
            let fixture = support::verified();
            let records = process_records(&fixture.outcome.root.join("process/lean"));
            for record in &records {
                assert_eq!(
                    record["stdout"].as_str().map(str::trim),
                    Some(""),
                    "a successful stage produced no unexplained stdout"
                );
                assert_eq!(
                    record["stderr"].as_str().map(str::trim),
                    Some(""),
                    "and no stderr"
                );
            }
            let warning = support::fake_toolchain(&[(
                "lake",
                &support::lake_wrapper(
                    "*/lean-src/*.lean",
                    "warning: fixture-planted warning on a successful compilation",
                    "stderr",
                    false,
                ),
            )]);
            let fake_path = warning.path().to_string_lossy().into_owned();
            support::with_env(&[("ELAN_HOME", Some(&fake_path))], || {
                let project = P::example();
                let error = project.verify_fails_with("LLV7006");
                assert!(
                    format!("{error}").contains("fixture-planted warning"),
                    "the diagnostic quotes the unexpected output: {error}"
                );
                assert!(
                    support::file_set(&project.root.join(".lexlean/verified")).is_empty(),
                    "nothing is published after a warning"
                );
            });

            // §20.4: a warning is remapped exactly like an error. Lean
            // 4.32.2 prints the unused-variable warning of a lifted
            // universal binder in the named form
            // `path:line:col: warning(name): message`, so the planted
            // message uses that form at the generated binder's own
            // position: the diagnostic must carry the source span of the
            // binder, the generated location as a note, and a note reading
            // the generated name back to its source spelling (§17.8).
            let lean_text = support::lean_text(&support::rendered(&P::example()), "Main");
            let (line, column) = support::lean_position_of(&lean_text, "llv0");
            let located = support::fake_toolchain(&[(
                "lake",
                &support::lake_message_wrapper(
                    &format!(
                        "$STAGING/lean-src/LexLeanExample/Main.lean:{line}:{column}: warning(lean.unusedVariables): Variable name `llv0` is not explicitly referenced."
                    ),
                    0,
                ),
            )]);
            let fake_path = located.path().to_string_lossy().into_owned();
            support::with_env(&[("ELAN_HOME", Some(&fake_path))], || {
                let project = P::example();
                let error = project.verify_fails_with("LLV7006");
                let diagnostic = error
                    .diagnostics
                    .iter()
                    .find(|diagnostic| diagnostic.code.as_str() == "LLV7006")
                    .expect("the warning");
                assert!(
                    diagnostic.message.contains("warning lean.unusedVariables"),
                    "the named severity form is kept: {}",
                    diagnostic.message
                );
                let span = diagnostic
                    .primary
                    .as_ref()
                    .expect("a warning carries a source span, exactly like an error");
                let source = project.read("src/Main.lex.tex");
                assert_eq!(
                    &source[span.byte_start..span.byte_end],
                    "n",
                    "the warning points at the binder in the source"
                );
                assert!(
                    diagnostic
                        .notes
                        .iter()
                        .any(|note| note.message.starts_with("generated location: ")),
                    "the generated location is a note: {diagnostic:?}"
                );
                assert!(
                    diagnostic.notes.iter().any(
                        |note| note.message == "generated name `llv0` is the source binder `n`"
                    ),
                    "the generated name is read back to its source spelling: {diagnostic:?}"
                );
                assert!(
                    support::file_set(&project.root.join(".lexlean/verified")).is_empty(),
                    "nothing is published after a warning"
                );
            });
        }
        // §22.4: separate-process replay for every module, and a replay
        // failure fails verification.
        "VR-08" => {
            let fixture = support::verified();
            let replays = process_records(&fixture.outcome.root.join("process/leanchecker"));
            assert_eq!(
                replays.len(),
                fixture.outcome.units.len(),
                "one replay per generated module"
            );
            for record in &replays {
                assert_eq!(
                    record["exit_code"].as_i64(),
                    Some(0),
                    "every replay succeeded"
                );
            }

            // A leanchecker that answers the fixed identity probe but fails
            // every replay is a replay failure, not a toolchain mismatch.
            let broken = support::fake_toolchain(&[(
                "leanchecker",
                "#!/bin/sh\nif [ \"$1\" = \"LexLeanIdentityProbe\" ]; then echo 'uncaught exception: Could not find any oleans for: LexLeanIdentityProbe' >&2; fi\nexit 1\n",
            )]);
            let fake_path = broken.path().to_string_lossy().into_owned();
            support::with_env(&[("ELAN_HOME", Some(&fake_path))], || {
                let project = P::example();
                let error = project.verify_fails_with("LLV7003");
                // A replay failure is about the module it replayed, so it
                // points at that module's source (§20.1), not at the
                // project manifest.
                let primary = error.diagnostics[0]
                    .primary
                    .as_ref()
                    .expect("a replay failure carries a location");
                assert_eq!(
                    primary.path, "src/Main.lex.tex",
                    "the replay failure points at the module source: {primary:?}"
                );
            });
        }
        // §18.9: the audit prints axioms exactly once per declaration.
        "VR-09" => {
            let members = lexlean::backend::lean::audit_modules(
                "0123456789abcdef0123456789abcdef",
                &[
                    (
                        "LexLeanExample.Zed".to_owned(),
                        vec!["Demo.Z.b".to_owned(), "Demo.Z.a".to_owned()],
                    ),
                    (
                        "LexLeanExample.Alpha".to_owned(),
                        vec!["Demo.A.one".to_owned()],
                    ),
                ],
            );
            assert_eq!(members.len(), 2, "one audit member per generated module");
            assert_eq!(members[0].generated_module, "LexLeanExample.Alpha");
            assert_eq!(members[1].declarations, ["Demo.Z.a", "Demo.Z.b"]);
            assert!(
                members.iter().all(|member| {
                    member.text.matches("\nimport ").count() == 1
                        && member.text.matches("#print axioms").count() == member.declarations.len()
                }),
                "each member imports one generated module and prints each owned declaration once"
            );
            let fixture = support::verified();
            let audit_dir = fixture.outcome.root.join("audit");
            let audit_source = support::file_set(&audit_dir)
                .into_iter()
                .find(|name| name.ends_with(".lean"))
                .map(|name| {
                    std::fs::read_to_string(audit_dir.join(name).as_std_path()).expect("read")
                })
                .expect("the audit module");
            assert_eq!(
                audit_source.matches("#print axioms").count(),
                1,
                "exactly one directive for the one generated declaration"
            );
            assert!(
                audit_source.contains("#print axioms LexLeanExample.Main.add_zero"),
                "the directive names the declaration: {audit_source}"
            );
        }
        // §22.5: the axiom parser accepts and rejects exactly the pinned
        // forms; the committed vectors are the oracle.
        "VR-10" => {
            let accepted = std::fs::read_to_string(
                support::repo_root()
                    .join("tests/golden/axiom-parser/accepted.txt")
                    .as_std_path(),
            )
            .expect("accepted vectors");
            for line in accepted.lines().filter(|line| !line.trim().is_empty()) {
                let expected = vec![quoted_name(line)];
                lexlean::verify::axiom::parse_audit_output(line, &expected)
                    .unwrap_or_else(|error| panic!("accepted vector failed: {line}: {error:?}"));
            }
            let rejected = std::fs::read_to_string(
                support::repo_root()
                    .join("tests/golden/axiom-parser/rejected.txt")
                    .as_std_path(),
            )
            .expect("rejected vectors");
            for line in rejected.lines().filter(|line| !line.trim().is_empty()) {
                let expected = vec![quoted_name(line)];
                assert!(
                    lexlean::verify::axiom::parse_audit_output(line, &expected).is_err(),
                    "rejected vector was accepted: {line}"
                );
            }
            // A record is not a line: the pinned toolchain breaks a long
            // axiom list at its 120-column format width, and the committed
            // wrapped vectors (blank-line separated, one record each) are
            // accepted with exactly the axioms of the unwrapped spelling.
            let wrapped = std::fs::read_to_string(
                support::repo_root()
                    .join("tests/golden/axiom-parser/accepted-wrapped.txt")
                    .as_std_path(),
            )
            .expect("wrapped vectors");
            let records: Vec<&str> = wrapped
                .split("\n\n")
                .map(str::trim_end)
                .filter(|record| !record.is_empty())
                .collect();
            assert!(
                records.iter().any(|record| record.contains('\n')),
                "the wrapped vectors contain a multi-line record: {wrapped}"
            );
            for record in &records {
                let expected = vec![quoted_name(record)];
                let observed = lexlean::verify::axiom::parse_audit_output(record, &expected)
                    .unwrap_or_else(|error| panic!("wrapped vector failed: {record}: {error:?}"));
                assert_eq!(observed.len(), 1, "one record per vector");
            }
            let three = records
                .iter()
                .find(|record| record.contains("even_or_not_and_more_words"))
                .expect("the three-axiom wrapped vector");
            let observed = lexlean::verify::axiom::parse_audit_output(three, &[quoted_name(three)])
                .expect("accepted");
            assert_eq!(
                observed[&quoted_name(three)],
                ["Classical.choice", "Quot.sound", "propext"],
                "a wrapped list yields the same sorted set as an unwrapped one"
            );
            // A record whose list never closes is still malformed, and the
            // rejection names the declaration whose record was expected
            // (§20.1), so `verify` can anchor it at that declaration.
            let failure = lexlean::verify::axiom::parse_audit_output(
                "'Demo.M.cut' depends on axioms: [propext,\n",
                &["Demo.M.cut".to_owned()],
            )
            .expect_err("an unterminated payload is rejected");
            assert_eq!(failure.diagnostic.code.as_str(), "LLV7004");
            assert_eq!(failure.declaration.as_deref(), Some("Demo.M.cut"));
            let mismatch = lexlean::verify::axiom::parse_audit_output(
                "'Demo.M.other' does not depend on any axioms\n",
                &["Demo.M.cut".to_owned()],
            )
            .expect_err("a record for the wrong declaration is rejected");
            assert_eq!(mismatch.declaration.as_deref(), Some("Demo.M.cut"));

            // The pinned toolchain's live `#print axioms` output, in its own
            // (unsorted) order, is accepted and the observed sets come back
            // sorted; an unknown constant's error line is rejected.
            if support::lean_backed("VR-10") {
                let (output, failing) = support::print_axioms_output();
                let expected = vec![
                    "Demo.M.no_ax".to_owned(),
                    "Demo.M.uses_choice".to_owned(),
                    "Demo.M.uses_funext".to_owned(),
                ];
                assert!(
                    output.contains("[propext, Classical.choice, Quot.sound]"),
                    "the toolchain prints its own order: {output}"
                );
                let observed = lexlean::verify::axiom::parse_audit_output(&output, &expected)
                    .unwrap_or_else(|error| panic!("live output rejected: {output}: {error:?}"));
                assert_eq!(observed["Demo.M.no_ax"], Vec::<String>::new());
                assert_eq!(
                    observed["Demo.M.uses_choice"],
                    ["Classical.choice", "Quot.sound", "propext"]
                );
                assert_eq!(observed["Demo.M.uses_funext"], ["Quot.sound"]);
                assert!(
                    lexlean::verify::axiom::parse_audit_output(&failing, &expected).is_err(),
                    "an unknown-constant error line is not an axiom record: {failing}"
                );

                // The pinned toolchain really does wrap: the vectors above
                // are its behavior, not a hand-written shape.
                let live = support::print_axioms_wrapped_output();
                let name =
                    "AVeryLongModulePrefixIndeedYesReallyLong.Main.even_or_not_and_more_words";
                assert!(
                    live.lines().count() > 1,
                    "the pinned toolchain wraps a record wider than its format width: {live:?}"
                );
                let observed =
                    lexlean::verify::axiom::parse_audit_output(&live, &[name.to_owned()])
                        .unwrap_or_else(|error| {
                            panic!("live wrapped output rejected: {live}: {error:?}")
                        });
                assert_eq!(
                    observed[name],
                    ["Classical.choice", "Quot.sound", "propext"]
                );

                // End to end: a project whose declaration name is long
                // enough to wrap its audit record verifies under pinned
                // Lean, through every stage.
                let _guard = support::env_shared();
                let long = support::long_named_em_project();
                let outcome = long
                    .engine()
                    .verify(VerifyRequest {
                        selection: Selection::Entrypoints,
                    })
                    .unwrap_or_else(|error| panic!("a long declaration name verifies: {error:#?}"));
                let audit =
                    std::fs::read_to_string(outcome.root.join("audit/output.txt").as_std_path())
                        .expect("the recorded audit output");
                let lean_name = support::LONG_AXIOM_COMPONENT.replace('-', "_");
                assert!(
                    audit.contains(&format!(
                        "'LexLeanExample.Main.{lean_name}' depends on axioms: [propext,\n"
                    )),
                    "the audit record really is wrapped: {audit}"
                );
            }
        }
        // §22.6: policies enforced exactly and recorded per declaration.
        "VR-11" => {
            multiple_policy_violations();
            let attestation = &support::verified().attestation;
            let declarations = attestation["declarations"].as_array().expect("policy rows");
            let row = declarations
                .iter()
                .find(|row| row["name"].as_str() == Some("LexLeanExample.Main.add_zero"))
                .expect("the example declaration row");
            assert_eq!(row["policy"]["kind"].as_str(), Some("none"));
            assert_eq!(
                row["observed"].as_array().map(Vec::len),
                Some(0),
                "an empty observed set under \\noaxioms"
            );

            // A sufficient allow-list verifies and records the observed set.
            let _guard = support::env_shared();
            let allowed = support::em_project("\\allowaxioms{Classical.choice;Quot.sound;propext}");
            let outcome = allowed
                .engine()
                .verify(VerifyRequest {
                    selection: Selection::Entrypoints,
                })
                .expect("a sufficient allow-list verifies");
            let attestation: serde_json::Value = serde_json::from_slice(
                &std::fs::read(outcome.root.join("attestation.json").as_std_path())
                    .expect("attestation"),
            )
            .expect("parses");
            let observed: Vec<&str> = attestation["declarations"][0]["observed"]
                .as_array()
                .expect("observed")
                .iter()
                .filter_map(|value| value.as_str())
                .collect();
            assert_eq!(
                observed,
                vec!["Classical.choice", "Quot.sound", "propext"],
                "the observed set is recorded sorted"
            );
            assert_eq!(
                attestation["declarations"][0]["policy"]["kind"].as_str(),
                Some("allow")
            );
            drop(_guard);

            // A policy violation is about the declaration that violated it,
            // so its primary location is that declaration's source span
            // (§20.1) rather than the project manifest.
            let (_, violation) = support::axioms_insufficient();
            let primary = violation.diagnostics[0]
                .primary
                .as_ref()
                .expect("a policy violation carries a location");
            assert_eq!(primary.path, "src/Main.lex.tex");
            assert_eq!(
                (primary.line_start, primary.column_start),
                (6, 1),
                "the span opens at the theorem environment: {primary:?}"
            );

            // `exact`: equality succeeds and records the policy; a superset
            // allow-list is a violation (§22.6), both through the CLI
            // fixtures under tests/fixtures/verification.
            let root = support::repo_root();
            let success = crate::fixtures::check(
                &root.join("tests/fixtures/verification/vr-11-exact-success"),
            )
            .unwrap_or_else(|error| panic!("{error}"));
            assert_eq!(success.exit, 0);
            let verified = success.project.root.join(".lexlean/verified");
            let attestation_path = support::file_set(&verified)
                .into_iter()
                .find(|file| file.ends_with("/attestation.json"))
                .map(|file| verified.join(file))
                .expect("the exact-success attestation");
            let exact: serde_json::Value = serde_json::from_slice(
                &std::fs::read(attestation_path.as_std_path()).expect("attestation"),
            )
            .expect("parses");
            let row = &exact["declarations"][0];
            assert_eq!(row["policy"]["kind"].as_str(), Some("exact"));
            assert_eq!(row["result"].as_str(), Some("ok"), "{row}");
            let allowed: Vec<&str> = row["policy"]["axioms"]
                .as_array()
                .expect("allowed set")
                .iter()
                .filter_map(|value| value.as_str())
                .collect();
            let observed: Vec<&str> = row["observed"]
                .as_array()
                .expect("observed set")
                .iter()
                .filter_map(|value| value.as_str())
                .collect();
            assert_eq!(allowed, observed, "exact: O = A");
            let mismatch = crate::fixtures::check(
                &root.join("tests/fixtures/verification/vr-11-exact-mismatch"),
            )
            .unwrap_or_else(|error| panic!("{error}"));
            assert_eq!(mismatch.codes, ["LLV7005"], "exact with a superset fails");
        }
        // §22.7: the exact output normalization rules.
        "VR-12" => {
            let normalizer = lexlean::verify::child::Normalizer::new(
                camino::Utf8Path::new("/tmp/stage-1"),
                camino::Utf8Path::new("/work/project"),
                camino::Utf8Path::new("/work/project/lake"),
                camino::Utf8Path::new("/opt/toolchain"),
            );
            let raw = b"/tmp/stage-1/audit/A.lean:1: note\r\n/work/project/src fine\n/opt/toolchain/bin/lean ok\ntrailing   \n\n\n";
            let normalized = normalizer.normalize(raw);
            assert!(normalized.contains("$STAGING/audit/A.lean"), "{normalized}");
            assert!(normalized.contains("$PROJECT/src"), "{normalized}");
            assert!(normalized.contains("$TOOLCHAIN/bin/lean"), "{normalized}");
            assert!(!normalized.contains('\r'), "CRLF normalizes to LF");
            assert!(
                normalized.contains("trailing\n"),
                "trailing spaces are removed: {normalized:?}"
            );
            assert!(
                !normalized.ends_with("\n\n"),
                "blank tails collapse: {normalized:?}"
            );
        }
        // §22.8: the complete fixed verified artifact set.
        "VR-13" => {
            let fixture = support::verified();
            let files = support::file_set(&fixture.outcome.root);
            type Matcher = Box<dyn Fn(&str) -> bool>;
            // The slots present exactly when a production root exists.
            // §21.9: language 1.2 publishes each semantic module's
            // declaration IDs; languages 1.0 and 1.1 publish none.
            let language_1_2: Vec<(&str, Matcher)> = vec![(
                "declarations/*.json",
                Box::new(|f: &str| f.starts_with("declarations/") && f.ends_with(".json")),
            )];
            let production: Vec<(&str, Matcher)> = vec![
                (
                    "production/*.eligibility.json",
                    Box::new(|f: &str| {
                        f.starts_with("production/") && f.ends_with(".eligibility.json")
                    }),
                ),
                (
                    "extract/*.lean",
                    Box::new(|f: &str| f.starts_with("extract/") && f.ends_with(".lean")),
                ),
                (
                    "extract/process.json",
                    Box::new(|f: &str| f == "extract/process.json"),
                ),
                (
                    "production/compiler-input.json",
                    Box::new(|f: &str| f == "production/compiler-input.json"),
                ),
                (
                    // Certificate A, held as kernel data (§17.17): one record
                    // per root beside the directory of its renderings.
                    "preserve/LexLeanPreserve/*/R<i>.lex.tex",
                    Box::new(|f: &str| {
                        f.starts_with("preserve/LexLeanPreserve/")
                            && f.ends_with(".lex.tex")
                            && f.matches('/').count() == 3
                    }),
                ),
                (
                    // Certificate B, held as kernel data (§17.17): one record
                    // per rendering of the root.
                    "preserve/LexLeanPreserve/*/R<i>/<Target>.lex.tex",
                    Box::new(|f: &str| {
                        f.starts_with("preserve/LexLeanPreserve/")
                            && f.ends_with(".lex.tex")
                            && !f.contains("/Compose/")
                            && f.matches('/').count() == 4
                    }),
                ),
                (
                    // Certificate E, held as kernel data (§17.17).
                    "preserve/LexLeanPreserve/*/*/Compose/*.lex.tex",
                    Box::new(|f: &str| {
                        f.starts_with("preserve/LexLeanPreserve/")
                            && f.contains("/Compose/")
                            && f.ends_with(".lex.tex")
                    }),
                ),
                (
                    "preserve/program/R<i>.json",
                    Box::new(|f: &str| f.starts_with("preserve/program/R") && f.ends_with(".json")),
                ),
                (
                    "preserve/crate/R<i>.<target>.rs",
                    Box::new(|f: &str| f.starts_with("preserve/crate/R") && f.ends_with(".rs")),
                ),
                (
                    "preserve/audit.txt",
                    Box::new(|f: &str| f == "preserve/audit.txt"),
                ),
                (
                    "preserve/preservation.json",
                    Box::new(|f: &str| f == "preserve/preservation.json"),
                ),
                (
                    "process/preserve/*.json",
                    Box::new(|f: &str| f.starts_with("process/preserve/")),
                ),
            ];
            let patterns: Vec<(&str, Matcher)> = vec![
                (
                    "attestation.json",
                    Box::new(|f: &str| f == "attestation.json"),
                ),
                (
                    "build-manifest.json",
                    Box::new(|f: &str| f == "build-manifest.json"),
                ),
                (
                    "modules/*.lean",
                    Box::new(|f: &str| f.starts_with("modules/") && f.ends_with(".lean")),
                ),
                (
                    "modules/*.tex",
                    Box::new(|f: &str| f.starts_with("modules/") && f.ends_with(".tex")),
                ),
                (
                    "maps/*.map.json",
                    Box::new(|f: &str| f.starts_with("maps/") && f.ends_with(".map.json")),
                ),
                (
                    "coverage/*.coverage.json",
                    Box::new(|f: &str| f.starts_with("coverage/") && f.ends_with(".coverage.json")),
                ),
                (
                    "lexicons/*.closure.json",
                    Box::new(|f: &str| f.starts_with("lexicons/") && f.ends_with(".closure.json")),
                ),
                (
                    "oleans/*.olean",
                    Box::new(|f: &str| f.starts_with("oleans/") && f.ends_with(".olean")),
                ),
                (
                    "probe/*.lean",
                    Box::new(|f: &str| f.starts_with("probe/") && f.ends_with(".lean")),
                ),
                (
                    "probe/process.json",
                    Box::new(|f: &str| f == "probe/process.json"),
                ),
                (
                    "audit/*.lean",
                    Box::new(|f: &str| f.starts_with("audit/") && f.ends_with(".lean")),
                ),
                (
                    "audit/output.txt",
                    Box::new(|f: &str| f == "audit/output.txt"),
                ),
                (
                    "audit/*.process.json",
                    Box::new(|f: &str| f.starts_with("audit/") && f.ends_with(".process.json")),
                ),
                (
                    "process/lean/*.json",
                    Box::new(|f: &str| f.starts_with("process/lean/")),
                ),
                (
                    "process/leanchecker/*.json",
                    Box::new(|f: &str| f.starts_with("process/leanchecker/")),
                ),
            ];
            for file in &files {
                assert!(
                    patterns.iter().any(|(_, matches)| matches(file)),
                    "§22.8: `{file}` is outside the fixed artifact set"
                );
                assert!(
                    !production.iter().any(|(_, matches)| matches(file)),
                    "§22.8: `{file}` exists without a production root"
                );
                assert!(
                    !language_1_2.iter().any(|(_, matches)| matches(file)),
                    "§22.8: `{file}` exists outside language 1.2"
                );
            }
            for (pattern, matches) in &patterns {
                assert!(
                    files.iter().any(|file| matches(file)),
                    "§22.8: the `{pattern}` slot is populated"
                );
            }
            // §30.4: every JSON artifact kind validates against its schema.
            let root = &fixture.outcome.root;
            support::assert_json_file_schema("attestation", &root.join("attestation.json"));
            support::assert_json_file_schema("build-manifest", &root.join("build-manifest.json"));
            for file in &files {
                if file.starts_with("maps/") {
                    support::assert_json_file_schema("source-map", &root.join(file));
                } else if file.starts_with("coverage/") {
                    support::assert_json_file_schema("coverage", &root.join(file));
                }
            }
            // A language-1.2 project with production roots carries exactly
            // the same set plus the extraction slots.
            if support::lean_backed("VR-13") {
                let project = P::copy_example("production");
                let verified = support::verify_ok(&project);
                let root = &verified.root;
                let files = support::file_set(root);
                for file in &files {
                    assert!(
                        patterns
                            .iter()
                            .chain(&production)
                            .chain(&language_1_2)
                            .any(|(_, matches)| matches(file)),
                        "§22.8: `{file}` is outside the fixed artifact set"
                    );
                }
                for (pattern, matches) in patterns.iter().chain(&production).chain(&language_1_2) {
                    assert!(
                        files.iter().any(|file| matches(file)),
                        "§22.8: the `{pattern}` slot is populated with production roots"
                    );
                }
                support::assert_json_file_schema("attestation-v2", &root.join("attestation.json"));
                support::assert_json_file_schema(
                    "compiler-input",
                    &root.join("production/compiler-input.json"),
                );
            }
        }
        // §22.9: the attestation ID is computed over the body without its
        // own field.
        "VR-14" => {
            let fixture = support::verified();
            let bytes = std::fs::read(fixture.outcome.root.join("attestation.json").as_std_path())
                .expect("attestation bytes");
            let parsed =
                lexlean::artifact::canonical_json::Json::parse(&bytes).expect("canonical JSON");
            let lexlean::artifact::canonical_json::Json::Obj(mut object) = parsed else {
                panic!("an attestation is an object")
            };
            let recorded = object
                .remove("attestation_id")
                .expect("the attestation carries its ID");
            let body = lexlean::artifact::canonical_json::Json::Obj(object).to_canonical_string();
            let recomputed = lexlean::artifact::content_id::attestation_id(&body);
            let lexlean::artifact::canonical_json::Json::Str(recorded_hex) = recorded else {
                panic!("the ID is a string")
            };
            assert_eq!(recomputed.label(), recorded_hex, "§22.9 recomputation");
            // A directory name cannot hold the label's colon, so the
            // directory is the label's hex digits.
            assert_eq!(
                fixture.outcome.root.file_name(),
                Some(recomputed.hex()),
                "the directory is the attestation ID"
            );
            assert!(!body.contains("timestamp"), "no timestamp is hashed");
        }
        // §22.1, I11: a failure in any stage (probe, module elaboration,
        // leanchecker replay, axiom audit, policy) removes staging and
        // publishes no verified artifact.
        "VR-15" => {
            let (project, _error) = support::broken_proof();
            let verified_root = project.root.join(".lexlean/verified");
            if verified_root.as_std_path().exists() {
                let leftovers = support::file_set(&verified_root);
                assert!(
                    leftovers.is_empty(),
                    "a failed verification leaves no staging or artifacts: {leftovers:?}"
                );
            }
            let root = support::repo_root();
            let stages = [
                (
                    "probe",
                    "tests/fixtures/verification/vr-15-probe-failure",
                    "LLT4003",
                ),
                (
                    "module",
                    "tests/negative/lean-elaboration-failure",
                    "LLV7002",
                ),
                (
                    "leanchecker",
                    "tests/negative/leanchecker-failure",
                    "LLV7003",
                ),
                ("audit", "tests/negative/malformed-axiom-output", "LLV7004"),
                ("policy", "tests/negative/axiom-policy-excess", "LLV7005"),
                (
                    "extraction",
                    "tests/negative/extraction-rejected",
                    "LLV7011",
                ),
                (
                    "extraction authority",
                    "tests/negative/extraction-authority-drift",
                    "LLV7012",
                ),
            ];
            for (stage, fixture, code) in stages {
                let observed = crate::fixtures::check(&root.join(fixture))
                    .unwrap_or_else(|error| panic!("{stage}: {error}"));
                assert_eq!(observed.codes, [code], "{stage} stage failure code");
                let lexlean_root = observed.project.root.join(".lexlean");
                let leftovers: Vec<String> = support::file_set(&lexlean_root)
                    .into_iter()
                    .filter(|file| file.starts_with("verified/") || file.contains(".staging-"))
                    .collect();
                assert!(
                    leftovers.is_empty(),
                    "{stage} failure left staging or verified files: {leftovers:?}"
                );
                let residue: Vec<String> =
                    std::fs::read_dir(lexlean_root.join("verified").as_std_path())
                        .into_iter()
                        .flatten()
                        .flatten()
                        .map(|entry| entry.file_name().to_string_lossy().into_owned())
                        .collect();
                assert!(
                    residue.is_empty(),
                    "{stage} failure left {residue:?} under .lexlean/verified"
                );
            }

            // §20.4: a rejection Lean reports in its named form
            // (`error(lean.unknownIdentifier)`, the shape Lean 4.32.2
            // prints) is remapped like any other, not lost to a bare
            // whole-output diagnostic: the failure carries the source span
            // of the token it names and keeps the error name.
            let lean_text = support::lean_text(&support::rendered(&P::example()), "Main");
            let (line, column) = support::lean_position_of(&lean_text, "Nat.add");
            let named = support::fake_toolchain(&[(
                "lake",
                &support::lake_message_wrapper(
                    &format!(
                        "$STAGING/lean-src/LexLeanExample/Main.lean:{line}:{column}: error(lean.unknownIdentifier): Unknown identifier `Nat.add`"
                    ),
                    1,
                ),
            )]);
            let fake_path = named.path().to_string_lossy().into_owned();
            support::with_env(&[("ELAN_HOME", Some(&fake_path))], || {
                let project = P::example();
                let error = project.verify_fails_with("LLV7002");
                let diagnostic = error
                    .diagnostics
                    .iter()
                    .find(|diagnostic| diagnostic.code.as_str() == "LLV7002")
                    .expect("the rejection");
                assert!(
                    diagnostic.message.contains("error lean.unknownIdentifier")
                        && diagnostic.message.contains("Unknown identifier"),
                    "the named severity form is kept: {}",
                    diagnostic.message
                );
                let span = diagnostic
                    .primary
                    .as_ref()
                    .expect("a named error is remapped to its source span");
                let source = project.read("src/Main.lex.tex");
                let spanned = &source[span.byte_start..span.byte_end];
                assert!(
                    spanned.contains('+') && spanned.len() < source.len(),
                    "the span covers the source the applied operator came from, not the whole file: {spanned:?}"
                );
                assert!(
                    support::file_set(&project.root.join(".lexlean/verified")).is_empty(),
                    "nothing is published after a rejection"
                );
            });
        }
        // §5.4: imported-theorem axioms stay subject to the policy.
        "VR-16" => {
            let (_, error) = support::axioms_insufficient();
            support::expect_code(error, "LLV7005");
            let rendered = format!("{error}");
            for axiom in ["propext", "Quot.sound"] {
                assert!(
                    rendered.contains(axiom),
                    "the observed excess from the imported theorem is reported: {rendered}"
                );
            }
        }
        // §22.2, §10.4: workspace files must match the lock, and every
        // Lake manifest dependency must be locally available; verification
        // never fetches.
        "VR-17" => {
            let _guard = support::env_shared();
            // A drifted workspace file without relocking is a stale lock.
            let drifted = P::example();
            drifted.edit(
                "lakefile.toml",
                "name = \"nat_add_zero_host\"",
                "name = \"renamed_host\"",
            );
            let error = drifted
                .engine()
                .verify(VerifyRequest {
                    selection: Selection::Entrypoints,
                })
                .err()
                .expect("a drifted workspace fails before Lean runs");
            support::expect_code(&error, "LLC0102");

            // A locked manifest naming a dependency that is not materialized
            // fails the Lake preflight with LLV7007 and publishes nothing.
            // Reaching the Lake preflight means passing the toolchain
            // preflight first, so this half needs the pinned toolchain; the
            // stale-lock half above fails before Lean runs and is asserted on
            // every supported host (§8.3).
            if !support::lean_backed("VR-17") {
                return;
            }
            let unavailable = P::example();
            unavailable.write(
                "lake-manifest.json",
                "{\"version\": \"1.2.0\",\n \"packagesDir\": \".lake/packages\",\n \"packages\": [{\"type\": \"path\", \"name\": \"absent_dep\", \"dir\": \"vendor/absent_dep\", \"inherited\": false, \"manifestFile\": \"lake-manifest.json\"}],\n \"name\": \"nat_add_zero_host\",\n \"lakeDir\": \".lake\",\n \"fixedToolchain\": false}\n",
            );
            unavailable.relock();
            let error = unavailable
                .engine()
                .verify(VerifyRequest {
                    selection: Selection::Entrypoints,
                })
                .err()
                .expect("an unavailable locked dependency fails preflight");
            support::expect_code(&error, "LLV7007");
            assert!(
                format!("{error}").contains("absent_dep"),
                "the diagnostic names the dependency: {error}"
            );
            assert!(
                support::file_set(&unavailable.root.join(".lexlean/verified")).is_empty(),
                "preflight failure publishes nothing"
            );
        }
        // §5.3: check and build never claim verified status.
        "VR-18" => {
            let project = P::example();
            let (exit, stdout, _) = project.cli(&["--diagnostic-format", "json", "check"]);
            assert_eq!(exit, 0);
            let value: serde_json::Value = serde_json::from_str(&stdout).expect("json");
            assert_ne!(value["status"].as_str(), Some("verified"));
            let (exit, stdout, _) = project.cli(&["--diagnostic-format", "json", "build"]);
            assert_eq!(exit, 0);
            let value: serde_json::Value = serde_json::from_str(&stdout).expect("json");
            assert_ne!(value["status"].as_str(), Some("verified"));
            assert!(
                !stdout.contains("kernel-checked"),
                "no kernel claim outside verify"
            );
        }
        "VR-19" => {
            let root = support::repo_root();
            let source = root.join("examples/uor-atlas/src");
            let generated = root.join("examples/uor-atlas/expected/build/modules");
            assert!(
                !root.join("lean/uor-atlas").exists()
                    && !root.join("xtask/lean/AtlasOracleExport.lean").exists(),
                "the completed one-time migration inputs are absent from the release tree"
            );

            let source_modules: std::collections::BTreeSet<String> = walkdir::WalkDir::new(&source)
                .into_iter()
                .flatten()
                .filter(|entry| entry.file_type().is_file())
                .filter_map(|entry| {
                    let relative = entry.path().strip_prefix(&source).ok()?;
                    let name = relative.to_string_lossy().replace(['\\', '/'], ".");
                    name.strip_suffix(".lex.tex").map(str::to_owned)
                })
                .collect();
            assert!(
                !source_modules.is_empty() && source_modules.contains("Atlas"),
                "the native Atlas source graph is nonempty and rooted"
            );

            let generated_modules: std::collections::BTreeSet<String> =
                walkdir::WalkDir::new(&generated)
                    .into_iter()
                    .flatten()
                    .filter(|entry| entry.file_type().is_file())
                    .filter_map(|entry| {
                        let relative = entry.path().strip_prefix(&generated).ok()?;
                        let name = relative.to_string_lossy().replace(['\\', '/'], ".");
                        name.strip_suffix(".lean").map(str::to_owned)
                    })
                    .collect();
            let expected_modules: std::collections::BTreeSet<String> = source_modules
                .iter()
                .map(|name| format!("LexLeanExample.{name}"))
                .collect();
            assert!(
                generated_modules == expected_modules,
                "every native Atlas source module has exactly one generated Lean module"
            );
            for entry in walkdir::WalkDir::new(&generated)
                .into_iter()
                .flatten()
                .filter(|entry| {
                    entry.file_type().is_file()
                        && entry
                            .path()
                            .extension()
                            .is_some_and(|extension| extension == "lean")
                })
            {
                let text = std::fs::read_to_string(entry.path()).expect("generated Lean reads");
                for line in text.lines() {
                    if let Some(import) = line.strip_prefix("public import ") {
                        assert!(
                            import == "Init" || generated_modules.contains(import),
                            "{} publicly imports `{import}` outside Init and its generated graph",
                            entry.path().display()
                        );
                    } else if let Some(import) = line.strip_prefix("import ") {
                        assert!(
                            import == "Lean",
                            "{} privately imports `{import}` instead of the fixed Lean backend support module",
                            entry.path().display()
                        );
                    }
                }
                // The one Lean text beside the module's data is the decoder of
                // core module 1: the released bytes of language 1.0, held as
                // the frozen data the backend reads (SPEC.md §17.12, RT-02).
                assert_eq!(
                    text.matches(lexlean::backend::runtime::frozen_core_decoder())
                        .count(),
                    1,
                    "{} carries the frozen decoder of core module 1 exactly once",
                    entry.path().display()
                );
            }

            for entry in walkdir::WalkDir::new(root.as_std_path())
                .into_iter()
                .filter_entry(|entry| {
                    ![".git", ".lake", ".lexlean", "expected", "target"]
                        .contains(&entry.file_name().to_string_lossy().as_ref())
                        && !support::holds_cache_tag(entry)
                })
                .flatten()
                .filter(|entry| {
                    entry.file_type().is_file()
                        && entry
                            .path()
                            .extension()
                            .is_some_and(|extension| extension == "lean")
                })
            {
                let text = std::fs::read_to_string(entry.path()).expect("Lean source reads");
                assert!(
                    !text.contains("UorAtlas"),
                    "{} is an independently authored Atlas Lean source",
                    entry.path().display()
                );
            }
        }
        // §22.14: scoped refutation.
        "VR-24" => {
            scoped_refutation();
            refutation_is_per_claim();
            refutation_needs_language_1_2();
            refutation_reaches_a_limit();
            refutation_corpus();
        }
        // §22.15: statement blocks.
        "VR-25" => {
            statement_blocks_of_each_verdict();
            a_claims_text_is_not_its_proofs();
            statement_blocks_come_last();
            a_failure_without_statement_blocks_says_why();
            no_verdict_of_an_earlier_run_looks_current();
            a_claim_on_a_rejected_declaration_has_no_block();
            a_project_with_a_source_package_has_no_blocks();
            no_parameter_captures_a_name_of_its_claim();
            statement_blocks_need_language_1_2();
        }
        other => panic!("no verification case is wired for {other}"),
    }
}

/// The platform-independent half of each Lean-backed case, run on hosts
/// without the pinned toolchain (§8.3): the format and option contracts
/// that need no Lean process.
fn run_platform_independent(id: &str) {
    match id {
        "VR-01" => {
            let project = P::example();
            for forbidden in [
                ["verify", "--skip-audit"],
                ["verify", "--no-replay"],
                ["verify", "--output"],
            ] {
                let (exit, _, _) = project.cli(&forbidden);
                assert_eq!(exit, 2, "verify rejects {forbidden:?}");
            }
        }
        "VR-04" => {
            let (probe, audit) = lexlean::verify::reserved_module_names(
                lexlean::artifact::content_id::Kappa::of(b"x"),
            );
            assert!(probe.starts_with("LexLeanProbe.P") && audit.starts_with("LexLeanAudit.A"));
            assert_ne!(probe, audit);
        }
        "VR-13" | "VR-14" => {
            for name in ["attestation", "build-manifest", "source-map", "coverage"] {
                let schema = support::schema(name);
                assert_eq!(
                    schema["$schema"].as_str(),
                    Some("https://json-schema.org/draft/2020-12/schema")
                );
            }
        }
        _ => {
            // Every other Lean-backed case has no assertion that is
            // meaningful without the toolchain; the host gate reported that.
        }
    }
}
