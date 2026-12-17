//! Canonical JSON (SPEC.md §21.7) written straight from a `Serialize` value.
//!
//! [`to_file_bytes`] gives the bytes of
//! `Json::parse(serde_json::to_string(value)).to_file_bytes()` without the
//! text, the `serde_json::Value` tree or the [`Json`](super::canonical_json::Json)
//! tree in between. A program's canonical bytes are as large as its printed
//! text (MNIST's are 4.7 MB), so the three intermediates were the time and
//! memory peak of a projection.
//!
//! Everything is written once, in the order `serde` gives it, into one
//! buffer. An object whose keys do not arrive in UTF-8 byte order leaves a
//! record of where its members lie; the final pass copies the buffer out,
//! taking each such object's members in key order. No member is moved before
//! that pass, so the work is linear in the output however deep the value
//! nests.

use serde::ser::{self, Serialize};

use super::canonical_json::write_escaped;

/// Why a value has no canonical JSON.
#[derive(Debug)]
pub struct Fail(String);

impl std::fmt::Display for Fail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Fail {}

impl ser::Error for Fail {
    fn custom<T: std::fmt::Display>(message: T) -> Self {
        Self(message.to_string())
    }
}

fn no_null<T>() -> Result<T, Fail> {
    Err(Fail("canonical JSON has no null".to_owned()))
}

/// An object whose members were written out of key order: the position of
/// its `{`, the position of its `}`, and its members' ranges in key order.
struct Reorder {
    open: usize,
    close: usize,
    members: Vec<(usize, usize)>,
}

#[derive(Default)]
struct Writer {
    buf: String,
    reorders: Vec<Reorder>,
}

impl Writer {
    fn int(&mut self, value: i64) {
        self.buf.push_str(&value.to_string());
    }

    fn wide<T: TryInto<i64> + std::fmt::Display + Copy>(&mut self, value: T) -> Result<(), Fail> {
        match value.try_into() {
            Ok(fits) => {
                self.int(fits);
                Ok(())
            }
            Err(_) => Err(Fail(format!(
                "canonical JSON has no non-integer number: {value}"
            ))),
        }
    }

    /// The buffer with every reordered object's members in key order.
    fn finish(mut self) -> String {
        enum Work {
            Range(usize, usize),
            Comma,
        }
        if self.reorders.is_empty() {
            return self.buf;
        }
        // Objects nest, so no two open at the same position.
        self.reorders.sort_by_key(|reorder| reorder.open);
        let mut out = String::with_capacity(self.buf.len());
        let mut work = vec![Work::Range(0, self.buf.len())];
        while let Some(next) = work.pop() {
            let (from, to) = match next {
                Work::Comma => {
                    out.push(',');
                    continue;
                }
                Work::Range(from, to) => (from, to),
            };
            let at = self.reorders.partition_point(|reorder| reorder.open < from);
            match self.reorders.get(at) {
                Some(reorder) if reorder.open < to => {
                    // Up to and including the `{`, then the members in key
                    // order, then from the `}` on.
                    out.push_str(&self.buf[from..=reorder.open]);
                    work.push(Work::Range(reorder.close, to));
                    for (index, &(start, end)) in reorder.members.iter().enumerate().rev() {
                        work.push(Work::Range(start, end));
                        if index > 0 {
                            work.push(Work::Comma);
                        }
                    }
                }
                _ => out.push_str(&self.buf[from..to]),
            }
        }
        out
    }
}

/// The canonical file bytes of `value`: its canonical JSON and one final LF.
///
/// # Errors
///
/// When the value holds what canonical JSON lacks: `null` (a `None` or a
/// unit), a float, an integer outside `i64`, or a map key that is not a
/// string, an integer or a boolean.
pub fn to_file_bytes<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, Fail> {
    let mut writer = Writer::default();
    value.serialize(&mut writer)?;
    let mut text = writer.finish();
    text.push('\n');
    Ok(text.into_bytes())
}

/// An array being written; `close` ends it (`]`, or `]}` in a variant).
struct Items<'a> {
    writer: &'a mut Writer,
    first: bool,
    close: &'static str,
}

impl Items<'_> {
    fn item<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Fail> {
        if !self.first {
            self.writer.buf.push(',');
        }
        self.first = false;
        value.serialize(&mut *self.writer)
    }

    fn done(self) {
        self.writer.buf.push_str(self.close);
    }
}

/// An object being written; `close` ends it (`}`, or `}}` in a variant).
struct Members<'a> {
    writer: &'a mut Writer,
    /// Where the object's `{` is.
    open: usize,
    /// Each member's key and its range, in the order written.
    members: Vec<(String, usize, usize)>,
    sorted: bool,
    /// A map's key, held until its value arrives.
    key: Option<String>,
    close: &'static str,
}

impl<'a> Members<'a> {
    fn open(writer: &'a mut Writer, close: &'static str) -> Self {
        writer.buf.push('{');
        Self {
            open: writer.buf.len() - 1,
            writer,
            members: Vec::new(),
            sorted: true,
            key: None,
            close,
        }
    }

    fn member<T: Serialize + ?Sized>(&mut self, key: String, value: &T) -> Result<(), Fail> {
        if let Some((last, _, _)) = self.members.last() {
            self.writer.buf.push(',');
            if last.as_str() >= key.as_str() {
                self.sorted = false;
            }
        }
        let start = self.writer.buf.len();
        write_escaped(&key, &mut self.writer.buf);
        self.writer.buf.push(':');
        value.serialize(&mut *self.writer)?;
        self.members.push((key, start, self.writer.buf.len()));
        Ok(())
    }

    fn done(mut self) -> Result<(), Fail> {
        if !self.sorted {
            self.members.sort_by(|left, right| left.0.cmp(&right.0));
            if self.members.windows(2).any(|pair| pair[0].0 == pair[1].0) {
                return Err(Fail(format!(
                    "duplicate key {}",
                    self.members
                        .windows(2)
                        .find(|pair| pair[0].0 == pair[1].0)
                        .map_or("", |pair| pair[0].0.as_str())
                )));
            }
            self.writer.reorders.push(Reorder {
                open: self.open,
                close: self.writer.buf.len(),
                members: self
                    .members
                    .iter()
                    .map(|&(_, start, end)| (start, end))
                    .collect(),
            });
        }
        self.writer.buf.push_str(self.close);
        Ok(())
    }
}

/// A map key as `serde_json` writes it: a string as itself, an integer or a
/// boolean as its text.
fn key_text<T: Serialize + ?Sized>(key: &T) -> Result<String, Fail> {
    match serde_json::to_value(key).map_err(|error| Fail(error.to_string()))? {
        serde_json::Value::String(text) => Ok(text),
        serde_json::Value::Number(number) => Ok(number.to_string()),
        serde_json::Value::Bool(flag) => Ok(flag.to_string()),
        _ => Err(Fail("key must be a string".to_owned())),
    }
}

impl<'a> ser::Serializer for &'a mut Writer {
    type Ok = ();
    type Error = Fail;
    type SerializeSeq = Items<'a>;
    type SerializeTuple = Items<'a>;
    type SerializeTupleStruct = Items<'a>;
    type SerializeTupleVariant = Items<'a>;
    type SerializeMap = Members<'a>;
    type SerializeStruct = Members<'a>;
    type SerializeStructVariant = Members<'a>;

    fn serialize_bool(self, value: bool) -> Result<(), Fail> {
        self.buf.push_str(if value { "true" } else { "false" });
        Ok(())
    }

    fn serialize_i8(self, value: i8) -> Result<(), Fail> {
        self.int(i64::from(value));
        Ok(())
    }

    fn serialize_i16(self, value: i16) -> Result<(), Fail> {
        self.int(i64::from(value));
        Ok(())
    }

    fn serialize_i32(self, value: i32) -> Result<(), Fail> {
        self.int(i64::from(value));
        Ok(())
    }

    fn serialize_i64(self, value: i64) -> Result<(), Fail> {
        self.int(value);
        Ok(())
    }

    fn serialize_i128(self, value: i128) -> Result<(), Fail> {
        self.wide(value)
    }

    fn serialize_u8(self, value: u8) -> Result<(), Fail> {
        self.int(i64::from(value));
        Ok(())
    }

    fn serialize_u16(self, value: u16) -> Result<(), Fail> {
        self.int(i64::from(value));
        Ok(())
    }

    fn serialize_u32(self, value: u32) -> Result<(), Fail> {
        self.int(i64::from(value));
        Ok(())
    }

    fn serialize_u64(self, value: u64) -> Result<(), Fail> {
        self.wide(value)
    }

    fn serialize_u128(self, value: u128) -> Result<(), Fail> {
        self.wide(value)
    }

    fn serialize_f32(self, value: f32) -> Result<(), Fail> {
        Err(Fail(format!(
            "canonical JSON has no non-integer number: {value}"
        )))
    }

    fn serialize_f64(self, value: f64) -> Result<(), Fail> {
        Err(Fail(format!(
            "canonical JSON has no non-integer number: {value}"
        )))
    }

    fn serialize_char(self, value: char) -> Result<(), Fail> {
        write_escaped(value.encode_utf8(&mut [0; 4]), &mut self.buf);
        Ok(())
    }

    fn serialize_str(self, value: &str) -> Result<(), Fail> {
        write_escaped(value, &mut self.buf);
        Ok(())
    }

    fn serialize_bytes(self, value: &[u8]) -> Result<(), Fail> {
        // As `serde_json`: an array of the bytes' values.
        self.buf.push('[');
        for (index, byte) in value.iter().enumerate() {
            if index > 0 {
                self.buf.push(',');
            }
            self.int(i64::from(*byte));
        }
        self.buf.push(']');
        Ok(())
    }

    fn serialize_none(self) -> Result<(), Fail> {
        no_null()
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<(), Fail> {
        value.serialize(self)
    }

    fn serialize_unit(self) -> Result<(), Fail> {
        no_null()
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<(), Fail> {
        no_null()
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _index: u32,
        variant: &'static str,
    ) -> Result<(), Fail> {
        write_escaped(variant, &mut self.buf);
        Ok(())
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<(), Fail> {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        _index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<(), Fail> {
        self.buf.push('{');
        write_escaped(variant, &mut self.buf);
        self.buf.push(':');
        value.serialize(&mut *self)?;
        self.buf.push('}');
        Ok(())
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Items<'a>, Fail> {
        self.buf.push('[');
        Ok(Items {
            writer: self,
            first: true,
            close: "]",
        })
    }

    fn serialize_tuple(self, len: usize) -> Result<Items<'a>, Fail> {
        ser::Serializer::serialize_seq(self, Some(len))
    }

    fn serialize_tuple_struct(self, _name: &'static str, len: usize) -> Result<Items<'a>, Fail> {
        ser::Serializer::serialize_seq(self, Some(len))
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _index: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<Items<'a>, Fail> {
        self.buf.push('{');
        write_escaped(variant, &mut self.buf);
        self.buf.push_str(":[");
        Ok(Items {
            writer: self,
            first: true,
            close: "]}",
        })
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Members<'a>, Fail> {
        Ok(Members::open(self, "}"))
    }

    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<Members<'a>, Fail> {
        Ok(Members::open(self, "}"))
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _index: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<Members<'a>, Fail> {
        self.buf.push('{');
        write_escaped(variant, &mut self.buf);
        self.buf.push(':');
        Ok(Members::open(self, "}}"))
    }
}

impl ser::SerializeSeq for Items<'_> {
    type Ok = ();
    type Error = Fail;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Fail> {
        self.item(value)
    }

    fn end(self) -> Result<(), Fail> {
        self.done();
        Ok(())
    }
}

impl ser::SerializeTuple for Items<'_> {
    type Ok = ();
    type Error = Fail;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Fail> {
        self.item(value)
    }

    fn end(self) -> Result<(), Fail> {
        self.done();
        Ok(())
    }
}

impl ser::SerializeTupleStruct for Items<'_> {
    type Ok = ();
    type Error = Fail;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Fail> {
        self.item(value)
    }

    fn end(self) -> Result<(), Fail> {
        self.done();
        Ok(())
    }
}

impl ser::SerializeTupleVariant for Items<'_> {
    type Ok = ();
    type Error = Fail;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Fail> {
        self.item(value)
    }

    fn end(self) -> Result<(), Fail> {
        self.done();
        Ok(())
    }
}

impl ser::SerializeMap for Members<'_> {
    type Ok = ();
    type Error = Fail;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Fail> {
        self.key = Some(key_text(key)?);
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Fail> {
        let key = self
            .key
            .take()
            .ok_or_else(|| Fail("a map value without its key".to_owned()))?;
        self.member(key, value)
    }

    fn end(self) -> Result<(), Fail> {
        self.done()
    }
}

impl ser::SerializeStruct for Members<'_> {
    type Ok = ();
    type Error = Fail;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), Fail> {
        self.member(key.to_owned(), value)
    }

    fn end(self) -> Result<(), Fail> {
        self.done()
    }
}

impl ser::SerializeStructVariant for Members<'_> {
    type Ok = ();
    type Error = Fail;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), Fail> {
        self.member(key.to_owned(), value)
    }

    fn end(self) -> Result<(), Fail> {
        self.done()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use serde::Serialize;

    use super::to_file_bytes;
    use crate::artifact::canonical_json::Json;

    /// The bytes the tree path gives: the text, parsed, written canonically.
    fn by_tree<T: Serialize + ?Sized>(value: &T) -> Vec<u8> {
        let text = serde_json::to_string(value).expect("serializes");
        Json::parse_unbounded(text.as_bytes())
            .expect("is canonical JSON")
            .to_file_bytes()
    }

    #[derive(Serialize)]
    enum Shape {
        Unit,
        Newtype(u8),
        Tuple(i64, String),
        Struct { zeta: bool, alpha: Vec<Shape> },
    }

    #[derive(Serialize)]
    #[serde(tag = "kind", rename_all = "snake_case")]
    enum Tagged {
        First {
            #[serde(rename = "type")]
            ty: String,
            body: Box<Tagged>,
        },
        Leaf {
            value: u32,
        },
    }

    #[derive(Serialize)]
    struct Whole {
        zebra: Vec<Shape>,
        text: String,
        inner: BTreeMap<String, BTreeMap<u32, bool>>,
        tagged: Tagged,
        bytes: (u8, i8, u64),
        apple: Option<i32>,
    }

    fn whole() -> Whole {
        Whole {
            zebra: vec![
                Shape::Unit,
                Shape::Newtype(7),
                Shape::Tuple(-3, "q\"\\\n\u{1}é".to_owned()),
                Shape::Struct {
                    zeta: true,
                    alpha: vec![Shape::Struct {
                        zeta: false,
                        alpha: vec![Shape::Unit],
                    }],
                },
            ],
            text: "\t\u{8}\u{c}\r\u{1f} plain".to_owned(),
            inner: BTreeMap::from([
                ("b".to_owned(), BTreeMap::from([(10, true), (9, false)])),
                ("a".to_owned(), BTreeMap::new()),
            ]),
            tagged: Tagged::First {
                ty: "t".to_owned(),
                body: Box::new(Tagged::First {
                    ty: "u".to_owned(),
                    body: Box::new(Tagged::Leaf { value: 1 }),
                }),
            },
            bytes: (255, -128, 1 << 62),
            apple: Some(-1),
        }
    }

    #[test]
    fn the_direct_writer_gives_the_tree_paths_bytes() {
        let value = whole();
        assert_eq!(to_file_bytes(&value).expect("writes"), by_tree(&value));
        // Nothing to reorder: one key, and keys already in order.
        assert_eq!(
            to_file_bytes(&Shape::Unit).expect("writes"),
            by_tree(&Shape::Unit)
        );
        let ordered = BTreeMap::from([("a", vec![1, 2]), ("b", vec![])]);
        assert_eq!(to_file_bytes(&ordered).expect("writes"), by_tree(&ordered));
    }

    #[test]
    fn a_deep_value_is_reordered_without_nesting_the_pass() {
        // Each level's keys arrive out of order (`kind` after `body`), so
        // every level is a reordered object inside the one before.
        let mut value = Tagged::Leaf { value: 0 };
        for depth in 0..2_000 {
            value = Tagged::First {
                ty: depth.to_string(),
                body: Box::new(value),
            };
        }
        let direct = std::thread::Builder::new()
            .stack_size(256 << 20)
            .spawn(move || (to_file_bytes(&value).expect("writes"), by_tree(&value)))
            .expect("a thread")
            .join()
            .expect("joins");
        assert_eq!(direct.0, direct.1);
    }

    #[test]
    fn what_canonical_json_lacks_is_refused() {
        assert!(to_file_bytes(&None::<u8>).is_err());
        assert!(to_file_bytes(&()).is_err());
        assert!(to_file_bytes(&1.5_f64).is_err());
        assert!(to_file_bytes(&u64::MAX).is_err());
        assert!(to_file_bytes(&BTreeMap::from([((1, 2), 3)])).is_err());
    }

    /// Every compiler fixture's program and its canonical form: the direct
    /// writer's bytes are the tree path's.
    #[test]
    fn every_fixture_program_is_written_identically() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let mut checked = 0;
        for (name, fixture) in crate::calculus::fixtures(&dir).expect("fixtures") {
            assert_eq!(
                to_file_bytes(&fixture.program).expect("writes"),
                by_tree(&fixture.program),
                "{name}: the program's bytes differ"
            );
            if let Ok(canonical) = fixture.program.canonical() {
                assert_eq!(
                    to_file_bytes(&canonical).expect("writes"),
                    by_tree(&canonical),
                    "{name}: the canonical form's bytes differ"
                );
            }
            checked += 1;
        }
        assert!(checked > 100);
    }
}
