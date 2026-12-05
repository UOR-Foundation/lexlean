//! Source decoding and normalization (SPEC.md §12.1).

use unicode_normalization::char::canonical_combining_class;
use unicode_normalization::{is_nfc, is_nfc_quick, IsNormalized, UnicodeNormalization};

use crate::diagnostic::{Diagnostic, Span};
use crate::{code, diagnostic::DiagnosticCode};

/// The result of normalizing one source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Normalized {
    /// The normalized text: LF line endings, NFC, one final LF.
    pub text: String,
}

fn at_byte(path: &str, text: &str, byte: usize) -> Span {
    let prefix = &text[..byte.min(text.len())];
    let line = prefix.matches('\n').count() + 1;
    let column = prefix
        .rsplit('\n')
        .next()
        .map_or(1, |tail| tail.chars().count() + 1);
    Span {
        path: path.to_owned(),
        byte_start: byte,
        byte_end: byte,
        line_start: line,
        column_start: column,
        line_end: line,
        column_end: column,
    }
}

fn reject(code: DiagnosticCode, path: &str, text: &str, byte: usize, message: &str) -> Diagnostic {
    Diagnostic::new(code, message).with_span(at_byte(path, text, byte))
}

/// The non-ASCII whitespace scalars §12.1 forbids, as an explicit list (the
/// scanner and normalizer have no dependency on host Unicode classes): the
/// line and paragraph separators, NEL, and every Unicode `White_Space`
/// scalar outside ASCII.
pub const NON_ASCII_WHITESPACE: [char; 20] = [
    '\u{0085}', '\u{00A0}', '\u{1680}', '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}',
    '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}', '\u{2009}', '\u{200A}', '\u{2028}', '\u{2029}',
    '\u{202F}', '\u{205F}', '\u{3000}', '\u{FEFF}',
];

/// Whether NFC leaves a scalar alone and nothing before it can compose with
/// it: a starter whose NFC quick check is Yes. NFC rewrites the text between
/// two such boundaries independently of the rest (UAX #15), so a fold is
/// located to the run it happens in.
fn is_boundary(scalar: char) -> bool {
    scalar.is_ascii()
        || (canonical_combining_class(scalar) == 0
            && is_nfc_quick(std::iter::once(scalar)) == IsNormalized::Yes)
}

/// The first string byte of the first run of `text` that NFC rewrites and
/// that holds a scalar of a quoted string of a module payload
/// (`scan::payload_string_bytes`), if any. A text the primitive scanner
/// refuses has no string boundaries to trust, so its refusal is returned:
/// `fmt` fails closed.
fn folded_string_byte(path: &str, text: &str) -> Result<Option<usize>, Vec<Diagnostic>> {
    let atoms = crate::source::scan::scan(path, text, u64::MAX).map_err(|error| vec![error])?;
    let quoted = crate::source::scan::payload_string_bytes(&atoms, text.len());
    let mut starts: Vec<usize> = text
        .char_indices()
        .filter(|(_, scalar)| is_boundary(*scalar))
        .map(|(byte, _)| byte)
        .collect();
    if starts.first() != Some(&0) {
        starts.insert(0, 0);
    }
    starts.push(text.len());
    for run in starts.windows(2) {
        let (start, end) = (run[0], run[1]);
        if start == end || is_nfc(&text[start..end]) {
            continue;
        }
        if let Some(inside) = quoted[start..end].iter().position(|inside| *inside) {
            return Ok(Some(start + inside));
        }
    }
    Ok(None)
}

/// Decode and normalize `.lex.tex` bytes (§12.1): valid UTF-8, CRLF and lone
/// CR to LF, NFC required, one final LF, and none of the forbidden scalars.
/// `for_fmt` additionally applies NFC and trims surplus final LFs instead of
/// rejecting them, because `fmt` rewrites such source canonically.
pub fn normalize(path: &str, bytes: &[u8], for_fmt: bool) -> Result<Normalized, Vec<Diagnostic>> {
    let mut diagnostics = Vec::new();

    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        diagnostics.push(
            Diagnostic::new(code!("LLL1001"), "a byte-order mark is forbidden")
                .with_span(Span::whole_file(path)),
        );
        return Err(diagnostics);
    }
    let raw = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => {
            diagnostics.push(
                Diagnostic::new(
                    code!("LLL1001"),
                    format!("source is not valid UTF-8 at byte {}", error.valid_up_to()),
                )
                .with_span(Span::whole_file(path)),
            );
            return Err(diagnostics);
        }
    };

    // CRLF and lone CR to LF first (§12.1), so every later offset is over the
    // line-normalized text.
    let line_text: String = {
        let mut out = String::with_capacity(raw.len());
        let mut chars = raw.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\r' {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push('\n');
            } else {
                out.push(c);
            }
        }
        out
    };

    let nfc_text;
    let composed = is_nfc(&line_text);
    let folded = for_fmt && !composed;
    let text: &str = if composed {
        &line_text
    } else if folded {
        nfc_text = line_text.nfc().collect::<String>();
        &nfc_text
    } else {
        diagnostics.push(
            Diagnostic::new(code!("LLL1003"), "source is not Unicode NFC")
                .with_span(Span::whole_file(path))
                .with_help("run `lexlean fmt` to rewrite the file canonically"),
        );
        return Err(diagnostics);
    };

    for (byte, scalar) in text.char_indices() {
        match scalar {
            '\0' => diagnostics.push(reject(
                code!("LLL1001"),
                path,
                text,
                byte,
                "NUL is forbidden",
            )),
            '\t' => diagnostics.push(reject(
                code!("LLL1002"),
                path,
                text,
                byte,
                "tab is forbidden",
            )),
            '%' => diagnostics.push(
                reject(
                    code!("LLL1002"),
                    path,
                    text,
                    byte,
                    "a raw percent character is forbidden; TeX comments do not exist",
                )
                .with_help("a percent sign may appear only through a glossary-defined control sequence such as \\percent"),
            ),
            '\u{2028}' | '\u{2029}' => diagnostics.push(reject(
                code!("LLL1001"),
                path,
                text,
                byte,
                "Unicode line and paragraph separators are forbidden",
            )),
            '\u{FEFF}' if byte > 0 => diagnostics.push(reject(
                code!("LLL1001"),
                path,
                text,
                byte,
                "a byte-order mark inside the file is forbidden",
            )),
            c if NON_ASCII_WHITESPACE.contains(&c) => diagnostics.push(reject(
                code!("LLL1001"),
                path,
                text,
                byte,
                &format!("non-ASCII whitespace U+{:04X} is forbidden", u32::from(c)),
            )),
            // Other ASCII control scalars (besides tab, LF, and NUL, which
            // have their own messages) match no atom class.
            c if c.is_ascii_control() && c != '\n' && c != '\t' && c != '\0' => {
                diagnostics.push(reject(
                    code!("LLL1001"),
                    path,
                    text,
                    byte,
                    &format!("forbidden scalar U+{:04X}", u32::from(c)),
                ));
            }
            _ => {}
        }
    }

    // `fmt` folds prose to NFC but never changes the value of a string
    // (§23.5): the escapes of the notation are how a string spells a scalar
    // NFC would fold, so a fold inside one is refused rather than made. The
    // forbidden scalars are checked first because NFC neither makes nor
    // removes one, and the scan of the unfolded text then fails only where
    // the folded one would too.
    if folded && diagnostics.is_empty() {
        let unfolded = line_text.as_str();
        if let Some(byte) = folded_string_byte(path, unfolded)? {
            diagnostics.push(
                reject(
                    code!("LLL1003"),
                    path,
                    unfolded,
                    byte,
                    "source is not Unicode NFC, and normalizing it would change the value of a string",
                )
                .with_help(
                    "write each scalar of the string that NFC would change as a `\\u` or `\\U` escape (SPEC.md §17.21.2); `lexlean fmt` never changes the value of a string",
                ),
            );
            return Err(diagnostics);
        }
    }

    for (index, line) in text.split('\n').enumerate() {
        if line.ends_with(' ') {
            let line_start: usize = text.split_inclusive('\n').take(index).map(str::len).sum();
            diagnostics.push(reject(
                code!("LLL1001"),
                path,
                text,
                line_start + line.len().saturating_sub(1),
                "trailing spaces are forbidden",
            ));
        }
    }

    if !text.ends_with('\n') {
        diagnostics.push(
            Diagnostic::new(code!("LLL1001"), "a source file must end in one LF")
                .with_span(Span::whole_file(path)),
        );
    }
    // Exactly one final LF (§12.1): surplus final LFs are noncanonical
    // source that formatting removes.
    let trimmed_text;
    let text: &str = if text.ends_with("\n\n") {
        if for_fmt {
            trimmed_text = format!("{}\n", text.trim_end_matches('\n'));
            &trimmed_text
        } else {
            let surplus_start = text.trim_end_matches('\n').len() + 1;
            diagnostics.push(
                reject(
                    code!("LLL1003"),
                    path,
                    text,
                    surplus_start,
                    "a source file must end in exactly one LF",
                )
                .with_help("remove the surplus final line breaks, or run `lexlean fmt`"),
            );
            text
        }
    } else {
        text
    };

    if diagnostics.is_empty() {
        Ok(Normalized {
            text: text.to_owned(),
        })
    } else {
        Err(diagnostics)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(result: Result<Normalized, Vec<Diagnostic>>) -> Vec<&'static str> {
        result
            .err()
            .unwrap_or_default()
            .iter()
            .map(|d| d.code.as_str())
            .collect()
    }

    #[test]
    fn line_endings_and_final_lf() {
        let ok = normalize("m", b"a\r\nb\rc\n", false).expect("normalizes");
        assert_eq!(ok.text, "a\nb\nc\n");
        assert_eq!(codes(normalize("m", b"a", false)), vec!["LLL1001"]);
        assert_eq!(codes(normalize("m", b"a\n\n", false)), vec!["LLL1003"]);
        assert_eq!(codes(normalize("m", b"a\n\n\n", false)), vec!["LLL1003"]);
        assert_eq!(
            normalize("m", b"a\n\n\n", true).expect("fmt trims").text,
            "a\n"
        );
        assert_eq!(codes(normalize("m", b"\n\n", false)), vec!["LLL1003"]);
        assert!(normalize("m", b"\n", false).is_ok());
    }

    #[test]
    fn forbidden_scalars() {
        assert_eq!(
            codes(normalize("m", b"\xEF\xBB\xBFa\n", false)),
            vec!["LLL1001"]
        );
        assert_eq!(codes(normalize("m", b"a\xFF\n", false)), vec!["LLL1001"]);
        assert_eq!(codes(normalize("m", b"a\0\n", false)), vec!["LLL1001"]);
        assert_eq!(codes(normalize("m", b"a\tb\n", false)), vec!["LLL1002"]);
        assert_eq!(codes(normalize("m", b"a % b\n", false)), vec!["LLL1002"]);
        assert_eq!(codes(normalize("m", b"a \n", false)), vec!["LLL1001"]);
        assert_eq!(
            codes(normalize("m", "a\u{2028}b\n".as_bytes(), false)),
            vec!["LLL1001"]
        );
        assert_eq!(
            codes(normalize("m", "a\u{00A0}b\n".as_bytes(), false)),
            vec!["LLL1001"]
        );
        assert_eq!(
            codes(normalize("m", "a\u{3000}b\n".as_bytes(), false)),
            vec!["LLL1001"]
        );
        assert_eq!(
            codes(normalize("m", "a\u{FEFF}b\n".as_bytes(), false)),
            vec!["LLL1001"]
        );
        assert_eq!(codes(normalize("m", b"a\x0Bb\n", false)), vec!["LLL1001"]);
        assert_eq!(
            codes(normalize("m", "n\u{0303}\n".as_bytes(), false)),
            vec!["LLL1003"]
        );
        assert_eq!(
            normalize("m", "n\u{0303}\n".as_bytes(), true)
                .expect("fmt composes")
                .text,
            "\u{00F1}\n"
        );
    }

    /// `fmt` folds prose and never a string: a scalar NFC would change inside
    /// a string of the notation or of a data-form argument is refused at its
    /// run, with the escape named, and the same scalar in prose is folded.
    #[test]
    fn fmt_never_changes_the_value_of_a_string() {
        let notation = |body: &str| {
            format!("\\begin{{lexlean}}{{M}}\n\\title{{T}}\n\\begin{{semanticmodule}}\ndefinition{{\n  name: s,\n  parameters: [],\n  result: String,\n  body: {body}\n}}\n\\end{{semanticmodule}}\n\\end{{lexlean}}\n")
        };
        for (label, body) in [
            ("a CJK compatibility ideograph", "\"\u{F900}\""),
            ("the angstrom sign", "\"a\u{212B}b\""),
            ("a supplementary compatibility ideograph", "\"\u{2F800}\""),
            ("a decomposed letter", "\"e\u{0301}\""),
            (
                "marks out of canonical order",
                "\"a\u{0301}\u{0315}\u{0300}\"",
            ),
            ("a fold after an escape", "\"\\n\u{F900}\""),
        ] {
            let source = notation(body);
            let error = normalize("m", source.as_bytes(), true).expect_err(label);
            assert_eq!(error.len(), 1, "{label}");
            assert_eq!(error[0].code.as_str(), "LLL1003", "{label}");
            assert!(
                error[0].help.iter().any(|help| help.contains("`\\U`")),
                "{label}: the help names the escape"
            );
            let span = error[0].primary.as_ref().expect("span");
            assert_eq!(span.line_start, 8, "{label}: the span is the string's line");
            // `check` refuses the whole file, as for any non-NFC source.
            assert_eq!(
                codes(normalize("m", source.as_bytes(), false)),
                vec!["LLL1003"]
            );
        }
        // Prose folds; so does a word of the notation, which is no string.
        let prose = notation("\"\\uf900\"").replace("\\title{T}", "\\title{n\u{0303}}");
        let folded = normalize("m", prose.as_bytes(), true).expect("prose folds");
        assert!(folded.text.contains("\\title{\u{00F1}}"));
        assert!(folded.text.contains("\"\\uf900\""));
        // A string closed before the fold is left out of it.
        let after = notation("\"a\" n\u{0303}");
        assert!(normalize("m", after.as_bytes(), true).is_ok());
        // A data-form string is a string too.
        let data = "\\begin{lexlean}{M}\n\\begin{semanticmodule}\n\\semanticdata{{\"name\":\"\u{F900}\"}}\n\\end{semanticmodule}\n\\end{lexlean}\n";
        assert_eq!(
            codes(normalize("m", data.as_bytes(), true)),
            vec!["LLL1003"]
        );
        // A quotation mark in prose opens no string.
        let quoted_prose = "\\title{\"n\u{0303}\"}\n";
        assert!(normalize("m", quoted_prose.as_bytes(), true).is_ok());
    }

    #[test]
    fn spans_point_at_the_offending_scalar() {
        let error = normalize("m", b"ab\tc\n", false).expect_err("tab");
        let span = error[0].primary.as_ref().expect("span");
        assert_eq!((span.line_start, span.column_start), (1, 3));
        let error = normalize("m", "x\n\u{00A0}\n".as_bytes(), false).expect_err("nbsp");
        let span = error[0].primary.as_ref().expect("span");
        assert_eq!((span.line_start, span.column_start), (2, 1));
    }
}
