//! `AU-15` (SPEC.md §17.21.2, §12.1, §21.2): the canonical notation of a
//! string. The escape set is read from `language/notation-1.2.toml` with the
//! `toml` crate and recomputed from the pinned Unicode tables over every
//! scalar value, so neither the compiler's compiled table nor the bootstrap's
//! byte string is the oracle of the other; the module cases read and format
//! strings through the engine, so the refusal of a malformed escape is the
//! one a user meets.

use lexlean::artifact::canonical_json::Json;
use lexlean::source::normalize::NON_ASCII_WHITESPACE;
use lexlean::surface::lex::{escapes, is_escaped, lex, quote, Token};
use unicode_normalization::char::canonical_combining_class;
use unicode_normalization::{is_nfc, is_nfc_quick, IsNormalized};

use crate::support::{self, repo_root, P};

const TABLE: &str = "language/notation-1.2.toml";
const BOOTSTRAP: &str = "bootstrap/src/SurfaceLex.lex.tex";

/// The inclusive ranges of one list of the escape set, as the file states them.
fn ranges(table: &toml::Table, name: &str) -> Vec<(u32, u32)> {
    table[name]
        .as_array()
        .unwrap_or_else(|| panic!("{TABLE}: `{name}` is a list"))
        .iter()
        .map(|entry| {
            let entry = entry.as_str().expect("an entry is a string");
            let (first, last) = entry.split_once("..").unwrap_or((entry, entry));
            let scalar =
                |digits: &str| u32::from_str_radix(digits, 16).expect("hexadecimal digits");
            (scalar(first), scalar(last))
        })
        .collect()
}

fn listed(list: &[(u32, u32)], code: u32) -> bool {
    list.iter()
        .any(|&(first, last)| (first..=last).contains(&code))
}

/// What §12.1 forbids in a source, stated as the normalizer states it.
fn forbidden(c: char) -> bool {
    u32::from(c) < 0x20 || c == '%' || c == '\u{7F}' || NON_ASCII_WHITESPACE.contains(&c)
}

/// What NFC may change, from the pinned Unicode tables.
fn unstable(c: char) -> bool {
    is_nfc_quick(std::iter::once(c)) != IsNormalized::Yes || canonical_combining_class(c) != 0
}

/// The merged ranges of both lists: the scalars written as escapes.
fn union(lists: &[&[(u32, u32)]]) -> Vec<(u32, u32)> {
    let mut all: Vec<(u32, u32)> = lists.iter().flat_map(|list| list.iter().copied()).collect();
    all.sort_unstable();
    let mut out: Vec<(u32, u32)> = Vec::new();
    for (first, last) in all {
        match out.last_mut() {
            Some(previous) if previous.1 + 1 >= first => previous.1 = previous.1.max(last),
            _ => out.push((first, last)),
        }
    }
    out
}

/// The decoded value of a text that lexes to exactly one string.
fn value(text: &str) -> String {
    match lex(text)
        .expect("a quoted string lexes")
        .into_iter()
        .map(|spanned| spanned.token)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [Token::Str(value)] => value.clone(),
        other => panic!("{text:?} lexed to {other:?}"),
    }
}

/// The escape set against the Unicode tables and §12.1, over every scalar.
fn every_scalar(forbidden_list: &[(u32, u32)], unstable_list: &[(u32, u32)]) -> usize {
    let mut escaped = 0usize;
    for code in 0..=0x10_FFFF_u32 {
        let Some(c) = char::from_u32(code) else {
            continue;
        };
        assert_eq!(
            listed(forbidden_list, code),
            forbidden(c),
            "{TABLE}: U+{code:04X} in `forbidden`"
        );
        assert_eq!(
            listed(unstable_list, code),
            unstable(c),
            "{TABLE}: U+{code:04X} in `unstable`"
        );
        assert_eq!(
            is_escaped(c),
            forbidden(c) || unstable(c),
            "the compiled escape set at U+{code:04X}"
        );
        escaped += usize::from(is_escaped(c));
        let text = c.to_string();
        let quoted = quote(&text);
        assert_eq!(value(&quoted), text, "U+{code:04X} reads back");
        assert!(
            is_nfc(&format!("x{quoted}\u{301}")),
            "U+{code:04X}: {quoted:?} is NFC beside a letter and a mark"
        );
        assert!(
            !quoted.chars().any(forbidden),
            "U+{code:04X}: {quoted:?} holds a forbidden scalar"
        );
        let expected = match c {
            '"' => "\"\\\"\"".to_owned(),
            '\\' => "\"\\\\\"".to_owned(),
            '\u{8}' => "\"\\b\"".to_owned(),
            '\u{C}' => "\"\\f\"".to_owned(),
            '\n' => "\"\\n\"".to_owned(),
            '\r' => "\"\\r\"".to_owned(),
            '\t' => "\"\\t\"".to_owned(),
            _ if is_escaped(c) && code <= 0xFFFF => format!("\"\\u{code:04x}\""),
            _ if is_escaped(c) => format!("\"\\U{code:08x}\""),
            _ => format!("\"{c}\""),
        };
        assert_eq!(quoted, expected, "the canonical spelling of U+{code:04X}");
    }
    escaped
}

/// The bootstrap's escape set: the byte string of `escapeTable`, three-byte
/// bounds in pairs.
fn bootstrap_table() -> Vec<(u32, u32)> {
    let source = std::fs::read_to_string(repo_root().join(BOOTSTRAP).as_std_path())
        .expect("the bootstrap source");
    let hex = source
        .split("name: escapeTable,")
        .nth(1)
        .and_then(|rest| rest.split("body: 0x").nth(1))
        .and_then(|rest| rest.split(',').next())
        .expect("`escapeTable` is a byte string");
    assert_eq!(hex.len() % 12, 0, "{BOOTSTRAP}: pairs of three-byte bounds");
    let number = |digits: &str| u32::from_str_radix(digits, 16).expect("hexadecimal");
    (0..hex.len() / 12)
        .map(|index| {
            let pair = &hex[index * 12..index * 12 + 12];
            (number(&pair[..6]), number(&pair[6..]))
        })
        .collect()
}

/// A definition whose body is the string literal `literal`.
fn definition(name: &str, literal: &str) -> String {
    format!(
        "definition{{\n  name: {name},\n  parameters: [],\n  result: String,\n  body: {literal}\n}}\n\n"
    )
}

/// The language-1.2 example with definitions inserted before its first one.
fn example_with(definitions: &str) -> P {
    let project = P::language_1_2_example();
    let main = project.read_raw("src/Main.lex.tex");
    let anchor = "definition{\n  name: doubledSuccessor,";
    assert!(main.contains(anchor), "the example's first definition");
    project.write_raw(
        "src/Main.lex.tex",
        &main.replacen(anchor, &format!("{definitions}{anchor}"), 1),
    );
    project
}

/// Strings spelled other ways format to their canonical spelling and keep
/// their values; malformed `\U` escapes are refused with `LLP2001`.
fn modules() {
    let spellings: [(&str, &str, &str); 9] = [
        ("supplementary", "\"\\U0002F800\"", "\"\\U0002f800\""),
        ("ideograph", "\"\\uF900\"", "\"\\uf900\""),
        ("angstrom", "\"\\u212b\"", "\"\\u212b\""),
        ("decomposed", "\"e\\u0301\"", "\"e\\u0301\""),
        ("wideAcute", "\"\\U000000e9\"", "\"\u{E9}\""),
        ("narrowAcute", "\"\\u00e9\"", "\"\u{E9}\""),
        ("percent", "\"100\\u0025\"", "\"100\\u0025\""),
        ("face", "\"\\U0001F600\"", "\"\u{1F600}\""),
        ("separator", "\"a\\u2028b\"", "\"a\\u2028b\""),
    ];
    let definitions: String = spellings
        .iter()
        .map(|(name, written, _)| definition(name, written))
        .collect();
    let project = example_with(&definitions);
    project.check_ok();
    let before =
        lexlean::sdk::read_module(&project.read_raw("src/Main.lex.tex")).expect("the module reads");
    project
        .engine()
        .format(lexlean::FormatRequest {
            selection: lexlean::Selection::Entrypoints,
            check_only: false,
        })
        .unwrap_or_else(|error| panic!("fmt respells the strings: {error}"));
    let formatted = project.read_raw("src/Main.lex.tex");
    for (name, _, canonical) in spellings {
        assert!(
            formatted.contains(&format!(
                "definition{{name: {name}, parameters: [], result: String, body: {canonical}}}\n"
            )),
            "`{name}` is written {canonical} after fmt:\n{formatted}"
        );
    }
    let after = lexlean::sdk::read_module(&formatted).expect("the formatted module reads");
    assert_eq!(before, after, "fmt changed the value of a string");
    let values: Vec<&serde_json::Value> = after["declarations"]
        .as_array()
        .expect("declarations")
        .iter()
        .filter_map(|declaration| declaration["body"].get("value"))
        .collect();
    for scalar in [
        "\u{2F800}",
        "\u{F900}",
        "\u{212B}",
        "e\u{301}",
        "100%",
        "a\u{2028}b",
    ] {
        assert!(
            values.iter().any(|value| value.as_str() == Some(scalar)),
            "the module holds the string {scalar:?}: {values:?}"
        );
    }
    project.check_ok();
    project.fmt_check_ok();

    for (label, literal) in [
        ("seven digits", "\"\\U0002f80\""),
        ("a digit that is not hexadecimal", "\"\\U0002f80g\""),
        ("a value beyond U+10FFFF", "\"\\U00110000\""),
        ("a surrogate", "\"\\U0000d800\""),
        ("a four-digit surrogate", "\"\\ud800\""),
        ("no digit", "\"\\U\""),
    ] {
        let refused = example_with(&definition("malformed", literal));
        let error = refused.check_err();
        support::expect_code(&error, "LLP2001");
        eprintln!("AU-15: {label} is refused: {error}");
    }
}

pub(super) fn run() {
    let text = std::fs::read_to_string(repo_root().join(TABLE).as_std_path()).expect(TABLE);
    let table: toml::Table = text.parse().expect("the escape set is TOML");
    assert_eq!(table["spec"].as_str(), Some("lexlean/notation-escapes/1"));
    assert_eq!(table["unicode"].as_str(), Some("17.0.0"), "Unicode 17.0.0");
    assert_eq!(
        unicode_normalization::UNICODE_VERSION,
        (17, 0, 0),
        "the pinned tables are the Unicode version the escape set names"
    );
    assert_eq!(escapes::UNICODE, "17.0.0");
    let forbidden_list = ranges(&table, "forbidden");
    let unstable_list = ranges(&table, "unstable");
    assert_eq!(
        escapes::FORBIDDEN,
        forbidden_list.as_slice(),
        "compiled `forbidden`"
    );
    assert_eq!(
        escapes::UNSTABLE,
        unstable_list.as_slice(),
        "compiled `unstable`"
    );
    let merged = union(&[&forbidden_list, &unstable_list]);
    assert_eq!(escapes::ESCAPED, merged.as_slice(), "compiled union");
    let escaped = every_scalar(&forbidden_list, &unstable_list);
    eprintln!(
        "AU-15: {escaped} scalars escaped in {} ranges, every scalar value read back",
        merged.len()
    );
    assert_eq!(
        bootstrap_table(),
        merged,
        "{BOOTSTRAP}: `escapeTable` is the escape set of {TABLE}"
    );

    // Canonical JSON is another contract: it escapes only what JSON requires.
    let held = "%\u{7F}\u{A0}\u{F900}\u{2F800}e\u{301}\u{2028}\u{FEFF}";
    assert_eq!(
        Json::Str(format!("{held}\"\\\u{1}")).to_canonical_string(),
        format!("\"{held}\\\"\\\\\\u0001\"")
    );

    modules();
}
