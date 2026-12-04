//! The reference interpreter: a step-for-step transcription of the LexLean
//! evaluator `TargetSemantics.eval` (SPEC.md §17.14). It is not the
//! definition of the calculus. It computes each fixture's expected outcome,
//! and the fixture theorems ask the kernel to confirm that outcome against
//! the LexLean evaluator, so any divergence fails verification.

use std::cmp::Ordering;
use std::rc::Rc;

use super::{Arm, Expr, IntKind, OrderingValue, Outcome, Prim, Program, Shape, Ty, Value};

/// A runtime value. Its parts are shared, so a copy (a variable read, a
/// binding, a field) costs a reference count and not the size of the value;
/// what a value is, and every step charged for it, is unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rv {
    Unit,
    Bool(bool),
    Nat(u64),
    Int(i64),
    Fixed(IntKind, i128),
    Str(Rc<str>),
    Bytes(Rc<[u8]>),
    Ord(Ordering),
    None,
    Some(Rc<Rv>),
    Ok(Rc<Rv>),
    Err(Rc<Rv>),
    List(Seq),
    Pair(Rc<Rv>, Rc<Rv>),
    Adt(u64, Rc<[Rv]>),
    Closure(u64, Rc<[Rv]>),
}

/// A list: the cells consed onto it, newest first, in front of a run of
/// shared items from `start` on. A `cons` makes one cell and shares the rest,
/// and taking a list apart (`Cons`) drops a cell or advances `start`, so
/// neither copies an item. Only the representation is here: what a list is,
/// and every step charged for it, is the denotation's.
#[derive(Clone)]
pub struct Seq {
    front: Option<Rc<Cell>>,
    run: Rc<[Rv]>,
    start: usize,
    len: usize,
}

struct Cell {
    head: Rv,
    next: Option<Rc<Cell>>,
}

/// A chain of cells is released one at a time, stopping at the first cell
/// another list holds: releasing a long list must not recurse once per item.
impl Drop for Cell {
    fn drop(&mut self) {
        let mut next = self.next.take();
        while let Some(cell) = next {
            next = match Rc::try_unwrap(cell) {
                Ok(mut alone) => alone.next.take(),
                Err(_) => None,
            };
        }
    }
}

impl Seq {
    /// The number of items.
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the list is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The items from first to last.
    pub fn iter(&self) -> impl Iterator<Item = &Rv> {
        std::iter::successors(self.front.as_deref(), |cell| cell.next.as_deref())
            .map(|cell| &cell.head)
            .chain(self.run[self.start..].iter())
    }

    /// The item at `index`, counted from the first: constant work in a run,
    /// and one step along the cells for each cell before it.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Rv> {
        let cells = self.len - (self.run.len() - self.start);
        if index < cells {
            self.iter().nth(index)
        } else {
            self.run.get(self.start + (index - cells))
        }
    }

    fn cons(&self, head: Rv) -> Self {
        Self {
            front: Some(Rc::new(Cell {
                head,
                next: self.front.clone(),
            })),
            run: Rc::clone(&self.run),
            start: self.start,
            len: self.len + 1,
        }
    }

    /// The first item and the list of the others, or `None` for the empty
    /// list.
    fn uncons(&self) -> Option<(&Rv, Self)> {
        let mut rest = self.clone();
        rest.len = self.len.checked_sub(1)?;
        if let Some(cell) = &self.front {
            rest.front.clone_from(&cell.next);
            Some((&cell.head, rest))
        } else {
            rest.start += 1;
            Some((&self.run[self.start], rest))
        }
    }
}

impl From<Vec<Rv>> for Seq {
    fn from(items: Vec<Rv>) -> Self {
        let len = items.len();
        Self {
            front: None,
            run: items.into(),
            start: 0,
            len,
        }
    }
}

impl FromIterator<Rv> for Seq {
    fn from_iter<I: IntoIterator<Item = Rv>>(items: I) -> Self {
        Self::from(items.into_iter().collect::<Vec<_>>())
    }
}

impl std::fmt::Debug for Seq {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_list().entries(self.iter()).finish()
    }
}

impl PartialEq for Seq {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl Eq for Seq {}

/// A runtime outcome; steps are charged exactly as the denotation charges
/// them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Out {
    Value(Rv, u64),
    Overflow(u64),
    Stuck,
    Exhausted,
}

fn add_steps(outcome: Out, extra: u64) -> Out {
    match outcome {
        Out::Value(value, steps) => Out::Value(value, steps + extra),
        Out::Overflow(steps) => Out::Overflow(steps + extra),
        other => other,
    }
}

/// `weight`: one per node, and a string's characters or a byte string's
/// bytes.
fn weight(value: &Rv) -> u64 {
    match value {
        Rv::Str(text) => 1 + text.chars().count() as u64,
        Rv::Bytes(octets) => 1 + octets.len() as u64,
        Rv::Some(inner) | Rv::Ok(inner) | Rv::Err(inner) => 1 + weight(inner),
        Rv::List(items) => 1 + items.iter().map(weight).sum::<u64>(),
        Rv::Adt(_, items) | Rv::Closure(_, items) => 1 + weights(items),
        Rv::Pair(left, right) => 1 + weight(left) + weight(right),
        Rv::Unit
        | Rv::Bool(_)
        | Rv::Nat(_)
        | Rv::Int(_)
        | Rv::Fixed(..)
        | Rv::Ord(_)
        | Rv::None => 1,
    }
}

fn weights(values: &[Rv]) -> u64 {
    values.iter().map(weight).sum()
}

/// `chargeResult`: a primitive's outcome charged `extra` steps and its
/// value's weight.
fn charge_result(outcome: Out, extra: u64) -> Out {
    match outcome {
        Out::Value(value, steps) => {
            let charged = steps + extra + weight(&value);
            Out::Value(value, charged)
        }
        Out::Overflow(steps) => Out::Overflow(steps + extra),
        other => other,
    }
}

fn nat_result(number: u128) -> Out {
    u64::try_from(number).map_or(Out::Overflow(0), |number| Out::Value(Rv::Nat(number), 0))
}

fn int_result(number: i128) -> Out {
    i64::try_from(number).map_or(Out::Overflow(0), |number| Out::Value(Rv::Int(number), 0))
}

fn fixed_value(kind: IntKind, number: i128) -> Option<Rv> {
    let (low, high) = kind.range();
    (low..=high)
        .contains(&number)
        .then_some(Rv::Fixed(kind, number))
}

fn option(value: Option<Rv>) -> Out {
    Out::Value(value.map_or(Rv::None, |value| Rv::Some(Rc::new(value))), 0)
}

/// Wrap a mathematical result into `kind` by two's complement truncation.
fn wrap(kind: IntKind, number: i128) -> i128 {
    let bits = kind.bits();
    let modulus: i128 = 1 << bits;
    let truncated = number.rem_euclid(modulus);
    if kind.signed() && truncated >= modulus / 2 {
        truncated - modulus
    } else {
        truncated
    }
}

/// Lean's `String.toInt?` followed by the canonical-spelling check.
fn parse_decimal(text: &str) -> Option<Result<i128, ()>> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let canonical = !digits.is_empty()
        && digits.bytes().all(|byte| byte.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'))
        && text != "-0";
    if !canonical {
        return None;
    }
    // A canonical decimal beyond i128 is outside every realized integer.
    Some(text.parse::<i128>().map_err(|_| ()))
}

#[allow(clippy::too_many_lines)]
pub(crate) fn primitive(operation: &Prim, values: &[Rv]) -> Out {
    use Rv::{Bool, Bytes, Fixed, Int, List, Nat, Str};
    match (operation, values) {
        (Prim::NatAdd, [Nat(a), Nat(b)]) => nat_result(u128::from(*a) + u128::from(*b)),
        (Prim::NatSub, [Nat(a), Nat(b)]) => Out::Value(Nat(a.saturating_sub(*b)), 0),
        (Prim::NatMul, [Nat(a), Nat(b)]) => nat_result(u128::from(*a) * u128::from(*b)),
        (Prim::NatQuot, [Nat(a), Nat(b), Nat(z)]) => {
            Out::Value(Nat(if *b == 0 { *z } else { a / b }), 0)
        }
        (Prim::NatRem, [Nat(a), Nat(b), Nat(z)]) => {
            Out::Value(Nat(if *b == 0 { *z } else { a % b }), 0)
        }
        (Prim::NatEq, [Nat(a), Nat(b)]) => Out::Value(Bool(a == b), 0),
        (Prim::NatLe, [Nat(a), Nat(b)]) => Out::Value(Bool(a <= b), 0),
        (Prim::NatLt, [Nat(a), Nat(b)]) => Out::Value(Bool(a < b), 0),
        (Prim::IntAdd, [Int(a), Int(b)]) => int_result(i128::from(*a) + i128::from(*b)),
        (Prim::IntSub, [Int(a), Int(b)]) => int_result(i128::from(*a) - i128::from(*b)),
        (Prim::IntMul, [Int(a), Int(b)]) => int_result(i128::from(*a) * i128::from(*b)),
        (Prim::IntNeg, [Int(a)]) => int_result(-i128::from(*a)),
        (Prim::IntQuot, [Int(a), Int(b), Int(z)]) => {
            if *b == 0 {
                int_result(i128::from(*z))
            } else {
                int_result(i128::from(*a) / i128::from(*b))
            }
        }
        (Prim::IntRem, [Int(a), Int(b), Int(z)]) => {
            if *b == 0 {
                int_result(i128::from(*z))
            } else {
                int_result(i128::from(*a) % i128::from(*b))
            }
        }
        (Prim::CheckedAdd, [Fixed(k, a), Fixed(l, b)]) if k == l => option(fixed_value(*k, a + b)),
        (Prim::CheckedSub, [Fixed(k, a), Fixed(l, b)]) if k == l => option(fixed_value(*k, a - b)),
        // Two 64-bit magnitudes can multiply past `i128`; such a product is
        // outside every width.
        (Prim::CheckedMul, [Fixed(k, a), Fixed(l, b)]) if k == l => option(
            a.checked_mul(*b)
                .and_then(|product| fixed_value(*k, product)),
        ),
        (Prim::CheckedQuot, [Fixed(k, a), Fixed(l, b)]) if k == l => option(if *b == 0 {
            None
        } else {
            fixed_value(*k, a / b)
        }),
        (Prim::CheckedNeg, [Fixed(k, a)]) if k.signed() => option(fixed_value(*k, -a)),
        (Prim::BitAnd, [Fixed(k, a), Fixed(l, b)]) if k == l => {
            Out::Value(Fixed(*k, wrap(*k, a & b)), 0)
        }
        (Prim::BitOr, [Fixed(k, a), Fixed(l, b)]) if k == l => {
            Out::Value(Fixed(*k, wrap(*k, a | b)), 0)
        }
        (Prim::BitXor, [Fixed(k, a), Fixed(l, b)]) if k == l => {
            Out::Value(Fixed(*k, wrap(*k, a ^ b)), 0)
        }
        (Prim::BitNot, [Fixed(k, a)]) => Out::Value(Fixed(*k, wrap(*k, !a)), 0),
        (Prim::ShiftLeft, [Fixed(k, a), Fixed(IntKind::U32, amount)]) => {
            option((*amount < i128::from(k.bits())).then(|| Fixed(*k, wrap(*k, a << amount))))
        }
        (Prim::ShiftRight, [Fixed(k, a), Fixed(IntKind::U32, amount)]) => {
            // Signed kinds shift arithmetically, as Lean's `IntN.shiftRight`.
            option((*amount < i128::from(k.bits())).then(|| Fixed(*k, wrap(*k, a >> amount))))
        }
        // Equality is defined on the closed scalars only, each against its
        // own kind; anything else is stuck, as in the denotation.
        (Prim::Equal, [Nat(a), Nat(b)]) => Out::Value(Bool(a == b), 0),
        (Prim::Equal, [Bool(a), Bool(b)]) => Out::Value(Bool(a == b), 0),
        (Prim::Equal, [Fixed(k, a), Fixed(l, b)]) if k == l => Out::Value(Bool(a == b), 0),
        (Prim::Equal, [Str(a), Str(b)]) => Out::Value(Bool(a == b), 0),
        (Prim::Equal, [Bytes(a), Bytes(b)]) => Out::Value(Bool(a == b), 0),
        (Prim::Equal, [Rv::Ord(a), Rv::Ord(b)]) => Out::Value(Bool(a == b), 0),
        (Prim::BoolNot, [Bool(a)]) => Out::Value(Bool(!a), 0),
        (Prim::BoolAnd, [Bool(a), Bool(b)]) => Out::Value(Bool(*a && *b), 0),
        (Prim::BoolOr, [Bool(a), Bool(b)]) => Out::Value(Bool(*a || *b), 0),
        (Prim::Append, [List(a), List(b)]) => {
            Out::Value(List(a.iter().chain(b.iter()).cloned().collect()), 0)
        }
        (Prim::Append, [Bytes(a), Bytes(b)]) => {
            Out::Value(Bytes(a.iter().chain(b.iter()).copied().collect()), 0)
        }
        (Prim::Length, [List(a)]) => nat_result(a.len() as u128),
        (Prim::Length, [Bytes(a)]) => nat_result(a.len() as u128),
        (Prim::Length, [Str(a)]) => nat_result(a.chars().count() as u128),
        (Prim::Index, [List(a), Nat(i)]) => {
            option(usize::try_from(*i).ok().and_then(|i| a.get(i)).cloned())
        }
        (Prim::Index, [Bytes(a), Nat(i)]) => option(
            usize::try_from(*i)
                .ok()
                .and_then(|i| a.get(i))
                .map(|byte| Fixed(IntKind::U8, i128::from(*byte))),
        ),
        (Prim::Slice, [List(a), Nat(start), Nat(count)]) => {
            option(span(a.len(), *start, *count).map(|part| {
                List(
                    a.iter()
                        .skip(part.start)
                        .take(part.len())
                        .cloned()
                        .collect(),
                )
            }))
        }
        (Prim::Slice, [Bytes(a), Nat(start), Nat(count)]) => {
            option(slice(a, *start, *count).map(|part| Bytes(part.into())))
        }
        (Prim::Utf8Encode, [Str(a)]) => Out::Value(Bytes(a.as_bytes().into()), 0),
        (Prim::Utf8Decode, [Bytes(a)]) => {
            option(std::str::from_utf8(a).ok().map(|text| Str(text.into())))
        }
        (Prim::Update, [Bytes(a), Nat(i), Fixed(IntKind::U8, byte)]) => option(
            usize::try_from(*i)
                .ok()
                .filter(|at| *at < a.len())
                .zip(u8::try_from(*byte).ok())
                .map(|(at, value)| {
                    let mut out = a.to_vec();
                    out[at] = value;
                    Bytes(out.into())
                }),
        ),
        (Prim::CompareBytes, [Bytes(a), Bytes(b)]) => Out::Value(Rv::Ord(a.cmp(b)), 0),
        (Prim::SplitExact, [Str(text), Str(delimiter), Fixed(IntKind::U32, maximum)]) => {
            let fields: Seq = text
                .split(&**delimiter)
                .map(|field| Str(field.into()))
                .collect();
            option(
                (!delimiter.is_empty() && fields.len() as i128 <= *maximum).then_some(List(fields)),
            )
        }
        (Prim::Join, [List(items), Str(delimiter)]) => {
            let mut texts = Vec::new();
            for item in items.iter() {
                let Str(text) = item else { return Out::Stuck };
                texts.push(&**text);
            }
            Out::Value(Str(texts.join(delimiter).into()), 0)
        }
        (Prim::FormatDecimal, [Int(a)]) => Out::Value(Str(a.to_string().into()), 0),
        (Prim::FormatDecimal, [Fixed(_, a)]) => Out::Value(Str(a.to_string().into()), 0),
        (Prim::Convert { target }, [Int(a)]) => option(fixed_value(*target, i128::from(*a))),
        (Prim::Convert { target }, [Fixed(_, a)]) => option(fixed_value(*target, *a)),
        (Prim::Compare, [left, right]) => {
            compare(left, right).map_or(Out::Stuck, |order| Out::Value(Rv::Ord(order), 0))
        }
        (Prim::ParseDecimal { target: Ty::Int }, [Str(text)]) => match parse_decimal(text) {
            None => Out::Value(Rv::None, 0),
            Some(Ok(number)) => i64::try_from(number).map_or(Out::Overflow(0), |number| {
                Out::Value(Rv::Some(Rc::new(Int(number))), 0)
            }),
            Some(Err(())) => Out::Overflow(0),
        },
        (
            Prim::ParseDecimal {
                target: Ty::Fixed { width },
            },
            [Str(text)],
        ) => match parse_decimal(text) {
            Some(Ok(number)) => option(fixed_value(*width, number)),
            None | Some(Err(())) => Out::Value(Rv::None, 0),
        },
        _ => Out::Stuck,
    }
}

/// `compareValue`: the key order, lexicographic through pairs and lists. A
/// decided prefix ends the comparison, so later components are never
/// examined, exactly as in the denotation.
fn compare(left: &Rv, right: &Rv) -> Option<Ordering> {
    match (left, right) {
        (Rv::Nat(a), Rv::Nat(b)) => Some(a.cmp(b)),
        (Rv::Int(a), Rv::Int(b)) => Some(a.cmp(b)),
        (Rv::Fixed(k, a), Rv::Fixed(l, b)) if k == l => Some(a.cmp(b)),
        (Rv::Bool(a), Rv::Bool(b)) => Some(a.cmp(b)),
        (Rv::Str(a), Rv::Str(b)) => Some(a.cmp(b)),
        (Rv::Pair(a, b), Rv::Pair(c, d)) => match compare(a, c)? {
            Ordering::Equal => compare(b, d),
            decided => Some(decided),
        },
        (Rv::List(left), Rv::List(right)) => {
            for (a, b) in left.iter().zip(right.iter()) {
                match compare(a, b)? {
                    Ordering::Equal => {}
                    decided => return Some(decided),
                }
            }
            Some(left.len().cmp(&right.len()))
        }
        _ => None,
    }
}

/// The places `start .. start + count` of a sequence of `len` items, or `None`
/// when it has fewer.
fn span(len: usize, start: u64, count: u64) -> Option<std::ops::Range<usize>> {
    let end = u128::from(start) + u128::from(count);
    if end > len as u128 {
        return None;
    }
    let start = usize::try_from(start).ok()?;
    let end = usize::try_from(end).ok()?;
    Some(start..end)
}

fn slice<T>(items: &[T], start: u64, count: u64) -> Option<&[T]> {
    span(items.len(), start, count).map(|part| &items[part])
}

pub(crate) fn destruct(shape: Shape, value: &Rv) -> Option<Vec<Rv>> {
    match (shape, value) {
        (Shape::None, Rv::None) | (Shape::Unit, Rv::Unit) => Some(Vec::new()),
        (Shape::Some, Rv::Some(inner))
        | (Shape::Ok, Rv::Ok(inner))
        | (Shape::Error, Rv::Err(inner)) => Some(vec![Rv::clone(inner)]),
        (Shape::Nil, Rv::List(items)) if items.is_empty() => Some(Vec::new()),
        (Shape::Cons, Rv::List(items)) => items
            .uncons()
            .map(|(head, rest)| vec![head.clone(), Rv::List(rest)]),
        (Shape::Zero, Rv::Nat(0)) => Some(Vec::new()),
        (Shape::Succ, Rv::Nat(number)) if *number > 0 => Some(vec![Rv::Nat(number - 1)]),
        (Shape::Pair, Rv::Pair(left, right)) => Some(vec![Rv::clone(left), Rv::clone(right)]),
        (Shape::True, Rv::Bool(true))
        | (Shape::False, Rv::Bool(false))
        | (Shape::Lt, Rv::Ord(Ordering::Less))
        | (Shape::Eq, Rv::Ord(Ordering::Equal))
        | (Shape::Gt, Rv::Ord(Ordering::Greater)) => Some(Vec::new()),
        (Shape::Adt { constructor }, Rv::Adt(tag, fields)) if *tag == constructor => {
            Some(fields.to_vec())
        }
        _ => None,
    }
}

pub(crate) fn construct(shape: Shape, values: Vec<Rv>) -> Out {
    let mut values = values;
    match (shape, values.len()) {
        (Shape::None, 0) => Out::Value(Rv::None, 0),
        (Shape::Some, 1) => Out::Value(Rv::Some(Rc::new(values.remove(0))), 0),
        (Shape::Ok, 1) => Out::Value(Rv::Ok(Rc::new(values.remove(0))), 0),
        (Shape::Error, 1) => Out::Value(Rv::Err(Rc::new(values.remove(0))), 0),
        (Shape::Nil, 0) => Out::Value(Rv::List(Seq::from(Vec::new())), 0),
        (Shape::Cons, 2) => match values.remove(1) {
            Rv::List(items) => Out::Value(Rv::List(items.cons(values.remove(0))), 0),
            _ => Out::Stuck,
        },
        (Shape::Zero, 0) => Out::Value(Rv::Nat(0), 0),
        (Shape::Succ, 1) => match values[0] {
            Rv::Nat(number) => nat_result(u128::from(number) + 1),
            _ => Out::Stuck,
        },
        (Shape::Pair, 2) => {
            let right = values.remove(1);
            Out::Value(Rv::Pair(Rc::new(values.remove(0)), Rc::new(right)), 0)
        }
        (Shape::True, 0) => Out::Value(Rv::Bool(true), 0),
        (Shape::False, 0) => Out::Value(Rv::Bool(false), 0),
        (Shape::Unit, 0) => Out::Value(Rv::Unit, 0),
        (Shape::Lt, 0) => Out::Value(Rv::Ord(Ordering::Less), 0),
        (Shape::Eq, 0) => Out::Value(Rv::Ord(Ordering::Equal), 0),
        (Shape::Gt, 0) => Out::Value(Rv::Ord(Ordering::Greater), 0),
        (Shape::Adt { constructor }, _) => Out::Value(Rv::Adt(constructor, values.into()), 0),
        _ => Out::Stuck,
    }
}

/// The bindings in scope, innermost first. A binding is pushed in front of
/// the bindings it extends, which it shares, so extending a scope costs one
/// binding and not a copy of the scope.
type Env = Option<Rc<Binding>>;

struct Binding {
    name: u64,
    value: Rv,
    outer: Env,
}

/// The innermost binding of `name` and the number of bindings examined
/// before it (`depth`).
fn lookup(env: &Env, name: u64) -> Option<(Rv, u64)> {
    let mut depth = 0;
    let mut at = env.as_deref();
    while let Some(binding) = at {
        if binding.name == name {
            return Some((binding.value.clone(), depth));
        }
        depth += 1;
        at = binding.outer.as_deref();
    }
    None
}

/// `env` extended by `names` bound to `values` in order, so the last name is
/// the innermost binding.
fn bind_all(names: &[u64], values: Vec<Rv>, env: &Env) -> Option<Env> {
    if names.len() != values.len() {
        return None;
    }
    let mut out = env.clone();
    for (name, value) in names.iter().copied().zip(values) {
        out = Some(Rc::new(Binding {
            name,
            value,
            outer: out,
        }));
    }
    Some(out)
}

/// What evaluation does next: evaluate an expression, or hand an outcome to
/// the innermost waiting frame.
enum Next<'p> {
    Eval(u64, Env, &'p Expr),
    Done(Out),
}

/// What an operand list's values are for, once all are evaluated.
enum Then<'p> {
    Build(Shape),
    Call {
        function: u64,
        fuel: u64,
    },
    Closure(u64),
    Apply {
        function: u64,
        captured: Rc<[Rv]>,
        target_steps: u64,
        fuel: u64,
    },
    Prim(&'p Prim),
}

/// A computation waiting for the outcome of an inner evaluation. Each frame
/// does exactly what the recursive transcription of `TargetSemantics.eval`
/// does after that inner evaluation returns, so outcomes and steps are the
/// denotation's.
enum Frame<'p> {
    /// The outcome gains these steps (`add_steps`).
    Add(u64),
    Let {
        name: u64,
        env: Env,
        body: &'p Expr,
        fuel: u64,
    },
    Cond {
        env: Env,
        then_branch: &'p Expr,
        else_branch: &'p Expr,
        fuel: u64,
    },
    Match {
        env: Env,
        arms: &'p [Arm],
        fuel: u64,
    },
    List {
        env: Env,
        exprs: &'p [Expr],
        next: usize,
        fuel: u64,
        values: Vec<Rv>,
        steps: u64,
        then: Then<'p>,
    },
    ApplyTarget {
        env: Env,
        operands: &'p [Expr],
        fuel: u64,
    },
    First,
    Second,
    Field(u64),
}

/// The evaluator. It keeps its continuation on a stack of its own, on the
/// heap, so the depth an evaluation reaches is bounded by its fuel and the
/// host's memory, never by the host's call stack.
struct Interp<'p> {
    program: &'p Program,
}

/// Push `steps` to be added to the outcome; consecutive additions merge, so
/// a chain of tail calls holds one frame.
fn push_add(stack: &mut Vec<Frame<'_>>, steps: u64) {
    if let Some(Frame::Add(held)) = stack.last_mut() {
        *held += steps;
    } else {
        stack.push(Frame::Add(steps));
    }
}

/// An operand's outcome that is no value: overflow gains the step of the
/// expression that waited for it, the rest pass through.
fn passed(outcome: Out) -> Out {
    match outcome {
        Out::Overflow(steps) => Out::Overflow(steps + 1),
        other => other,
    }
}

impl<'p> Interp<'p> {
    fn eval(&self, fuel: u64, env: &Env, expr: &'p Expr) -> Out {
        let mut stack: Vec<Frame<'p>> = Vec::new();
        let mut next = self.start(fuel, env.clone(), expr, &mut stack);
        loop {
            next = match next {
                Next::Eval(fuel, env, expr) => self.start(fuel, env, expr, &mut stack),
                Next::Done(outcome) => match stack.pop() {
                    None => return outcome,
                    Some(frame) => self.resume(frame, outcome, &mut stack),
                },
            };
        }
    }

    /// Begin evaluating `expr`: an outcome now, or a frame and the first
    /// inner evaluation.
    fn start(&self, fuel: u64, env: Env, expr: &'p Expr, stack: &mut Vec<Frame<'p>>) -> Next<'p> {
        let Some(remaining) = fuel.checked_sub(1) else {
            return Next::Done(Out::Exhausted);
        };
        match expr {
            Expr::Value { value, .. } => {
                Next::Done(to_runtime(value).map_or(Out::Stuck, |value| Out::Value(value, 1)))
            }
            Expr::Var { name } => Next::Done(
                lookup(&env, *name)
                    .map_or(Out::Stuck, |(value, depth)| Out::Value(value, 1 + depth)),
            ),
            Expr::Let {
                name, bound, body, ..
            } => {
                stack.push(Frame::Let {
                    name: *name,
                    env: env.clone(),
                    body,
                    fuel: remaining,
                });
                Next::Eval(remaining, env, bound)
            }
            Expr::Cond {
                condition,
                then_branch,
                else_branch,
            } => {
                stack.push(Frame::Cond {
                    env: env.clone(),
                    then_branch,
                    else_branch,
                    fuel: remaining,
                });
                Next::Eval(remaining, env, condition)
            }
            Expr::Match {
                scrutinee, arms, ..
            } => {
                stack.push(Frame::Match {
                    env: env.clone(),
                    arms,
                    fuel: remaining,
                });
                Next::Eval(remaining, env, scrutinee)
            }
            Expr::Build {
                shape, operands, ..
            } => self.list(
                env,
                operands,
                0,
                remaining,
                Vec::new(),
                0,
                Then::Build(*shape),
                stack,
            ),
            Expr::Call { function, operands } => self.list(
                env,
                operands,
                0,
                remaining,
                Vec::new(),
                0,
                Then::Call {
                    function: *function,
                    fuel: remaining,
                },
                stack,
            ),
            Expr::Closure { function, captures } => self.list(
                env,
                captures,
                0,
                remaining,
                Vec::new(),
                0,
                Then::Closure(*function),
                stack,
            ),
            Expr::Apply { target, operands } => {
                stack.push(Frame::ApplyTarget {
                    env: env.clone(),
                    operands,
                    fuel: remaining,
                });
                Next::Eval(remaining, env, target)
            }
            Expr::Prim {
                operation,
                operands,
            } => self.list(
                env,
                operands,
                0,
                remaining,
                Vec::new(),
                0,
                Then::Prim(operation),
                stack,
            ),
            Expr::First { value } => {
                stack.push(Frame::First);
                Next::Eval(remaining, env, value)
            }
            Expr::Second { value } => {
                stack.push(Frame::Second);
                Next::Eval(remaining, env, value)
            }
            Expr::Field { value, index } => {
                stack.push(Frame::Field(*index));
                Next::Eval(remaining, env, value)
            }
        }
    }

    /// The operand list from `next` on, at the fuel the list has there
    /// (`eval_list`: each operand one level deeper than the one before it,
    /// and the end of the list one level deeper than the last).
    #[allow(clippy::too_many_arguments)]
    fn list(
        &self,
        env: Env,
        exprs: &'p [Expr],
        next: usize,
        fuel: u64,
        values: Vec<Rv>,
        steps: u64,
        then: Then<'p>,
        stack: &mut Vec<Frame<'p>>,
    ) -> Next<'p> {
        let Some(remaining) = fuel.checked_sub(1) else {
            return Next::Done(Out::Exhausted);
        };
        let Some(head) = exprs.get(next) else {
            return self.listed(values, steps, then, stack);
        };
        stack.push(Frame::List {
            env: env.clone(),
            exprs,
            next: next + 1,
            fuel: remaining,
            values,
            steps,
            then,
        });
        Next::Eval(remaining, env, head)
    }

    /// Every operand has its value: what the expression that waited for
    /// them does with them.
    fn listed(
        &self,
        values: Vec<Rv>,
        steps: u64,
        then: Then<'p>,
        stack: &mut Vec<Frame<'p>>,
    ) -> Next<'p> {
        match then {
            Then::Build(shape) => Next::Done(add_steps(construct(shape, values), steps + 1)),
            Then::Call { function, fuel } => self.enter(fuel, function, values, steps + 1, stack),
            Then::Closure(function) => {
                Next::Done(Out::Value(Rv::Closure(function, values.into()), steps + 1))
            }
            Then::Apply {
                function,
                captured,
                target_steps,
                fuel,
            } => {
                let passed = captured.len() as u64;
                let mut all = captured.to_vec();
                all.extend(values);
                self.enter(
                    fuel,
                    function,
                    all,
                    target_steps + steps + 1 + passed,
                    stack,
                )
            }
            Then::Prim(operation) => Next::Done(charge_result(
                primitive(operation, &values),
                steps + 1 + weights(&values),
            )),
        }
    }

    /// Enter `function` with `values` (`call`): its body at `fuel`, its
    /// outcome charged `steps` more.
    fn enter(
        &self,
        fuel: u64,
        function: u64,
        values: Vec<Rv>,
        steps: u64,
        stack: &mut Vec<Frame<'p>>,
    ) -> Next<'p> {
        let Some(callee) = usize::try_from(function)
            .ok()
            .and_then(|index| self.program.functions.get(index))
        else {
            return Next::Done(Out::Stuck);
        };
        let Some(env) = bind_all(&callee.parameters, values, &None) else {
            return Next::Done(Out::Stuck);
        };
        push_add(stack, steps);
        Next::Eval(fuel, env, &callee.body)
    }

    /// The tried arms (`eval_arms`): each one a level deeper and a step more.
    fn arms(
        fuel: u64,
        env: &Env,
        value: &Rv,
        arms: &'p [Arm],
        stack: &mut Vec<Frame<'p>>,
    ) -> Next<'p> {
        let mut fuel = fuel;
        for (tried, arm) in arms.iter().enumerate() {
            let Some(remaining) = fuel.checked_sub(1) else {
                return Next::Done(Out::Exhausted);
            };
            if let Some(fields) = destruct(arm.shape, value) {
                return match bind_all(&arm.binders, fields, env) {
                    None => Next::Done(Out::Stuck),
                    Some(extended) => {
                        push_add(stack, tried as u64 + 1);
                        Next::Eval(remaining, extended, &arm.body)
                    }
                };
            }
            fuel = remaining;
        }
        Next::Done(if fuel == 0 {
            Out::Exhausted
        } else {
            Out::Stuck
        })
    }

    /// Hand `outcome` to `frame`.
    fn resume(&self, frame: Frame<'p>, outcome: Out, stack: &mut Vec<Frame<'p>>) -> Next<'p> {
        match frame {
            Frame::Add(steps) => Next::Done(add_steps(outcome, steps)),
            Frame::Let {
                name,
                env,
                body,
                fuel,
            } => match outcome {
                Out::Value(value, steps) => {
                    let extended = Some(Rc::new(Binding {
                        name,
                        value,
                        outer: env,
                    }));
                    push_add(stack, steps + 1);
                    Next::Eval(fuel, extended, body)
                }
                other => Next::Done(passed(other)),
            },
            Frame::Cond {
                env,
                then_branch,
                else_branch,
                fuel,
            } => match outcome {
                Out::Value(Rv::Bool(flag), steps) => {
                    push_add(stack, steps + 1);
                    Next::Eval(fuel, env, if flag { then_branch } else { else_branch })
                }
                Out::Value(..) => Next::Done(Out::Stuck),
                other => Next::Done(passed(other)),
            },
            Frame::Match { env, arms, fuel } => match outcome {
                Out::Value(value, steps) => {
                    push_add(stack, steps + 1);
                    Self::arms(fuel, &env, &value, arms, stack)
                }
                other => Next::Done(passed(other)),
            },
            Frame::List {
                env,
                exprs,
                next,
                fuel,
                mut values,
                steps,
                then,
            } => match outcome {
                Out::Value(value, head) => {
                    values.push(value);
                    self.list(env, exprs, next, fuel, values, steps + head, then, stack)
                }
                // An operand that overflows ends the list with the steps of
                // the operands before it, and the expression that waited for
                // the list gains its own step.
                Out::Overflow(head) => Next::Done(Out::Overflow(steps + head + 1)),
                other => Next::Done(other),
            },
            Frame::ApplyTarget {
                env,
                operands,
                fuel,
            } => match outcome {
                Out::Value(Rv::Closure(function, captured), target_steps) => self.list(
                    env,
                    operands,
                    0,
                    fuel,
                    Vec::new(),
                    0,
                    Then::Apply {
                        function,
                        captured,
                        target_steps,
                        fuel,
                    },
                    stack,
                ),
                Out::Value(..) => Next::Done(Out::Stuck),
                other => Next::Done(passed(other)),
            },
            Frame::First => match outcome {
                Out::Value(Rv::Pair(left, _), steps) => {
                    Next::Done(Out::Value(Rv::clone(&left), steps + 1))
                }
                Out::Value(..) => Next::Done(Out::Stuck),
                other => Next::Done(passed(other)),
            },
            Frame::Second => match outcome {
                Out::Value(Rv::Pair(_, right), steps) => {
                    Next::Done(Out::Value(Rv::clone(&right), steps + 1))
                }
                Out::Value(..) => Next::Done(Out::Stuck),
                other => Next::Done(passed(other)),
            },
            Frame::Field(index) => match outcome {
                Out::Value(Rv::Adt(_, fields), steps) => Next::Done(
                    usize::try_from(index)
                        .ok()
                        .and_then(|position| fields.get(position))
                        .map_or(Out::Stuck, |selected| {
                            Out::Value(selected.clone(), steps + 1 + index)
                        }),
                ),
                Out::Value(..) => Next::Done(Out::Stuck),
                other => Next::Done(passed(other)),
            },
        }
    }
}

/// A literal as a runtime value; `None` for a literal with no runtime form.
#[must_use]
pub fn to_runtime(value: &Value) -> Option<Rv> {
    let number = |text: &str| text.parse::<i128>().ok();
    Some(match value {
        Value::Unit => Rv::Unit,
        Value::Bool { value } => Rv::Bool(*value),
        Value::Nat { value } => Rv::Nat(value.parse().ok()?),
        Value::Int { value } => Rv::Int(value.parse().ok()?),
        Value::U8 { value } => fixed_value(IntKind::U8, number(value)?)?,
        Value::U16 { value } => fixed_value(IntKind::U16, number(value)?)?,
        Value::U32 { value } => fixed_value(IntKind::U32, number(value)?)?,
        Value::U64 { value } => fixed_value(IntKind::U64, number(value)?)?,
        Value::I8 { value } => fixed_value(IntKind::I8, number(value)?)?,
        Value::I16 { value } => fixed_value(IntKind::I16, number(value)?)?,
        Value::I32 { value } => fixed_value(IntKind::I32, number(value)?)?,
        Value::I64 { value } => fixed_value(IntKind::I64, number(value)?)?,
        Value::String { value } => Rv::Str(value.as_str().into()),
        Value::Bytes { hex } => Rv::Bytes(
            (0..hex.len())
                .step_by(2)
                .map(|at| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok())
                .collect::<Option<Rc<[u8]>>>()?,
        ),
        Value::Ordering { value } => Rv::Ord(match value {
            OrderingValue::Lt => Ordering::Less,
            OrderingValue::Eq => Ordering::Equal,
            OrderingValue::Gt => Ordering::Greater,
        }),
        Value::None => Rv::None,
        Value::Some { value } => Rv::Some(Rc::new(to_runtime(value)?)),
        Value::Ok { value } => Rv::Ok(Rc::new(to_runtime(value)?)),
        Value::Error { value } => Rv::Err(Rc::new(to_runtime(value)?)),
        Value::List { items } => Rv::List(Seq::from(
            items.iter().map(to_runtime).collect::<Option<Vec<_>>>()?,
        )),
        Value::Pair { left, right } => {
            Rv::Pair(Rc::new(to_runtime(left)?), Rc::new(to_runtime(right)?))
        }
        Value::Adt {
            constructor,
            fields,
        } => Rv::Adt(
            *constructor,
            fields.iter().map(to_runtime).collect::<Option<_>>()?,
        ),
        Value::Closure { function, captures } => Rv::Closure(
            *function,
            captures.iter().map(to_runtime).collect::<Option<_>>()?,
        ),
    })
}

/// A runtime value in the exact JSON form.
#[must_use]
pub fn from_runtime(value: &Rv) -> Value {
    match value {
        Rv::Unit => Value::Unit,
        Rv::Bool(value) => Value::Bool { value: *value },
        Rv::Nat(value) => Value::Nat {
            value: value.to_string(),
        },
        Rv::Int(value) => Value::Int {
            value: value.to_string(),
        },
        Rv::Fixed(kind, number) => {
            let value = number.to_string();
            match kind {
                IntKind::U8 => Value::U8 { value },
                IntKind::U16 => Value::U16 { value },
                IntKind::U32 => Value::U32 { value },
                IntKind::U64 => Value::U64 { value },
                IntKind::I8 => Value::I8 { value },
                IntKind::I16 => Value::I16 { value },
                IntKind::I32 => Value::I32 { value },
                IntKind::I64 => Value::I64 { value },
            }
        }
        Rv::Str(value) => Value::String {
            value: value.to_string(),
        },
        Rv::Bytes(bytes) => Value::Bytes {
            hex: bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
        },
        Rv::Ord(ordering) => Value::Ordering {
            value: match ordering {
                Ordering::Less => OrderingValue::Lt,
                Ordering::Equal => OrderingValue::Eq,
                Ordering::Greater => OrderingValue::Gt,
            },
        },
        Rv::None => Value::None,
        Rv::Some(inner) => Value::Some {
            value: Box::new(from_runtime(inner)),
        },
        Rv::Ok(inner) => Value::Ok {
            value: Box::new(from_runtime(inner)),
        },
        Rv::Err(inner) => Value::Error {
            value: Box::new(from_runtime(inner)),
        },
        Rv::List(items) => Value::List {
            items: items.iter().map(from_runtime).collect(),
        },
        Rv::Pair(left, right) => Value::Pair {
            left: Box::new(from_runtime(left)),
            right: Box::new(from_runtime(right)),
        },
        Rv::Adt(constructor, fields) => Value::Adt {
            constructor: *constructor,
            fields: fields.iter().map(from_runtime).collect(),
        },
        Rv::Closure(function, captures) => Value::Closure {
            function: *function,
            captures: captures.iter().map(from_runtime).collect(),
        },
    }
}

/// Run function `entry` on `arguments` with `fuel`, as `TargetSemantics.run`.
#[must_use]
pub fn run(program: &Program, fuel: u64, entry: u64, arguments: &[Value]) -> Outcome {
    let Some(values) = arguments
        .iter()
        .map(to_runtime)
        .collect::<Option<Vec<Rv>>>()
    else {
        return Outcome::Stuck;
    };
    let interp = Interp { program };
    let Some(function) = usize::try_from(entry)
        .ok()
        .and_then(|index| program.functions.get(index))
    else {
        return Outcome::Stuck;
    };
    let Some(env) = bind_all(&function.parameters, values, &None) else {
        return Outcome::Stuck;
    };
    match interp.eval(fuel, &env, &function.body) {
        Out::Value(value, steps) => Outcome::Value {
            value: from_runtime(&value),
            steps,
        },
        Out::Overflow(steps) => Outcome::Overflow { steps },
        Out::Stuck => Outcome::Stuck,
        Out::Exhausted => Outcome::Exhausted,
    }
}

#[cfg(test)]
mod tests {
    use super::{construct, destruct, primitive, weight, Out, Rv, Seq};
    use crate::calculus::{Prim, Shape};

    fn nat_list(items: std::ops::Range<u64>) -> Seq {
        items.map(Rv::Nat).collect()
    }

    fn consed(items: std::ops::Range<u64>, onto: Seq) -> Seq {
        items
            .rev()
            .fold(onto, |list, item| list.cons(Rv::Nat(item)))
    }

    fn value(outcome: Out) -> Rv {
        match outcome {
            Out::Value(value, _) => value,
            other => panic!("no value: {other:?}"),
        }
    }

    /// The evaluator keeps its own stack: a recursion 200,000 calls deep,
    /// not in tail position, is evaluated on a thread whose stack is
    /// 256 KiB, with the outcome and the steps the denotation gives
    /// (`sum-to`: 12 n + 4 steps).
    #[test]
    fn a_deep_recursion_needs_no_host_stack() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../compiler/fixtures/sum-to.json");
        let fixture: crate::calculus::Fixture =
            serde_json::from_slice(&std::fs::read(path).expect("the sum-to fixture"))
                .expect("a fixture");
        let depth: u64 = 200_000;
        let outcome = std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(move || {
                super::run(
                    &fixture.program,
                    u64::MAX,
                    fixture.entry,
                    &[crate::calculus::Value::Nat {
                        value: depth.to_string(),
                    }],
                )
            })
            .expect("a thread")
            .join()
            .expect("no overflow of the host stack");
        assert_eq!(
            outcome,
            crate::calculus::Outcome::Value {
                value: crate::calculus::Value::Nat {
                    value: (depth * (depth + 1) / 2).to_string(),
                },
                steps: 12 * depth + 4,
            }
        );
    }

    /// A list of cells over a run is the list a run alone is, to every
    /// operation that reads a list.
    #[test]
    fn cells_over_a_run_read_as_one_run() {
        let flat = nat_list(0..9);
        let mixed = consed(0..4, nat_list(4..9));
        assert_eq!(mixed, flat);
        assert_eq!(mixed.len(), 9);
        assert_eq!(format!("{mixed:?}"), format!("{flat:?}"));
        assert_eq!(
            weight(&Rv::List(mixed.clone())),
            weight(&Rv::List(flat.clone()))
        );
        for at in 0..11 {
            assert_eq!(mixed.get(at), flat.get(at), "item {at}");
        }
        for (start, count) in [(0, 9), (2, 4), (5, 3), (9, 0), (9, 1), (3, u64::MAX)] {
            let slice = |list: &Seq| {
                primitive(
                    &Prim::Slice,
                    &[Rv::List(list.clone()), Rv::Nat(start), Rv::Nat(count)],
                )
            };
            assert_eq!(slice(&mixed), slice(&flat), "slice {start} {count}");
        }
        let append = |left: &Seq, right: &Seq| {
            value(primitive(
                &Prim::Append,
                &[Rv::List(left.clone()), Rv::List(right.clone())],
            ))
        };
        assert_eq!(append(&mixed, &flat), append(&flat, &mixed));
        let (mut left, mut right) = (Rv::List(mixed), Rv::List(flat));
        while let Some(mut parts) = destruct(Shape::Cons, &left) {
            assert_eq!(Some(&parts), destruct(Shape::Cons, &right).as_ref());
            right = destruct(Shape::Cons, &right).expect("a cons").remove(1);
            left = parts.remove(1);
        }
        assert!(destruct(Shape::Nil, &left).is_some());
        assert!(destruct(Shape::Nil, &right).is_some());
    }

    /// Consing onto a list leaves it, and every other list that shares it,
    /// as it was.
    #[test]
    fn a_cons_changes_no_list_that_shares_its_tail() {
        let tail = consed(2..4, nat_list(4..6));
        let one = tail.cons(Rv::Nat(1));
        let other = tail.cons(Rv::Nat(7));
        assert_eq!(tail, nat_list(2..6));
        assert_eq!(one, nat_list(1..6));
        assert_eq!(other.get(0), Some(&Rv::Nat(7)));
        assert_eq!(other.get(1), Some(&Rv::Nat(2)));
    }

    /// A long list of cells is built in time linear in its length and
    /// released without recursing once per item, on a test's small stack.
    #[test]
    fn a_long_chain_of_cells_is_released_on_a_small_stack() {
        let mut list = Rv::List(Seq::from(Vec::new()));
        for item in 0..1_000_000 {
            list = value(construct(Shape::Cons, vec![Rv::Nat(item), list]));
        }
        let Rv::List(items) = &list else {
            panic!("a list")
        };
        let shared = items.clone();
        assert_eq!(shared.len(), 1_000_000);
        drop(list);
        assert_eq!(shared.get(999_999), Some(&Rv::Nat(0)));
        drop(shared);
    }
}
