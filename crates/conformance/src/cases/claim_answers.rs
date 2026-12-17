//! VR-24 (SPEC.md §20.6): what `verify` says of every claim, over real
//! projects and the pinned Lean. Each case compares the whole list, so a claim
//! that is missing, named twice, or answered otherwise fails it. The rules
//! themselves are tested over made-up evidence in `verify::answers`.

use crate::support::{self, P};

/// A language-1.2 module of semantic theorems that imports `imports`.
fn module(name: &str, imports: &[&str], theorems: &str) -> String {
    let imports: String = imports
        .iter()
        .map(|import| format!("\\importmodule{{{import}}}\n"))
        .collect();
    format!(
        "\\begin{{lexlean}}{{{name}}}\n\\useglossary{{lexlean.std.bool@1.2.0}}\n\\useglossary{{lexlean.std.nat@1.2.0}}\n{imports}\\title{{Natural number addition}}\n\\begin{{semanticmodule}}\n{theorems}\\end{{semanticmodule}}\n\\end{{lexlean}}\n"
    )
}

fn claim(name: &str, parameters: &str, statement: &str, proof: &str, axioms: &str) -> String {
    format!(
        "theorem{{\n  name: {name},\n  parameters: [{parameters}],\n  statement: {statement},\n  proof: {proof},\n  axioms: [{axioms}]\n}}\n\n"
    )
}

fn closed(name: &str, statement: &str) -> String {
    claim(name, "", statement, "decide{}", "")
}

fn truth() -> String {
    closed("sum_true", "((2 + 3) = 5)")
}

fn falsehood() -> String {
    closed("sum_false", "((2 + 2) = 5)")
}

fn open(name: &str) -> String {
    claim(name, "n : Nat", "((n + 1) = n)", "decide{}", "")
}

fn project(language: &str, modules: &[(&str, String)]) -> P {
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
    for (name, source) in modules {
        project.write(&format!("src/{name}.lex.tex"), source);
    }
    project.relock();
    project
}

fn one_module(theorems: &str) -> P {
    project("1.2", &[("Main", module("Main", &[], theorems))])
}

/// `verify`'s command result.
fn result(project: &P) -> serde_json::Value {
    let (exit, json, stderr) = project.cli(&["verify", "--diagnostic-format", "json"]);
    let json: serde_json::Value =
        serde_json::from_str(&json).unwrap_or_else(|_| panic!("JSON result: {stderr}"));
    assert_eq!(json["exit_code"], exit);
    json
}

/// Each claim with its answer, as `module.claim: answer`.
fn lines(result: &serde_json::Value) -> Vec<String> {
    result["answers"]
        .as_array()
        .unwrap_or_else(|| panic!("the result has answers: {result}"))
        .iter()
        .map(|row| {
            let word = |name: &str| row[name].as_str().expect("text").to_owned();
            assert!(!word("reason").is_empty(), "{row}");
            assert_eq!(row.as_object().expect("a row").len(), 4, "{row}");
            format!("{}.{}: {}", word("module"), word("claim"), word("answer"))
        })
        .collect()
}

fn reason(result: &serde_json::Value, claim: &str) -> String {
    result["answers"]
        .as_array()
        .expect("answers")
        .iter()
        .find(|row| row["claim"] == claim)
        .and_then(|row| row["reason"].as_str())
        .unwrap_or_else(|| panic!("no answer for `{claim}`: {result}"))
        .to_owned()
}

/// `lake`, run with the pinned one, which also runs `shell` after Lean has
/// compiled a module of the project: `$code` is Lean's exit code.
fn lake_then(shell: &str) -> String {
    format!(
        "#!/bin/sh\nreal=\"$(dirname \"$(readlink -f \"$(dirname \"$0\")/lean\")\")/lake\"\nmodule=\nif [ \"$1\" = \"env\" ] && [ \"$2\" = \"lean\" ]; then\n  for argument in \"$@\"; do\n    case \"$argument\" in\n      */lean-src/*.lean) module=\"$argument\" ;;\n    esac\n  done\nfi\nif [ -z \"$module\" ]; then exec \"$real\" \"$@\"; fi\n\"$real\" \"$@\"\ncode=$?\n{shell}\nexit \"$code\"\n"
    )
}

/// `work` with `tool` of the pinned toolchain replaced by `script`.
fn with_tool(tool: &str, script: &str, work: impl FnOnce()) {
    let fake = support::fake_toolchain(&[(tool, script)]);
    let home = fake.path().to_string_lossy().into_owned();
    support::with_env(&[("ELAN_HOME", Some(&home))], work);
}

pub(super) fn run() {
    {
        let _guard = support::env_shared();
        one_module_at_a_time();
        several_modules();
        what_is_no_answer();
        attempts_at_a_false_answer();
        large_numbers();
    }
    if support::posix_shell_backed("VR-24") {
        lean_dies();
        lean_reaches_the_time_limit();
        the_replay_refuses();
        the_sources_change();
    }
}

fn one_module_at_a_time() {
    // True, false, and open: accepted but attested by nothing, refuted, and
    // uncertain. The same is said in human mode, on stderr.
    let project = one_module(&format!("{}{}{}", truth(), falsehood(), open("open_false")));
    let found = result(&project);
    assert_eq!(
        lines(&found),
        [
            "Main.sum_true: not attested",
            "Main.sum_false: refuted",
            "Main.open_false: uncertain"
        ],
        "{found}"
    );
    assert!(reason(&found, "open_false").contains("does not make it false"));
    let (_, stdout, stderr) = project.cli(&["verify"]);
    assert_eq!(stdout, "");
    for line in [
        "not attested: `sum_true` of `Main`: ",
        "refuted: `sum_false` of `Main`: ",
        "uncertain: `open_false` of `Main`: ",
    ] {
        assert!(stderr.contains(line), "{line}: {stderr}");
    }

    // Proved, and then human mode has nothing to add.
    let project = one_module(&truth());
    let found = result(&project);
    assert_eq!(found["exit_code"], 0, "{found}");
    assert_eq!(lines(&found), ["Main.sum_true: proved"], "{found}");
    let (_, _, stderr) = project.cli(&["verify"]);
    assert_eq!(stderr, "");

    // A claim Lean accepts and its axiom policy refuses.
    let stated = claim("stated", "", "((2 + 3) = 5)", "decide{}", "propext");
    let found = result(&one_module(&format!("{}{stated}", truth())));
    assert_eq!(found["diagnostics"][0]["code"], "LLV7005", "{found}");
    assert_eq!(
        lines(&found),
        ["Main.sum_true: not attested", "Main.stated: not attested"],
        "{found}"
    );
    assert!(reason(&found, "stated").contains("LLV7005"));
    assert!(reason(&found, "sum_true").contains("Lean accepted it, but"));

    // Lean stops after its hundredth error, so of a claim after them nothing
    // is known.
    let many: String = (0..101)
        .map(|index| open(&format!("open{index}")))
        .collect();
    let found = result(&one_module(&format!("{many}{}", truth())));
    let answers = lines(&found);
    assert_eq!(answers.len(), 102, "{found}");
    assert!(
        answers.iter().all(|line| line.ends_with(": uncertain")),
        "{answers:?}"
    );

    // A claim that rests on a rejected one is uncertain, true or not, and the
    // reason names it; a claim beside them is not touched by it.
    let recursion = "definition{\n  name: same,\n  parameters: [number : Nat],\n  result: Nat,\n  body: number,\n  axioms: []\n}\n\ntheorem{\n  name: countdown_decreases,\n  parameters: [number : Nat, steps : Nat],\n  statement: (((number <? 2) = false) -> ((prim subtract number 2 : Nat) < number)),\n  proof: simplify{definitions: [same]},\n  axioms: []\n}\n\ndefinition{\n  name: countdown,\n  parameters: [number : Nat, steps : Nat],\n  result: Nat,\n  body: (if (number <? 2) then steps else (countdown (prim subtract number 2 : Nat) (steps + 1))),\n  axioms: [Quot.sound, propext],\n  termination: {evidence: [countdown_decreases], measure: number}\n}\n\n";
    let rests = claim(
        "rests",
        "",
        "((countdown 5 0) = 2)",
        "decide{}",
        "Quot.sound, propext",
    );
    let found = result(&one_module(&format!("{recursion}{rests}{}", truth())));
    assert_eq!(
        lines(&found),
        [
            "Main.countdown_decreases: uncertain",
            "Main.rests: uncertain",
            "Main.sum_true: not attested"
        ],
        "{found}"
    );
    assert!(
        reason(&found, "rests").contains("countdown_decreases"),
        "{found}"
    );

    // A false claim its tactic fails on: only `decide` is refuted.
    let simplified = claim(
        "simplified",
        "",
        "((2 + 2) = 5)",
        "simplify{definitions: [same]}",
        "",
    );
    let same = "definition{\n  name: same,\n  parameters: [number : Nat],\n  result: Nat,\n  body: number,\n  axioms: []\n}\n\n";
    let found = result(&one_module(&format!("{same}{simplified}")));
    assert_eq!(lines(&found), ["Main.simplified: uncertain"], "{found}");
    assert!(reason(&found, "simplified").contains("only a closed claim"));

    // A document theorem.
    let found = result(&P::example());
    assert_eq!(lines(&found), ["Main.add_zero: proved"], "{found}");
}

fn several_modules() {
    // Three modules in a chain, the middle one false: the first was accepted
    // and the last never reached.
    let found = result(&project(
        "1.2",
        &[
            ("Base", module("Base", &[], &truth())),
            ("Middle", module("Middle", &["Base"], &falsehood())),
            (
                "Main",
                module("Main", &["Middle"], &closed("top", "((1 + 1) = 2)")),
            ),
        ],
    ));
    assert_eq!(
        lines(&found),
        [
            "Base.sum_true: not attested",
            "Main.top: not checked",
            "Middle.sum_false: refuted"
        ],
        "{found}"
    );

    // Above an import that fails, a true and a false claim are alike.
    let found = result(&project(
        "1.2",
        &[
            ("Base", module("Base", &[], &open("open_false"))),
            (
                "Main",
                module("Main", &["Base"], &format!("{}{}", truth(), falsehood())),
            ),
        ],
    ));
    assert_eq!(
        lines(&found),
        [
            "Base.open_false: uncertain",
            "Main.sum_true: not checked",
            "Main.sum_false: not checked"
        ],
        "{found}"
    );
}

fn what_is_no_answer() {
    // A project that does not check has no claims to answer for.
    let mistaken = format!("{}{}", falsehood(), closed("mistaken", "((2 + 2) = true)"));
    let built = one_module(&mistaken);
    let found = result(&built);
    assert_eq!(found["success"], false);
    assert!(found.get("answers").is_none(), "{found}");
    let (_, _, stderr) = built.cli(&["verify"]);
    assert!(stderr.contains("no claim was checked"), "{stderr}");

    // No other command states answers.
    let built = one_module(&falsehood());
    for command in ["check", "build"] {
        let (exit, json, stderr) = built.cli(&[command, "--diagnostic-format", "json"]);
        assert_eq!(exit, 0, "{stderr}");
        assert!(!json.contains("\"answers\""), "{command}: {json}");
    }

    // Language 1.1 cannot record a refutation, and its diagnostics are as
    // they were.
    let source = super::verification::LANGUAGE_1_1_FALSEHOOD.to_owned();
    let found = result(&project("1.1", &[("Main", source)]));
    assert_eq!(lines(&found), ["Main.sum_false: uncertain"], "{found}");
    assert!(
        reason(&found, "sum_false").contains("before 1.2"),
        "{found}"
    );
}

fn attempts_at_a_false_answer() {
    // A false claim named like a true one of another module.
    let same = |statement: &str| closed("same_name", statement);
    let found = result(&project(
        "1.2",
        &[
            ("Base", module("Base", &[], &same("((2 + 3) = 5)"))),
            ("Main", module("Main", &["Base"], &same("((2 + 2) = 5)"))),
        ],
    ));
    assert_eq!(
        lines(&found),
        ["Base.same_name: not attested", "Main.same_name: refuted"],
        "{found}"
    );

    // Rejected claims whose diagnostics the limit cuts off.
    let project = one_module(&format!(
        "{}{}{}{}",
        open("open0"),
        open("open1"),
        open("open2"),
        truth()
    ));
    project.edit(
        "lexlean.toml",
        "max_diagnostics = 256",
        "max_diagnostics = 1",
    );
    project.relock();
    let found = result(&project);
    assert_eq!(
        found["diagnostics"].as_array().expect("diagnostics").len(),
        2,
        "{found}"
    );
    assert_eq!(
        lines(&found),
        [
            "Main.open0: uncertain",
            "Main.open1: uncertain",
            "Main.open2: uncertain",
            "Main.sum_true: not attested"
        ],
        "{found}"
    );
}

/// True claims of large numbers. What is expected is stated before the run:
/// Lean decides both within the project's limits, so both are proved. Were a
/// limit reached, they would be uncertain, as `lean_reaches_the_time_limit`
/// shows, and this case would fail.
fn large_numbers() {
    let model = format!(
        "{}{}",
        closed("large_sum", "((100000 + 1) = 100001)"),
        closed(
            "large_product",
            "((prim multiply 100000 100000 : Nat) = 10000000000)"
        )
    );
    let found = result(&one_module(&model));
    assert_eq!(
        lines(&found),
        ["Main.large_sum: proved", "Main.large_product: proved"],
        "{found}"
    );
}

/// Lean does not finish within `child_timeout_ms`. It was asked and gave no
/// verdict, so the claims are uncertain, and the reason is the limit. (Not
/// checked is for a module that Lean was never asked about, or could not be.)
fn lean_reaches_the_time_limit() {
    let slow = lake_then("exit \"$code\"").replace("module=\"$argument\" ;;", "sleep 120 ;;");
    with_tool("lake", &slow, || {
        let project = one_module(&format!("{}{}", truth(), falsehood()));
        project.edit(
            "lexlean.toml",
            "child_timeout_ms = 300000",
            "child_timeout_ms = 30000",
        );
        project.relock();
        let found = result(&project);
        assert_eq!(found["diagnostics"][0]["code"], "LLS8002", "{found}");
        assert_eq!(
            lines(&found),
            ["Main.sum_true: uncertain", "Main.sum_false: uncertain"],
            "{found}"
        );
        assert!(reason(&found, "sum_true").contains("LLS8002"), "{found}");
    });
}

fn lean_dies() {
    // After a rejection Lean dies, in three ways. Nothing is then known of
    // the claim it had not spoken of.
    let model = format!("{}{}", open("open_false"), truth());
    for death in [
        "if [ \"$code\" -ne 0 ]; then code=134; fi",
        "if [ \"$code\" -ne 0 ]; then echo 'terminated' >&2; fi",
        "if [ \"$code\" -ne 0 ]; then echo 'INTERNAL PANIC: unreachable'; fi",
    ] {
        with_tool("lake", &lake_then(death), || {
            let found = result(&one_module(&model));
            assert_eq!(
                lines(&found),
                ["Main.open_false: uncertain", "Main.sum_true: uncertain"],
                "{death}: {found}"
            );
        });
    }

    // A toolchain that does not work checks nothing.
    with_tool("lake", "#!/bin/sh\nexit 1\n", || {
        let found = result(&one_module(&format!("{}{}", truth(), falsehood())));
        assert_eq!(
            lines(&found),
            ["Main.sum_true: not checked", "Main.sum_false: not checked"],
            "{found}"
        );
    });
}

fn the_replay_refuses() {
    // The replay refuses `Base`: its claims and those of every module above
    // it, two steps up too, are uncertain. `Other` does not rest on it.
    let refusing = "#!/bin/sh\nreal=\"$(dirname \"$(readlink -f \"$(dirname \"$0\")/lean\")\")/leanchecker\"\ncase \"$*\" in\n  *Base*) echo 'leanchecker: refused' >&2; exit 1 ;;\nesac\nexec \"$real\" \"$@\"\n";
    with_tool("leanchecker", refusing, || {
        let found = result(&project(
            "1.2",
            &[
                ("Base", module("Base", &[], &truth())),
                (
                    "Middle",
                    module("Middle", &["Base"], &closed("middle", "((1 + 1) = 2)")),
                ),
                (
                    "Other",
                    module("Other", &[], &closed("apart", "((1 + 2) = 3)")),
                ),
                (
                    "Main",
                    module(
                        "Main",
                        &["Middle", "Other"],
                        &closed("top", "((1 + 3) = 4)"),
                    ),
                ),
            ],
        ));
        assert_eq!(found["diagnostics"][0]["code"], "LLV7003", "{found}");
        assert_eq!(
            lines(&found),
            [
                "Base.sum_true: uncertain",
                "Main.top: uncertain",
                "Middle.middle: uncertain",
                "Other.apart: not attested"
            ],
            "{found}"
        );
        // A document theorem, whose project has no module of that name.
        let found = result(&P::example());
        assert_eq!(lines(&found), ["Main.add_zero: proved"], "{found}");
    });
}

fn the_sources_change() {
    // While Lean reads the project, its one claim is rewritten. Nothing is
    // refuted: a refutation would be of the new claim.
    let rewrite = "if [ \"$code\" -ne 0 ]; then\n  source=\"${module%%/.lexlean/*}/src/Main.lex.tex\"\n  sed 's/2 + 2/2 + 1/' \"$source\" > \"$source.new\" && mv \"$source.new\" \"$source\"\nfi";
    with_tool("lake", &lake_then(rewrite), || {
        let project = one_module(&falsehood());
        let before = project.read("src/Main.lex.tex");
        let found = result(&project);
        assert_ne!(project.read("src/Main.lex.tex"), before, "not rewritten");
        assert_eq!(lines(&found), ["Main.sum_false: uncertain"], "{found}");
        assert!(reason(&found, "sum_false").contains("changed"), "{found}");
        assert_eq!(found["diagnostics"][0]["code"], "LLV7002", "{found}");
        let refutations = project.root.join(".lexlean/refutations");
        assert!(support::file_set(&refutations).is_empty());
    });

    // It is rewritten between two refutation runs. The first run holds two
    // claims and fails, since no procedure settles one of them; the source
    // changes as it fails, and the run of the other claim alone refutes
    // nothing.
    let rewrite = "if [ \"$code\" -ne 0 ] && grep -qF '¬(' \"$module\"; then\n  source=\"${module%%/.lexlean/*}/src/Main.lex.tex\"\n  sed 's/2 + 2/2 + 1/' \"$source\" > \"$source.new\" && mv \"$source.new\" \"$source\"\nfi";
    with_tool("lake", &lake_then(rewrite), || {
        let undecided = closed("undecided", "(forall (n : Nat), ((n + 0) = n))");
        let project = one_module(&format!("{}{undecided}", falsehood()));
        let before = project.read("src/Main.lex.tex");
        let found = result(&project);
        assert_ne!(project.read("src/Main.lex.tex"), before, "not rewritten");
        assert_eq!(
            lines(&found),
            ["Main.sum_false: uncertain", "Main.undecided: uncertain"],
            "{found}"
        );
        assert!(reason(&found, "sum_false").contains("changed"), "{found}");
    });
}
