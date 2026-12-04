//! The imperative core (Phase 1 spike; design note `imperative-core-design.md`).
//!
//! One lowering from a calculus program to a language-neutral imperative
//! form: every operand an atom (A-normal form), closures as tagged records
//! applied through one dispatcher per function type, the overflow failure
//! typing decided once and marked on every site that can fail, and a function
//! whose self calls are all tail calls as a loop over its parameters. Every
//! language prints from this form; none repeats these decisions.
//!
//! `run` is the core's reference interpreter. It shares the calculus
//! interpreter's primitives, constructors and destructors, so a disagreement
//! between the two is a lowering defect, never a primitive one.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::Serialize;

use super::check::{primitive_type, Checker};
use super::interp::{self, Out, Rv};
use super::{Adt, Expr, Outcome, Prim, Program, Shape, Ty, Value};

/// An operand: a local or a literal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Atom {
    Var { name: u64 },
    Lit {
        #[serde(rename = "type")]
        ty: Ty,
        value: Value,
    },
}

/// A right-hand side: one operation over atoms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Rhs {
    Atom { atom: Atom },
    Prim { operation: Prim, types: Vec<Ty>, operands: Vec<Atom> },
    Call { function: u64, operands: Vec<Atom> },
    Make {
        #[serde(rename = "type")]
        ty: Ty,
        shape: Shape,
        operands: Vec<Atom>,
    },
    Closure { function: u64, captures: Vec<Atom> },
    Dispatch { dispatcher: usize, closure: Atom, operands: Vec<Atom> },
    First { value: Atom },
    Second { value: Atom },
    Field { value: Atom, index: u64 },
}

/// One arm of a `switch`: a shape and the locals its fields bind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Arm {
    pub shape: Shape,
    pub binders: Vec<(u64, Ty)>,
    pub body: Vec<Stmt>,
}

/// A statement. A block ends in `Return`, `Next`, or `Yield`, or in an `If`
/// or `Switch` each of whose branches does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Stmt {
    /// `let name = rhs`, or `let name = rhs?` when `fallible`: on overflow
    /// the function returns overflow.
    Let {
        name: u64,
        #[serde(rename = "type")]
        ty: Ty,
        rhs: Rhs,
        fallible: bool,
    },
    /// When `join` names a local, the branches end in `Yield` to it and the
    /// block continues after the `If`; otherwise they end the function.
    If { condition: Atom, then_block: Vec<Stmt>, else_block: Vec<Stmt>, join: Option<(u64, Ty)> },
    Switch {
        scrutinee: Atom,
        #[serde(rename = "type")]
        ty: Ty,
        arms: Vec<Arm>,
        join: Option<(u64, Ty)>,
    },
    /// Rebind every parameter of a looping function, simultaneously, and
    /// run its body again.
    Next { operands: Vec<Atom> },
    Return { atom: Atom },
    /// Assign the innermost enclosing join's local and leave its branch.
    Yield { name: u64, atom: Atom },
}

/// A function of the core.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Function {
    pub parameters: Vec<(u64, Ty)>,
    pub result: Ty,
    /// Can return overflow.
    pub fallible: bool,
    /// Every self call is a tail call: the body runs in a loop, and `Next`
    /// rebinds the parameters.
    pub looped: bool,
    /// Reachable from itself through calls or closures other than the self
    /// tail calls of a loop: its stack depth is bounded only by its input.
    pub recursive: bool,
    pub body: Vec<Stmt>,
}

/// One function type's dispatcher: the closures that inhabit it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Dispatcher {
    pub parameters: Vec<Ty>,
    pub result: Ty,
    /// `(function, captured)`: the closed function and how many of its
    /// parameters the closure captures, ascending.
    pub members: Vec<(u64, usize)>,
    pub fallible: bool,
}

/// A program of the core.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CoreProgram {
    pub adts: Vec<Adt>,
    pub functions: Vec<Function>,
    pub dispatchers: Vec<Dispatcher>,
}

fn fail<T>(reason: impl Into<String>) -> Result<T, String> {
    Err(reason.into())
}

fn type_key(ty: &Ty) -> String {
    serde_json::to_string(ty).unwrap_or_default()
}

/// The primitives whose result can overflow (§17.16 *Failure typing*).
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

fn walk(expr: &Expr, visit: &mut dyn FnMut(&Expr)) {
    visit(expr);
    match expr {
        Expr::Value { .. } | Expr::Var { .. } => {}
        Expr::Let { bound, body, .. } => {
            walk(bound, visit);
            walk(body, visit);
        }
        Expr::Cond { condition, then_branch, else_branch } => {
            walk(condition, visit);
            walk(then_branch, visit);
            walk(else_branch, visit);
        }
        Expr::Match { scrutinee, arms, .. } => {
            walk(scrutinee, visit);
            for arm in arms {
                walk(&arm.body, visit);
            }
        }
        Expr::Build { operands, .. } | Expr::Call { operands, .. } | Expr::Prim { operands, .. } => {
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
        Expr::First { value } | Expr::Second { value } | Expr::Field { value, .. } => walk(value, visit),
    }
}

fn max_name(expr: &Expr, top: &mut u64) {
    walk(expr, &mut |e| match e {
        Expr::Var { name } | Expr::Let { name, .. } => *top = (*top).max(*name),
        Expr::Match { arms, .. } => {
            for arm in arms {
                for binder in &arm.binders {
                    *top = (*top).max(*binder);
                }
            }
        }
        _ => {}
    });
}

struct Lowerer<'a> {
    program: &'a Program,
    dispatcher_index: BTreeMap<String, usize>,
    dispatchers: Vec<Dispatcher>,
    me: u64,
    looped: bool,
    fresh: u64,
}

enum Dest {
    Return,
    Yield(u64),
}

impl<'a> Lowerer<'a> {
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
                .ok_or_else(|| format!("core: no constructor {constructor} of ADT {index}"))?,
            _ => Vec::new(),
        })
    }

    fn temp(&mut self) -> u64 {
        self.fresh += 1;
        self.fresh
    }

    fn bind(&mut self, out: &mut Vec<Stmt>, ty: Ty, rhs: Rhs) -> (Atom, Ty) {
        let name = self.temp();
        out.push(Stmt::Let { name, ty: ty.clone(), rhs, fallible: false });
        (Atom::Var { name }, ty)
    }

    fn atoms(&mut self, exprs: &[Expr], scope: &mut Vec<(u64, Ty)>, out: &mut Vec<Stmt>) -> Result<(Vec<Atom>, Vec<Ty>), String> {
        let mut atoms = Vec::new();
        let mut types = Vec::new();
        for expr in exprs {
            let (atom, ty) = self.expr(expr, scope, out)?;
            atoms.push(atom);
            types.push(ty);
        }
        Ok((atoms, types))
    }

    /// Lowers `expr` in value position: statements into `out`, its value as
    /// an atom, with its type.
    fn expr(&mut self, expr: &Expr, scope: &mut Vec<(u64, Ty)>, out: &mut Vec<Stmt>) -> Result<(Atom, Ty), String> {
        match expr {
            Expr::Value { ty, value } => Ok((Atom::Lit { ty: ty.clone(), value: value.clone() }, ty.clone())),
            Expr::Var { name } => {
                let ty = scope
                    .iter()
                    .rev()
                    .find(|(bound, _)| bound == name)
                    .map(|(_, ty)| ty.clone())
                    .ok_or_else(|| format!("core: local {name} is unbound"))?;
                Ok((Atom::Var { name: *name }, ty))
            }
            Expr::Let { .. } | Expr::Cond { .. } | Expr::Match { .. } => {
                let ty = Checker { program: self.program }.expr(expr, scope)?;
                let join = self.temp();
                self.tail(expr, scope, out, &Dest::Yield(join), Some((join, ty.clone())))?;
                Ok((Atom::Var { name: join }, ty))
            }
            Expr::Build { shape, ty, operands } => {
                let (atoms, _) = self.atoms(operands, scope, out)?;
                Ok(self.bind(out, ty.clone(), Rhs::Make { ty: ty.clone(), shape: *shape, operands: atoms }))
            }
            Expr::Call { function, operands } => {
                let (atoms, _) = self.atoms(operands, scope, out)?;
                let result = self
                    .program
                    .functions
                    .get(*function as usize)
                    .ok_or_else(|| format!("core: no function {function}"))?
                    .result
                    .clone();
                Ok(self.bind(out, result, Rhs::Call { function: *function, operands: atoms }))
            }
            Expr::Closure { function, captures } => {
                let (atoms, _) = self.atoms(captures, scope, out)?;
                let callee = &self.program.functions[*function as usize];
                let ty = Ty::Fn {
                    parameters: callee.types[captures.len()..].to_vec(),
                    result: Box::new(callee.result.clone()),
                };
                Ok(self.bind(out, ty, Rhs::Closure { function: *function, captures: atoms }))
            }
            Expr::Apply { target, operands } => {
                let (closure, ty) = self.expr(target, scope, out)?;
                let (atoms, _) = self.atoms(operands, scope, out)?;
                let Ty::Fn { result, .. } = &ty else {
                    return fail("core: an application of a value that is not a function");
                };
                let result = *result.clone();
                let dispatcher = self.dispatcher_for(&ty);
                Ok(self.bind(out, result, Rhs::Dispatch { dispatcher, closure, operands: atoms }))
            }
            Expr::Prim { operation, operands } => {
                let (atoms, types) = self.atoms(operands, scope, out)?;
                let ty = primitive_type(operation, &types)?;
                Ok(self.bind(out, ty, Rhs::Prim { operation: operation.clone(), types, operands: atoms }))
            }
            Expr::First { value } | Expr::Second { value } => {
                let (atom, ty) = self.expr(value, scope, out)?;
                let Ty::Pair { left, right } = ty else {
                    return fail("core: a projection of a value that is not a pair");
                };
                if matches!(expr, Expr::First { .. }) {
                    Ok(self.bind(out, *left, Rhs::First { value: atom }))
                } else {
                    Ok(self.bind(out, *right, Rhs::Second { value: atom }))
                }
            }
            Expr::Field { value, index } => {
                let (atom, ty) = self.expr(value, scope, out)?;
                let fields = self.shape_fields(Shape::Adt { constructor: 0 }, &ty)?;
                let field = fields.get(*index as usize).cloned().ok_or("core: no such field")?;
                Ok(self.bind(out, field, Rhs::Field { value: atom, index: *index }))
            }
        }
    }

    /// The dispatcher of a function type, made when the program applies a
    /// type no closure inhabits.
    fn dispatcher_for(&mut self, ty: &Ty) -> usize {
        let key = type_key(ty);
        if let Some(index) = self.dispatcher_index.get(&key) {
            return *index;
        }
        let (parameters, result) = match ty {
            Ty::Fn { parameters, result } => (parameters.clone(), *result.clone()),
            _ => (Vec::new(), Ty::Unit),
        };
        let index = self.dispatchers.len();
        self.dispatchers.push(Dispatcher { parameters, result, members: Vec::new(), fallible: false });
        self.dispatcher_index.insert(key, index);
        index
    }

    /// Lowers `expr` in a position whose value goes to `dest`; `join`, when
    /// given, marks the first `If`/`Switch` reached as the join's owner.
    fn tail(
        &mut self,
        expr: &Expr,
        scope: &mut Vec<(u64, Ty)>,
        out: &mut Vec<Stmt>,
        dest: &Dest,
        join: Option<(u64, Ty)>,
    ) -> Result<(), String> {
        match expr {
            Expr::Let { name, ty, bound, body } => {
                let (atom, _) = self.expr(bound, scope, out)?;
                out.push(Stmt::Let { name: *name, ty: ty.clone(), rhs: Rhs::Atom { atom }, fallible: false });
                scope.push((*name, ty.clone()));
                let result = self.tail(body, scope, out, dest, join);
                scope.pop();
                result
            }
            Expr::Cond { condition, then_branch, else_branch } => {
                let (condition, _) = self.expr(condition, scope, out)?;
                let mut then_block = Vec::new();
                self.tail(then_branch, scope, &mut then_block, dest, None)?;
                let mut else_block = Vec::new();
                self.tail(else_branch, scope, &mut else_block, dest, None)?;
                out.push(Stmt::If { condition, then_block, else_block, join });
                Ok(())
            }
            Expr::Match { ty, scrutinee, arms } => {
                let (atom, scrutinee_ty) = self.expr(scrutinee, scope, out)?;
                let mut lowered = Vec::new();
                for arm in arms {
                    let fields = self.shape_fields(arm.shape, &scrutinee_ty)?;
                    let binders: Vec<(u64, Ty)> = arm.binders.iter().copied().zip(fields).collect();
                    let depth = scope.len();
                    scope.extend(binders.iter().cloned());
                    let mut body = Vec::new();
                    let result = self.tail(&arm.body, scope, &mut body, dest, None);
                    scope.truncate(depth);
                    result?;
                    lowered.push(Arm { shape: arm.shape, binders, body });
                }
                let _ = ty;
                out.push(Stmt::Switch { scrutinee: atom, ty: scrutinee_ty, arms: lowered, join });
                Ok(())
            }
            Expr::Call { function, operands } if *function == self.me && self.looped && matches!(dest, Dest::Return) => {
                let (operands, _) = self.atoms(operands, scope, out)?;
                out.push(Stmt::Next { operands });
                Ok(())
            }
            other => {
                let (atom, _) = self.expr(other, scope, out)?;
                out.push(match (dest, join) {
                    // A join no `If` or `Switch` took: the value is bound directly.
                    (Dest::Yield(name), Some((_, ty))) => Stmt::Let { name: *name, ty, rhs: Rhs::Atom { atom }, fallible: false },
                    (Dest::Return, _) => Stmt::Return { atom },
                    (Dest::Yield(name), None) => Stmt::Yield { name: *name, atom },
                });
                Ok(())
            }
        }
    }
}

fn visit_stmts(block: &[Stmt], visit: &mut dyn FnMut(&Stmt)) {
    for stmt in block {
        visit(stmt);
        match stmt {
            Stmt::If { then_block, else_block, .. } => {
                visit_stmts(then_block, visit);
                visit_stmts(else_block, visit);
            }
            Stmt::Switch { arms, .. } => {
                for arm in arms {
                    visit_stmts(&arm.body, visit);
                }
            }
            _ => {}
        }
    }
}

fn mark_fallible(block: &mut [Stmt], functions: &[bool], dispatchers: &[bool]) {
    for stmt in block {
        match stmt {
            Stmt::Let { rhs, fallible, .. } => {
                *fallible = match rhs {
                    Rhs::Prim { operation, .. } => prim_fallible(operation),
                    Rhs::Make { shape, .. } => *shape == Shape::Succ,
                    Rhs::Call { function, .. } => functions[*function as usize],
                    Rhs::Dispatch { dispatcher, .. } => dispatchers[*dispatcher],
                    _ => false,
                };
            }
            Stmt::If { then_block, else_block, .. } => {
                mark_fallible(then_block, functions, dispatchers);
                mark_fallible(else_block, functions, dispatchers);
            }
            Stmt::Switch { arms, .. } => {
                for arm in arms {
                    mark_fallible(&mut arm.body, functions, dispatchers);
                }
            }
            _ => {}
        }
    }
}

/// Lowers a valid calculus program to the core.
///
/// # Errors
///
/// A reason when the program is not valid.
pub fn lower(program: &Program) -> Result<CoreProgram, String> {
    super::check::check(program)?;
    let mut lowerer = Lowerer {
        program,
        dispatcher_index: BTreeMap::new(),
        dispatchers: Vec::new(),
        me: 0,
        looped: false,
        fresh: 0,
    };
    // Dispatchers: one per function type a closure of the program has.
    for function in &program.functions {
        let mut found = Vec::new();
        walk(&function.body, &mut |expr| {
            if let Expr::Closure { function, captures } = expr {
                found.push((*function, captures.len()));
            }
        });
        for (target, captured) in found {
            let callee = program.functions.get(target as usize).ok_or("core: closure of a missing function")?;
            let ty = Ty::Fn { parameters: callee.types[captured..].to_vec(), result: Box::new(callee.result.clone()) };
            let index = lowerer.dispatcher_for(&ty);
            let members = &mut lowerer.dispatchers[index].members;
            if !members.contains(&(target, captured)) {
                members.push((target, captured));
            }
        }
    }
    let mut functions = Vec::new();
    for (index, function) in program.functions.iter().enumerate() {
        lowerer.me = index as u64;
        lowerer.looped = super::rust::loops(lowerer.me, function);
        let mut top = function.parameters.iter().copied().max().unwrap_or(0);
        max_name(&function.body, &mut top);
        lowerer.fresh = top;
        let mut scope: Vec<(u64, Ty)> = function.parameters.iter().copied().zip(function.types.iter().cloned()).collect();
        let mut body = Vec::new();
        lowerer.tail(&function.body, &mut scope, &mut body, &Dest::Return, None)?;
        functions.push(Function {
            parameters: scope,
            result: function.result.clone(),
            fallible: false,
            looped: lowerer.looped,
            recursive: false,
            body,
        });
    }
    let mut dispatchers = lowerer.dispatchers;
    for dispatcher in &mut dispatchers {
        dispatcher.members.sort_unstable();
    }
    // The failure typing: the least fixed point over calls and dispatch.
    let own: Vec<bool> = functions
        .iter()
        .map(|function| {
            let mut fails = false;
            visit_stmts(&function.body, &mut |stmt| {
                if let Stmt::Let { rhs, .. } = stmt {
                    fails |= match rhs {
                        Rhs::Prim { operation, .. } => prim_fallible(operation),
                        Rhs::Make { shape, .. } => *shape == Shape::Succ,
                        _ => false,
                    };
                }
            });
            fails
        })
        .collect();
    let mut fallible = own;
    let mut dispatch_fallible = vec![false; dispatchers.len()];
    loop {
        let mut changed = false;
        for (index, dispatcher) in dispatchers.iter().enumerate() {
            if !dispatch_fallible[index] && dispatcher.members.iter().any(|(f, _)| fallible[*f as usize]) {
                dispatch_fallible[index] = true;
                changed = true;
            }
        }
        for (index, function) in functions.iter().enumerate() {
            if fallible[index] {
                continue;
            }
            let mut fails = false;
            visit_stmts(&function.body, &mut |stmt| {
                if let Stmt::Let { rhs, .. } = stmt {
                    fails |= match rhs {
                        Rhs::Call { function, .. } => fallible[*function as usize],
                        Rhs::Dispatch { dispatcher, .. } => dispatch_fallible[*dispatcher],
                        _ => false,
                    };
                }
            });
            if fails {
                fallible[index] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // Recursion: reachable from itself by calls (other than a loop's self
    // tail calls, which are `Next`) or closures.
    let edges: Vec<BTreeSet<usize>> = functions
        .iter()
        .map(|function| {
            let mut out = BTreeSet::new();
            visit_stmts(&function.body, &mut |stmt| {
                if let Stmt::Let { rhs, .. } = stmt {
                    match rhs {
                        Rhs::Call { function, .. } | Rhs::Closure { function, .. } => {
                            out.insert(*function as usize);
                        }
                        _ => {}
                    }
                }
            });
            out
        })
        .collect();
    for (index, function) in functions.iter_mut().enumerate() {
        function.fallible = fallible[index];
        mark_fallible(&mut function.body, &fallible, &dispatch_fallible);
        let mut seen = BTreeSet::new();
        let mut stack: Vec<usize> = edges[index].iter().copied().collect();
        while let Some(next) = stack.pop() {
            if next == index {
                function.recursive = true;
                break;
            }
            if seen.insert(next) {
                stack.extend(edges[next].iter().copied());
            }
        }
    }
    for (index, dispatcher) in dispatchers.iter_mut().enumerate() {
        dispatcher.fallible = dispatch_fallible[index];
    }
    Ok(CoreProgram { adts: program.adts.clone(), functions, dispatchers })
}

enum Flow {
    Normal,
    Return(Rv),
    Next(Vec<Rv>),
    Yield,
    Overflow,
    Stuck,
    Exhausted,
}

struct Machine<'a> {
    program: &'a CoreProgram,
    fuel: u64,
}

impl Machine<'_> {
    fn atom(&self, env: &HashMap<u64, Rv>, atom: &Atom) -> Option<Rv> {
        match atom {
            Atom::Var { name } => env.get(name).cloned(),
            Atom::Lit { value, .. } => interp::to_runtime(value),
        }
    }

    fn atoms(&self, env: &HashMap<u64, Rv>, atoms: &[Atom]) -> Option<Vec<Rv>> {
        atoms.iter().map(|atom| self.atom(env, atom)).collect()
    }

    fn call(&mut self, function: u64, arguments: Vec<Rv>) -> Out {
        let Some(callee) = self.program.functions.get(function as usize) else { return Out::Stuck };
        if callee.parameters.len() != arguments.len() {
            return Out::Stuck;
        }
        let mut env: HashMap<u64, Rv> = HashMap::new();
        let mut arguments = arguments;
        loop {
            for ((name, _), value) in callee.parameters.iter().zip(arguments) {
                env.insert(*name, value);
            }
            match self.block(&mut env, &callee.body) {
                Flow::Return(value) => return Out::Value(value, 0),
                Flow::Next(next) if callee.looped && next.len() == callee.parameters.len() => arguments = next,
                Flow::Overflow => return if callee.fallible { Out::Overflow(0) } else { Out::Stuck },
                Flow::Exhausted => return Out::Exhausted,
                _ => return Out::Stuck,
            }
        }
    }

    fn rhs(&mut self, env: &HashMap<u64, Rv>, rhs: &Rhs) -> Out {
        let value = |v: Option<Rv>| v.map_or(Out::Stuck, |v| Out::Value(v, 0));
        match rhs {
            Rhs::Atom { atom } => value(self.atom(env, atom)),
            Rhs::Prim { operation, operands, .. } => match self.atoms(env, operands) {
                Some(values) => interp::primitive(operation, &values),
                None => Out::Stuck,
            },
            Rhs::Call { function, operands } => match self.atoms(env, operands) {
                Some(values) => self.call(*function, values),
                None => Out::Stuck,
            },
            Rhs::Make { shape, operands, .. } => match self.atoms(env, operands) {
                Some(values) => interp::construct(*shape, values),
                None => Out::Stuck,
            },
            Rhs::Closure { function, captures } => match self.atoms(env, captures) {
                Some(values) => Out::Value(Rv::Closure(*function, values.into()), 0),
                None => Out::Stuck,
            },
            Rhs::Dispatch { dispatcher, closure, operands } => {
                let (Some(Rv::Closure(function, captured)), Some(values)) = (self.atom(env, closure), self.atoms(env, operands)) else {
                    return Out::Stuck;
                };
                let Some(table) = self.program.dispatchers.get(*dispatcher) else { return Out::Stuck };
                if !table.members.contains(&(function, captured.len())) {
                    return Out::Stuck;
                }
                let mut all = captured.to_vec();
                all.extend(values);
                self.call(function, all)
            }
            Rhs::First { value: atom } => match self.atom(env, atom) {
                Some(Rv::Pair(left, _)) => Out::Value(Rv::clone(&left), 0),
                _ => Out::Stuck,
            },
            Rhs::Second { value: atom } => match self.atom(env, atom) {
                Some(Rv::Pair(_, right)) => Out::Value(Rv::clone(&right), 0),
                _ => Out::Stuck,
            },
            Rhs::Field { value: atom, index } => match self.atom(env, atom) {
                Some(Rv::Adt(_, fields)) => value(fields.get(*index as usize).cloned()),
                _ => Out::Stuck,
            },
        }
    }

    fn block(&mut self, env: &mut HashMap<u64, Rv>, block: &[Stmt]) -> Flow {
        for stmt in block {
            if self.fuel == 0 {
                return Flow::Exhausted;
            }
            self.fuel -= 1;
            match stmt {
                Stmt::Let { name, rhs, fallible, .. } => match self.rhs(env, rhs) {
                    Out::Value(value, _) => {
                        env.insert(*name, value);
                    }
                    Out::Overflow(_) => return if *fallible { Flow::Overflow } else { Flow::Stuck },
                    Out::Exhausted => return Flow::Exhausted,
                    Out::Stuck => return Flow::Stuck,
                },
                Stmt::If { condition, then_block, else_block, join } => {
                    let flow = match self.atom(env, condition) {
                        Some(Rv::Bool(true)) => self.block(env, then_block),
                        Some(Rv::Bool(false)) => self.block(env, else_block),
                        _ => Flow::Stuck,
                    };
                    match (flow, join) {
                        (Flow::Yield, Some(_)) => {}
                        (other, _) => return other,
                    }
                }
                Stmt::Switch { scrutinee, arms, join, .. } => {
                    let Some(value) = self.atom(env, scrutinee) else { return Flow::Stuck };
                    let mut flow = Flow::Stuck;
                    for arm in arms {
                        if let Some(fields) = interp::destruct(arm.shape, &value) {
                            if fields.len() != arm.binders.len() {
                                return Flow::Stuck;
                            }
                            for ((name, _), field) in arm.binders.iter().zip(fields) {
                                env.insert(*name, field);
                            }
                            flow = self.block(env, &arm.body);
                            break;
                        }
                    }
                    match (flow, join) {
                        (Flow::Yield, Some(_)) => {}
                        (other, _) => return other,
                    }
                }
                Stmt::Next { operands } => {
                    return self.atoms(env, operands).map_or(Flow::Stuck, Flow::Next);
                }
                Stmt::Return { atom } => return self.atom(env, atom).map_or(Flow::Stuck, Flow::Return),
                Stmt::Yield { name, atom } => {
                    let Some(value) = self.atom(env, atom) else { return Flow::Stuck };
                    env.insert(*name, value);
                    return Flow::Yield;
                }
            }
        }
        Flow::Normal
    }
}

/// Runs function `entry` of a core program on `arguments`, bounded by `fuel`
/// statements. Steps are not counted: the core's cost model is not the
/// calculus's, and only the observation is compared.
#[must_use]
pub fn run(program: &CoreProgram, fuel: u64, entry: u64, arguments: &[Value]) -> Outcome {
    let Some(values) = arguments.iter().map(interp::to_runtime).collect::<Option<Vec<Rv>>>() else {
        return Outcome::Stuck;
    };
    let mut machine = Machine { program, fuel };
    match machine.call(entry, values) {
        Out::Value(value, _) => Outcome::Value { value: interp::from_runtime(&value), steps: 0 },
        Out::Overflow(_) => Outcome::Overflow { steps: 0 },
        Out::Stuck => Outcome::Stuck,
        Out::Exhausted => Outcome::Exhausted,
    }
}

#[cfg(test)]
mod tests {
    use super::{lower, run};
    use crate::calculus::{fixtures, interp, Outcome};

    /// Every committed fixture whose calculus outcome is a value or overflow
    /// has the same observation in the core: the lowering's differential.
    #[test]
    fn the_core_agrees_with_the_calculus_on_every_fixture() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let all = fixtures(&dir).expect("fixtures");
        let (mut compared, mut skipped) = (0, 0);
        let mut failures = Vec::new();
        for (name, fixture) in &all {
            let calculus = interp::run(&fixture.program, fixture.fuel, fixture.entry, &fixture.arguments);
            let core = match lower(&fixture.program) {
                Ok(core) => core,
                Err(reason) => {
                    failures.push(format!("{name}: does not lower: {reason}"));
                    continue;
                }
            };
            let observed = run(&core, 10_000_000, fixture.entry, &fixture.arguments);
            match (&calculus, &observed) {
                (Outcome::Value { value: a, .. }, Outcome::Value { value: b, .. }) if a == b => compared += 1,
                (Outcome::Overflow { .. }, Outcome::Overflow { .. }) => compared += 1,
                (Outcome::Stuck | Outcome::Exhausted, _) => skipped += 1,
                _ => failures.push(format!("{name}: calculus {calculus:?}, core {observed:?}")),
            }
        }
        eprintln!("core differential: {compared} agree, {skipped} without an observation, {} disagree", failures.len());
        assert!(failures.is_empty(), "{}", failures.join("\n"));
        assert!(compared > 100, "too few fixtures compared: {compared}");
    }
}
