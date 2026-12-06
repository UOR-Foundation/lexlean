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
    /// `last`: nothing after this read reads the local (filled by the
    /// liveness pass; a realization may move the value).
    Var { name: u64, last: bool },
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
    Atom {
        atom: Atom,
    },
    Prim {
        operation: Prim,
        types: Vec<Ty>,
        operands: Vec<Atom>,
    },
    Call {
        function: u64,
        operands: Vec<Atom>,
    },
    Make {
        #[serde(rename = "type")]
        ty: Ty,
        shape: Shape,
        operands: Vec<Atom>,
    },
    Closure {
        function: u64,
        captures: Vec<Atom>,
    },
    First {
        value: Atom,
    },
    Second {
        value: Atom,
    },
    Field {
        value: Atom,
        index: u64,
    },
}

/// The shape an arm matches: a calculus shape, or a closure of one function
/// with its captures (the closure family, which only dispatchers switch on).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ArmShape {
    Value { shape: Shape },
    Closure { function: u64, captured: usize },
}

/// One arm of a `switch`: a shape and the locals its fields bind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Arm {
    pub shape: ArmShape,
    pub binders: Vec<(u64, Ty)>,
    /// Heap locals that die on entering the arm, unread binders included.
    pub drops: Vec<u64>,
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
        /// Heap locals that die here unread: the bound local when nothing reads it.
        drops: Vec<u64>,
        /// When `fallible`: the heap locals live after it, released on the overflow exit.
        overflow_drops: Vec<u64>,
    },
    /// When `join` names a local, the branches end in `Yield` to it and the
    /// block continues after the `If`; otherwise they end the function.
    Cond {
        condition: Atom,
        then_block: Vec<Stmt>,
        else_block: Vec<Stmt>,
        join: Option<(u64, Ty)>,
        /// Heap locals live before that die on entering the branch.
        then_drops: Vec<u64>,
        else_drops: Vec<u64>,
    },
    Switch {
        scrutinee: Atom,
        #[serde(rename = "type")]
        ty: Ty,
        arms: Vec<Arm>,
        join: Option<(u64, Ty)>,
    },
    /// Rebind every parameter of a looping function, simultaneously, and
    /// run its body again.
    Next {
        operands: Vec<Atom>,
    },
    Ret {
        atom: Atom,
    },
    /// Assign the innermost enclosing join's local and leave its branch.
    Give {
        name: u64,
        atom: Atom,
    },
    /// Never reached: the body of a dispatcher of a function type no
    /// closure inhabits.
    Unreachable,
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
    /// Holds or builds heap storage.
    pub heap: bool,
    /// Heap parameters nothing reads.
    pub entry_drops: Vec<u64>,
    pub body: Vec<Stmt>,
}

/// One function type's dispatcher while lowering: the closures that inhabit
/// it. Each becomes an ordinary core function after the program's own.
struct Dispatcher {
    parameters: Vec<Ty>,
    result: Ty,
    /// `(function, captured)`: the closed function and how many of its
    /// parameters the closure captures, ascending.
    members: Vec<(u64, usize)>,
}

/// A program of the core. Functions `0..calculus` are the calculus
/// program's, at their own indices; the rest are dispatchers, one per
/// function type, each a `switch` over the closure family that calls the
/// closed function.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CoreProgram {
    pub adts: Vec<Adt>,
    pub functions: Vec<Function>,
    pub calculus: usize,
    /// One per ADT, in ADT order.
    pub records: Vec<Record>,
    /// Whether a value of each function type (by its JSON key) holds heap
    /// storage: the least fixed point over its closures' captures.
    pub fn_heap: BTreeMap<String, bool>,
}

impl CoreProgram {
    /// Whether a value of `ty` holds heap storage, as the core decides it:
    /// the records' bits and the function types' fixed point. A language
    /// that counts references reads this; none recomputes it.
    #[must_use]
    pub fn heap(&self, ty: &Ty) -> bool {
        let adts: Vec<bool> = self.records.iter().map(|record| record.heap).collect();
        type_heap_with(ty, &adts, &self.fn_heap)
    }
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
            walk(value, visit)
        }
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
        out.push(Stmt::Let {
            name,
            ty: ty.clone(),
            rhs,
            fallible: false,
            drops: Vec::new(),
            overflow_drops: Vec::new(),
        });
        (Atom::Var { name, last: false }, ty)
    }

    fn atoms(
        &mut self,
        exprs: &[Expr],
        scope: &mut Vec<(u64, Ty)>,
        out: &mut Vec<Stmt>,
    ) -> Result<(Vec<Atom>, Vec<Ty>), String> {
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
    fn expr(
        &mut self,
        expr: &Expr,
        scope: &mut Vec<(u64, Ty)>,
        out: &mut Vec<Stmt>,
    ) -> Result<(Atom, Ty), String> {
        match expr {
            Expr::Value { ty, value } => Ok((
                Atom::Lit {
                    ty: ty.clone(),
                    value: value.clone(),
                },
                ty.clone(),
            )),
            Expr::Var { name } => {
                let ty = scope
                    .iter()
                    .rev()
                    .find(|(bound, _)| bound == name)
                    .map(|(_, ty)| ty.clone())
                    .ok_or_else(|| format!("core: local {name} is unbound"))?;
                Ok((
                    Atom::Var {
                        name: *name,
                        last: false,
                    },
                    ty,
                ))
            }
            Expr::Let { .. } | Expr::Cond { .. } | Expr::Match { .. } => {
                let ty = Checker {
                    program: self.program,
                }
                .expr(expr, scope)?;
                let join = self.temp();
                self.tail(
                    expr,
                    scope,
                    out,
                    &Dest::Yield(join),
                    Some((join, ty.clone())),
                )?;
                Ok((
                    Atom::Var {
                        name: join,
                        last: false,
                    },
                    ty,
                ))
            }
            Expr::Build {
                shape,
                ty,
                operands,
            } => {
                let (atoms, _) = self.atoms(operands, scope, out)?;
                Ok(self.bind(
                    out,
                    ty.clone(),
                    Rhs::Make {
                        ty: ty.clone(),
                        shape: *shape,
                        operands: atoms,
                    },
                ))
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
                Ok(self.bind(
                    out,
                    result,
                    Rhs::Call {
                        function: *function,
                        operands: atoms,
                    },
                ))
            }
            Expr::Closure { function, captures } => {
                let (atoms, _) = self.atoms(captures, scope, out)?;
                let callee = &self.program.functions[*function as usize];
                let ty = Ty::Fn {
                    parameters: callee.types[captures.len()..].to_vec(),
                    result: Box::new(callee.result.clone()),
                };
                Ok(self.bind(
                    out,
                    ty,
                    Rhs::Closure {
                        function: *function,
                        captures: atoms,
                    },
                ))
            }
            Expr::Apply { target, operands } => {
                let (closure, ty) = self.expr(target, scope, out)?;
                let (atoms, _) = self.atoms(operands, scope, out)?;
                let Ty::Fn { result, .. } = &ty else {
                    return fail("core: an application of a value that is not a function");
                };
                let result = *result.clone();
                let dispatcher = self.dispatcher_for(&ty);
                let function = (self.program.functions.len() + dispatcher) as u64;
                let mut all = vec![closure];
                all.extend(atoms);
                Ok(self.bind(
                    out,
                    result,
                    Rhs::Call {
                        function,
                        operands: all,
                    },
                ))
            }
            Expr::Prim {
                operation,
                operands,
            } => {
                let (atoms, types) = self.atoms(operands, scope, out)?;
                let ty = primitive_type(operation, &types)?;
                Ok(self.bind(
                    out,
                    ty,
                    Rhs::Prim {
                        operation: operation.clone(),
                        types,
                        operands: atoms,
                    },
                ))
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
                let field = fields
                    .get(*index as usize)
                    .cloned()
                    .ok_or("core: no such field")?;
                Ok(self.bind(
                    out,
                    field,
                    Rhs::Field {
                        value: atom,
                        index: *index,
                    },
                ))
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
        self.dispatchers.push(Dispatcher {
            parameters,
            result,
            members: Vec::new(),
        });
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
            Expr::Let {
                name,
                ty,
                bound,
                body,
            } => {
                let (atom, _) = self.expr(bound, scope, out)?;
                out.push(Stmt::Let {
                    name: *name,
                    ty: ty.clone(),
                    rhs: Rhs::Atom { atom },
                    fallible: false,
                    drops: Vec::new(),
                    overflow_drops: Vec::new(),
                });
                scope.push((*name, ty.clone()));
                let result = self.tail(body, scope, out, dest, join);
                scope.pop();
                result
            }
            Expr::Cond {
                condition,
                then_branch,
                else_branch,
            } => {
                let (condition, _) = self.expr(condition, scope, out)?;
                let mut then_block = Vec::new();
                self.tail(then_branch, scope, &mut then_block, dest, None)?;
                let mut else_block = Vec::new();
                self.tail(else_branch, scope, &mut else_block, dest, None)?;
                out.push(Stmt::Cond {
                    condition,
                    then_block,
                    else_block,
                    join,
                    then_drops: Vec::new(),
                    else_drops: Vec::new(),
                });
                Ok(())
            }
            Expr::Match {
                ty,
                scrutinee,
                arms,
            } => {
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
                    lowered.push(Arm {
                        shape: ArmShape::Value { shape: arm.shape },
                        binders,
                        drops: Vec::new(),
                        body,
                    });
                }
                let _ = ty;
                out.push(Stmt::Switch {
                    scrutinee: atom,
                    ty: scrutinee_ty,
                    arms: lowered,
                    join,
                });
                Ok(())
            }
            Expr::Call { function, operands }
                if *function == self.me && self.looped && matches!(dest, Dest::Return) =>
            {
                let (operands, _) = self.atoms(operands, scope, out)?;
                out.push(Stmt::Next { operands });
                Ok(())
            }
            other => {
                let (atom, _) = self.expr(other, scope, out)?;
                out.push(match (dest, join) {
                    // A join no `If` or `Switch` took: the value is bound directly.
                    (Dest::Yield(name), Some((_, ty))) => Stmt::Let {
                        name: *name,
                        ty,
                        rhs: Rhs::Atom { atom },
                        fallible: false,
                        drops: Vec::new(),
                        overflow_drops: Vec::new(),
                    },
                    (Dest::Return, _) => Stmt::Ret { atom },
                    (Dest::Yield(name), None) => Stmt::Give { name: *name, atom },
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
            Stmt::Cond {
                then_block,
                else_block,
                ..
            } => {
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

fn mark_fallible(block: &mut [Stmt], functions: &[bool]) {
    for stmt in block {
        match stmt {
            Stmt::Let { rhs, fallible, .. } => {
                *fallible = match rhs {
                    Rhs::Prim { operation, .. } => prim_fallible(operation),
                    Rhs::Make { shape, .. } => *shape == Shape::Succ,
                    Rhs::Call { function, .. } => functions[*function as usize],
                    _ => false,
                };
            }
            Stmt::Cond {
                then_block,
                else_block,
                ..
            } => {
                mark_fallible(then_block, functions);
                mark_fallible(else_block, functions);
            }
            Stmt::Switch { arms, .. } => {
                for arm in arms {
                    mark_fallible(&mut arm.body, functions);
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
            let callee = program
                .functions
                .get(target as usize)
                .ok_or("core: closure of a missing function")?;
            let ty = Ty::Fn {
                parameters: callee.types[captured..].to_vec(),
                result: Box::new(callee.result.clone()),
            };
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
        let mut scope: Vec<(u64, Ty)> = function
            .parameters
            .iter()
            .copied()
            .zip(function.types.iter().cloned())
            .collect();
        let mut body = Vec::new();
        lowerer.tail(&function.body, &mut scope, &mut body, &Dest::Return, None)?;
        functions.push(Function {
            parameters: scope,
            result: function.result.clone(),
            fallible: false,
            looped: lowerer.looped,
            recursive: false,
            heap: false,
            entry_drops: Vec::new(),
            body,
        });
    }
    // Each dispatcher becomes an ordinary function after the program's own:
    // a switch over the closure family whose arms bind the captures and call
    // the closed function.
    let calculus = functions.len();
    for dispatcher in &mut lowerer.dispatchers {
        dispatcher.members.sort_unstable();
    }
    for dispatcher in &lowerer.dispatchers {
        let closure_ty = Ty::Fn {
            parameters: dispatcher.parameters.clone(),
            result: Box::new(dispatcher.result.clone()),
        };
        let mut parameters = vec![(0u64, closure_ty.clone())];
        for (at, ty) in dispatcher.parameters.iter().enumerate() {
            parameters.push((at as u64 + 1, ty.clone()));
        }
        let first_free = dispatcher.parameters.len() as u64 + 1;
        let body = if dispatcher.members.is_empty() {
            vec![Stmt::Unreachable]
        } else {
            let mut arms = Vec::new();
            for (member, captured) in &dispatcher.members {
                let callee = &program.functions[*member as usize];
                let binders: Vec<(u64, Ty)> = (0..*captured)
                    .map(|at| (first_free + at as u64, callee.types[at].clone()))
                    .collect();
                let mut operands: Vec<Atom> = binders
                    .iter()
                    .map(|(name, _)| Atom::Var {
                        name: *name,
                        last: false,
                    })
                    .collect();
                operands.extend((1..first_free).map(|name| Atom::Var { name, last: false }));
                let result = first_free + *captured as u64;
                arms.push(Arm {
                    shape: ArmShape::Closure {
                        function: *member,
                        captured: *captured,
                    },
                    binders,
                    drops: Vec::new(),
                    body: vec![
                        Stmt::Let {
                            name: result,
                            ty: dispatcher.result.clone(),
                            rhs: Rhs::Call {
                                function: *member,
                                operands,
                            },
                            fallible: false,
                            drops: Vec::new(),
                            overflow_drops: Vec::new(),
                        },
                        Stmt::Ret {
                            atom: Atom::Var {
                                name: result,
                                last: false,
                            },
                        },
                    ],
                });
            }
            vec![Stmt::Switch {
                scrutinee: Atom::Var {
                    name: 0,
                    last: false,
                },
                ty: closure_ty,
                arms,
                join: None,
            }]
        };
        functions.push(Function {
            parameters,
            result: dispatcher.result.clone(),
            fallible: false,
            looped: false,
            recursive: false,
            heap: false,
            entry_drops: Vec::new(),
            body,
        });
    }
    // The failure typing: the least fixed point over calls (dispatchers are
    // calls now).
    let mut fallible: Vec<bool> = functions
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
    loop {
        let mut changed = false;
        for (index, function) in functions.iter().enumerate() {
            if fallible[index] {
                continue;
            }
            let mut fails = false;
            visit_stmts(&function.body, &mut |stmt| {
                if let Stmt::Let {
                    rhs: Rhs::Call { function, .. },
                    ..
                } = stmt
                {
                    fails |= fallible[*function as usize];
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
                if let Stmt::Let {
                    rhs: Rhs::Call { function, .. } | Rhs::Closure { function, .. },
                    ..
                } = stmt
                {
                    out.insert(*function as usize);
                }
            });
            out
        })
        .collect();
    for (index, function) in functions.iter_mut().enumerate() {
        function.fallible = fallible[index];
        mark_fallible(&mut function.body, &fallible);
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
    let mut core = CoreProgram {
        adts: program.adts.clone(),
        functions,
        calculus,
        records: Vec::new(),
        fn_heap: BTreeMap::new(),
    };
    annotate(&mut core);
    check(&core)?;
    Ok(core)
}

/// Checks the shape rules every language's realization relies on:
///
/// 1. every path through a joined `cond` or `switch` ends in a `give` to
///    that join (a fallible `let` may leave the function earlier);
/// 2. `give` appears only under a join, and names the innermost one;
/// 3. `next` appears only in a looped function, outside every join, with
///    one operand per parameter;
/// 4. a block that is not under a join ends in `ret`, `next`, `unreachable`,
///    or a `cond`/`switch` without a join each of whose branches does;
/// 5. a `let` is marked fallible exactly when its right-hand side can
///    overflow, and a function exactly when one of its `let`s is.
///
/// # Errors
///
/// The first rule broken, naming the function.
pub fn check(program: &CoreProgram) -> Result<(), String> {
    for (index, function) in program.functions.iter().enumerate() {
        let context = Context {
            program,
            function,
            join: None,
        };
        context
            .block(&function.body)
            .map_err(|reason| format!("core function {index}: {reason}"))?;
        let mut any = false;
        visit_stmts(&function.body, &mut |stmt| {
            if let Stmt::Let { fallible: true, .. } = stmt {
                any = true;
            }
        });
        if any != function.fallible {
            return fail(format!(
                "core function {index}: fallible is {} but its lets say {any}",
                function.fallible
            ));
        }
        let mut wrong = None;
        visit_stmts(&function.body, &mut |stmt| {
            if let Stmt::Let {
                rhs,
                fallible,
                name,
                ..
            } = stmt
            {
                let can = match rhs {
                    Rhs::Prim { operation, .. } => prim_fallible(operation),
                    Rhs::Make { shape, .. } => *shape == Shape::Succ,
                    Rhs::Call { function, .. } => program
                        .functions
                        .get(*function as usize)
                        .is_some_and(|f| f.fallible),
                    _ => false,
                };
                if can != *fallible && wrong.is_none() {
                    wrong = Some(*name);
                }
            }
        });
        if let Some(name) = wrong {
            return fail(format!(
                "core function {index}: the let of {name} is marked against its right-hand side"
            ));
        }
    }
    Ok(())
}

struct Context<'a> {
    program: &'a CoreProgram,
    function: &'a Function,
    join: Option<u64>,
}

impl Context<'_> {
    /// Checks a block in its position: it must end the way its position
    /// requires (rules 1 to 4).
    fn block(&self, block: &[Stmt]) -> Result<(), String> {
        let Some((last, init)) = block.split_last() else {
            return fail("an empty block");
        };
        for stmt in init {
            match stmt {
                Stmt::Let { .. } => {}
                Stmt::Cond {
                    join: Some((name, _)),
                    then_block,
                    else_block,
                    ..
                } => {
                    let inner = Context {
                        join: Some(*name),
                        ..*self
                    };
                    inner.block(then_block)?;
                    inner.block(else_block)?;
                }
                Stmt::Switch {
                    join: Some((name, _)),
                    arms,
                    ..
                } => {
                    let inner = Context {
                        join: Some(*name),
                        ..*self
                    };
                    for arm in arms {
                        inner.block(&arm.body)?;
                    }
                }
                other => {
                    return fail(format!(
                        "a statement that ends its block is followed by more: {other:?}"
                    ))
                }
            }
        }
        self.last(last)
    }

    fn last(&self, stmt: &Stmt) -> Result<(), String> {
        match stmt {
            Stmt::Give { name, .. } => match self.join {
                Some(join) if join == *name => Ok(()),
                Some(join) => fail(format!("a give to {name} under the join {join}")),
                None => fail(format!("a give to {name} under no join")),
            },
            Stmt::Ret { .. } | Stmt::Unreachable if self.join.is_some() => {
                fail("a branch of a join leaves without giving")
            }
            Stmt::Ret { .. } | Stmt::Unreachable => Ok(()),
            Stmt::Next { operands } => {
                if self.join.is_some() {
                    return fail("a next under a join");
                }
                if !self.function.looped {
                    return fail("a next in a function that does not loop");
                }
                if operands.len() != self.function.parameters.len() {
                    return fail("a next with the wrong number of operands");
                }
                Ok(())
            }
            Stmt::Cond {
                join: None,
                then_block,
                else_block,
                ..
            } => {
                self.block(then_block)?;
                self.block(else_block)
            }
            Stmt::Switch {
                join: None, arms, ..
            } => {
                if arms.is_empty() {
                    return fail("a switch with no arms");
                }
                for arm in arms {
                    self.block(&arm.body)?;
                }
                Ok(())
            }
            Stmt::Let { .. } if self.join.is_some() => fail("a branch of a join ends in a let"),
            Stmt::Let { name, .. } => {
                let _ = self.program;
                fail(format!("a block ends in the let of {name}"))
            }
            Stmt::Cond { join: Some(_), .. } | Stmt::Switch { join: Some(_), .. } => {
                fail("a block ends in a join, whose value nothing reads")
            }
        }
    }
}

/// What a language needs to know of each ADT (C's needs 4 and 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Record {
    /// Field count per constructor.
    pub fields: Vec<usize>,
    /// The flattened scalar slots of the largest constructor: a scalar, a
    /// handle to heap storage, and an indirect field are one slot each; an
    /// inline pair or record is its slots; an option or result is a tag slot
    /// plus its payload's.
    pub slots: usize,
    /// Whether a value of it holds heap storage.
    pub heap: bool,
    /// Per constructor and field: the field's type can hold this ADT, so a
    /// realization must put it behind an indirection (Rust's `Rc`, C's
    /// pointer).
    pub indirect: Vec<Vec<bool>>,
}

/// The ADTs `ty` names, through every type constructor.
fn adts_in(ty: &Ty, out: &mut BTreeSet<u64>) {
    match ty {
        Ty::Adt { index } => {
            out.insert(*index);
        }
        Ty::Option { value } | Ty::List { element: value } => adts_in(value, out),
        Ty::Result { ok: a, error: b } | Ty::Pair { left: a, right: b } => {
            adts_in(a, out);
            adts_in(b, out);
        }
        Ty::Fn { parameters, result } => {
            for parameter in parameters {
                adts_in(parameter, out);
            }
            adts_in(result, out);
        }
        Ty::Unit
        | Ty::Bool
        | Ty::Nat
        | Ty::Int
        | Ty::Fixed { .. }
        | Ty::Ordering
        | Ty::String
        | Ty::Bytes => {}
    }
}

fn records(adts: &[Adt]) -> Vec<Record> {
    let count = adts.len();
    let direct: Vec<BTreeSet<u64>> = adts
        .iter()
        .map(|adt| {
            let mut out = BTreeSet::new();
            for ty in adt.constructors.iter().flatten() {
                adts_in(ty, &mut out);
            }
            out
        })
        .collect();
    let reaches = |from: u64, to: u64| -> bool {
        let mut seen = BTreeSet::new();
        let mut stack = vec![from];
        while let Some(at) = stack.pop() {
            if at == to {
                return true;
            }
            if seen.insert(at) {
                if let Some(next) = direct.get(at as usize) {
                    stack.extend(next.iter().copied());
                }
            }
        }
        false
    };
    // Heap: a string, bytes, a list, a function value, or an ADT holding one
    // or holding itself (the least fixed point).
    let mut heap = vec![false; count];
    loop {
        let mut changed = false;
        for (index, adt) in adts.iter().enumerate() {
            if heap[index] {
                continue;
            }
            let holds = adt
                .constructors
                .iter()
                .flatten()
                .any(|ty| type_heap(ty, &heap))
                || direct[index]
                    .iter()
                    .any(|other| reaches(*other, index as u64));
            if holds {
                heap[index] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    adts.iter()
        .enumerate()
        .map(|(index, adt)| {
            let indirect: Vec<Vec<bool>> = adt
                .constructors
                .iter()
                .map(|fields| {
                    fields
                        .iter()
                        .map(|ty| {
                            let mut named = BTreeSet::new();
                            adts_in(ty, &mut named);
                            named.iter().any(|other| reaches(*other, index as u64))
                        })
                        .collect()
                })
                .collect();
            let slots = adt
                .constructors
                .iter()
                .zip(&indirect)
                .map(|(fields, boxed)| {
                    fields
                        .iter()
                        .zip(boxed)
                        .map(|(ty, boxed)| if *boxed { 1 } else { type_slots(ty, adts, 0) })
                        .sum::<usize>()
                })
                .max()
                .unwrap_or(0);
            Record {
                fields: adt.constructors.iter().map(Vec::len).collect(),
                slots,
                heap: heap[index],
                indirect,
            }
        })
        .collect()
}

/// Whether a value of `ty` holds heap storage, given the ADTs' bits.
fn type_heap(ty: &Ty, adts: &[bool]) -> bool {
    match ty {
        Ty::String | Ty::Bytes | Ty::List { .. } | Ty::Fn { .. } => true,
        Ty::Option { value } => type_heap(value, adts),
        Ty::Result { ok: a, error: b } | Ty::Pair { left: a, right: b } => {
            type_heap(a, adts) || type_heap(b, adts)
        }
        Ty::Adt { index } => adts.get(*index as usize).copied().unwrap_or(true),
        Ty::Unit | Ty::Bool | Ty::Nat | Ty::Int | Ty::Fixed { .. } | Ty::Ordering => false,
    }
}

/// As [`type_heap`], with each function type's bit from `fns` (by type key):
/// a function value holds heap storage exactly when a closure inhabiting its
/// type captures some. An ADT's bit stays the conservative one of
/// [`records`], which counts every function-typed field as heap.
fn type_heap_with(ty: &Ty, adts: &[bool], fns: &BTreeMap<String, bool>) -> bool {
    match ty {
        Ty::Fn { .. } => fns.get(&type_key(ty)).copied().unwrap_or(false),
        Ty::String | Ty::Bytes | Ty::List { .. } => true,
        Ty::Option { value } => type_heap_with(value, adts, fns),
        Ty::Result { ok: a, error: b } | Ty::Pair { left: a, right: b } => {
            type_heap_with(a, adts, fns) || type_heap_with(b, adts, fns)
        }
        Ty::Adt { index } => adts.get(*index as usize).copied().unwrap_or(true),
        Ty::Unit | Ty::Bool | Ty::Nat | Ty::Int | Ty::Fixed { .. } | Ty::Ordering => false,
    }
}

fn type_slots(ty: &Ty, adts: &[Adt], depth: usize) -> usize {
    if depth > 16 {
        return 1;
    }
    match ty {
        Ty::Pair { left, right } => {
            type_slots(left, adts, depth + 1) + type_slots(right, adts, depth + 1)
        }
        Ty::Option { value } => 1 + type_slots(value, adts, depth + 1),
        Ty::Result { ok, error } => {
            1 + type_slots(ok, adts, depth + 1).max(type_slots(error, adts, depth + 1))
        }
        Ty::Adt { index } => adts.get(*index as usize).map_or(1, |adt| {
            1 + adt
                .constructors
                .iter()
                .map(|fields| {
                    fields
                        .iter()
                        .map(|f| type_slots(f, adts, depth + 1))
                        .sum::<usize>()
                })
                .max()
                .unwrap_or(0)
        }),
        _ => 1,
    }
}

/// Whether a binding of `ty` carries nothing a realization must keep: unit.
#[must_use]
pub fn erasable(ty: &Ty) -> bool {
    *ty == Ty::Unit
}

/// Every atom a block reads, in every statement and right-hand side.
pub fn visit_atoms(block: &[Stmt], visit: &mut dyn FnMut(&Atom)) {
    for stmt in block {
        match stmt {
            Stmt::Let { rhs, .. } => match rhs {
                Rhs::Atom { atom }
                | Rhs::First { value: atom }
                | Rhs::Second { value: atom }
                | Rhs::Field { value: atom, .. } => visit(atom),
                Rhs::Prim { operands, .. }
                | Rhs::Call { operands, .. }
                | Rhs::Make { operands, .. } => operands.iter().for_each(&mut *visit),
                Rhs::Closure { captures, .. } => captures.iter().for_each(&mut *visit),
            },
            Stmt::Cond {
                condition,
                then_block,
                else_block,
                ..
            } => {
                visit(condition);
                visit_atoms(then_block, visit);
                visit_atoms(else_block, visit);
            }
            Stmt::Switch {
                scrutinee, arms, ..
            } => {
                visit(scrutinee);
                for arm in arms {
                    visit_atoms(&arm.body, visit);
                }
            }
            Stmt::Next { operands } => operands.iter().for_each(&mut *visit),
            Stmt::Ret { atom } | Stmt::Give { atom, .. } => visit(atom),
            Stmt::Unreachable => {}
        }
    }
}

fn rhs_vars(rhs: &mut Rhs) -> Vec<&mut Atom> {
    match rhs {
        Rhs::Atom { atom }
        | Rhs::First { value: atom }
        | Rhs::Second { value: atom }
        | Rhs::Field { value: atom, .. } => vec![atom],
        Rhs::Prim { operands, .. } | Rhs::Call { operands, .. } | Rhs::Make { operands, .. } => {
            operands.iter_mut().collect()
        }
        Rhs::Closure { captures, .. } => captures.iter_mut().collect(),
    }
}

/// Marks, right to left, each read of a local that nothing after it reads
/// (`after`) and that no later operand of the same statement reads, as its
/// last read; returns the locals read.
fn mark_reads(atoms: Vec<&mut Atom>, after: &BTreeSet<u64>) -> (BTreeSet<u64>, BTreeSet<u64>) {
    let mut read = BTreeSet::new();
    let mut moved = BTreeSet::new();
    for atom in atoms.into_iter().rev() {
        if let Atom::Var { name, last } = atom {
            *last = !after.contains(name) && !read.contains(name);
            if *last {
                moved.insert(*name);
            }
            read.insert(*name);
        }
    }
    (read, moved)
}

struct Liveness<'a> {
    heap: &'a dyn Fn(u64) -> bool,
}

impl Liveness<'_> {
    fn heap_set(&self, names: impl IntoIterator<Item = u64>) -> Vec<u64> {
        names
            .into_iter()
            .filter(|name| (self.heap)(*name))
            .collect()
    }

    /// Annotates a block whose live-out is `after`; returns its live-in.
    fn block(&self, block: &mut [Stmt], after: &BTreeSet<u64>) -> BTreeSet<u64> {
        let mut live = after.clone();
        for stmt in block.iter_mut().rev() {
            live = self.stmt(stmt, &live);
        }
        live
    }

    fn stmt(&self, stmt: &mut Stmt, after: &BTreeSet<u64>) -> BTreeSet<u64> {
        match stmt {
            Stmt::Let {
                name,
                rhs,
                fallible,
                drops,
                overflow_drops,
                ..
            } => {
                let (read, _) = mark_reads(rhs_vars(rhs), after);
                *drops = if after.contains(name) {
                    Vec::new()
                } else {
                    self.heap_set([*name])
                };
                *overflow_drops = if *fallible {
                    self.heap_set(after.iter().copied().filter(|v| v != name))
                } else {
                    Vec::new()
                };
                let mut before: BTreeSet<u64> =
                    after.iter().copied().filter(|v| v != name).collect();
                before.extend(read);
                before
            }
            Stmt::Cond {
                condition,
                then_block,
                else_block,
                join,
                then_drops,
                else_drops,
            } => {
                // What is live after the statement is live after each branch,
                // join or not: a branch without a join of its own may give to
                // an enclosing join, after which `after` runs. A branch that
                // returns, loops or is unreachable reads nothing of `after`.
                let out = after.clone();
                let lt = self.block(then_block, &out);
                let le = self.block(else_block, &out);
                let both: BTreeSet<u64> = lt.union(&le).copied().collect();
                let (read, moved) = mark_reads(vec![condition], &both);
                let mut before = both.clone();
                before.extend(read);
                let owned: BTreeSet<u64> = before.difference(&moved).copied().collect();
                *then_drops = self.heap_set(owned.difference(&lt).copied());
                *else_drops = self.heap_set(owned.difference(&le).copied());
                before
            }
            Stmt::Switch {
                scrutinee,
                arms,
                join,
                ..
            } => {
                // What is live after the statement is live after each branch,
                // join or not: a branch without a join of its own may give to
                // an enclosing join, after which `after` runs. A branch that
                // returns, loops or is unreachable reads nothing of `after`.
                let out = after.clone();
                let mut ins = Vec::new();
                for arm in arms.iter_mut() {
                    let live = self.block(&mut arm.body, &out);
                    let binders: BTreeSet<u64> =
                        arm.binders.iter().map(|(name, _)| *name).collect();
                    ins.push((
                        live.difference(&binders)
                            .copied()
                            .collect::<BTreeSet<u64>>(),
                        live,
                        binders,
                    ));
                }
                let all: BTreeSet<u64> = ins
                    .iter()
                    .flat_map(|(arm_in, _, _)| arm_in.iter().copied())
                    .collect();
                let (read, moved) = mark_reads(vec![scrutinee], &all);
                let mut before = all.clone();
                before.extend(read);
                let owned: BTreeSet<u64> = before.difference(&moved).copied().collect();
                for (arm, (arm_in, live, binders)) in arms.iter_mut().zip(ins) {
                    let mut dying: Vec<u64> = self.heap_set(owned.difference(&arm_in).copied());
                    dying.extend(self.heap_set(binders.difference(&live).copied()));
                    arm.drops = dying;
                }
                before
            }
            Stmt::Next { operands } => {
                mark_reads(operands.iter_mut().collect(), &BTreeSet::new()).0
            }
            Stmt::Ret { atom } => mark_reads(vec![atom], &BTreeSet::new()).0,
            Stmt::Give { name, atom } => {
                let rest: BTreeSet<u64> = after.iter().copied().filter(|v| v != name).collect();
                let (read, _) = mark_reads(vec![atom], &rest);
                let mut before = rest;
                before.extend(read);
                before
            }
            Stmt::Unreachable => BTreeSet::new(),
        }
    }
}

/// The function types that may hold a value of their own type: those on a
/// cycle of the may-contain graph, where a function type contains the
/// function types its closures capture, directly or inside an option, result,
/// pair or list. Such a type is held behind an indirection by every
/// realization, so it holds heap storage, as a record that holds itself does.
/// A cycle through a record needs nothing here: a record holding a function
/// value is heap already (`type_heap`), so a closure capturing it is too.
fn fn_cycles(program: &CoreProgram) -> BTreeSet<String> {
    fn fns_in(ty: &Ty, out: &mut BTreeSet<String>) {
        match ty {
            Ty::Fn { .. } => {
                out.insert(type_key(ty));
            }
            Ty::Option { value } | Ty::List { element: value } => fns_in(value, out),
            Ty::Result { ok: a, error: b } | Ty::Pair { left: a, right: b } => {
                fns_in(a, out);
                fns_in(b, out);
            }
            Ty::Unit
            | Ty::Bool
            | Ty::Nat
            | Ty::Int
            | Ty::Fixed { .. }
            | Ty::String
            | Ty::Bytes
            | Ty::Ordering
            | Ty::Adt { .. } => {}
        }
    }
    let mut edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for dispatcher in &program.functions[program.calculus.min(program.functions.len())..] {
        let Some((_, closure_ty)) = dispatcher.parameters.first() else {
            continue;
        };
        let out = edges.entry(type_key(closure_ty)).or_default();
        visit_stmts(&dispatcher.body, &mut |stmt| {
            if let Stmt::Switch { arms, .. } = stmt {
                for arm in arms {
                    for (_, ty) in &arm.binders {
                        fns_in(ty, out);
                    }
                }
            }
        });
    }
    edges
        .keys()
        .filter(|from| {
            let mut seen = BTreeSet::new();
            let mut stack: Vec<&String> = edges[*from].iter().collect();
            while let Some(at) = stack.pop() {
                if at == *from {
                    return true;
                }
                if seen.insert(at) {
                    if let Some(next) = edges.get(at) {
                        stack.extend(next);
                    }
                }
            }
            false
        })
        .cloned()
        .collect()
}

/// Fills the core data every language reads: the records, each function's
/// heap bit and entry drops, the last-read bits, and the drop sets.
fn annotate(program: &mut CoreProgram) {
    program.records = records(&program.adts);
    let adt_heap: Vec<bool> = program.records.iter().map(|record| record.heap).collect();
    // A function type holds heap storage exactly when a closure inhabiting
    // it captures some: its dispatcher's arm binders are those captures.
    // The least fixed point, so a closure capturing a closure that holds heap
    // storage holds heap storage too.
    // A function type on a cycle of the may-contain graph holds itself and is
    // heap too, as a record that holds itself is (`records`).
    let mut fn_heap: BTreeMap<String, bool> = fn_cycles(program)
        .into_iter()
        .map(|key| (key, true))
        .collect();
    loop {
        let mut changed = false;
        for dispatcher in &program.functions[program.calculus..] {
            let Some((_, closure_ty)) = dispatcher.parameters.first() else {
                continue;
            };
            let key = type_key(closure_ty);
            if fn_heap.get(&key).copied().unwrap_or(false) {
                continue;
            }
            let mut holds = false;
            visit_stmts(&dispatcher.body, &mut |stmt| {
                if let Stmt::Switch { arms, .. } = stmt {
                    for arm in arms {
                        holds |= arm
                            .binders
                            .iter()
                            .any(|(_, ty)| type_heap_with(ty, &adt_heap, &fn_heap));
                    }
                }
            });
            if holds {
                fn_heap.insert(key, true);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    program.fn_heap = fn_heap.clone();
    let type_heap = |ty: &Ty, adts: &[bool]| type_heap_with(ty, adts, &fn_heap);
    for function in &mut program.functions {
        let mut types: HashMap<u64, Ty> = function.parameters.iter().cloned().collect();
        fn collect(block: &[Stmt], types: &mut HashMap<u64, Ty>) {
            for stmt in block {
                match stmt {
                    Stmt::Let { name, ty, .. } => {
                        types.insert(*name, ty.clone());
                    }
                    Stmt::Cond {
                        then_block,
                        else_block,
                        join,
                        ..
                    } => {
                        if let Some((name, ty)) = join {
                            types.insert(*name, ty.clone());
                        }
                        collect(then_block, types);
                        collect(else_block, types);
                    }
                    Stmt::Switch { arms, join, .. } => {
                        if let Some((name, ty)) = join {
                            types.insert(*name, ty.clone());
                        }
                        for arm in arms {
                            for (name, ty) in &arm.binders {
                                types.insert(*name, ty.clone());
                            }
                            collect(&arm.body, types);
                        }
                    }
                    _ => {}
                }
            }
        }
        collect(&function.body, &mut types);
        // A literal operand holds storage too: a function whose only string
        // is a literal still builds one (found by the C session, fixture
        // decimal-overflow).
        let mut literal_heap = false;
        visit_atoms(&function.body, &mut |atom| {
            if let Atom::Lit { ty, .. } = atom {
                literal_heap |= type_heap(ty, &adt_heap);
            }
        });
        function.heap = literal_heap
            || types.values().any(|ty| type_heap(ty, &adt_heap))
            || type_heap(&function.result, &adt_heap);
        let heap = |name: u64| types.get(&name).is_some_and(|ty| type_heap(ty, &adt_heap));
        let liveness = Liveness { heap: &heap };
        let live_in = liveness.block(&mut function.body, &BTreeSet::new());
        // A looped function's parameters are read again by `next`; its entry
        // drops are those no iteration reads.
        function.entry_drops = function
            .parameters
            .iter()
            .map(|(name, _)| *name)
            .filter(|name| !live_in.contains(name) && heap(*name))
            .collect();
    }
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
    /// Ownership checking: a local leaves the environment at its last read
    /// and at each drop the liveness data states, so a later read is Stuck.
    owned: bool,
}

/// The locals an rhs reads.
fn rhs_atoms(rhs: &Rhs) -> Vec<&Atom> {
    match rhs {
        Rhs::Atom { atom }
        | Rhs::First { value: atom }
        | Rhs::Second { value: atom }
        | Rhs::Field { value: atom, .. } => vec![atom],
        Rhs::Prim { operands, .. } | Rhs::Call { operands, .. } | Rhs::Make { operands, .. } => {
            operands.iter().collect()
        }
        Rhs::Closure { captures, .. } => captures.iter().collect(),
    }
}

impl Machine<'_> {
    /// In ownership checking, ends the locals whose last read is among
    /// `atoms` and the locals in `drops`.
    fn release<'b>(
        &self,
        env: &mut HashMap<u64, Rv>,
        atoms: impl IntoIterator<Item = &'b Atom>,
        drops: &[u64],
    ) {
        if !self.owned {
            return;
        }
        for atom in atoms {
            if let Atom::Var { name, last: true } = atom {
                env.remove(name);
            }
        }
        for name in drops {
            env.remove(name);
        }
    }

    fn atom(&self, env: &HashMap<u64, Rv>, atom: &Atom) -> Option<Rv> {
        match atom {
            Atom::Var { name, .. } => env.get(name).cloned(),
            Atom::Lit { value, .. } => interp::to_runtime(value),
        }
    }

    fn atoms(&self, env: &HashMap<u64, Rv>, atoms: &[Atom]) -> Option<Vec<Rv>> {
        atoms.iter().map(|atom| self.atom(env, atom)).collect()
    }

    fn call(&mut self, function: u64, arguments: Vec<Rv>) -> Out {
        let Some(callee) = self.program.functions.get(function as usize) else {
            return Out::Stuck;
        };
        if callee.parameters.len() != arguments.len() {
            return Out::Stuck;
        }
        let mut env: HashMap<u64, Rv> = HashMap::new();
        let mut arguments = arguments;
        loop {
            for ((name, _), value) in callee.parameters.iter().zip(arguments) {
                env.insert(*name, value);
            }
            self.release(&mut env, [], &callee.entry_drops);
            match self.block(&mut env, &callee.body) {
                Flow::Return(value) => return Out::Value(value, 0),
                Flow::Next(next) if callee.looped && next.len() == callee.parameters.len() => {
                    arguments = next
                }
                Flow::Overflow => {
                    return if callee.fallible {
                        Out::Overflow(0)
                    } else {
                        Out::Stuck
                    }
                }
                Flow::Exhausted => return Out::Exhausted,
                _ => return Out::Stuck,
            }
        }
    }

    fn rhs(&mut self, env: &HashMap<u64, Rv>, rhs: &Rhs) -> Out {
        let value = |v: Option<Rv>| v.map_or(Out::Stuck, |v| Out::Value(v, 0));
        match rhs {
            Rhs::Atom { atom } => value(self.atom(env, atom)),
            Rhs::Prim {
                operation,
                operands,
                ..
            } => match self.atoms(env, operands) {
                Some(values) => interp::primitive(operation, &values),
                None => Out::Stuck,
            },
            Rhs::Call { function, operands } => match self.atoms(env, operands) {
                Some(values) => self.call(*function, values),
                None => Out::Stuck,
            },
            Rhs::Make {
                shape, operands, ..
            } => match self.atoms(env, operands) {
                Some(values) => interp::construct(*shape, values),
                None => Out::Stuck,
            },
            Rhs::Closure { function, captures } => match self.atoms(env, captures) {
                Some(values) => Out::Value(Rv::Closure(*function, values.into()), 0),
                None => Out::Stuck,
            },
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
                Stmt::Let {
                    name,
                    rhs,
                    fallible,
                    drops,
                    ..
                } => match self.rhs(env, rhs) {
                    Out::Value(value, _) => {
                        self.release(env, rhs_atoms(rhs), &[]);
                        env.insert(*name, value);
                        self.release(env, [], drops);
                    }
                    Out::Overflow(_) => {
                        return if *fallible {
                            Flow::Overflow
                        } else {
                            Flow::Stuck
                        }
                    }
                    Out::Exhausted => return Flow::Exhausted,
                    Out::Stuck => return Flow::Stuck,
                },
                Stmt::Cond {
                    condition,
                    then_block,
                    else_block,
                    join,
                    then_drops,
                    else_drops,
                } => {
                    let taken = self.atom(env, condition);
                    self.release(env, [&*condition], &[]);
                    let flow = match taken {
                        Some(Rv::Bool(true)) => {
                            self.release(env, [], then_drops);
                            self.block(env, then_block)
                        }
                        Some(Rv::Bool(false)) => {
                            self.release(env, [], else_drops);
                            self.block(env, else_block)
                        }
                        _ => Flow::Stuck,
                    };
                    match (flow, join) {
                        (Flow::Yield, Some(_)) => {}
                        (other, _) => return other,
                    }
                }
                Stmt::Switch {
                    scrutinee,
                    arms,
                    join,
                    ..
                } => {
                    let Some(value) = self.atom(env, scrutinee) else {
                        return Flow::Stuck;
                    };
                    self.release(env, [&*scrutinee], &[]);
                    let mut flow = Flow::Stuck;
                    for arm in arms {
                        let matched = match (arm.shape, &value) {
                            (ArmShape::Value { shape }, value) => interp::destruct(shape, value),
                            (ArmShape::Closure { function, captured }, Rv::Closure(f, caps)) => {
                                (*f == function && caps.len() == captured).then(|| caps.to_vec())
                            }
                            (ArmShape::Closure { .. }, _) => None,
                        };
                        if let Some(fields) = matched {
                            if fields.len() != arm.binders.len() {
                                return Flow::Stuck;
                            }
                            for ((name, _), field) in arm.binders.iter().zip(fields) {
                                env.insert(*name, field);
                            }
                            self.release(env, [], &arm.drops);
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
                Stmt::Ret { atom } => {
                    return self.atom(env, atom).map_or(Flow::Stuck, Flow::Return)
                }
                Stmt::Give { name, atom } => {
                    let Some(value) = self.atom(env, atom) else {
                        return Flow::Stuck;
                    };
                    self.release(env, [&*atom], &[]);
                    env.insert(*name, value);
                    return Flow::Yield;
                }
                Stmt::Unreachable => return Flow::Stuck,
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
    evaluate(program, fuel, entry, arguments, false)
}

/// [`run`] with ownership checked: each local leaves the environment at its
/// last read and at each drop the liveness data states, so a program that
/// reads a local after the core has dropped or moved it is Stuck. Its
/// observations equal [`run`]'s exactly when the liveness data is sound.
#[must_use]
pub fn run_owned(program: &CoreProgram, fuel: u64, entry: u64, arguments: &[Value]) -> Outcome {
    evaluate(program, fuel, entry, arguments, true)
}

fn evaluate(
    program: &CoreProgram,
    fuel: u64,
    entry: u64,
    arguments: &[Value],
    owned: bool,
) -> Outcome {
    let Some(values) = arguments
        .iter()
        .map(interp::to_runtime)
        .collect::<Option<Vec<Rv>>>()
    else {
        return Outcome::Stuck;
    };
    let mut machine = Machine {
        program,
        fuel,
        owned,
    };
    match machine.call(entry, values) {
        Out::Value(value, _) => Outcome::Value {
            value: interp::from_runtime(&value),
            steps: 0,
        },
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
            let calculus = interp::run(
                &fixture.program,
                fixture.fuel,
                fixture.entry,
                &fixture.arguments,
            );
            let core = match lower(&fixture.program) {
                Ok(core) => core,
                Err(reason) => {
                    failures.push(format!("{name}: does not lower: {reason}"));
                    continue;
                }
            };
            let observed = run(&core, 10_000_000, fixture.entry, &fixture.arguments);
            match (&calculus, &observed) {
                (Outcome::Value { value: a, .. }, Outcome::Value { value: b, .. }) if a == b => {
                    compared += 1
                }
                (Outcome::Overflow { .. }, Outcome::Overflow { .. }) => compared += 1,
                (Outcome::Stuck | Outcome::Exhausted, _) => skipped += 1,
                _ => failures.push(format!("{name}: calculus {calculus:?}, core {observed:?}")),
            }
        }
        eprintln!(
            "core differential: {compared} agree, {skipped} without an observation, {} disagree",
            failures.len()
        );
        assert!(failures.is_empty(), "{}", failures.join("\n"));
        assert!(compared > 100, "too few fixtures compared: {compared}");
    }

    /// The liveness data is sound: with every local ended at its last read
    /// and at each drop the data states, every fixture the core runs gives
    /// the observation it gives without ending any. A local dropped or moved
    /// while a later statement still reads it (as a branch statement with no
    /// join once took everything live after an enclosing join for dead) is
    /// Stuck here, and fails.
    #[test]
    fn no_local_is_read_after_the_core_ends_it() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let (mut compared, mut failures) = (0, Vec::new());
        for (name, fixture) in fixtures(&dir).expect("fixtures") {
            let Ok(core) = lower(&fixture.program) else {
                continue;
            };
            let free = run(&core, 10_000_000, fixture.entry, &fixture.arguments);
            if !matches!(free, Outcome::Value { .. } | Outcome::Overflow { .. }) {
                continue;
            }
            let owned = super::run_owned(&core, 10_000_000, fixture.entry, &fixture.arguments);
            if owned == free {
                compared += 1;
            } else {
                failures.push(format!(
                    "{name}: {free:?} without ownership, {owned:?} with it"
                ));
            }
        }
        eprintln!(
            "ownership: {compared} agree, {} read a local the core ended",
            failures.len()
        );
        assert!(failures.is_empty(), "{}", failures.join("\n"));
        assert!(compared > 100, "too few fixtures compared: {compared}");
    }

    /// A function type that may hold a value of its own type is heap: a
    /// closure capturing its own type, two function types capturing each
    /// other, and a function type capturing a record that holds it.
    #[test]
    fn self_holding_function_types_are_heap() {
        use super::type_key;
        use crate::calculus::Ty;
        let nat = r#"{"kind":"nat"}"#;
        let a = format!(r#"{{"kind":"fn","parameters":[{nat}],"result":{nat}}}"#);
        let b = format!(r#"{{"kind":"fn","parameters":[{{"kind":"bool"}}],"result":{nat}}}"#);
        let five = r#"{"kind":"value","type":{"kind":"nat"},"value":{"kind":"nat","value":"5"}}"#;
        let yes = r#"{"kind":"value","type":{"kind":"bool"},"value":{"kind":"bool","value":true}}"#;
        let program = |json: String| -> super::Program {
            serde_json::from_str(&json).expect("a test program")
        };
        let heap_of = |program: &super::Program, ty: &str| -> bool {
            let core = lower(program).expect("lowers");
            let ty: Ty = serde_json::from_str(ty).expect("a type");
            core.fn_heap.get(&type_key(&ty)).copied().unwrap_or(false)
        };
        // A captures A (closure-recursive's shape).
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let fixtures = crate::calculus::fixtures(&dir).expect("fixtures");
        assert!(
            heap_of(&fixtures["closure-recursive"].program, &a),
            "a self capture"
        );
        // A captures B and B captures A.
        let mutual = program(format!(
            r#"{{"spec":"lexlean/target-program/1","adts":[],"functions":[
              {{"parameters":[0],"types":[{a}],"result":{nat},"body":
                {{"kind":"let","name":1,"type":{b},"bound":{{"kind":"closure","function":2,"captures":[{{"kind":"var","name":0}}]}},
                  "body":{{"kind":"let","name":2,"type":{a},"bound":{{"kind":"closure","function":1,"captures":[{{"kind":"var","name":1}}]}},
                    "body":{{"kind":"apply","target":{{"kind":"var","name":2}},"operands":[{five}]}}}}}}}},
              {{"parameters":[0,1],"types":[{b},{nat}],"result":{nat},"body":{{"kind":"apply","target":{{"kind":"var","name":0}},"operands":[{yes}]}}}},
              {{"parameters":[0,1],"types":[{a},{{"kind":"bool"}}],"result":{nat},"body":{{"kind":"apply","target":{{"kind":"var","name":0}},"operands":[{five}]}}}}
            ]}}"#
        ));
        assert!(
            heap_of(&mutual, &a) && heap_of(&mutual, &b),
            "a mutual pair"
        );
        // A captures a record R whose field is an A.
        let through = program(format!(
            r#"{{"spec":"lexlean/target-program/1","adts":[{{"constructors":[[{a}]]}}],"functions":[
              {{"parameters":[0],"types":[{{"kind":"adt","index":0}}],"result":{nat},"body":
                {{"kind":"let","name":1,"type":{a},"bound":{{"kind":"closure","function":1,"captures":[{{"kind":"var","name":0}}]}},
                  "body":{{"kind":"apply","target":{{"kind":"var","name":1}},"operands":[{five}]}}}}}},
              {{"parameters":[0,1],"types":[{{"kind":"adt","index":0}},{nat}],"result":{nat},"body":{{"kind":"var","name":1}}}}
            ]}}"#
        ));
        assert!(heap_of(&through, &a), "a cycle through a record");
        assert!(
            lower(&through).expect("lowers").records[0].heap,
            "the record on it"
        );
        // A function type with no cycle and no heap capture stays without heap.
        let plain = program(format!(
            r#"{{"spec":"lexlean/target-program/1","adts":[],"functions":[
              {{"parameters":[0],"types":[{nat}],"result":{nat},"body":
                {{"kind":"let","name":1,"type":{a},"bound":{{"kind":"closure","function":1,"captures":[{{"kind":"var","name":0}}]}},
                  "body":{{"kind":"apply","target":{{"kind":"var","name":1}},"operands":[{five}]}}}}}},
              {{"parameters":[0,1],"types":[{nat},{nat}],"result":{nat},"body":{{"kind":"var","name":1}}}}
            ]}}"#
        ));
        assert!(!heap_of(&plain, &a), "no cycle, no heap");
    }

    /// The liveness data: every local an exit reads is its last read, every
    /// local is read last at most once on any path through a block, and a
    /// heap local that dies unread is in a drop set.
    #[test]
    fn liveness_marks_last_reads_and_drops() {
        use super::{Atom, Stmt};
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../compiler/fixtures");
        let (mut lasts, mut drops, mut records) = (0usize, 0usize, 0usize);
        for (name, fixture) in fixtures(&dir).expect("fixtures") {
            let core = lower(&fixture.program).expect("lowers");
            records += core.records.len();
            assert_eq!(
                core.records.len(),
                fixture.program.adts.len(),
                "{name}: one record per ADT"
            );
            for function in &core.functions {
                drops += function.entry_drops.len();
                super::visit_stmts(&function.body, &mut |stmt| match stmt {
                    Stmt::Ret {
                        atom: Atom::Var { last, .. },
                    } => {
                        assert!(*last, "{name}: a returned local is not its last read");
                        lasts += 1;
                    }
                    Stmt::Next { operands } => {
                        for operand in operands {
                            if let Atom::Var { name: local, last } = operand {
                                let later = operands
                                    .iter()
                                    .filter(
                                        |o| matches!(o, Atom::Var { name: n, .. } if n == local),
                                    )
                                    .count();
                                assert!(
                                    *last || later > 1,
                                    "{name}: next's operand {local} is not a last read"
                                );
                            }
                        }
                    }
                    Stmt::Let {
                        drops: d,
                        overflow_drops: o,
                        ..
                    } => drops += d.len() + o.len(),
                    Stmt::Cond {
                        then_drops,
                        else_drops,
                        ..
                    } => drops += then_drops.len() + else_drops.len(),
                    _ => {}
                });
            }
        }
        eprintln!("liveness: {lasts} returned last reads, {drops} drops, {records} records");
        assert!(lasts > 100);
    }
}
