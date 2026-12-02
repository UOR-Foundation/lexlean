//! SM-45: `to_int` and `checked_convert` of a `Nat` operand in language 1.2
//! (SPEC.md §17.11, §17.12 *Widening conversions* rule 3, #652).

use crate::support::{self, P};

/// Every fixed-width type: its notation, whether it is signed, and its width.
const WIDTHS: [(&str, bool, u32); 8] = [
    ("UInt8", false, 8),
    ("Int8", true, 8),
    ("UInt16", false, 16),
    ("Int16", true, 16),
    ("UInt32", false, 32),
    ("Int32", true, 32),
    ("UInt64", false, 64),
    ("Int64", true, 64),
];

/// 2^100, a `Nat` no production width holds.
const LARGE: &str = "1267650600228229401496703205376";

/// The exact policy of a checked conversion: the runtime's own checked
/// conversion of an `Int` observes these, and a `Nat` source, which converts
/// through `Int.ofNat`, adds none (the `from_int` theorem pins the `Int` side).
const CHECKED: &str = "Quot.sound, propext";

/// The greatest value of a fixed-width type.
fn greatest(signed: bool, width: u32) -> u128 {
    if signed {
        (1_u128 << (width - 1)) - 1
    } else {
        (1_u128 << width) - 1
    }
}

fn theorem(name: &str, statement: &str, axioms: &str) -> String {
    format!(
        "theorem{{\n  name: {name},\n  parameters: [],\n  statement: {statement},\n  proof: reflexivity{{}},\n  axioms: [{axioms}]\n}}\n"
    )
}

fn module(body: &str) -> String {
    format!(
        "\\begin{{lexlean}}{{Main}}\n\\useglossary{{lexlean.std.nat@1.2.0}}\n\\title{{Natural number addition}}\n\\begin{{semanticmodule}}\n{body}\\end{{semanticmodule}}\n\\end{{lexlean}}\n"
    )
}

/// One closed theorem per vector: `to_int` of zero, of each width's greatest
/// value and the value after it, and of 2^100 is that value as an `Int`;
/// `checked_convert` of zero is some zero at every width, of each width's
/// greatest value is some of it, and of the value after it is none.
fn vectors() -> String {
    let mut out = String::new();
    let mut push = |text: String| {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&text);
    };
    push(theorem(
        "from_int",
        "((prim checked_convert (255 : Int) : (Option UInt8)) = (ctor Option.some [UInt8] (255 : UInt8)))",
        CHECKED,
    ));
    let mut exact = vec!["0".to_owned(), LARGE.to_owned()];
    for (ty, signed, width) in WIDTHS {
        let max = greatest(signed, width);
        exact.push(max.to_string());
        exact.push((max + 1).to_string());
        let target = format!("(Option {ty})");
        let lower = ty.to_lowercase();
        push(theorem(
            &format!("zero_{lower}"),
            &format!(
                "((prim checked_convert 0 : {target}) = (ctor Option.some [{ty}] (0 : {ty})))"
            ),
            CHECKED,
        ));
        push(theorem(
            &format!("max_{lower}"),
            &format!(
                "((prim checked_convert {max} : {target}) = (ctor Option.some [{ty}] ({max} : {ty})))"
            ),
            CHECKED,
        ));
        push(theorem(
            &format!("over_{lower}"),
            &format!(
                "((prim checked_convert {} : {target}) = (ctor Option.none [{ty}]))",
                max + 1
            ),
            CHECKED,
        ));
    }
    exact.sort();
    exact.dedup();
    for (index, value) in exact.iter().enumerate() {
        push(theorem(
            &format!("exact_{index}"),
            &format!("((prim to_int {value} : Int) = ({value} : Int))"),
            "",
        ));
    }
    out
}

fn project_of(text: &str, language: &str) -> P {
    let project = P::example();
    project.edit(
        "lexlean.toml",
        "language = \"1.0\"",
        &format!("language = \"{language}\""),
    );
    project.write("src/Main.lex.tex", text);
    project.relock();
    project
}

fn definition(name: &str, result: &str, body: &str, production: bool) -> String {
    let production = if production {
        ",\n  executable: true,\n  production: {effects: [], targets: [rust-core]}"
    } else {
        ""
    };
    // `to_int` of a `Nat` is the core constructor and observes no axiom.
    let axioms = if body.contains("checked_convert") {
        CHECKED
    } else {
        ""
    };
    format!(
        "definition{{\n  name: {name},\n  parameters: [n : Nat],\n  result: {result},\n  body: {body},\n  axioms: [{axioms}]{production}\n}}\n"
    )
}

/// Run the case of `SM-45`.
pub fn run() {
    // The vectors link, render, and verify: the kernel decides each one.
    let text = module(&format!(
        "{}\n{}\n{}",
        definition("exact", "Int", "(prim to_int n : Int)", false),
        definition(
            "narrow",
            "(Option UInt8)",
            "(prim checked_convert n : (Option UInt8))",
            false
        ),
        vectors()
    ));
    let accepted = project_of(&text, "1.2");
    let checked = support::checked_project(&accepted);
    let core = serde_json::to_value(
        checked.modules["Main"]
            .document
            .semantic
            .as_ref()
            .expect("a semantic module"),
    )
    .expect("module JSON");
    support::assert_schema("semantic-module-v2", "conversions of a Nat", &core);
    let rendered = support::rendered(&accepted);
    let lean = support::lean_text(&rendered, "Main");
    for expected in [
        "(Int.ofNat (n) : Int)",
        "(LexLeanRuntime.checkedConvert ((Int.ofNat (n) : Int)) : Option (UInt8))",
        &format!("(Int.ofNat ({LARGE}) : Int)"),
    ] {
        assert!(lean.contains(expected), "missing {expected:?} in:\n{lean}");
    }
    // Neither form is a bit sum, and no runtime helper but the existing
    // checked conversion is named.
    for absent in ["__widen", "toInt", "toNat", "ofNatChecked"] {
        assert!(!lean.contains(absent), "{absent} in:\n{lean}");
    }
    // The canonical document states the source conversion.
    let tex = support::tex_text(&rendered, "Main");
    assert!(tex.contains("toInt"), "the document states to_int:\n{tex}");
    if support::verify_ok_backed("SM-45", &accepted).is_some() {
        // No wrapping: the value after UInt8's greatest is not its zero,
        // and the exact Int of 2^100 is not that value minus one.
        for (name, statement) in [
            (
                "wraps",
                "((prim checked_convert 256 : (Option UInt8)) = (ctor Option.some [UInt8] (0 : UInt8)))",
            ),
            (
                "reinterprets",
                "((prim checked_convert 128 : (Option Int8)) = (ctor Option.some [Int8] (-128 : Int8)))",
            ),
            (
                "truncates",
                &format!("((prim to_int {LARGE} : Int) = (1267650600228229401496703205375 : Int))"),
            ),
        ] {
            let wrong = project_of(&module(&theorem(name, statement, CHECKED)), "1.2");
            wrong.check_ok();
            wrong.verify_fails_with("LLV7002");
        }
    }

    // The fixed-width conversions are elaborated exactly as before.
    let coverage = P::copy_example("production-coverage");
    coverage.relock();
    let lean = support::lean_text(&support::rendered(&coverage), "Prims");
    assert!(
        lean.contains("(let __widen0 : UInt8 := u8;") && !lean.contains("Int.ofNat"),
        "the coverage example's conversions are elaborated as bit sums:\n{lean}"
    );

    // Misuse is refused in linking, and production roots by eligibility.
    let natural =
        |name: &str, result: &str, body: &str| module(&definition(name, result, body, false));
    for (what, text, language, code, message) in [
        (
            "a checked conversion of a Nat to Option Nat",
            natural(
                "toNat",
                "(Option Nat)",
                "(prim checked_convert n : (Option Nat))",
            ),
            "1.2",
            "LLT4001",
            "CheckedConvert target must be fixed-width",
        ),
        (
            "a checked conversion of a Nat to Option Int",
            natural(
                "toInt",
                "(Option Int)",
                "(prim checked_convert n : (Option Int))",
            ),
            "1.2",
            "LLT4001",
            "CheckedConvert target must be fixed-width",
        ),
        (
            "a checked conversion of a Nat to a result that is not an Option",
            natural("bare", "UInt8", "(prim checked_convert n : UInt8)"),
            "1.2",
            "LLT4001",
            "CheckedConvert returns Option of a fixed integer",
        ),
        (
            "a checked conversion of two Nat operands",
            natural(
                "pair",
                "(Option UInt8)",
                "(prim checked_convert n n : (Option UInt8))",
            ),
            "1.2",
            "LLT4001",
            "expects 1 argument(s), received 2",
        ),
        (
            "an exact conversion of two Nat operands",
            natural("pair", "Int", "(prim to_int n n : Int)"),
            "1.2",
            "LLT4001",
            "expects 1 argument(s), received 2",
        ),
        (
            "an exact conversion of a Nat to Nat",
            natural("same", "Nat", "(prim to_int n : Nat)"),
            "1.2",
            "LLT4001",
            "primitive ToInt result",
        ),
        (
            "a production root over to_int of a Nat",
            module(&definition("probe", "Int", "(prim to_int n : Int)", true)),
            "1.2",
            "LLT4005",
            "`to_int` of `Nat`",
        ),
        (
            "a production root over checked_convert of a Nat",
            module(&definition(
                "probe",
                "(Option UInt8)",
                "(prim checked_convert n : (Option UInt8))",
                true,
            )),
            "1.2",
            "LLT4005",
            "`to_int` of `Nat`",
        ),
    ] {
        let planted = project_of(&text, language);
        let error = planted.check_fails_with(code);
        let shown = format!("{error:?}");
        assert!(shown.contains(message), "{what}: {shown}");
        planted.assert_no_backend_output_with(code);
    }

    // Language 1.1 refuses both forms: `to_int` is itself a 1.2 primitive,
    // and `checked_convert` admits a Nat only in 1.2. The checked conversion
    // is planted where it is otherwise well typed (the example's own
    // `convertInt64` body), so only the language gate can refuse it.
    for (from, replacement, message) in [
        (
            r#"{"arguments":[{"kind":"var","name":"value"}],"kind":"primitive","operation":"checked_convert","result":{"kind":"option","value":{"kind":"int64"}}}"#,
            r#"{"arguments":[{"kind":"nat","value":"7"}],"kind":"primitive","operation":"checked_convert","result":{"kind":"option","value":{"kind":"int64"}}}"#,
            "`checked_convert of a Nat` is a language-1.2 construct",
        ),
        (
            r#"{"arguments":[{"kind":"var","name":"value"}],"kind":"primitive","operation":"format_decimal","result":{"kind":"string"}}"#,
            r#"{"arguments":[{"kind":"nat","value":"7"}],"kind":"primitive","operation":"to_int","result":{"kind":"int"}}"#,
            "`widening primitive` is a language-1.2 construct",
        ),
    ] {
        let planted = P::copy_example("semantic-1.1");
        let source = planted.read("src/Portable.lex.tex");
        assert!(source.contains(from), "the 1.1 example holds {from}");
        planted.write(
            "src/Portable.lex.tex",
            &source.replacen(from, replacement, 1),
        );
        let error = planted.check_fails_with("LLT4001");
        assert!(error.to_string().contains(message), "language 1.1: {error}");
        planted.assert_no_backend_output();
    }
}
