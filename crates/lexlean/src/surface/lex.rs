//! Lexing of the surface notation.
//!
//! A token is a delimiter (`:=` and `::` are one token each), a quoted string, or a word: the longest run of
//! scalars that are neither white space, a delimiter, nor a quote. Everything
//! the notation spells (names, numerals, operators, keywords) is a word; what
//! a word means is decided by the position that reads it.

use super::SurfaceError;

/// One lexical token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    /// `{`.
    LBrace,
    /// `}`.
    RBrace,
    /// `[`.
    LBrack,
    /// `]`.
    RBrack,
    /// `(`.
    LParen,
    /// `)`.
    RParen,
    /// `,`.
    Comma,
    /// `:`.
    Colon,
    /// `:=`.
    ColonEq,
    /// `::`.
    Scope,
    /// `;`.
    Semi,
    /// A quoted string, escapes decoded.
    Str(String),
    /// A word.
    Word(String),
}

/// A token with the byte range it was read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spanned {
    /// The token.
    pub token: Token,
    /// The first byte of the token.
    pub start: usize,
    /// One past the last byte of the token.
    pub end: usize,
}

/// Whether a scalar ends a word.
fn is_delimiter(c: char) -> bool {
    c.is_whitespace() || matches!(c, '{' | '}' | '[' | ']' | '(' | ')' | ',' | ':' | ';' | '"')
}

/// Split `text` into tokens.
///
/// # Errors
///
/// An unterminated string or an invalid escape.
pub fn lex(text: &str) -> Result<Vec<Spanned>, SurfaceError> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        let rest = &text[index..];
        let Some(c) = rest.chars().next() else {
            break;
        };
        let start = index;
        if c.is_whitespace() {
            index += c.len_utf8();
            continue;
        }
        let token = match c {
            '{' => Token::LBrace,
            '}' => Token::RBrace,
            '[' => Token::LBrack,
            ']' => Token::RBrack,
            '(' => Token::LParen,
            ')' => Token::RParen,
            ',' => Token::Comma,
            ';' => Token::Semi,
            ':' => {
                if rest.starts_with(":=") {
                    index += 1;
                    Token::ColonEq
                } else if rest.starts_with("::") {
                    index += 1;
                    Token::Scope
                } else {
                    Token::Colon
                }
            }
            '"' => {
                let (value, length) = string(rest, start)?;
                index += length - 1;
                Token::Str(value)
            }
            _ => {
                let length = rest
                    .char_indices()
                    .find(|(_, scalar)| is_delimiter(*scalar))
                    .map_or(rest.len(), |(at, _)| at);
                index += length - 1;
                Token::Word(rest[..length].to_owned())
            }
        };
        index += 1;
        tokens.push(Spanned {
            token,
            start,
            end: index,
        });
    }
    Ok(tokens)
}

/// Read the string literal at the start of `rest`; its decoded value and the
/// byte length of the literal.
pub(crate) fn string(rest: &str, offset: usize) -> Result<(String, usize), SurfaceError> {
    let mut value = String::new();
    let mut chars = rest.char_indices();
    chars.next();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => return Ok((value, at + 1)),
            '\\' => {
                let Some((_, escape)) = chars.next() else {
                    break;
                };
                match escape {
                    '"' => value.push('"'),
                    '\\' => value.push('\\'),
                    '/' => value.push('/'),
                    'b' => value.push('\u{0008}'),
                    'f' => value.push('\u{000C}'),
                    'n' => value.push('\n'),
                    'r' => value.push('\r'),
                    't' => value.push('\t'),
                    'u' => {
                        let mut code = 0u32;
                        for _ in 0..4 {
                            let digit = chars
                                .next()
                                .and_then(|(_, digit)| digit.to_digit(16))
                                .ok_or_else(|| SurfaceError {
                                    offset: offset + at,
                                    message: "a `\\u` escape takes four hexadecimal digits"
                                        .to_owned(),
                                })?;
                            code = code * 16 + digit;
                        }
                        let scalar = char::from_u32(code).ok_or_else(|| SurfaceError {
                            offset: offset + at,
                            message: format!("`\\u{code:04x}` is not a Unicode scalar value"),
                        })?;
                        value.push(scalar);
                    }
                    // A scalar beyond the Basic Multilingual Plane has no
                    // four-digit escape, and a surrogate pair would tie the
                    // notation to UTF-16; a fixed width keeps one reading
                    // per digit string, as `\u` has.
                    'U' => {
                        let mut code = 0u32;
                        for _ in 0..8 {
                            let digit = chars
                                .next()
                                .and_then(|(_, digit)| digit.to_digit(16))
                                .ok_or_else(|| SurfaceError {
                                    offset: offset + at,
                                    message: "a `\\U` escape takes eight hexadecimal digits"
                                        .to_owned(),
                                })?;
                            code = code * 16 + digit;
                        }
                        let scalar = char::from_u32(code).ok_or_else(|| SurfaceError {
                            offset: offset + at,
                            message: format!("`\\U{code:08x}` is not a Unicode scalar value"),
                        })?;
                        value.push(scalar);
                    }
                    other => {
                        return Err(SurfaceError {
                            offset: offset + at,
                            message: format!("`\\{other}` is not an escape"),
                        });
                    }
                }
            }
            c if (c as u32) < 0x20 => {
                return Err(SurfaceError {
                    offset: offset + at,
                    message: "a control character must be escaped in a string".to_owned(),
                });
            }
            c => value.push(c),
        }
    }
    Err(SurfaceError {
        offset,
        message: "unterminated string".to_owned(),
    })
}

/// The escape set of the notation, compiled from `language/notation-1.2.toml`
/// by the build script (SPEC.md §17.21.2).
pub mod escapes {
    include!(concat!(env!("OUT_DIR"), "/notation_escapes.rs"));
}

/// Whether the notation writes `scalar` as a `\u` or `\U` escape: §12.1
/// forbids it in a source, or NFC may change it (`language/notation-1.2.toml`).
#[must_use]
pub fn is_escaped(scalar: char) -> bool {
    let code = u32::from(scalar);
    escapes::ESCAPED
        .binary_search_by(|&(first, last)| {
            if last < code {
                std::cmp::Ordering::Less
            } else if first > code {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// The canonical notation of a string (SPEC.md §17.21.2): the quotation mark,
/// the backslash, and the controls that have one written with a short escape,
/// every other scalar of the escape set as `\uhhhh` (the Basic Multilingual
/// Plane) or `\Uhhhhhhhh` (beyond it) in lower-case hexadecimal, and every
/// other scalar raw. The text is therefore NFC and free of every scalar §12.1
/// forbids whatever the value, so what `fmt` writes is a source; canonical
/// JSON (§21.7) is a separate contract and escapes only what JSON requires.
#[must_use]
pub fn quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for scalar in text.chars() {
        match scalar {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if is_escaped(c) && u32::from(c) <= 0xFFFF => {
                out.push_str(&format!("\\u{:04x}", u32::from(c)));
            }
            c if is_escaped(c) => out.push_str(&format!("\\U{:08x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::{escapes, is_escaped, lex, quote, Token};
    use crate::source::normalize::NON_ASCII_WHITESPACE;
    use unicode_normalization::char::canonical_combining_class;
    use unicode_normalization::{is_nfc, is_nfc_quick, IsNormalized};

    fn words(text: &str) -> Vec<Token> {
        lex(text)
            .expect("lexes")
            .into_iter()
            .map(|spanned| spanned.token)
            .collect()
    }

    /// Delimiters split words, `:=` is one token, and white space is dropped.
    #[test]
    fn delimiters_split_words() {
        assert_eq!(
            words("add{left: x, right: 1} := (a -> b);"),
            vec![
                Token::Word("add".into()),
                Token::LBrace,
                Token::Word("left".into()),
                Token::Colon,
                Token::Word("x".into()),
                Token::Comma,
                Token::Word("right".into()),
                Token::Colon,
                Token::Word("1".into()),
                Token::RBrace,
                Token::ColonEq,
                Token::LParen,
                Token::Word("a".into()),
                Token::Word("->".into()),
                Token::Word("b".into()),
                Token::RParen,
                Token::Semi,
            ]
        );
    }

    /// A string decodes its escapes and `quote` is its inverse.
    #[test]
    fn strings_round_trip() {
        for text in [
            "",
            "plain",
            "a \"b\" \\ c",
            "line\nbreak\ttab",
            "\u{1}\u{1f}",
            "é𝔸",
        ] {
            let quoted = quote(text);
            assert_eq!(
                words(&quoted),
                vec![Token::Str(text.to_owned())],
                "{quoted}"
            );
        }
    }

    /// Malformed strings fail with an offset, and never panic.
    #[test]
    fn malformed_strings_are_errors() {
        for text in [
            "\"open",
            "\"bad \\q\"",
            "\"\\u12\"",
            "\"\\ud800\"",
            "\"\n\"",
        ] {
            assert!(lex(text).is_err(), "{text:?}");
        }
    }

    /// The decoded value of a one-string text.
    fn value(text: &str) -> String {
        match words(text).as_slice() {
            [Token::Str(value)] => value.clone(),
            other => panic!("{text:?} lexed to {other:?}"),
        }
    }

    /// `\U` takes exactly eight digits of either case, of a scalar value; the
    /// four-digit escape and the short ones read as they always have.
    #[test]
    fn supplementary_escapes_read() {
        assert_eq!(value("\"\\U0002f800\""), "\u{2F800}");
        assert_eq!(value("\"\\U0002F800\""), "\u{2F800}");
        assert_eq!(value("\"\\U000000e9\""), "\u{E9}");
        assert_eq!(value("\"\\U0010ffff\""), "\u{10FFFF}");
        assert_eq!(value("\"\\U00000000\""), "\u{0}");
        assert_eq!(value("\"a\\U0001f600b\""), "a\u{1F600}b");
        assert_eq!(value("\"\\uf900\""), "\u{F900}");
        let refused = |text: &str, message: &str| {
            let error = lex(text).expect_err(text);
            assert_eq!(error.offset, 1, "{text:?}: the offset is the escape's");
            assert_eq!(error.message, message, "{text:?}");
        };
        let short = "a `\\U` escape takes eight hexadecimal digits";
        refused("\"\\U0002f80\"", short);
        refused("\"\\U0002f80g\"", short);
        refused("\"\\U\"", short);
        refused("\"\\U0002f80", short);
        refused("\"\\U+0002f80\"", short);
        refused(
            "\"\\U00110000\"",
            "`\\U00110000` is not a Unicode scalar value",
        );
        refused(
            "\"\\U0000d800\"",
            "`\\U0000d800` is not a Unicode scalar value",
        );
        refused(
            "\"\\Uffffffff\"",
            "`\\Uffffffff` is not a Unicode scalar value",
        );
        refused("\"\\ud800\"", "`\\ud800` is not a Unicode scalar value");
    }

    /// The canonical notation escapes what §12.1 forbids and what NFC may
    /// change, the Basic Multilingual Plane in four digits and the rest in
    /// eight, and writes the rest raw.
    #[test]
    fn quote_escapes_the_escape_set() {
        for (value, written) in [
            ("%", "\"\\u0025\""),
            ("\u{7F}", "\"\\u007f\""),
            ("\u{A0}", "\"\\u00a0\""),
            ("\u{2028}\u{2029}\u{FEFF}", "\"\\u2028\\u2029\\ufeff\""),
            ("\u{F900}", "\"\\uf900\""),
            ("\u{212B}", "\"\\u212b\""),
            ("\u{2F800}", "\"\\U0002f800\""),
            ("e\u{301}", "\"e\\u0301\""),
            ("x\u{301}", "\"x\\u0301\""),
            ("\u{1}\n", "\"\\u0001\\n\""),
            ("\u{85}", "\"\\u0085\""),
            (
                "\u{E9}\u{2115}\u{1F600}\u{20000}",
                "\"\u{E9}\u{2115}\u{1F600}\u{20000}\"",
            ),
        ] {
            assert_eq!(quote(value), written, "{value:?}");
        }
        assert_eq!(escapes::UNICODE, "17.0.0");
    }

    /// Over every scalar: the compiled table is the union of what §12.1
    /// forbids and what the pinned Unicode data says NFC may change, and the
    /// one-scalar string is written NFC, free of forbidden scalars, and read
    /// back equal, also between a letter and a combining mark.
    #[test]
    fn every_scalar_has_a_canonical_notation() {
        assert_eq!(
            unicode_normalization::UNICODE_VERSION,
            (17, 0, 0),
            "the pinned tables are the version the escape set names"
        );
        let forbidden = |c: char| {
            (c as u32) < 0x20 || c == '%' || c == '\u{7F}' || NON_ASCII_WHITESPACE.contains(&c)
        };
        let listed = |table: &[(u32, u32)], c: char| {
            table
                .iter()
                .any(|&(first, last)| (first..=last).contains(&u32::from(c)))
        };
        for code in 0..=0x10_FFFF_u32 {
            let Some(c) = char::from_u32(code) else {
                continue;
            };
            let unstable = is_nfc_quick(std::iter::once(c)) != IsNormalized::Yes
                || canonical_combining_class(c) != 0;
            assert_eq!(listed(escapes::UNSTABLE, c), unstable, "U+{code:04X}");
            assert_eq!(listed(escapes::FORBIDDEN, c), forbidden(c), "U+{code:04X}");
            assert_eq!(is_escaped(c), unstable || forbidden(c), "U+{code:04X}");
            let text = c.to_string();
            let quoted = quote(&text);
            assert_eq!(value(&quoted), text, "U+{code:04X}");
            let around = format!("x{quoted}\u{301}");
            assert!(is_nfc(&around), "U+{code:04X}: {quoted:?}");
            assert!(!quoted.chars().any(forbidden), "U+{code:04X}: {quoted:?}");
        }
    }
}
