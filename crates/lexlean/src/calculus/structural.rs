//! The imperative core's evaluation as `compiler/src/CoreSemantics` defines
//! it, fuel included: the outcome Lean's kernel computes for
//! `CoreSemantics.run`, with no steps counted.
//!
//! `imperative::run` is the core's reference interpreter, which counts the
//! calculus's steps. This module is the transcription of the LexLean
//! evaluator instead: its fuel bounds what the kernel's reduction spends, so
//! the writer of the core fixture modules can refuse a theorem the kernel
//! would refuse for want of fuel. Nothing here defines meaning: where it and
//! `CoreSemantics` disagree, `CoreSemantics` wins, and the fixture theorems
//! and Lean's evaluator make the disagreement a failed check.

use super::imperative::{Arm, ArmShape, Atom, CoreProgram, Rhs, Stmt};
use super::interp::{self, Out, Rv};
use super::{Outcome, Shape, Ty, Value};

/// The flow of a block as `CoreSemantics.Flow` states it.
enum Structural {
    Normal,
    Returned(Rv),
    Next(Vec<Rv>),
    Yielded(Vec<(u64, Rv)>),
    Overflow,
    Stuck,
    Exhausted,
}

/// The core evaluator exactly as `CoreSemantics` defines it, fuel included:
/// each call, right-hand side, statement and arm tried spends one unit of the
/// fuel it was given and passes the rest on, so the fuel bounds the depth of
/// the evaluation, not its length. An environment is searched from its end,
/// the last binding first, as `TargetSemantics.lookup` searches from its head.
struct Kernel<'a> {
    program: &'a CoreProgram,
}

type Env = Vec<(u64, Rv)>;

impl Kernel<'_> {
    fn atom(env: &[(u64, Rv)], atom: &Atom) -> Option<Rv> {
        match atom {
            Atom::Var { name, .. } => env
                .iter()
                .rev()
                .find(|(bound, _)| bound == name)
                .map(|(_, value)| value.clone()),
            Atom::Lit { value, .. } => interp::to_runtime(value),
        }
    }

    fn atoms(env: &[(u64, Rv)], atoms: &[Atom]) -> Option<Vec<Rv>> {
        atoms.iter().map(|atom| Self::atom(env, atom)).collect()
    }

    /// `TargetSemantics.bindAll`: each name bound in turn, when there are
    /// as many names as values.
    fn bind(names: &[(u64, Ty)], values: Vec<Rv>, env: &[(u64, Rv)]) -> Option<Env> {
        (names.len() == values.len()).then(|| {
            let mut out = env.to_vec();
            out.extend(names.iter().map(|(name, _)| *name).zip(values));
            out
        })
    }

    fn call(&self, mut fuel: u64, function: u64, mut arguments: Vec<Rv>) -> Out {
        loop {
            let Some(remaining) = fuel.checked_sub(1) else {
                return Out::Exhausted;
            };
            let Some(callee) = self.program.functions.get(function as usize) else {
                return Out::Stuck;
            };
            let Some(env) = Self::bind(&callee.parameters, arguments, &[]) else {
                return Out::Stuck;
            };
            match self.block(remaining, env, &callee.body) {
                Structural::Returned(value) => return Out::Value(value, 0),
                Structural::Next(next) if callee.looped => {
                    fuel = remaining;
                    arguments = next;
                }
                Structural::Overflow if callee.fallible => return Out::Overflow(0),
                Structural::Exhausted => return Out::Exhausted,
                _ => return Out::Stuck,
            }
        }
    }

    fn rhs(&self, fuel: u64, env: &[(u64, Rv)], rhs: &Rhs) -> Out {
        let Some(remaining) = fuel.checked_sub(1) else {
            return Out::Exhausted;
        };
        let found = |value: Option<Rv>| value.map_or(Out::Stuck, |value| Out::Value(value, 0));
        let part = |atom: &Atom, shape: Shape, index: u64| {
            let parts = interp::destruct(shape, &Self::atom(env, atom)?)?;
            parts.into_iter().nth(usize::try_from(index).ok()?)
        };
        match rhs {
            Rhs::Atom { atom } => found(Self::atom(env, atom)),
            Rhs::Prim {
                operation,
                operands,
                ..
            } => Self::atoms(env, operands)
                .map_or(Out::Stuck, |values| interp::primitive(operation, &values)),
            Rhs::Call { function, operands } => Self::atoms(env, operands)
                .map_or(Out::Stuck, |values| self.call(remaining, *function, values)),
            Rhs::Make {
                shape, operands, ..
            } => Self::atoms(env, operands)
                .map_or(Out::Stuck, |values| interp::construct(*shape, values)),
            Rhs::Closure { function, captures } => found(
                Self::atoms(env, captures).map(|values| Rv::Closure(*function, values.into())),
            ),
            Rhs::First { value } => found(part(value, Shape::Pair, 0)),
            Rhs::Second { value } => found(part(value, Shape::Pair, 1)),
            // The denotation reads a field of constructor 0: a record's.
            Rhs::Field { value, index } => {
                found(part(value, Shape::Adt { constructor: 0 }, *index))
            }
        }
    }

    /// A joined branch's flow: `Ok` with the environment the block continues
    /// in, or the flow that ends it.
    fn joined(flow: Structural) -> Result<Env, Structural> {
        match flow {
            Structural::Yielded(env) => Ok(env),
            Structural::Normal => Err(Structural::Stuck),
            other => Err(other),
        }
    }

    fn block(&self, mut fuel: u64, mut env: Env, mut stmts: &[Stmt]) -> Structural {
        loop {
            let Some(remaining) = fuel.checked_sub(1) else {
                return Structural::Exhausted;
            };
            fuel = remaining;
            let Some((stmt, rest)) = stmts.split_first() else {
                return Structural::Normal;
            };
            stmts = rest;
            let (flow, join) = match stmt {
                Stmt::Let {
                    name,
                    rhs,
                    fallible,
                    ..
                } => {
                    match self.rhs(remaining, &env, rhs) {
                        Out::Value(value, _) => env.push((*name, value)),
                        Out::Overflow(_) if *fallible => return Structural::Overflow,
                        Out::Exhausted => return Structural::Exhausted,
                        Out::Overflow(_) | Out::Stuck => return Structural::Stuck,
                    }
                    continue;
                }
                Stmt::Cond {
                    condition,
                    then_block,
                    else_block,
                    join,
                    ..
                } => {
                    let flow = match Self::atom(&env, condition) {
                        Some(Rv::Bool(true)) => self.block(remaining, env.clone(), then_block),
                        Some(Rv::Bool(false)) => self.block(remaining, env.clone(), else_block),
                        _ => return Structural::Stuck,
                    };
                    (flow, join)
                }
                Stmt::Switch {
                    scrutinee,
                    arms,
                    join,
                    ..
                } => {
                    let Some(value) = Self::atom(&env, scrutinee) else {
                        return Structural::Stuck;
                    };
                    (self.select(remaining, &env, &value, arms), join)
                }
                Stmt::Next { operands } => {
                    return Self::atoms(&env, operands).map_or(Structural::Stuck, Structural::Next)
                }
                Stmt::Ret { atom } => {
                    return Self::atom(&env, atom).map_or(Structural::Stuck, Structural::Returned)
                }
                Stmt::Give { name, atom } => {
                    let Some(value) = Self::atom(&env, atom) else {
                        return Structural::Stuck;
                    };
                    env.push((*name, value));
                    return Structural::Yielded(env);
                }
                Stmt::Unreachable => return Structural::Stuck,
            };
            if join.is_none() {
                return flow;
            }
            match Self::joined(flow) {
                Ok(joined) => env = joined,
                Err(flow) => return flow,
            }
        }
    }

    fn select(&self, mut fuel: u64, env: &[(u64, Rv)], value: &Rv, arms: &[Arm]) -> Structural {
        for arm in arms {
            let Some(remaining) = fuel.checked_sub(1) else {
                return Structural::Exhausted;
            };
            fuel = remaining;
            let matched = match (arm.shape, value) {
                (ArmShape::Value { shape }, value) => interp::destruct(shape, value),
                (ArmShape::Closure { function, captured }, Rv::Closure(f, caps)) => {
                    (*f == function && caps.len() == captured).then(|| caps.to_vec())
                }
                (ArmShape::Closure { .. }, _) => None,
            };
            if let Some(fields) = matched {
                return match Self::bind(&arm.binders, fields, env) {
                    Some(extended) => self.block(remaining, extended, &arm.body),
                    None => Structural::Stuck,
                };
            }
        }
        if fuel == 0 {
            Structural::Exhausted
        } else {
            Structural::Stuck
        }
    }
}

/// Runs function `entry` of a core program on `arguments` as
/// `CoreSemantics.run fuel` does: the outcome the kernel computes, with no
/// steps counted. The core fixture modules state this outcome for each
/// fixture.
#[must_use]
pub fn run(program: &CoreProgram, fuel: u64, entry: u64, arguments: &[Value]) -> Outcome {
    let Some(values) = arguments
        .iter()
        .map(interp::to_runtime)
        .collect::<Option<Vec<Rv>>>()
    else {
        return Outcome::Stuck;
    };
    match (Kernel { program }).call(fuel, entry, values) {
        Out::Value(value, _) => Outcome::Value {
            value: interp::from_runtime(&value),
            steps: 0,
        },
        Out::Overflow(_) => Outcome::Overflow { steps: 0 },
        Out::Stuck => Outcome::Stuck,
        Out::Exhausted => Outcome::Exhausted,
    }
}
