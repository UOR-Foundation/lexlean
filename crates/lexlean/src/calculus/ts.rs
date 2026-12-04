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

use super::check::Checker;
use super::{Expr, IntKind, OrderingValue, Prim, Program, Shape, Ty, Value};

/// The runtime every `ts-std` module carries, printed before the program.
pub const RUNTIME: &str = include_str!("ts_runtime.ts");

/// The target identifier of the production registry.
pub const TARGET: &str = "ts-std";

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
    let core = if big { format!("{text}n") } else { text.to_owned() };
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

/// Whether a primitive can return `OVERFLOW`.
fn prim_fallible(operation: &Prim) -> bool {
    matches!(
        operation,
        Prim::NatAdd
            | Prim::NatMul
            | Prim::IntAdd
            | Prim::IntSub
            | Prim::IntMul
            | Prim::IntNeg
            | Prim::IntQuot
            | Prim::IntRem
            | Prim::ParseDecimal { target: Ty::Int }
    )
}

struct Dispatcher {
    index: usize,
    parameters: Vec<Ty>,
    result: Ty,
    members: Vec<(u64, usize)>,
}

enum Dest {
    Return,
    Assign(String),
}

struct Renderer<'a> {
    program: &'a Program,
    fallible: Vec<bool>,
    dispatchers: BTreeMap<String, Dispatcher>,
    dispatcher_fallible: Vec<bool>,
    out: String,
    temp: u64,
    me: u64,
    looping: Option<Vec<u64>>,
}

fn walk(expr: &Expr, visit: &mut dyn FnMut(&Expr)) {
    visit(expr);
    match expr {
        Expr::Value { .. } | Expr::Var { .. } => {}
        Expr::Let { bound, body, .. } => {
            walk(bound, visit);
            walk(body, visit);
        }
        Expr::Cond {
            condition,
            then_branch,
            else_branch,
        } => {
            walk(condition, visit);
            walk(then_branch, visit);
            walk(else_branch, visit);
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            walk(scrutinee, visit);
            for arm in arms {
                walk(&arm.body, visit);
            }
        }
        Expr::Build { operands, .. }
        | Expr::Call { operands, .. }
        | Expr::Prim { operands, .. } => {
            for operand in operands {
                walk(operand, visit);
            }
        }
        Expr::Closure { captures, .. } => {
            for capture in captures {
                walk(capture, visit);
            }
        }
        Expr::Apply { target, operands } => {
            walk(target, visit);
            for operand in operands {
                walk(operand, visit);
            }
        }
        Expr::First { value } | Expr::Second { value } | Expr::Field { value, .. } => {
            walk(value, visit);
        }
    }
}

impl<'a> Renderer<'a> {
    fn new(program: &'a Program) -> Result<Self, String> {
        let mut dispatchers: BTreeMap<String, Dispatcher> = BTreeMap::new();
        for function in &program.functions {
            let mut found = Vec::new();
            walk(&function.body, &mut |expr| {
                if let Expr::Closure { function, captures } = expr {
                    found.push((*function, captures.len()));
                }
            });
            for (target, captured) in found {
                let callee = usize::try_from(target)
                    .ok()
                    .and_then(|at| program.functions.get(at))
                    .ok_or_else(|| format!("ts-std: closure of missing function {target}"))?;
                let parameters = callee.types[captured..].to_vec();
                let key = type_key(&Ty::Fn {
                    parameters: parameters.clone(),
                    result: Box::new(callee.result.clone()),
                });
                let next = dispatchers.len();
                let entry = dispatchers.entry(key).or_insert_with(|| Dispatcher {
                    index: next,
                    parameters,
                    result: callee.result.clone(),
                    members: Vec::new(),
                });
                if !entry.members.contains(&(target, captured)) {
                    entry.members.push((target, captured));
                }
            }
        }
        for dispatcher in dispatchers.values_mut() {
            dispatcher.members.sort_unstable();
        }
        let mut renderer = Self {
            program,
            fallible: vec![false; program.functions.len()],
            dispatcher_fallible: vec![false; dispatchers.len()],
            dispatchers,
            out: String::new(),
            temp: 0,
            me: 0,
            looping: None,
        };
        renderer.failure_typing()?;
        Ok(renderer)
    }

    /// The least fixed point of "can return `OVERFLOW`" over calls and
    /// applications (§17.16 *Failure typing*, decided here independently).
    fn failure_typing(&mut self) -> Result<(), String> {
        loop {
            let mut changed = false;
            for (index, function) in self.program.functions.iter().enumerate() {
                if self.fallible[index] {
                    continue;
                }
                let mut scope: Vec<(u64, Ty)> = function
                    .parameters
                    .iter()
                    .copied()
                    .zip(function.types.iter().cloned())
                    .collect();
                if self.may_fail(&function.body, &mut scope)? {
                    self.fallible[index] = true;
                    changed = true;
                }
            }
            for dispatcher in self.dispatchers.values() {
                let fails = dispatcher
                    .members
                    .iter()
                    .any(|(member, _)| self.fallible[*member as usize]);
                if fails && !self.dispatcher_fallible[dispatcher.index] {
                    self.dispatcher_fallible[dispatcher.index] = true;
                    changed = true;
                }
            }
            if !changed {
                return Ok(());
            }
        }
    }

    fn type_of(&self, expr: &Expr, scope: &mut Vec<(u64, Ty)>) -> Result<Ty, String> {
        Checker {
            program: self.program,
        }
        .expr(expr, scope)
    }

    fn may_fail(&self, expr: &Expr, scope: &mut Vec<(u64, Ty)>) -> Result<bool, String> {
        // Sites are found by a walk; an application needs its target's type,
        // which the walk below computes with a scope it maintains itself.
        Ok(match expr {
            Expr::Value { .. } | Expr::Var { .. } => false,
            Expr::Let {
                name,
                ty,
                bound,
                body,
            } => {
                if self.may_fail(bound, scope)? {
                    return Ok(true);
                }
                scope.push((*name, ty.clone()));
                let result = self.may_fail(body, scope);
                scope.pop();
                result?
            }
            Expr::Cond {
                condition,
                then_branch,
                else_branch,
            } => {
                self.may_fail(condition, scope)?
                    || self.may_fail(then_branch, scope)?
                    || self.may_fail(else_branch, scope)?
            }
            Expr::Match {
                scrutinee, arms, ..
            } => {
                if self.may_fail(scrutinee, scope)? {
                    return Ok(true);
                }
                let scrutinee_ty = self.type_of(scrutinee, scope)?;
                for arm in arms {
                    let fields = self.shape_fields(arm.shape, &scrutinee_ty)?;
                    let depth = scope.len();
                    scope.extend(arm.binders.iter().copied().zip(fields));
                    let fails = self.may_fail(&arm.body, scope);
                    scope.truncate(depth);
                    if fails? {
                        return Ok(true);
                    }
                }
                false
            }
            Expr::Build {
                shape, operands, ..
            } => {
                *shape == Shape::Succ || self.any_fail(operands, scope)?
            }
            Expr::Call { function, operands } => {
                self.fallible[*function as usize] || self.any_fail(operands, scope)?
            }
            Expr::Closure { captures, .. } => self.any_fail(captures, scope)?,
            Expr::Apply { target, operands } => {
                let ty = self.type_of(target, scope)?;
                self.dispatcher_of(&ty)
                    .is_some_and(|index| self.dispatcher_fallible[index])
                    || self.may_fail(target, scope)?
                    || self.any_fail(operands, scope)?
            }
            Expr::Prim {
                operation,
                operands,
            } => prim_fallible(operation) || self.any_fail(operands, scope)?,
            Expr::First { value } | Expr::Second { value } | Expr::Field { value, .. } => {
                self.may_fail(value, scope)?
            }
        })
    }

    fn any_fail(&self, exprs: &[Expr], scope: &mut Vec<(u64, Ty)>) -> Result<bool, String> {
        for expr in exprs {
            if self.may_fail(expr, scope)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn dispatcher_of(&self, ty: &Ty) -> Option<usize> {
        self.dispatchers.get(&type_key(ty)).map(|d| d.index)
    }

    fn shape_fields(&self, shape: Shape, ty: &Ty) -> Result<Vec<Ty>, String> {
        Ok(match (shape, ty) {
            (Shape::Some, Ty::Option { value }) => vec![*value.clone()],
            (Shape::Ok, Ty::Result { ok, .. }) => vec![*ok.clone()],
            (Shape::Error, Ty::Result { error, .. }) => vec![*error.clone()],
            (Shape::Cons, Ty::List { element }) => vec![*element.clone(), ty.clone()],
            (Shape::Succ, Ty::Nat) => vec![Ty::Nat],
            (Shape::Pair, Ty::Pair { left, right }) => vec![*left.clone(), *right.clone()],
            (Shape::Adt { constructor }, Ty::Adt { index }) => self
                .program
                .adts
                .get(*index as usize)
                .and_then(|adt| adt.constructors.get(constructor as usize))
                .cloned()
                .ok_or_else(|| format!("ts-std: no constructor {constructor} of ADT {index}"))?,
            _ => Vec::new(),
        })
    }

    fn fresh(&mut self) -> String {
        self.temp += 1;
        format!("t{}", self.temp)
    }

    fn line(&mut self, indent: usize, text: &str) {
        for _ in 0..indent {
            self.out.push_str("  ");
        }
        self.out.push_str(text);
        self.out.push('\n');
    }

    /// Binds `value` to a fresh constant, returning `OVERFLOW` from the
    /// function when `fallible` and the value is `OVERFLOW`.
    fn bind(&mut self, indent: usize, value: &str, fallible: bool) -> String {
        let name = self.fresh();
        self.line(indent, &format!("const {name} = {value};"));
        if fallible {
            self.line(indent, &format!("if ({name} === OVERFLOW) return OVERFLOW;"));
        }
        name
    }

    fn operands(
        &mut self,
        exprs: &[Expr],
        scope: &mut Vec<(u64, Ty)>,
        indent: usize,
    ) -> Result<Vec<String>, String> {
        exprs
            .iter()
            .map(|expr| self.expr(expr, scope, indent))
            .collect()
    }

    /// Emits the statements computing `expr` and returns an atom naming its
    /// value.
    fn expr(&mut self, expr: &Expr, scope: &mut Vec<(u64, Ty)>, indent: usize) -> Result<String, String> {
        match expr {
            Expr::Value { ty, value } => literal(value, ty),
            Expr::Var { name } => Ok(format!("v{name}")),
            Expr::Let { .. } | Expr::Cond { .. } | Expr::Match { .. } => {
                let ty = self.type_of(expr, scope)?;
                let name = self.fresh();
                self.line(indent, &format!("let {name}: {};", ts_type(&ty)));
                self.stmt(expr, scope, indent, &Dest::Assign(name.clone()))?;
                Ok(name)
            }
            Expr::Build {
                shape,
                ty,
                operands,
            } => {
                let values = self.operands(operands, scope, indent)?;
                let built = match (shape, values.as_slice()) {
                    (Shape::None, []) => "NONE".to_owned(),
                    (Shape::Some, [v]) => format!("some({v})"),
                    (Shape::Ok, [v]) => format!("ok({v})"),
                    (Shape::Error, [v]) => format!("err({v})"),
                    (Shape::Nil, []) => "null".to_owned(),
                    (Shape::Cons, [h, t]) => format!("cons({h}, {t})"),
                    (Shape::Zero, []) => "0n".to_owned(),
                    (Shape::Succ, [v]) => return Ok(self.bind(indent, &format!("natAdd({v}, 1n)"), true)),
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
                        let _ = ty;
                        object
                    }
                    (shape, _) => return fail(format!("ts-std: build of {shape:?} with wrong arity")),
                };
                Ok(self.bind(indent, &built, false))
            }
            Expr::Call { function, operands } => {
                let values = self.operands(operands, scope, indent)?;
                let call = format!("f{function}({})", values.join(", "));
                Ok(self.bind(indent, &call, self.fallible[*function as usize]))
            }
            Expr::Closure { function, captures } => {
                let values = self.operands(captures, scope, indent)?;
                let closure = format!("Object.freeze({{ fn: {function}, k: Object.freeze([{}]) }})", values.join(", "));
                Ok(self.bind(indent, &closure, false))
            }
            Expr::Apply { target, operands } => {
                let ty = self.type_of(target, scope)?;
                let index = self
                    .dispatcher_of(&ty)
                    .ok_or_else(|| "ts-std: an application of a function type no closure inhabits".to_owned())?;
                let closure = self.expr(target, scope, indent)?;
                let mut values = vec![closure];
                values.extend(self.operands(operands, scope, indent)?);
                let call = format!("ap{index}({})", values.join(", "));
                Ok(self.bind(indent, &call, self.dispatcher_fallible[index]))
            }
            Expr::Prim {
                operation,
                operands,
            } => {
                let types = operands
                    .iter()
                    .map(|operand| self.type_of(operand, scope))
                    .collect::<Result<Vec<_>, _>>()?;
                let values = self.operands(operands, scope, indent)?;
                let text = prim(operation, &types, &values)?;
                Ok(self.bind(indent, &text, prim_fallible(operation)))
            }
            Expr::First { value } => {
                let v = self.expr(value, scope, indent)?;
                Ok(self.bind(indent, &format!("{v}[0]"), false))
            }
            Expr::Second { value } => {
                let v = self.expr(value, scope, indent)?;
                Ok(self.bind(indent, &format!("{v}[1]"), false))
            }
            Expr::Field { value, index } => {
                let v = self.expr(value, scope, indent)?;
                Ok(self.bind(indent, &format!("{v}.f{index}"), false))
            }
        }
    }

    fn finish(&mut self, indent: usize, dest: &Dest, value: &str) {
        match dest {
            Dest::Return => self.line(indent, &format!("return {value};")),
            Dest::Assign(name) => self.line(indent, &format!("{name} = {value};")),
        }
    }

    /// Emits `expr` as statements that end by delivering its value to `dest`.
    fn stmt(
        &mut self,
        expr: &Expr,
        scope: &mut Vec<(u64, Ty)>,
        indent: usize,
        dest: &Dest,
    ) -> Result<(), String> {
        match expr {
            Expr::Let {
                name,
                ty,
                bound,
                body,
            } => {
                let value = self.expr(bound, scope, indent)?;
                self.line(indent, &format!("const v{name}: {} = {value};", ts_type(ty)));
                scope.push((*name, ty.clone()));
                let result = self.stmt(body, scope, indent, dest);
                scope.pop();
                result
            }
            Expr::Cond {
                condition,
                then_branch,
                else_branch,
            } => {
                let flag = self.expr(condition, scope, indent)?;
                self.line(indent, &format!("if ({flag}) {{"));
                self.stmt(then_branch, scope, indent + 1, dest)?;
                self.line(indent, "} else {");
                self.stmt(else_branch, scope, indent + 1, dest)?;
                self.line(indent, "}");
                Ok(())
            }
            Expr::Match {
                scrutinee, arms, ..
            } => {
                let scrutinee_ty = self.type_of(scrutinee, scope)?;
                let m = self.expr(scrutinee, scope, indent)?;
                for (position, arm) in arms.iter().enumerate() {
                    let (test, reads): (String, Vec<String>) = match arm.shape {
                        Shape::None => (format!("{m}.c === 0"), vec![]),
                        Shape::Some => (format!("{m}.c === 1"), vec![format!("{m}.f0")]),
                        Shape::Ok => (format!("{m}.c === 0"), vec![format!("{m}.f0")]),
                        Shape::Error => (format!("{m}.c === 1"), vec![format!("{m}.f0")]),
                        Shape::Nil => (format!("{m} === null"), vec![]),
                        Shape::Cons => (format!("{m} !== null"), vec![format!("{m}.h"), format!("{m}.t")]),
                        Shape::Zero => (format!("{m} === 0n"), vec![]),
                        Shape::Succ => (format!("{m} !== 0n"), vec![format!("({m} - 1n)")]),
                        Shape::Pair => ("true".to_owned(), vec![format!("{m}[0]"), format!("{m}[1]")]),
                        Shape::True => (format!("{m} === true"), vec![]),
                        Shape::False => (format!("{m} === false"), vec![]),
                        Shape::Unit => ("true".to_owned(), vec![]),
                        Shape::Lt => (format!("{m} === -1"), vec![]),
                        Shape::Eq => (format!("{m} === 0"), vec![]),
                        Shape::Gt => (format!("{m} === 1"), vec![]),
                        Shape::Adt { constructor } => {
                            let arity = self.shape_fields(arm.shape, &scrutinee_ty)?.len();
                            (
                                format!("{m}.c === {constructor}"),
                                (0..arity).map(|at| format!("{m}.f{at}")).collect(),
                            )
                        }
                    };
                    let last = position + 1 == arms.len();
                    if position == 0 && last {
                        self.line(indent, "{");
                    } else if position == 0 {
                        self.line(indent, &format!("if ({test}) {{"));
                    } else if last {
                        self.line(indent, "} else {");
                    } else {
                        self.line(indent, &format!("}} else if ({test}) {{"));
                    }
                    let fields = self.shape_fields(arm.shape, &scrutinee_ty)?;
                    for ((binder, read), ty) in arm.binders.iter().zip(&reads).zip(&fields) {
                        self.line(indent + 1, &format!("const v{binder}: {} = {read};", ts_type(ty)));
                    }
                    let depth = scope.len();
                    scope.extend(arm.binders.iter().copied().zip(fields));
                    let result = self.stmt(&arm.body, scope, indent + 1, dest);
                    scope.truncate(depth);
                    result?;
                }
                self.line(indent, "}");
                Ok(())
            }
            Expr::Call { function, operands }
                if *function == self.me && matches!(dest, Dest::Return) && self.looping.is_some() =>
            {
                let values = self.operands(operands, scope, indent)?;
                let parameters = self.looping.clone().unwrap_or_default();
                let mut next = Vec::new();
                for value in &values {
                    next.push(self.bind(indent, value, false));
                }
                for (parameter, value) in parameters.iter().zip(&next) {
                    self.line(indent, &format!("v{parameter} = {value};"));
                }
                self.line(indent, "continue;");
                Ok(())
            }
            other => {
                let value = self.expr(other, scope, indent)?;
                self.finish(indent, dest, &value);
                Ok(())
            }
        }
    }

    fn function(&mut self, index: usize) -> Result<(), String> {
        let function = &self.program.functions[index];
        self.me = index as u64;
        self.temp = 0;
        let loops = super::rust::loops(self.me, function);
        self.looping = loops.then(|| function.parameters.clone());
        let result = if self.fallible[index] {
            format!("R<{}>", ts_type(&function.result))
        } else {
            ts_type(&function.result)
        };
        let parameters: Vec<String> = function
            .parameters
            .iter()
            .zip(&function.types)
            .enumerate()
            .map(|(at, (name, ty))| {
                if loops {
                    format!("p{at}: {}", ts_type(ty))
                } else {
                    format!("v{name}: {}", ts_type(ty))
                }
            })
            .collect();
        self.line(0, &format!("function f{index}({}): {result} {{", parameters.join(", ")));
        let mut scope: Vec<(u64, Ty)> = function
            .parameters
            .iter()
            .copied()
            .zip(function.types.iter().cloned())
            .collect();
        let body = function.body.clone();
        let mut indent = 1;
        if loops {
            for (at, (name, ty)) in function.parameters.iter().zip(&function.types).enumerate() {
                self.line(1, &format!("let v{name}: {} = p{at};", ts_type(ty)));
            }
            self.line(1, "for (;;) {");
            indent = 2;
        }
        self.stmt(&body, &mut scope, indent, &Dest::Return)?;
        if loops {
            self.line(1, "}");
        }
        self.line(0, "}");
        Ok(())
    }

    fn dispatchers(&mut self) {
        let mut all: Vec<(usize, Vec<Ty>, Ty, Vec<(u64, usize)>)> = self
            .dispatchers
            .values()
            .map(|d| (d.index, d.parameters.clone(), d.result.clone(), d.members.clone()))
            .collect();
        all.sort_by_key(|d| d.0);
        for (index, parameters, result, members) in all {
            let result = if self.dispatcher_fallible[index] {
                format!("R<{}>", ts_type(&result))
            } else {
                ts_type(&result)
            };
            let params: Vec<String> = parameters
                .iter()
                .enumerate()
                .map(|(at, ty)| format!("a{at}: {}", ts_type(ty)))
                .collect();
            let mut head = vec!["c: Clo".to_owned()];
            head.extend(params);
            self.line(0, &format!("function ap{index}({}): {result} {{", head.join(", ")));
            self.line(1, "const k = c.k as any[];");
            self.line(1, "switch (c.fn) {");
            for (member, captured) in members {
                let mut arguments: Vec<String> = (0..captured).map(|at| format!("k[{at}]")).collect();
                arguments.extend((0..parameters.len()).map(|at| format!("a{at}")));
                self.line(2, &format!("case {member}: return f{member}({});", arguments.join(", ")));
            }
            self.line(2, "default: return unreachable();");
            self.line(1, "}");
            self.line(0, "}");
        }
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
        Prim::ParseDecimal { target } => return fail(format!("ts-std: parse_decimal at {target:?}")),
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

/// The `ts-std` module of `program`, exporting `entry` as `name`.
///
/// # Errors
///
/// A reason when the program cannot be rendered faithfully.
pub fn render(program: &Program, entry: u64, name: &str, program_kappa: &str) -> Result<String, String> {
    let mut renderer = Renderer::new(program)?;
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
    for index in 0..program.functions.len() {
        renderer.function(index)?;
    }
    renderer.dispatchers();
    text.push_str(&renderer.out);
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
    let result = if renderer.fallible[entry as usize] {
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
    let arguments: Vec<String> = (0..function.types.len()).map(|at| format!("a{at}")).collect();
    let _ = writeln!(text, "export function {name}({}): {result} {{", parameters.join(", "));
    for guard in guards {
        text.push_str(&guard);
        text.push('\n');
    }
    let _ = writeln!(text, "  return f{entry}({});", arguments.join(", "));
    text.push_str("}\n");
    Ok(text)
}
