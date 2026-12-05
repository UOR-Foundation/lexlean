//! The `ts-std` rendering of a target program (slice; design note
//! `typescript-target-design.md`). Uncertified: no certificate relates the
//! module to the program, and `production build` refuses the target.
//!
//! The program is printed as one TypeScript module of the erasable subset
//! (type annotations and `type` aliases only), so the `.js` is the
//! type-erasure of the `.ts`. Natural and integer numbers are range-checked
//! `bigint`, fixed widths up to 32 bits are `number`, `u64`/`i64` are
//! `bigint`; a value outside its realization is the `OVERFLOW` symbol, which
//! every fallible call site tests and returns. Function values are
//! defunctionalized: one dispatcher per function type.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::imperative::{Arm, ArmShape, Atom, CoreProgram, Rhs, Stmt};
use super::{IntKind, OrderingValue, Prim, Program, Shape, Ty, Value};

/// The runtime every `ts-std` module carries, printed before the program.
pub const RUNTIME: &str = include_str!("ts_runtime.ts");

/// The target identifier of the production registry.
pub const TARGET: &str = "ts-std";

/// The schema of a `ts-std` package's `provenance.json`.
pub const PROVENANCE_SPEC: &str = "lexlean/ts-provenance/1";

/// What a `ts-std` package says of where it came from. The fields are in
/// key order, so the canonical writer copies nothing into place.
#[derive(serde::Serialize)]
struct Provenance<'a> {
    certified: bool,
    compiler_semantics: String,
    exports: [ProvenanceExport<'a>; 1],
    files: BTreeMap<&'a str, String>,
    name: &'a str,
    program: &'a str,
    renderer: String,
    runtime: String,
    spec: &'static str,
    target: &'static str,
    version: &'a str,
}

#[derive(serde::Serialize)]
struct ProvenanceExport<'a> {
    function: u64,
    name: &'a str,
}

/// The digest of the renderer's sources, as a target descriptor records it.
#[must_use]
pub fn renderer_digest() -> crate::artifact::content_id::Kappa {
    let mut hasher = crate::artifact::content_id::FramedHasher::new("lexlean-ts-renderer-v0");
    hasher.frame("ts.rs", include_bytes!("ts.rs"));
    hasher.frame("ts_runtime.ts", RUNTIME.as_bytes());
    hasher.finish()
}

/// The κ-label of the runtime text.
#[must_use]
pub fn runtime_kappa() -> crate::artifact::content_id::Kappa {
    crate::artifact::content_id::Kappa::of(RUNTIME.as_bytes())
}

fn fail<T>(reason: impl Into<String>) -> Result<T, String> {
    Err(reason.into())
}

fn kind_name(kind: IntKind) -> &'static str {
    match kind {
        IntKind::U8 => "K_U8",
        IntKind::U16 => "K_U16",
        IntKind::U32 => "K_U32",
        IntKind::U64 => "K_U64",
        IntKind::I8 => "K_I8",
        IntKind::I16 => "K_I16",
        IntKind::I32 => "K_I32",
        IntKind::I64 => "K_I64",
    }
}

fn is_big(kind: IntKind) -> bool {
    kind.bits() == 64
}

fn type_key(ty: &Ty) -> String {
    serde_json::to_string(ty).unwrap_or_default()
}

/// The TypeScript type of a calculus type.
fn ts_type(ty: &Ty) -> String {
    match ty {
        Ty::Unit => "undefined".to_owned(),
        Ty::Bool => "boolean".to_owned(),
        Ty::Nat | Ty::Int => "bigint".to_owned(),
        Ty::Fixed { width } => {
            if is_big(*width) {
                "bigint".to_owned()
            } else {
                "number".to_owned()
            }
        }
        Ty::String => "string".to_owned(),
        Ty::Bytes => "Uint8Array".to_owned(),
        Ty::Ordering => "Ord".to_owned(),
        Ty::Option { value } => format!("Opt<{}>", ts_type(value)),
        Ty::Result { ok, error } => format!("Res<{}, {}>", ts_type(ok), ts_type(error)),
        Ty::List { element } => format!("List<{}>", ts_type(element)),
        Ty::Pair { left, right } => format!("readonly [{}, {}]", ts_type(left), ts_type(right)),
        Ty::Adt { index } => format!("A{index}"),
        Ty::Fn { .. } => "Clo".to_owned(),
    }
}

/// A string literal by LexLean's own escaper: printable ASCII other than
/// `"` and `\` as itself, every other scalar as `\u{..}`.
fn string_literal(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            ' '..='~' => out.push(character),
            other => {
                let _ = write!(out, "\\u{{{:x}}}", u32::from(other));
            }
        }
    }
    out.push('"');
    out
}

fn number_literal(text: &str, big: bool) -> String {
    let core = if big {
        format!("{text}n")
    } else {
        text.to_owned()
    };
    if text.starts_with('-') {
        format!("({core})")
    } else {
        core
    }
}

/// A literal of `value` at `ty`.
fn literal(value: &Value, ty: &Ty) -> Result<String, String> {
    Ok(match (value, ty) {
        (Value::Unit, Ty::Unit) => "undefined".to_owned(),
        (Value::Bool { value }, Ty::Bool) => value.to_string(),
        (Value::Nat { value }, Ty::Nat) | (Value::Int { value }, Ty::Int) => {
            number_literal(value, true)
        }
        (
            Value::U8 { value }
            | Value::U16 { value }
            | Value::U32 { value }
            | Value::U64 { value }
            | Value::I8 { value }
            | Value::I16 { value }
            | Value::I32 { value }
            | Value::I64 { value },
            Ty::Fixed { width },
        ) => number_literal(value, is_big(*width)),
        (Value::String { value }, Ty::String) => string_literal(value),
        (Value::Bytes { hex }, Ty::Bytes) => format!("bytesOf({})", string_literal(hex)),
        (Value::Ordering { value }, Ty::Ordering) => match value {
            OrderingValue::Lt => "(-1)".to_owned(),
            OrderingValue::Eq => "0".to_owned(),
            OrderingValue::Gt => "1".to_owned(),
        },
        (Value::None, Ty::Option { .. }) => "NONE".to_owned(),
        (Value::Some { value }, Ty::Option { value: inner }) => {
            format!("some({})", literal(value, inner)?)
        }
        (Value::Ok { value }, Ty::Result { ok, .. }) => format!("ok({})", literal(value, ok)?),
        (Value::Error { value }, Ty::Result { error, .. }) => {
            format!("err({})", literal(value, error)?)
        }
        (Value::List { items }, Ty::List { element }) => {
            let mut out = "null".to_owned();
            for item in items.iter().rev() {
                out = format!("cons({}, {out})", literal(item, element)?);
            }
            out
        }
        (Value::Pair { left, right }, Ty::Pair { left: l, right: r }) => {
            format!("pair({}, {})", literal(left, l)?, literal(right, r)?)
        }
        (other, ty) => return fail(format!("ts-std: no literal of {other:?} at {ty:?}")),
    })
}

struct Printer<'a> {
    program: &'a CoreProgram,
    out: String,
    temp: u64,
}

fn atom(value: &Atom) -> Result<String, String> {
    match value {
        Atom::Var { name, .. } => Ok(format!("v{name}")),
        Atom::Lit { ty, value } => literal(value, ty),
    }
}

fn atoms(values: &[Atom]) -> Result<Vec<String>, String> {
    values.iter().map(atom).collect()
}

impl Printer<'_> {
    fn line(&mut self, indent: usize, text: &str) {
        for _ in 0..indent {
            self.out.push_str("  ");
        }
        self.out.push_str(text);
        self.out.push('\n');
    }

    fn rhs(&self, rhs: &Rhs) -> Result<String, String> {
        Ok(match rhs {
            Rhs::Atom { atom: a } => atom(a)?,
            Rhs::Prim {
                operation,
                types,
                operands,
            } => prim(operation, types, &atoms(operands)?)?,
            Rhs::Call { function, operands } => {
                format!("f{function}({})", atoms(operands)?.join(", "))
            }
            Rhs::Closure { function, captures } => {
                format!(
                    "Object.freeze({{ fn: {function}, k: Object.freeze([{}]) }})",
                    atoms(captures)?.join(", ")
                )
            }
            Rhs::First { value } => format!("{}[0]", atom(value)?),
            Rhs::Second { value } => format!("{}[1]", atom(value)?),
            Rhs::Field { value, index } => format!("{}.f{index}", atom(value)?),
            Rhs::Make {
                shape, operands, ..
            } => {
                let v = atoms(operands)?;
                match (shape, v.as_slice()) {
                    (Shape::None, []) => "NONE".to_owned(),
                    (Shape::Some, [a]) => format!("some({a})"),
                    (Shape::Ok, [a]) => format!("ok({a})"),
                    (Shape::Error, [a]) => format!("err({a})"),
                    (Shape::Nil, []) => "null".to_owned(),
                    (Shape::Cons, [h, t]) => format!("cons({h}, {t})"),
                    (Shape::Zero, []) => "0n".to_owned(),
                    (Shape::Succ, [a]) => format!("natAdd({a}, 1n)"),
                    (Shape::Pair, [a, b]) => format!("pair({a}, {b})"),
                    (Shape::True, []) => "true".to_owned(),
                    (Shape::False, []) => "false".to_owned(),
                    (Shape::Unit, []) => "undefined".to_owned(),
                    (Shape::Lt, []) => "(-1)".to_owned(),
                    (Shape::Eq, []) => "0".to_owned(),
                    (Shape::Gt, []) => "1".to_owned(),
                    (Shape::Adt { constructor }, fields) => {
                        let mut object = format!("Object.freeze({{ c: {constructor} as const");
                        for (at, field) in fields.iter().enumerate() {
                            let _ = write!(object, ", f{at}: {field}");
                        }
                        object.push_str(" })");
                        object
                    }
                    (shape, _) => {
                        return fail(format!("ts-std: build of {shape:?} with wrong arity"))
                    }
                }
            }
        })
    }

    fn block(&mut self, block: &[Stmt], indent: usize, parameters: &[u64]) -> Result<(), String> {
        for stmt in block {
            match stmt {
                Stmt::Let {
                    name,
                    ty,
                    rhs,
                    fallible,
                    ..
                } => {
                    let value = self.rhs(rhs)?;
                    self.line(
                        indent,
                        &format!(
                            "const v{name}: {} = {value};",
                            if *fallible {
                                format!("R<{}>", ts_type(ty))
                            } else {
                                ts_type(ty)
                            }
                        ),
                    );
                    if *fallible {
                        self.line(
                            indent,
                            &format!("if (v{name} === OVERFLOW) return OVERFLOW;"),
                        );
                    }
                }
                Stmt::Cond {
                    condition,
                    then_block,
                    else_block,
                    join,
                    ..
                } => {
                    if let Some((name, ty)) = join {
                        self.line(indent, &format!("let v{name}: {};", ts_type(ty)));
                    }
                    self.line(indent, &format!("if ({}) {{", atom(condition)?));
                    self.block(then_block, indent + 1, parameters)?;
                    self.line(indent, "} else {");
                    self.block(else_block, indent + 1, parameters)?;
                    self.line(indent, "}");
                }
                Stmt::Switch {
                    scrutinee,
                    ty,
                    arms,
                    join,
                } => {
                    if let Some((name, join_ty)) = join {
                        self.line(indent, &format!("let v{name}: {};", ts_type(join_ty)));
                    }
                    let m = atom(scrutinee)?;
                    let _ = ty;
                    for (position, arm) in arms.iter().enumerate() {
                        let shape = match arm.shape {
                            ArmShape::Value { shape } => shape,
                            ArmShape::Closure { function, captured } => {
                                let test = format!("{m}.fn === {function}");
                                let reads: Vec<String> = (0..captured)
                                    .map(|at| format!("({m}.k as any[])[{at}]"))
                                    .collect();
                                self.arm(
                                    indent,
                                    position,
                                    arms.len(),
                                    &test,
                                    &reads,
                                    arm,
                                    parameters,
                                )?;
                                continue;
                            }
                        };
                        let (test, reads): (String, Vec<String>) = match shape {
                            Shape::None => (format!("{m}.c === 0"), vec![]),
                            Shape::Some | Shape::Error => {
                                (format!("{m}.c === 1"), vec![format!("{m}.f0")])
                            }
                            Shape::Ok => (format!("{m}.c === 0"), vec![format!("{m}.f0")]),
                            Shape::Nil => (format!("{m} === null"), vec![]),
                            Shape::Cons => (
                                format!("{m} !== null"),
                                vec![format!("{m}.h"), format!("{m}.t")],
                            ),
                            Shape::Zero => (format!("{m} === 0n"), vec![]),
                            Shape::Succ => (format!("{m} !== 0n"), vec![format!("({m} - 1n)")]),
                            Shape::Pair => (
                                "true".to_owned(),
                                vec![format!("{m}[0]"), format!("{m}[1]")],
                            ),
                            Shape::True => (format!("{m} === true"), vec![]),
                            Shape::False => (format!("{m} === false"), vec![]),
                            Shape::Unit => ("true".to_owned(), vec![]),
                            Shape::Lt => (format!("{m} === -1"), vec![]),
                            Shape::Eq => (format!("{m} === 0"), vec![]),
                            Shape::Gt => (format!("{m} === 1"), vec![]),
                            Shape::Adt { constructor } => (
                                format!("{m}.c === {constructor}"),
                                (0..arm.binders.len())
                                    .map(|at| format!("{m}.f{at}"))
                                    .collect(),
                            ),
                        };
                        self.arm(indent, position, arms.len(), &test, &reads, arm, parameters)?;
                    }
                    self.line(indent, "}");
                }
                Stmt::Unreachable => self.line(indent, "return unreachable();"),
                Stmt::Next { operands } => {
                    let values = atoms(operands)?;
                    let mut next = Vec::new();
                    for value in values {
                        self.temp += 1;
                        let name = format!("n{}", self.temp);
                        self.line(indent, &format!("const {name} = {value};"));
                        next.push(name);
                    }
                    for (parameter, value) in parameters.iter().zip(&next) {
                        self.line(indent, &format!("v{parameter} = {value};"));
                    }
                    self.line(indent, "continue;");
                }
                Stmt::Ret { atom: a } => {
                    let value = atom(a)?;
                    self.line(indent, &format!("return {value};"));
                }
                Stmt::Give { name, atom: a } => {
                    let value = atom(a)?;
                    self.line(indent, &format!("v{name} = {value};"));
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn arm(
        &mut self,
        indent: usize,
        position: usize,
        count: usize,
        test: &str,
        reads: &[String],
        arm: &Arm,
        parameters: &[u64],
    ) -> Result<(), String> {
        let last = position + 1 == count;
        if position == 0 && last {
            self.line(indent, "{");
        } else if position == 0 {
            self.line(indent, &format!("if ({test}) {{"));
        } else if last {
            self.line(indent, "} else {");
        } else {
            self.line(indent, &format!("}} else if ({test}) {{"));
        }
        for ((binder, field_ty), read) in arm.binders.iter().zip(reads) {
            self.line(
                indent + 1,
                &format!("const v{binder}: {} = {read};", ts_type(field_ty)),
            );
        }
        self.block(&arm.body, indent + 1, parameters)
    }

    fn function(&mut self, index: usize) -> Result<(), String> {
        let function = &self.program.functions[index];
        self.temp = 0;
        let result = if function.fallible {
            format!("R<{}>", ts_type(&function.result))
        } else {
            ts_type(&function.result)
        };
        let parameters: Vec<String> = function
            .parameters
            .iter()
            .enumerate()
            .map(|(at, (name, ty))| {
                if function.looped {
                    format!("p{at}: {}", ts_type(ty))
                } else {
                    format!("v{name}: {}", ts_type(ty))
                }
            })
            .collect();
        let names: Vec<u64> = function.parameters.iter().map(|(name, _)| *name).collect();
        let body = function.body.clone();
        let looped = function.looped;
        let typed: Vec<(u64, Ty)> = function.parameters.clone();
        self.line(
            0,
            &format!("function f{index}({}): {result} {{", parameters.join(", ")),
        );
        if looped {
            for (at, (name, ty)) in typed.iter().enumerate() {
                self.line(1, &format!("let v{name}: {} = p{at};", ts_type(ty)));
            }
            self.line(1, "for (;;) {");
            self.block(&body, 2, &names)?;
            self.line(1, "}");
        } else {
            self.block(&body, 1, &names)?;
        }
        self.line(0, "}");
        Ok(())
    }
}

fn prim(operation: &Prim, types: &[Ty], values: &[String]) -> Result<String, String> {
    let v = |at: usize| values.get(at).cloned().unwrap_or_default();
    let width = |at: usize| match types.get(at) {
        Some(Ty::Fixed { width }) => Some(*width),
        _ => None,
    };
    let k = |at: usize| width(at).map(kind_name).unwrap_or("K_I64");
    Ok(match operation {
        Prim::NatAdd => format!("natAdd({}, {})", v(0), v(1)),
        Prim::NatSub => format!("natSub({}, {})", v(0), v(1)),
        Prim::NatMul => format!("natMul({}, {})", v(0), v(1)),
        Prim::NatQuot => format!("natQuot({}, {}, {})", v(0), v(1), v(2)),
        Prim::NatRem => format!("natRem({}, {}, {})", v(0), v(1), v(2)),
        Prim::NatEq => format!("({} === {})", v(0), v(1)),
        Prim::NatLe => format!("({} <= {})", v(0), v(1)),
        Prim::NatLt => format!("({} < {})", v(0), v(1)),
        Prim::IntAdd => format!("intAdd({}, {})", v(0), v(1)),
        Prim::IntSub => format!("intSub({}, {})", v(0), v(1)),
        Prim::IntMul => format!("intMul({}, {})", v(0), v(1)),
        Prim::IntNeg => format!("intNeg({})", v(0)),
        Prim::IntQuot => format!("intQuot({}, {}, {})", v(0), v(1), v(2)),
        Prim::IntRem => format!("intRem({}, {}, {})", v(0), v(1), v(2)),
        Prim::CheckedAdd => format!("fxAdd({}, {}, {})", k(0), v(0), v(1)),
        Prim::CheckedSub => format!("fxSub({}, {}, {})", k(0), v(0), v(1)),
        Prim::CheckedMul => format!("fxMul({}, {}, {})", k(0), v(0), v(1)),
        Prim::CheckedNeg => format!("fxNeg({}, {})", k(0), v(0)),
        Prim::CheckedQuot => format!("fxQuot({}, {}, {})", k(0), v(0), v(1)),
        Prim::BitAnd => format!("fxAnd({}, {}, {})", k(0), v(0), v(1)),
        Prim::BitOr => format!("fxOr({}, {}, {})", k(0), v(0), v(1)),
        Prim::BitXor => format!("fxXor({}, {}, {})", k(0), v(0), v(1)),
        Prim::BitNot => format!("fxNot({}, {})", k(0), v(0)),
        Prim::ShiftLeft => format!("fxShl({}, {}, {})", k(0), v(0), v(1)),
        Prim::ShiftRight => format!("fxShr({}, {}, {})", k(0), v(0), v(1)),
        Prim::Equal => format!("eq({}, {})", v(0), v(1)),
        Prim::BoolNot => format!("(!{})", v(0)),
        Prim::BoolAnd => format!("({} && {})", v(0), v(1)),
        Prim::BoolOr => format!("({} || {})", v(0), v(1)),
        Prim::Append => match types.first() {
            Some(Ty::Bytes) => format!("bytesAppend({}, {})", v(0), v(1)),
            _ => format!("listAppend({}, {})", v(0), v(1)),
        },
        Prim::Length => match types.first() {
            Some(Ty::Bytes) => format!("BigInt({}.length)", v(0)),
            Some(Ty::String) => format!("strLen({})", v(0)),
            _ => format!("listLen({})", v(0)),
        },
        Prim::Index => match types.first() {
            Some(Ty::Bytes) => format!("bytesIndex({}, {})", v(0), v(1)),
            _ => format!("listIndex({}, {})", v(0), v(1)),
        },
        Prim::Slice => match types.first() {
            Some(Ty::Bytes) => format!("bytesSlice({}, {}, {})", v(0), v(1), v(2)),
            _ => format!("listSlice({}, {}, {})", v(0), v(1), v(2)),
        },
        Prim::Utf8Encode => format!("utf8Encode({})", v(0)),
        Prim::Utf8Decode => format!("utf8Decode({})", v(0)),
        Prim::CompareBytes => format!("compareBytes({}, {})", v(0), v(1)),
        Prim::SplitExact => format!("splitExact({}, {}, {})", v(0), v(1), v(2)),
        Prim::Join => format!("join({}, {})", v(0), v(1)),
        Prim::FormatDecimal => format!("formatDecimal({})", v(0)),
        Prim::Compare => format!("compare({}, {})", v(0), v(1)),
        Prim::Convert { target } => format!("convert({}, {})", kind_name(*target), v(0)),
        Prim::ParseDecimal { target: Ty::Int } => format!("parseInt64({})", v(0)),
        Prim::ParseDecimal {
            target: Ty::Fixed { width },
        } => format!("parseFixed({}, {})", kind_name(*width), v(0)),
        Prim::ParseDecimal { target } => {
            return fail(format!("ts-std: parse_decimal at {target:?}"))
        }
        Prim::Update => format!("update({}, {}, {})", v(0), v(1), v(2)),
    })
}

/// The boundary check of a value of `ty`: a function `ck<n>` per type.
struct Checks {
    names: BTreeMap<String, usize>,
    bodies: Vec<String>,
}

impl Checks {
    fn of(&mut self, ty: &Ty, program: &Program) -> Result<String, String> {
        let key = type_key(ty);
        if let Some(index) = self.names.get(&key) {
            return Ok(format!("ck{index}"));
        }
        let index = self.bodies.len();
        self.names.insert(key, index);
        self.bodies.push(String::new());
        let body = match ty {
            Ty::Unit => "x === undefined".to_owned(),
            Ty::Bool => "typeof x === \"boolean\"".to_owned(),
            Ty::Nat => "isNat(x)".to_owned(),
            Ty::Int => "isInt(x)".to_owned(),
            Ty::Fixed { width } => format!("isFixed({}, x)", kind_name(*width)),
            Ty::String => "isText(x)".to_owned(),
            Ty::Bytes => "x instanceof Uint8Array".to_owned(),
            Ty::Ordering => "x === -1 || x === 0 || x === 1".to_owned(),
            Ty::Option { value } => {
                let inner = self.of(value, program)?;
                format!("isTag(x, 0, 0) || (isTag(x, 1, 1) && {inner}(x.f0))")
            }
            Ty::Result { ok, error } => {
                let o = self.of(ok, program)?;
                let e = self.of(error, program)?;
                format!("(isTag(x, 0, 1) && {o}(x.f0)) || (isTag(x, 1, 1) && {e}(x.f0))")
            }
            Ty::List { element } => {
                let inner = self.of(element, program)?;
                format!(
                    "(() => {{ for (let y = x; y !== null; y = y.t) {{ if (typeof y !== \"object\" || Object.keys(y).length !== 2 || !(\"h\" in y) || !(\"t\" in y) || !{inner}(y.h)) return false; }} return true; }})()"
                )
            }
            Ty::Pair { left, right } => {
                let l = self.of(left, program)?;
                let r = self.of(right, program)?;
                format!("Array.isArray(x) && x.length === 2 && {l}(x[0]) && {r}(x[1])")
            }
            Ty::Adt { index: adt } => {
                let constructors = program
                    .adts
                    .get(*adt as usize)
                    .ok_or_else(|| format!("ts-std: no ADT {adt}"))?
                    .constructors
                    .clone();
                let mut cases = Vec::new();
                for (constructor, fields) in constructors.iter().enumerate() {
                    let mut case = format!("(isTag(x, {constructor}, {})", fields.len());
                    for (at, field) in fields.iter().enumerate() {
                        let check = self.of(field, program)?;
                        let _ = write!(case, " && {check}(x.f{at})");
                    }
                    case.push(')');
                    cases.push(case);
                }
                cases.join(" || ")
            }
            Ty::Fn { .. } => return fail("ts-std: a function value at a root boundary"),
        };
        self.bodies[index] = format!("const ck{index} = (x: any): boolean => {body};");
        Ok(format!("ck{index}"))
    }
}

/// The `ts-std` module of `program`, exporting `entry` as `name`: the
/// program is lowered to the imperative core, then printed.
///
/// # Errors
///
/// A reason when the program cannot be rendered faithfully.
pub fn render(
    program: &Program,
    entry: u64,
    name: &str,
    program_kappa: &str,
) -> Result<String, String> {
    // No whole-module memo: a key built from a caller's label can serve
    // another program's text (found by the Python session), and a key built
    // from the program itself costs a serialization as large as printing.
    // The per-function print cache, keyed by what each function is, keeps an
    // unchanged program's printing to lookups. `program_kappa` only labels
    // the module's header.
    let language = super::language::Language::embedded_ts()?;
    let timing = std::env::var_os("LEXLEAN_PROJECTION_TIMING").is_some();
    let started = std::time::Instant::now();
    let core = super::imperative::lower(program)?;
    let lowered = started.elapsed().as_micros();
    let text = super::language::Printer::new(language, &core).module(
        program,
        entry,
        name,
        program_kappa,
    )?;
    if timing {
        eprintln!(
            "timing ts module core_lower_us={lowered} print_us={}",
            started.elapsed().as_micros() - lowered
        );
    }
    Ok(text)
}

/// The `ts-std` module of a program already lowered to the core: the text
/// [`render`] gives, without lowering again.
///
/// # Errors
///
/// A reason when the program cannot be rendered faithfully.
pub fn render_lowered(
    lowered: &super::language::Lowered,
    program: &Program,
    entry: u64,
    name: &str,
    program_kappa: &str,
) -> Result<String, String> {
    let language = super::language::Language::embedded_ts()?;
    super::language::Printer::of(language, lowered).module(program, entry, name, program_kappa)
}

/// The runtime's and the renderer's κ-labels, as the `ts-std` descriptor
/// records them.
///
/// # Errors
///
/// None today; the signature is the language-target table's.
pub fn descriptor_kappas() -> Result<
    (
        crate::artifact::content_id::Kappa,
        crate::artifact::content_id::Kappa,
    ),
    String,
> {
    Ok((runtime_kappa(), renderer_digest()))
}

/// A `ts-std` package's files, in path order: npm's manifest (`package.json`,
/// an ES module with no dependencies, private), `provenance.json` and
/// `src/index.ts`.
///
/// Nothing here is computed twice for a root or a process: the module is
/// printed from the root's one shared lowering, the runtime's and renderer's
/// κ-labels are the pair the language-target table keeps, and the provenance
/// goes straight to canonical bytes.
///
/// # Errors
///
/// As [`render`].
pub fn package(
    request: &super::language::PackageRequest<'_>,
) -> Result<Vec<(String, Vec<u8>)>, String> {
    let text = render_lowered(
        request.lowered,
        request.program,
        request.entry,
        request.export,
        request.program_kappa,
    )?;
    let npm = format!(
        "{{\"exports\":\"./src/index.ts\",\"name\":\"{}\",\"private\":true,\"type\":\"module\",\"version\":\"{}\"}}\n",
        request.name, request.version
    );
    let (runtime, renderer) = super::language::language_target(TARGET)
        .ok_or_else(|| format!("`{TARGET}` is not a language target"))?
        .kappas()?;
    let (npm, text) = (npm.into_bytes(), text.into_bytes());
    let label = |bytes: &[u8]| crate::artifact::content_id::Kappa::of(bytes).label();
    let provenance = crate::artifact::canonical_ser::to_file_bytes(&Provenance {
        certified: false,
        compiler_semantics: crate::compiler_semantics_id_for(crate::LANGUAGE_1_2).label(),
        exports: [ProvenanceExport {
            function: request.entry,
            name: request.export,
        }],
        files: BTreeMap::from([
            ("package.json", label(&npm)),
            ("src/index.ts", label(&text)),
        ]),
        name: request.name,
        program: request.program_kappa,
        renderer: renderer.label(),
        runtime: runtime.label(),
        spec: PROVENANCE_SPEC,
        target: TARGET,
        version: request.version,
    })
    .map_err(|error| format!("provenance is not canonical JSON: {error}"))?;
    Ok(vec![
        ("package.json".to_owned(), npm),
        ("provenance.json".to_owned(), provenance),
        ("src/index.ts".to_owned(), text),
    ])
}

/// The hand-written printer the language module replaced, kept as the
/// oracle of the generic printer's byte-identity test.
///
/// # Errors
///
/// A reason when the program cannot be rendered faithfully.
pub fn render_reference(
    program: &Program,
    entry: u64,
    name: &str,
    program_kappa: &str,
) -> Result<String, String> {
    let core = super::imperative::lower(program)?;
    let mut printer = Printer {
        program: &core,
        out: String::new(),
        temp: 0,
    };
    let mut text = String::new();
    let _ = writeln!(
        text,
        "// LexLean ts-std rendering (uncertified) of the program {program_kappa}."
    );
    text.push_str(RUNTIME);
    text.push('\n');
    for (index, adt) in program.adts.iter().enumerate() {
        let mut cases = Vec::new();
        for (constructor, fields) in adt.constructors.iter().enumerate() {
            let mut case = format!("{{ readonly c: {constructor}");
            for (at, field) in fields.iter().enumerate() {
                let _ = write!(case, "; readonly f{at}: {}", ts_type(field));
            }
            case.push_str(" }");
            cases.push(case);
        }
        let _ = writeln!(text, "export type A{index} = {};", cases.join(" | "));
    }
    for index in 0..core.functions.len() {
        printer.function(index)?;
    }
    text.push_str(&printer.out);
    let function = program
        .functions
        .get(entry as usize)
        .ok_or_else(|| format!("ts-std: no function {entry}"))?;
    let mut checks = Checks {
        names: BTreeMap::new(),
        bodies: Vec::new(),
    };
    let mut guards = Vec::new();
    for (at, ty) in function.types.iter().enumerate() {
        let check = checks.of(ty, program)?;
        guards.push(format!(
            "  if (!{check}(a{at})) refuse(\"{name}: argument {at} is not a value of its type\");"
        ));
    }
    for body in &checks.bodies {
        text.push_str(body);
        text.push('\n');
    }
    let result = if core.functions[entry as usize].fallible {
        format!("R<{}>", ts_type(&function.result))
    } else {
        ts_type(&function.result)
    };
    let parameters: Vec<String> = function
        .types
        .iter()
        .enumerate()
        .map(|(at, ty)| format!("a{at}: {}", ts_type(ty)))
        .collect();
    let arguments: Vec<String> = (0..function.types.len())
        .map(|at| format!("a{at}"))
        .collect();
    let _ = writeln!(
        text,
        "export function {name}({}): {result} {{",
        parameters.join(", ")
    );
    for guard in guards {
        text.push_str(&guard);
        text.push('\n');
    }
    let _ = writeln!(text, "  return f{entry}({});", arguments.join(", "));
    text.push_str("}\n");
    Ok(text)
}
