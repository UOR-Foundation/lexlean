use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::sync::OnceLock;

pub fn run_nat(ops: Vec<(usize, usize, String)>) -> (Vec<Option<String>>, Vec<(usize, String)>) {
    let mut table: BTreeMap<usize, String> = BTreeMap::new();
    let mut seen = Vec::new();
    for (code, key, value) in ops {
        seen.push(table.get(&key).cloned());
        if code == 0 {
            table.insert(key, value);
        } else if code == 1 {
            table.remove(&key);
        }
    }
    (seen, table.into_iter().collect())
}

pub fn run_pair(ops: Vec<(usize, usize, usize, String)>) -> (Vec<Option<String>>, Vec<((usize, usize), String)>) {
    let mut table: BTreeMap<(usize, usize), String> = BTreeMap::new();
    let mut seen = Vec::new();
    for (code, a, b, value) in ops {
        seen.push(table.get(&(a, b)).cloned());
        if code == 0 {
            table.insert((a, b), value);
        } else if code == 1 {
            table.remove(&(a, b));
        }
    }
    (seen, table.into_iter().collect())
}

pub fn run_tail(ops: Vec<(usize, usize, String, String)>) -> (Vec<Option<String>>, Vec<((usize, String), String)>) {
    let mut table: BTreeMap<(usize, String), String> = BTreeMap::new();
    let mut seen = Vec::new();
    for (code, a, b, value) in ops {
        seen.push(table.get(&(a, b.clone())).cloned());
        if code == 0 {
            table.insert((a, b), value);
        } else if code == 1 {
            table.remove(&(a, b));
        }
    }
    (seen, table.into_iter().collect())
}

fn visit(xs: &[usize], depth: usize, f: &mut impl FnMut(usize)) {
    for x in xs {
        f(*x + depth);
    }
    if depth < 3 {
        visit(xs, depth + 1, f);
    }
}

pub fn count_over(xs: Vec<usize>, limit: usize) -> (usize, Vec<usize>) {
    let mut over = 0;
    let mut seen = Vec::new();
    visit(&xs, 0, &mut |v| {
        if v > limit {
            over += 1;
        }
        seen.push(v);
    });
    (over, seen)
}

pub fn combos(xs: Vec<usize>) -> (usize, Vec<usize>) {
    let mut count = 0;
    let mut out = Vec::new();
    for x in xs {
        let even: Option<usize> = if x % 2 == 0 { Some(x) } else { None };
        let y = even
            .map(|v| {
                count += 1;
                v * 2
            })
            .unwrap_or_else(|| {
                count += 10;
                x
            });
        let big: Result<usize, usize> = if x > 5 { Ok(y) } else { Err(y) };
        let z = match big.map_err(|e| {
            count += 100;
            e + 1
        }) {
            Ok(a) => a,
            Err(b) => b,
        };
        out.push(z);
    }
    (count, out)
}

pub fn ordering_probe(xs: Vec<(usize, String)>) -> (Vec<(usize, String)>, Option<(usize, String)>, Option<(usize, String)>, Vec<(usize, String)>) {
    let mut stable = xs.clone();
    stable.sort_by(|p, q| p.0.cmp(&q.0));
    let most = xs.iter().cloned().max_by_key(|p| p.0);
    let least = xs.iter().cloned().min_by_key(|p| p.0);
    let mut both = xs.clone();
    both.sort_by(|p, q| q.0.cmp(&p.0).then_with(|| p.1.cmp(&q.1)));
    (stable, most, least, both)
}

pub fn slices(xs: Vec<usize>, wrapped: Option<Vec<usize>>) -> (usize, usize, usize, usize) {
    let shape = match xs.as_slice() {
        [] => 0,
        [x] => 100 + x,
        [x, y] if x > y => 200 + x - y,
        [x, y, rest @ ..] => 300 + x + y + rest.len(),
        _ => 999,
    };
    let last = match xs.as_slice() {
        [.., last] => *last,
        [] => 7,
    };
    let inner = match &wrapped {
        Some(v) => match v.as_slice() {
            [a] => *a,
            [a, b, ..] => a + b,
            [] => 1,
        },
        None => 2,
    };
    let triple = [xs.len(), last, inner];
    let [p, q, r] = triple;
    (shape, last, inner, p + q * 10 + r * 100)
}

pub fn char_probe(s: String) -> (Vec<usize>, usize, usize, String, bool) {
    let starts: Vec<usize> = s.char_indices().map(|(i, _)| i).collect();
    let white = s.chars().filter(|c| c.is_whitespace()).count();
    let alpha = s.chars().filter(|c| c.is_ascii_alphabetic()).count();
    let mut masked = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            masked.push('#');
        } else {
            masked.push(c);
        }
    }
    let upper = match s.as_bytes().first() {
        Some(b) => *b == b'Q' || b.is_ascii_uppercase(),
        None => false,
    };
    (starts, white, alpha, masked, upper)
}

pub struct Counter {
    log: std::cell::RefCell<Vec<usize>>,
    total: std::cell::Cell<usize>,
}

impl Counter {
    fn note(&self, x: usize) {
        let mut log = self.log.borrow_mut();
        log.push(x);
        if x > 3 {
            log.push(x * 2);
        }
        self.total.set(self.total.get() + x);
    }
}

pub fn alias_probe(xs: Vec<usize>) -> (Vec<usize>, usize) {
    let counter = Counter { log: std::cell::RefCell::new(Vec::new()), total: std::cell::Cell::new(0) };
    for x in xs {
        counter.note(x);
    }
    let total = counter.total.get();
    let log = counter.log.borrow().clone();
    (log, total)
}

pub fn eager_probe(xs: Vec<usize>, limit: usize) -> (Option<usize>, Vec<usize>, Vec<usize>, Option<usize>, usize) {
    let mut seen = 0;
    let first = xs.iter().find_map(|x| {
        seen += 1;
        if *x > limit { Some(*x * 2) } else { None }
    });
    let mut kept = 0;
    let evens: Vec<usize> = xs.iter().copied().filter(|x| {
        kept += 1;
        x % 2 == 0
    }).collect();
    let mut total = 0;
    let halves: Vec<usize> = xs.iter().filter_map(|x| {
        total += *x;
        if *x % 2 == 0 { Some(*x / 2) } else { None }
    }).collect();
    let mut bumped = 0;
    let then = (xs.len() > 2).then(|| {
        bumped += 7;
        xs.len()
    });
    (first, evens, halves, then, seen * 1000000 + kept * 10000 + total * 100 + bumped)
}

pub fn named_probe(xs: Vec<usize>) -> (usize, usize, Option<usize>, usize, bool, usize) {
    let mut count = 0;
    let mut bump = |x: usize| {
        count += x;
    };
    bump(1);
    for x in xs.iter() {
        bump(*x);
    }
    let pick = |x: usize| -> usize {
        if x > 3 {
            return 100;
        }
        x
    };
    let mut picked = 0;
    for x in xs.iter() {
        picked += pick(*x);
    }
    let mut looked = 0;
    let found = xs.iter().copied().find(|x| {
        looked += 1;
        *x > 4
    });
    let mut steps = 0;
    let folded = xs.iter().fold(0, |acc, x| {
        steps += 1;
        if *x == 0 {
            return acc;
        }
        acc * 2 + *x
    });
    let small = xs.iter().all(|x| {
        if *x > 7 {
            return false;
        }
        *x != 5
    });
    let first_big: Result<usize, usize> = xs.first().copied().ok_or(0).and_then(|x| {
        if x > 5 {
            return Err(x);
        }
        Ok(x + 1)
    });
    let coded = match first_big {
        Ok(v) => v,
        Err(e) => 1000 + e,
    };
    (count, picked, found, folded * 1000 + steps * 100 + looked, small, coded)
}

pub fn shadow_probe(xs: Vec<usize>, wrapped: Option<Vec<usize>>) -> (usize, Vec<usize>, usize, usize) {
    let mut v = xs.clone();
    let mut n = 0;
    if xs.len() > 1 {
        let mut v = Vec::new();
        v.push(9);
        n = v.len();
    }
    let mut total = 0;
    for x in xs.iter() {
        let mut total = *x;
        total += 1;
        n += total;
    }
    total += v.len();
    v.push(n);
    let mut wrapped = wrapped;
    let inner = if let Some(mut wrapped) = wrapped.clone() {
        wrapped.push(1);
        wrapped.len()
    } else {
        0
    };
    n += inner;
    let n = n + 1;
    let shown = format!("{n}{total}");
    (n, v, total + wrapped.map_or(0, |w| w.len()), shown.len())
}

pub fn index_probe(keys: Vec<String>, at: usize) -> (usize, bool, bool) {
    let mut table: BTreeMap<String, usize> = BTreeMap::new();
    for (i, key) in keys.iter().enumerate() {
        table.insert(key.clone(), i);
    }
    let first = if keys.is_empty() { 0 } else { table[&keys[at % keys.len()]] };
    let sorted = keys.windows(2).all(|pair| pair[0] <= pair[1]);
    let clash = keys.windows(2).any(|pair| pair[0] >= pair[1]);
    (first, sorted, clash)
}

pub fn entry_probe(words: Vec<String>) -> (Vec<(String, usize)>, Vec<(String, Vec<usize>)>, usize) {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut places: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut firsts: BTreeMap<String, usize> = BTreeMap::new();
    for (i, word) in words.iter().enumerate() {
        *counts.entry(word.clone()).or_insert(0) += 1;
        places.entry(word.clone()).or_default().push(i);
        firsts.entry(word.clone()).or_insert(i);
    }
    let total = firsts.values().copied().sum::<usize>();
    (counts.into_iter().collect(), places.into_iter().collect(), total)
}

pub fn map_probe(pairs: Vec<(String, usize)>, more: Vec<(String, usize)>, ask: String) -> (Vec<(String, usize)>, Option<(String, usize)>) {
    let mut table: BTreeMap<String, usize> = BTreeMap::new();
    for (key, value) in pairs.iter() {
        table.insert(key.clone(), *value);
    }
    table.extend(more.iter().map(|(key, value)| (key.clone(), *value + 100)));
    let found = table.get_key_value(&ask).map(|(key, value)| (key.clone(), *value));
    (table.into_iter().collect(), found)
}

fn write_all(out: &mut String, parts: &[String]) -> std::fmt::Result {
    use std::fmt::Write;
    for part in parts {
        out.write_str(part)?;
        out.write_char('|')?;
    }
    Ok(())
}

pub fn write_probe(parts: Vec<String>) -> (String, bool) {
    let mut out = String::from(">");
    let ok = write_all(&mut out, &parts).is_ok();
    (out, ok)
}

pub enum Shape {
    Leaf(usize),
    Pair(Box<Shape>, Box<Shape>),
    Many(Vec<Shape>),
}

impl std::fmt::Display for Shape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Shape::Leaf(n) => write!(f, "{n}"),
            Shape::Pair(a, b) => write!(f, "({a} {b})"),
            Shape::Many(items) => {
                f.write_str("[")?;
                for item in items {
                    write!(f, "{item};")?;
                }
                f.write_str("]")
            }
        }
    }
}

fn shape_of(codes: &[usize], depth: usize) -> Shape {
    match codes {
        [] => Shape::Leaf(depth),
        [x] => Shape::Leaf(*x),
        [x, rest @ ..] => {
            if x % 3 == 0 && depth < 4 {
                Shape::Pair(Box::new(Shape::Leaf(*x)), Box::new(shape_of(rest, depth + 1)))
            } else if x % 3 == 1 && depth < 4 {
                Shape::Many(vec![shape_of(rest, depth + 1), Shape::Leaf(*x)])
            } else {
                shape_of(rest, depth + 1)
            }
        }
    }
}

pub fn display_probe(codes: Vec<usize>) -> String {
    shape_of(&codes, 0).to_string()
}

fn grow(v: &mut Vec<usize>) -> Vec<usize> {
    v.push(v.len());
    v.clone()
}

/// `w` is made by a call that borrows `v` mutably, and is a value of its own: its type says so, where its syntax
/// does not. A write to it is no write to `v`. Only the front end from rustc's tree knows the type, so only it
/// translates this function (probe/run.py).
pub fn typed_probe(xs: Vec<usize>) -> (usize, Vec<usize>, Vec<usize>) {
    let mut v = xs;
    let mut w = grow(&mut v);
    w.push(7);
    let n = w.len() + v.len();
    (n, v, w)
}

fn early(v: &mut Vec<usize>, limit: usize) -> usize {
    for x in v.iter_mut() {
        if *x > limit {
            *x = limit;
            return 1;
        }
        *x += 10;
    }
    0
}

/// writes through a `&mut` to an element (writeback.py): a `for` over `&mut v` and over `iter_mut()`, with a `break`,
/// a `continue` and a `return` leaving the body after a write, and `last_mut()` in an `if let`, with and without the
/// element there.
pub fn writeback_probe(xs: Vec<usize>, stop: usize) -> (Vec<usize>, Vec<Vec<usize>>, usize, Vec<usize>, usize) {
    let mut v = xs.clone();
    let mut rows: Vec<Vec<usize>> = Vec::new();
    let mut seen = 0;
    for x in &mut v {
        if *x == stop {
            *x = 100;
            break;
        }
        if *x % 2 == 0 {
            *x += 1;
            continue;
        }
        *x = *x * 2;
        seen += 1;
    }
    for x in xs.iter() {
        if *x > 5 {
            rows.push(Vec::new());
        }
        if let Some(last) = rows.last_mut() {
            last.push(*x);
            if *x == 3 {
                continue;
            }
            last.push(0);
        } else {
            seen += 100;
        }
    }
    for row in rows.iter_mut() {
        row.push(seen);
    }
    let mut w = xs.clone();
    let hit = early(&mut w, stop);
    (v, rows, seen, w, hit)
}

/// a map extended by a hash map given whole: the hash map's order cannot be seen, since its keys are distinct and
/// the insertions commute; a later value replaces the one held.
pub fn extend_probe(ps: Vec<(String, usize)>, more: Vec<(String, usize)>) -> Vec<(String, usize)> {
    let mut base: BTreeMap<String, usize> = BTreeMap::new();
    for (k, v) in ps {
        base.insert(k, v);
    }
    let mut extra: HashMap<String, usize> = HashMap::new();
    for (k, v) in more {
        extra.insert(k, v);
    }
    base.extend(extra);
    base.into_iter().collect()
}

/// a collected `map` whose closure writes what it captures, inside another: each is a loop with a list of its own.
pub fn nested_collect_probe(rows: Vec<Vec<usize>>) -> (Vec<Vec<usize>>, usize) {
    let mut count = 0;
    let out: Vec<Vec<usize>> = rows
        .iter()
        .map(|row| {
            count += 1;
            row.iter()
                .map(|x| {
                    count += *x;
                    *x + count
                })
                .collect()
        })
        .collect();
    (out, count)
}

fn squares() -> &'static Vec<usize> {
    static TABLE: OnceLock<Vec<usize>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut made = Vec::new();
        for i in 0..5 {
            made.push(i * i);
        }
        made
    })
}

/// a value computed once (once.py): the closure reads nothing of its function, so the cell is the value.
pub fn once_probe(n: usize) -> usize {
    let table = squares();
    table[n % 5] + table.len()
}

pub struct Failure {
    pub code: usize,
    pub reason: String,
}

impl From<String> for Failure {
    fn from(reason: String) -> Self {
        Self { code: 7, reason }
    }
}

fn bounded(n: usize) -> Result<usize, String> {
    if n > 3 {
        Err(format!("big {n}"))
    } else {
        Ok(n + 1)
    }
}

fn doubled(n: usize) -> Result<usize, Failure> {
    let a = bounded(n)?;
    Ok(a * 2)
}

/// `?` on an error of another type: the error goes through the crate's own `From` impl.
pub fn convert_probe(n: usize) -> (usize, usize, String) {
    match doubled(n) {
        Ok(v) => (v, 0, String::new()),
        Err(f) => (0, f.code, f.reason),
    }
}

pub const LARGE: u64 = 1 << 32;

fn labelled(message: impl std::fmt::Display) -> String {
    format!("label: {message}")
}

/// a shift of two literals, in a constant and in an expression, and a parameter written `impl Display`, given a
/// string by one call and a number by another.
pub fn shift_probe(n: u64) -> (u64, String, String) {
    (n + (48 << 10) + LARGE, labelled("x"), labelled(n))
}

fn lengths(ps: &[(String, usize)]) -> BTreeMap<String, usize> {
    ps.iter().map(|p| (p.0.clone(), p.0.len())).collect()
}

/// pairs collected into a map, as a function's result and under a `let` with the map's type: a later pair replaces
/// an earlier one of its key.
pub fn collect_map_probe(ps: Vec<(String, usize)>) -> (Vec<(String, usize)>, usize) {
    let m: BTreeMap<String, usize> = ps.iter().map(|p| (p.0.clone(), p.1 + 1)).collect();
    let n = lengths(&ps).len();
    (m.into_iter().collect(), n)
}

/// a `char` cast to its code point (one to four bytes of UTF-8), a range used as an iterator (`rev`, `filter`,
/// `chain`), and an iterator of one item.
pub fn range_probe(s: String, n: usize) -> (Vec<u32>, Vec<usize>, Vec<usize>, Vec<usize>) {
    let codes: Vec<u32> = s.chars().map(|c| c as u32).collect();
    let down: Vec<usize> = (0..n).rev().collect();
    let tail: Vec<usize> = (1..=n).chain(std::iter::once(99)).collect();
    let evens: Vec<usize> = (0..n).filter(|x| x % 2 == 0).collect();
    (codes, down, tail, evens)
}

fn signed(negative: bool, magnitude: u64) -> i128 {
    if negative {
        -(magnitude as i128)
    } else {
        magnitude as i128
    }
}

/// the operations whose result depends on the integer's width: saturating and checked arithmetic at `u64`, `u32`
/// and `u8`, a cast to a narrower type, and a checked conversion to one.
fn width_probe(a: u64, b: u32, c: u8) -> Vec<u64> {
    let mut out: Vec<u64> = Vec::new();
    out.push(a.saturating_add(a));
    out.push(a.saturating_mul(3));
    out.push(match a.checked_add(a) {
        Some(v) => v,
        None => 7,
    });
    out.push(match a.checked_mul(a) {
        Some(v) => v,
        None => 9,
    });
    out.push(b.saturating_add(b) as u64);
    out.push(c.saturating_mul(c) as u64);
    out.push((a as u32) as u64);
    out.push((a as u8) as u64);
    out.push(match u32::try_from(a) {
        Ok(v) => v as u64,
        Err(_) => 11,
    });
    out
}

/// arithmetic on i128, of either sign: sum, difference, product, quotient and remainder (both toward zero), the
/// Euclidean remainder, a shift, and the text of each.
pub fn wide_probe(na: bool, x: u64, nb: bool, y: u64, bits: u32) -> String {
    let a = signed(na, x);
    let b = signed(nb, y);
    let modulus = 1_i128 << bits;
    let annotated: i128 = 1 << bits;
    // an unsigned number as an i64: a failure past i64::MAX
    let fits: usize = match i64::try_from(x) {
        Ok(_) => 1,
        Err(_) => 0,
    };
    let widths: Vec<String> = width_probe(x, (y % 4294967296) as u32, (bits % 256) as u8).iter().map(|v| v.to_string()).collect();
    format!("{};{};{};{};{};{};{};{};{};{}", a + b, a - b, a * b, a / b, a % b, a.rem_euclid(b), modulus - a, annotated - a, fits, widths.join(","))
}

/// numbers in hexadecimal of either case and padded with zeros to a width, and a code point so written.
pub fn hex_probe(n: usize, s: String) -> String {
    let codes: Vec<String> = s.chars().map(|c| format!("\\u{:04x}", c as u32)).collect();
    // a character from its code point: one to four bytes, none for a surrogate or past U+10FFFF
    let mut made = String::new();
    for code in vec![n % 70000, n % 4096 + 55296, (n % 4096) * 300] {
        match char::from_u32(code as u32) {
            Some(c) => made.push(c),
            None => made.push('!'),
        }
    }
    // an unsigned number read in hexadecimal: an optional `+`, either case, a failure past the type or on a bad digit
    let mut parsed = String::new();
    for t in vec![format!("{:x}", n), format!("+{:X}", n % 300), format!("{:x}g", n % 16), String::new()] {
        match u8::from_str_radix(&t, 16) {
            Ok(v) => parsed.push_str(&v.to_string()),
            Err(_) => parsed.push('e'),
        }
        parsed.push(',');
    }
    // braces written beside a placeholder: `{{{}}}` is a brace, the value, a brace
    format!("{:04X}|{:04x}|{n:02x}|{:x}|{n:03}|{}|{}|{{{}}}", n, n, n, codes.join(""), made, parsed)
}

pub enum Nest {
    Pi { binders: Vec<usize>, body: Box<Nest> },
    Leaf(usize),
}

fn nest(xs: &[usize], depth: usize) -> Nest {
    if depth == 0 {
        return Nest::Leaf(xs.len());
    }
    Nest::Pi { binders: xs.iter().map(|x| x + depth).collect(), body: Box::new(nest(xs, depth - 1)) }
}

fn flatten(ty: Nest) -> (Vec<usize>, usize) {
    let mut binders = Vec::new();
    let mut probe = ty;
    loop {
        match probe {
            Nest::Pi { binders: group, body } => {
                binders.extend(group);
                probe = *body;
            }
            Nest::Leaf(n) => return (binders, n),
        }
    }
}

#[derive(Default)]
pub struct Seen {
    pub seen: Vec<usize>,
}

fn noted(a: usize, b: usize, seen: &mut Seen) -> bool {
    seen.seen.push(a);
    seen.seen.len() == 1 && a == b
}

fn zipped(ps: &[String], args: &[usize]) -> Result<BTreeMap<String, usize>, String> {
    if ps.len() != args.len() {
        return Err(format!("{} and {}", ps.len(), args.len()));
    }
    Ok(ps.iter().cloned().zip(args.iter().cloned()).collect())
}

/// a `loop` left only by `return`, a write into a temporary the call drops (`&mut Seen::default()`), and
/// `Ok(pairs.collect())` into a map.
pub fn loop_probe(xs: Vec<usize>, depth: usize, names: Vec<String>) -> (Vec<usize>, usize, bool, Vec<(String, usize)>, String) {
    let (binders, leaf) = flatten(nest(&xs, depth));
    let same = noted(depth, depth, &mut Seen::default());
    match zipped(&names, &xs) {
        Ok(m) => (binders, leaf, same, m.into_iter().collect(), String::new()),
        Err(e) => (binders, leaf, same, Vec::new(), e),
    }
}

/// a set iterated: in its own order, whatever the order of insertion, for strings, numbers and pairs, by `for` and
/// by `iter()`.
pub fn set_probe(ws: Vec<String>, xs: Vec<usize>) -> (Vec<String>, Vec<usize>, Vec<(usize, String)>) {
    let mut words: BTreeSet<String> = BTreeSet::new();
    for w in ws.iter() {
        words.insert(w.clone());
    }
    let mut seen: Vec<String> = Vec::new();
    for w in &words {
        seen.push(w.clone());
    }
    let mut nums: BTreeSet<usize> = BTreeSet::new();
    for x in xs.iter() {
        nums.insert(*x);
    }
    let mut pairs: BTreeSet<(usize, String)> = BTreeSet::new();
    for (x, w) in xs.iter().zip(ws.iter()) {
        pairs.insert((*x, w.clone()));
    }
    (seen, nums.iter().copied().collect(), pairs.into_iter().collect())
}

/// `if let Some(x) = m.get_mut(k)` on a map and on a list, with a key that is there and one that is not, and an
/// early `return` after a write.
pub fn getmut_probe(ws: Vec<String>, xs: Vec<usize>, at: usize) -> (Vec<(String, usize)>, Vec<usize>, usize) {
    let mut m: BTreeMap<String, usize> = BTreeMap::new();
    for w in ws.iter() {
        if w.len() > 1 {
            m.insert(w.clone(), 0);
        }
    }
    for w in ws.iter() {
        if let Some(n) = m.get_mut(w) {
            *n += w.len();
        }
    }
    let mut v = xs.clone();
    if let Some(y) = v.get_mut(at) {
        *y = *y * 10;
        if *y > 50 {
            return (m.into_iter().collect(), v, 1);
        }
        *y += 1;
    }
    (m.into_iter().collect(), v, 0)
}

/// rsplit by patterns that overlap themselves and do not, a bool and a char as numbers, a bool shown, a set from an
/// array, and standard types named by their full path.
pub fn misc_probe(s: String, b: bool, c: String) -> (Vec<String>, Vec<String>, Vec<String>, u64, u32, String, usize) {
    let by_colons: Vec<String> = s.rsplit("::").map(|p| p.to_string()).collect();
    let by_aa: Vec<String> = s.rsplit("aa").map(|p| p.to_string()).collect();
    let by_comma: Vec<String> = s.rsplit(",").map(|p| p.to_string()).collect();
    let first = c.chars().next().unwrap_or('x');
    let set = std::collections::BTreeSet::from([s.clone(), c.clone(), s.clone()]);
    let m: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    (by_colons, by_aa, by_comma, u64::from(b), u32::from(first), format!("{b}"), set.len() + m.len())
}

fn half(x: usize) -> Option<usize> {
    if x % 2 == 0 {
        Some(x / 2)
    } else {
        None
    }
}

/// closures with their own exits in positions with no function to return from: `?` in filter_map, a loop and a
/// `return` in map, and a `return` in any.
pub fn closure_exit_probe(rows: Vec<Vec<usize>>) -> (Vec<usize>, Vec<usize>, bool) {
    let halves: Vec<usize> = rows
        .iter()
        .filter_map(|row| {
            let first = row.first()?;
            let h = half(*first)?;
            Some(h + row.len())
        })
        .collect();
    let capped: Vec<usize> = rows
        .iter()
        .map(|row| {
            let mut total = 0;
            for x in row {
                total += x;
                if total > 12 {
                    return 12;
                }
            }
            total
        })
        .collect();
    let any_big = rows.iter().any(|row| {
        for x in row {
            if *x > 7 {
                return true;
            }
        }
        false
    });
    (halves, capped, any_big)
}

pub const SORTED_WORDS: &[&str] = &["a", "abc", "b", "do", "fun", "z"];

/// a binary search on a constant, literal and sorted: whether it finds the item, either way round.
pub fn search_probe(w: String) -> (bool, bool) {
    (SORTED_WORDS.binary_search(&w.as_str()).is_ok(), SORTED_WORDS.binary_search(&w.as_str()).is_err())
}

#[derive(Clone, Copy)]
pub enum Tagged {
    Eq,
    ExistsUnique,
}

impl Tagged {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::ExistsUnique => "exists-unique",
        }
    }
}

/// a method of the crate's own type named as a standard one (`as_str`) is the crate's.
pub fn tag_probe(b: bool) -> String {
    let t = if b { Tagged::Eq } else { Tagged::ExistsUnique };
    format!("core::{}", t.as_str())
}

/// a number type's method named as a function, folded.
pub fn fold_probe(xs: Vec<u64>) -> (u64, u64, u64) {
    (xs.iter().copied().fold(1, u64::saturating_add), xs.iter().copied().fold(0, u64::max), xs.iter().copied().fold(99, u64::min))
}

pub enum Bound {
    Var(String),
    Bind(String, Box<Bound>),
    Pair(Box<Bound>, Box<Bound>),
}

fn build_bound(xs: &[usize], depth: usize) -> Bound {
    match xs {
        [] => Bound::Var(format!("v{}", depth % 3)),
        [x, rest @ ..] => {
            let name = format!("v{}", (x / 3) % 3);
            if x % 3 == 0 {
                Bound::Bind(name, Box::new(build_bound(rest, depth + 1)))
            } else if x % 3 == 1 {
                Bound::Pair(Box::new(Bound::Var(name)), Box::new(build_bound(rest, depth + 1)))
            } else {
                Bound::Pair(Box::new(build_bound(rest, depth + 1)), Box::new(Bound::Var(name)))
            }
        }
    }
}

fn free_in(t: &Bound, bound: &mut BTreeSet<String>, out: &mut BTreeSet<String>) {
    // the names newly bound, by a filter that writes the set and is followed by `cloned` before `collect`
    let scoped = |names: &[String], inner: &Bound, bound: &mut BTreeSet<String>, out: &mut BTreeSet<String>| {
        let added: Vec<String> = names
            .iter()
            .filter(|name| bound.insert((*name).clone()))
            .cloned()
            .collect();
        free_in(inner, bound, out);
        for name in added {
            bound.remove(&name);
        }
    };
    match t {
        Bound::Var(n) => {
            if !bound.contains(n) {
                out.insert(n.clone());
            }
        }
        Bound::Bind(n, body) => scoped(std::slice::from_ref(n), body, bound, out),
        Bound::Pair(a, b) => {
            free_in(a, bound, out);
            free_in(b, bound, out);
        }
    }
}

/// a local closure whose `&mut` parameters are the caller's sets, called with them, inside a recursion.
pub fn free_probe(xs: Vec<usize>) -> Vec<String> {
    let mut bound = BTreeSet::new();
    let mut out = BTreeSet::new();
    free_in(&build_bound(&xs, 0), &mut bound, &mut out);
    out.into_iter().collect()
}

/// a local closure's `&mut` parameter given `&mut v`: the writes reach `v` (the translator before this probe gave
/// back `v` unchanged).
pub fn closure_mut_probe(xs: Vec<usize>) -> Vec<usize> {
    let mut v = xs.clone();
    let push = |t: &mut Vec<usize>, x: usize| {
        t.push(x);
    };
    push(&mut v, 1);
    push(&mut v, xs.len());
    push(&mut v, tone_weight(&xs));
    push(&mut v, tone_mix(&xs));
    v
}

/// an enum and a struct declared inside the function: types of its module that only it names, the enum compared by
/// the equality it derives.
fn local_kind(xs: &[usize]) -> usize {
    #[derive(PartialEq)]
    enum Phase {
        Odd,
        Even(usize),
    }
    struct Count {
        odd: usize,
        even: usize,
    }
    let mut count = Count { odd: 0, even: 0 };
    for x in xs {
        let phase = if *x % 2 == 0 { Phase::Even(*x) } else { Phase::Odd };
        if phase == Phase::Odd {
            count.odd += 1;
        }
        match phase {
            Phase::Odd => {}
            Phase::Even(n) => {
                count.even += n;
            }
        }
    }
    count.odd * 100 + count.even
}

struct Stack {
    head: usize,
    items: Vec<usize>,
}

/// locals that take a value from a parameter and are then changed: the local alone changes, since nothing binds it
/// to the parameter's part (no `&mut`, no borrow, no cell).
fn stack_sum(stack: Stack, carried: &mut Vec<usize>) -> usize {
    let mut term = stack.head;
    let mut own = stack.items;
    own.push(term);
    for x in carried.iter() {
        term = term + *x;
    }
    carried.push(term);
    term + own.len()
}

fn twice<F: Fn(usize) -> usize>(f: F, x: usize) -> usize {
    f(f(x))
}

struct Ledger {
    seen: Vec<usize>,
}

impl Ledger {
    /// a reader that shares its name with a mutating method of other types
    fn insert(&self, x: usize) -> usize {
        self.seen.len() + x
    }
}

fn ledger_of(xs: &[usize]) -> Ledger {
    Ledger { seen: xs.to_vec() }
}

/// a `&` parameter of a type with no cell in it, read by a method named as a mutation is: nothing can change behind
/// it, so it is not handed back, and a temporary may be given for it.
fn tally(ledger: &Ledger, x: usize) -> usize {
    ledger.insert(x)
}

/// a string emptied, white space trimmed from the start, a set's difference and intersection, a closure whose written
/// result is a set, and a function given to a generic function.
fn tone_sets(xs: &[usize]) -> usize {
    // a string emptied; white space trimmed from the start; a set's difference and intersection, in order
    let mut label = String::from("abc");
    label.clear();
    label.push_str("x");
    let mut extra = label.len() + "  \t pad ".trim_start().len();
    let mut evens: BTreeSet<usize> = BTreeSet::new();
    let mut small: BTreeSet<usize> = BTreeSet::new();
    for x in xs {
        if *x % 2 == 0 {
            evens.insert(*x);
        }
        if *x < 6 {
            small.insert(*x);
        }
    }
    for x in evens.difference(&small) {
        extra = extra * 2 + *x;
    }
    for x in evens.intersection(&small) {
        extra = extra * 2 + *x + 1;
    }
    // an item removed from a set where the item is no variable (a field of a pair)
    let pair = (4usize, 1usize);
    if small.remove(&pair.0) {
        extra += 50;
    }
    extra += small.len();
    for d in doubled_all(xs) {
        extra += d;
    }
    // a closure whose written result is a set; a function given to a generic function
    let thirds = |rows: &[usize]| -> BTreeSet<_> { rows.iter().map(|r| *r % 3).collect() };
    extra += thirds(xs).len() + twice(|v| v + 3, xs.len());
    // the same generic function called again, after the first call: no call of itself
    extra += twice(|v| v * 2, 5);
    extra
}

// The compiler's crate has these two modules the same way: generated, and included, so that neither is source
// the translator reads. `embedded` is what build.rs writes; `blake3_package` is the standard library's export.
mod embedded {
    include!("embedded.in");
}

mod blake3_package {
    include!("../../../crates/lexlean/blake3_package.rs");
}

/// a function nested in a function and named as a value, where the caller maps with it.
fn doubled_all(xs: &[usize]) -> Vec<usize> {
    fn twice_it(x: &usize) -> usize {
        *x * 2
    }
    xs.iter().map(twice_it).collect()
}

fn checked_row(n: usize) -> Result<Vec<usize>, String> {
    if n > 9 {
        Err("big".to_string())
    } else {
        Ok(vec![n, n + 1])
    }
}

/// a `for` whose iterated value is made with `?`, inside another loop: the `?` leaves the function, with either
/// loop's state.
fn staged(xs: &[usize]) -> Result<usize, String> {
    let mut total = 0;
    let mut next = 0;
    while next < xs.len() {
        for x in checked_row(xs[next])? {
            total += x;
        }
        next += 1;
    }
    Ok(total)
}

fn made_table() -> Vec<usize> {
    vec![7, 11, 13]
}

/// a cell initialized by a function named, not by a closure: the function called where the cell is read.
fn table_at(at: usize) -> usize {
    static TABLE: OnceLock<Vec<usize>> = OnceLock::new();
    TABLE.get_or_init(made_table)[at % 3]
}

/// the build's constant, and the κ-label of the standard library's BLAKE3 by the package that exports it.
fn boundary_probe(message: &[u8]) -> Vec<u8> {
    let label = blake3_package::run(blake3_package::Bytes::lit(message)).expect("a message of this length");
    let mut out: Vec<u8> = label.octets().try_into().expect("a label");
    if crate::embedded::PRODUCTION_DATA {
        out.push(43);
    }
    out
}

/// `..` in a tuple pattern, locals that take a value from a parameter, and a range drained from a vector.
fn tone_tail(xs: &[usize]) -> usize {
    let mut extra = 0;
    // `..` in a tuple pattern: the elements it leaves out, in a closure's parameter and in a match
    let quads: Vec<(usize, usize, usize, usize)> = vec![(xs.len(), 1, 2, 3)];
    if quads.iter().any(|(count, ..)| *count == xs.len()) {
        extra += 11;
    }
    match quads[0] {
        (0, ..) => {
            extra += 1;
        }
        (_, .., last) => {
            extra += last;
        }
    }
    // the κ-label of the empty message (tests/kappa/vectors.json), and the build's constant
    let label = boundary_probe(&[]);
    extra += label.len();
    for (at, byte) in label.iter().enumerate() {
        extra += (*byte as usize) * (at + 1);
    }
    extra += table_at(xs.len());
    extra += match staged(xs) {
        Ok(total) => total,
        Err(_) => 500,
    };
    let mut carried = vec![1usize, 2];
    extra += stack_sum(Stack { head: xs.len(), items: xs.to_vec() }, &mut carried) + carried.len();
    // a range drained from a vector: what leaves it, and what stays
    let mut pool = xs.to_vec();
    if pool.len() >= 2 {
        let mid: Vec<usize> = pool.drain(1..2).collect();
        let rest: Vec<usize> = pool.drain(1..).collect();
        extra += mid[0] + rest.len() * 3 + pool.len() * 7;
    }
    extra
}

/// a name a block brings in (`use shapes::Tone as T;`), a type written as a path, a `for` over a map itself, a list of
/// sets flattened, `is_ok_and`, `copy_from_slice`, and `append`.
fn tone_mix(xs: &[usize]) -> usize {
    use shapes::Tone as T;
    let first: self::shapes::Tone = if xs.len() > 2 { T::High(xs.len()) } else { T::Low };
    let mut total = match first {
        T::Low => 1,
        T::High(n) => n + 2,
    };
    let mut by_value: BTreeMap<usize, usize> = BTreeMap::new();
    for x in xs {
        by_value.insert(*x, *x * 3);
    }
    for (k, v) in &by_value {
        total = total * 7 + *k + *v;
    }
    let mut low: BTreeSet<usize> = BTreeSet::new();
    let mut high: BTreeSet<usize> = BTreeSet::new();
    for x in xs {
        if *x < 5 {
            low.insert(*x);
        } else {
            high.insert(*x);
        }
    }
    let sets = vec![high, low];
    let flat: Vec<usize> = sets.iter().flatten().cloned().collect();
    for x in flat.iter() {
        total = total * 3 + *x;
    }
    if u8::from_str_radix("ff", 16).is_ok_and(|v| v > 200) {
        total += 1000;
    }
    let mut front = xs.to_vec();
    let mut back = xs.to_vec();
    back.reverse();
    if front.len() == back.len() {
        front.copy_from_slice(&back);
    }
    front.append(&mut back);
    total + front.len() * 10 + back.len() + front.first().copied().unwrap_or(77) + tally(&ledger_of(xs), 3) + local_kind(xs) + tone_sets(xs) + tone_tail(xs)
}

mod shapes {
    pub enum Tone {
        Low,
        High(usize),
    }
}

mod counts {
    pub type Tone = usize;

    pub fn bump(t: Tone) -> Tone {
        t + 1
    }
}

use shapes::Tone;

/// a function nested in a function names a type by its module's import: that type, and not an alias of the same name
/// in another module (the loader left a nested function's names unresolved, and the alias was read for the enum).
fn tone_weight(xs: &[usize]) -> usize {
    fn weigh(t: &Tone) -> usize {
        match t {
            Tone::Low => 1,
            Tone::High(n) => *n + 2,
        }
    }
    let mut total = 0;
    for x in xs {
        let t = if *x % 2 == 0 { Tone::Low } else { Tone::High(*x) };
        total += weigh(&t);
    }
    // a type left to inference: `Vec<_>`
    let doubled: Vec<_> = xs.iter().map(|x| *x * 2).collect();
    total + counts::bump(0) + doubled.len()
}

/// characters collected into a String, slices of exactly two (the remainder dropped), and a set kept by a test.
struct Shelf {
    by_name: BTreeMap<String, usize>,
}

enum Held {
    Map(BTreeMap<String, usize>),
}

/// pairs collected into a map that is a struct's field, and into one that is a variant's: each read back in the
/// map's own order, a repeated key held once.
fn shelf_total(by_name: &BTreeMap<String, usize>) -> usize {
    let mut total = 0;
    for (_, v) in by_name.iter() {
        total += *v;
    }
    total
}

/// a map the function writes: its parameter is handed back to the caller.
fn shelf_grown(by_name: &mut BTreeMap<String, usize>) -> usize {
    by_name.insert("z".to_string(), 0);
    by_name.len()
}

fn shelf_keys(ws: &[String]) -> Vec<String> {
    let shelf = Shelf { by_name: ws.iter().map(|w| (w.clone(), w.len())).collect() };
    let held = Held::Map(ws.iter().map(|w| (w.clone(), w.len() + 1)).collect());
    let mut out: Vec<String> = Vec::new();
    for (k, v) in shelf.by_name.iter() {
        out.push(format!("{}{}", k, v));
    }
    match held {
        Held::Map(m) => {
            for (k, v) in m.iter() {
                out.push(format!("{}{}", k, v));
            }
        }
    }
    // pairs collected with no type written: the function they are passed to takes a map
    let pairs = ws.iter().map(|w| (w.clone(), w.len())).collect();
    out.push(format!("t{}", shelf_total(&pairs)));
    // the same given as `&mut ….collect()`: a temporary, which nothing reads after the call
    out.push(format!("g{}", shelf_grown(&mut ws.iter().map(|w| (w.clone(), w.len())).collect())));
    out
}

pub fn chunk_probe(name: String, xs: Vec<usize>, keep: Vec<String>) -> (String, Vec<usize>, Vec<String>) {
    let tail = format!("_y{}", name.chars().skip(2).collect::<String>());
    let mut pairs: Vec<usize> = xs.chunks_exact(2).map(|c| c[0] * 10 + c[1]).collect();
    // chunks keeps the short last slice; div_ceil rounds a quotient up; reverse turns a vector in place
    for c in xs.chunks(3) {
        pairs.push(c.len() * 100 + (c[0] + 7).div_ceil(c.len()));
    }
    let mut back = xs.clone();
    back.reverse();
    pairs.extend(back);
    // split_off keeps the front and gives the rest; from_ref is the slice of one item
    let mut front = xs.clone();
    let rest = if front.len() >= 2 { front.split_off(2) } else { Vec::new() };
    let kept = front.len();
    let single = std::slice::from_ref(&kept);
    pairs.push(single.len() * 10 + single[0]);
    pairs.extend(rest);
    let mut set: BTreeSet<String> = BTreeSet::new();
    for w in name.split('a') {
        set.insert(w.to_string());
    }
    set.retain(|w| keep.contains(w));
    let mut words: Vec<String> = set.into_iter().collect();
    words.extend(shelf_keys(&keep));
    // from_utf8 of a prefix of the name's bytes, which may end inside a character
    let cut = xs.len().min(name.len());
    match std::str::from_utf8(&name.as_bytes()[..cut]) {
        Ok(text) => words.push(format!("ok{}", text)),
        Err(_) => words.push("bad".to_string()),
    }
    (tail, pairs, words)
}

fn checked(n: usize) -> Result<usize, Failure> {
    if n > 3 {
        return Err(format!("big {n}").into());
    }
    if n == 0 {
        Err("zero".to_string().into())
    } else {
        Ok(n)
    }
}

/// `Err(x.into())` in a return and as a function's last value: the error goes through the crate's `From` impl.
pub fn into_probe(n: usize) -> (usize, usize, String) {
    match checked(n) {
        Ok(v) => (v, 0, String::new()),
        Err(f) => (0, f.code, f.reason),
    }
}
