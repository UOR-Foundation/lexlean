//! The `CoreFixtures` module of the `compiler` project: for each fixture
//! `TargetFixtures` states, its program lowered to the imperative core
//! (`lexlean::calculus::imperative::lower`) as a `CoreSyntax.Program`, the
//! core evaluation of its entry on its arguments (`<id>Run`, by
//! `CoreSemantics.run` at the fixture's own fuel), and the theorem
//! `<id>Outcome` that the kernel reduces that evaluation to the fixture's
//! expected outcome. The core counts no steps, so a value or an overflow is
//! stated with zero steps: the observation, not the cost, is what the
//! lowering preserves.
//!
//! A fixture has no theorem, only its program and its evaluation, when
//! ([`EXCLUDED`] names each, with its reason):
//!
//! - its program reaches a kernel-opaque primitive, which Lean's kernel does
//!   not reduce (the same fixtures have no theorem in `TargetFixtures`):
//!   `byte-compare`, `byte-order`, `decimal`, `decimal-overflow`,
//!   `decimal-overflow-wide`, `fixed-decimal-{i8,i16,i32,i64,u8,u16,u32,u64}`
//!   and `split-and-join`;
//! - its expected outcome is exhaustion, which the core's fuel, a depth
//!   bound and not a step count, does not reproduce: `sum-to-exhausted`.
//!
//! [`run_structural`] is the core's fuel convention transcribed: the writer
//! refuses a fixture whose transcribed outcome is not the stated one, so a
//! theorem here is never one the kernel would refuse for want of fuel.

use lexlean::calculus::imperative::{
    lower, run_structural, Arm, ArmShape, Atom, CoreProgram, Function, Rhs, Stmt,
};
use lexlean::calculus::{term, Outcome};
use serde_json::{json, Value as Json};

use super::{fixture_module, identifier, kernel_reducible, Case, RUN_AXIOMS, TARGET_FIXTURES};
use crate::lx;

/// The module stating the core fixtures.
pub const FIXTURES: &str = "CoreFixtures";
/// The module defining the core syntax.
pub const SYNTAX: &str = "CoreSyntax";
/// The module defining the core evaluation.
pub const SEMANTICS: &str = "CoreSemantics";

/// Every fixture of `TargetFixtures` with no core theorem, and why.
pub const EXCLUDED: [(&str, &str); 15] = [
    ("byte-compare", OPAQUE),
    ("byte-order", OPAQUE),
    ("decimal", OPAQUE),
    ("decimal-overflow", OPAQUE),
    ("decimal-overflow-wide", OPAQUE),
    ("fixed-decimal-i16", OPAQUE),
    ("fixed-decimal-i32", OPAQUE),
    ("fixed-decimal-i64", OPAQUE),
    ("fixed-decimal-i8", OPAQUE),
    ("fixed-decimal-u16", OPAQUE),
    ("fixed-decimal-u32", OPAQUE),
    ("fixed-decimal-u64", OPAQUE),
    ("fixed-decimal-u8", OPAQUE),
    ("split-and-join", OPAQUE),
    ("sum-to-exhausted", EXHAUSTED),
];

const OPAQUE: &str = "a kernel-opaque primitive";
const EXHAUSTED: &str = "an exhausted outcome";

fn ctor(name: &str, arguments: Vec<Json>) -> Json {
    json!({"kind": "constructor", "constructor": term::member(SYNTAX, name), "arguments": arguments})
}

fn target(name: &str) -> Json {
    term::named(term::SYNTAX, name)
}

fn core(name: &str) -> Json {
    term::named(SYNTAX, name)
}

fn nat_list(numbers: impl IntoIterator<Item = u64>) -> Json {
    term::list(
        &json!({"kind": "nat"}),
        numbers.into_iter().map(term::nat).collect(),
    )
}

fn boolean(value: bool) -> Json {
    json!({"kind": "bool", "value": value})
}

fn index(number: usize) -> Json {
    term::nat(u64::try_from(number).expect("an index fits u64"))
}

fn atom(atom: &Atom) -> Json {
    match atom {
        Atom::Var { name, .. } => ctor("Atom.var", vec![term::nat(*name)]),
        Atom::Lit { ty, value } => ctor("Atom.lit", vec![term::ty(ty), term::value(value)]),
    }
}

fn atoms(items: &[Atom]) -> Json {
    term::list(&core("Atom"), items.iter().map(atom).collect())
}

fn rhs(rhs: &Rhs) -> Json {
    match rhs {
        Rhs::Atom { atom: operand } => ctor("Rhs.atom", vec![atom(operand)]),
        Rhs::Prim {
            operation,
            types,
            operands,
        } => ctor(
            "Rhs.prim",
            vec![
                term::prim(operation),
                term::list(&target("Ty"), types.iter().map(term::ty).collect()),
                atoms(operands),
            ],
        ),
        Rhs::Call { function, operands } => {
            ctor("Rhs.call", vec![term::nat(*function), atoms(operands)])
        }
        Rhs::Make {
            ty,
            shape,
            operands,
        } => ctor(
            "Rhs.make",
            vec![term::ty(ty), term::shape(*shape), atoms(operands)],
        ),
        Rhs::Closure { function, captures } => {
            ctor("Rhs.closure", vec![term::nat(*function), atoms(captures)])
        }
        Rhs::First { value } => ctor("Rhs.first", vec![atom(value)]),
        Rhs::Second { value } => ctor("Rhs.second", vec![atom(value)]),
        Rhs::Field { value, index } => ctor("Rhs.field", vec![atom(value), term::nat(*index)]),
    }
}

fn arm(arm: &Arm) -> Json {
    let shape = match arm.shape {
        ArmShape::Value { shape } => ctor("ArmShape.value", vec![term::shape(shape)]),
        ArmShape::Closure { function, captured } => ctor(
            "ArmShape.closure",
            vec![term::nat(function), index(captured)],
        ),
    };
    ctor(
        "Arm.arm",
        vec![
            shape,
            nat_list(arm.binders.iter().map(|(name, _)| *name)),
            term::list(
                &target("Ty"),
                arm.binders.iter().map(|(_, ty)| term::ty(ty)).collect(),
            ),
            block(&arm.body),
        ],
    )
}

fn block(statements: &[Stmt]) -> Json {
    term::list(&core("Stmt"), statements.iter().map(stmt).collect())
}

fn stmt(statement: &Stmt) -> Json {
    match statement {
        Stmt::Let {
            name,
            ty,
            rhs: right,
            fallible,
            ..
        } => ctor(
            "Stmt.let",
            vec![term::nat(*name), term::ty(ty), rhs(right), boolean(*fallible)],
        ),
        Stmt::Cond {
            condition,
            then_block,
            else_block,
            join,
            ..
        } => {
            let branches = [atom(condition), block(then_block), block(else_block)];
            match join {
                None => ctor("Stmt.cond", branches.to_vec()),
                Some((name, ty)) => ctor(
                    "Stmt.condJoin",
                    [term::nat(*name), term::ty(ty)]
                        .into_iter()
                        .chain(branches)
                        .collect(),
                ),
            }
        }
        Stmt::Switch {
            scrutinee,
            ty,
            arms,
            join,
        } => {
            let parts = [
                atom(scrutinee),
                term::ty(ty),
                term::list(&core("Arm"), arms.iter().map(arm).collect()),
            ];
            match join {
                None => ctor("Stmt.switch", parts.to_vec()),
                Some((name, joined)) => ctor(
                    "Stmt.switchJoin",
                    [term::nat(*name), term::ty(joined)]
                        .into_iter()
                        .chain(parts)
                        .collect(),
                ),
            }
        }
        Stmt::Next { operands } => ctor("Stmt.next", vec![atoms(operands)]),
        Stmt::Ret { atom: operand } => ctor("Stmt.ret", vec![atom(operand)]),
        Stmt::Give {
            name,
            atom: operand,
        } => ctor("Stmt.give", vec![term::nat(*name), atom(operand)]),
        Stmt::Unreachable => ctor("Stmt.unreachable", Vec::new()),
    }
}

fn function(function: &Function) -> Json {
    json!({"kind": "record", "type": term::member(SYNTAX, "Function"), "fields": [
        {"field": "parameters", "value": nat_list(function.parameters.iter().map(|(name, _)| *name))},
        {"field": "types", "value": term::list(&target("Ty"), function.parameters.iter().map(|(_, ty)| term::ty(ty)).collect())},
        {"field": "result", "value": term::ty(&function.result)},
        {"field": "fallible", "value": boolean(function.fallible)},
        {"field": "looped", "value": boolean(function.looped)},
        {"field": "recursive", "value": boolean(function.recursive)},
        {"field": "body", "value": block(&function.body)}
    ]})
}

/// A core program as a `CoreSyntax.Program` term: what the denotation
/// reads of it (the liveness and heap annotations are a realization's).
#[must_use]
pub fn program(program: &CoreProgram) -> Json {
    json!({"kind": "record", "type": term::member(SYNTAX, "Program"), "fields": [
        {"field": "adts", "value": term::list(&target("Adt"), program.adts.iter().map(term::adt).collect())},
        {"field": "functions", "value": term::list(&core("Function"), program.functions.iter().map(function).collect())},
        {"field": "calculus", "value": index(program.calculus)}
    ]})
}

/// The outcome the core states for a fixture's expected outcome: its
/// observation, with no steps.
#[must_use]
pub fn observation(outcome: &Outcome) -> Outcome {
    match outcome {
        Outcome::Value { value, .. } => Outcome::Value {
            value: value.clone(),
            steps: 0,
        },
        Outcome::Overflow { .. } => Outcome::Overflow { steps: 0 },
        other => other.clone(),
    }
}

/// Why a fixture has no core theorem, or `None` when it has one.
///
/// # Panics
///
/// Panics when the fixture does not lower, or when the transcribed core
/// evaluation at its fuel is not its expected observation: a lowering or a
/// fuel defect, never a reason to drop the theorem.
#[must_use]
pub fn exclusion(case: &Case, core: &CoreProgram) -> Option<&'static str> {
    let fixture = &case.fixture;
    if fixture.expected == Outcome::Exhausted {
        return Some(EXHAUSTED);
    }
    if !kernel_reducible(fixture) {
        return Some(OPAQUE);
    }
    let expected = observation(&fixture.expected);
    let observed = run_structural(core, fixture.fuel, fixture.entry, &fixture.arguments);
    assert_eq!(
        observed, expected,
        "fixture {}: the core evaluates {observed:?} at fuel {}, the fixture states {expected:?}",
        fixture.name, fixture.fuel
    );
    None
}

/// The declarations stating one fixture in the core, and why it has no
/// theorem, if it has none.
fn declarations(case: &Case) -> (Vec<Json>, Option<&'static str>) {
    let fixture = &case.fixture;
    let id = identifier(&fixture.name);
    let lowered = lower(&fixture.program)
        .unwrap_or_else(|reason| panic!("fixture {} does not lower: {reason}", fixture.name));
    let program_name = format!("{id}Program");
    let run_name = format!("{id}Run");
    let run = json!({"kind": "call", "function": term::member(SEMANTICS, "run"), "arguments": [
        term::nat(fixture.fuel),
        {"kind": "call", "function": {"name": program_name}, "arguments": []},
        term::nat(fixture.entry),
        term::list(&target("Value"), fixture.arguments.iter().map(term::value).collect())
    ]});
    let mut out = vec![
        json!({"kind": "definition", "name": program_name, "parameters": [], "result": core("Program"), "body": program(&lowered)}),
        json!({"kind": "definition", "name": run_name, "parameters": [], "result": term::named(term::SEMANTICS, "Outcome"), "body": run, "axioms": RUN_AXIOMS}),
    ];
    let excluded = exclusion(case, &lowered);
    if excluded.is_none() {
        out.push(json!({"kind": "theorem", "name": format!("{id}Outcome"), "parameters": [],
            "axioms": RUN_AXIOMS,
            "statement": {"kind": "eq",
                "left": {"kind": "call", "function": {"name": run_name}, "arguments": []},
                "right": term::outcome(&observation(&fixture.expected))},
            "proof": {"kind": "reflexivity"}}));
    }
    (out, excluded)
}

/// The `CoreFixtures` module: every fixture `TargetFixtures` states, lowered.
///
/// # Panics
///
/// Panics when the fixtures without a theorem are not exactly [`EXCLUDED`].
#[must_use]
pub fn module(cases: &[Case]) -> String {
    let cases: Vec<&Case> = cases
        .iter()
        .filter(|case| fixture_module(&case.fixture.name) == TARGET_FIXTURES)
        .collect();
    let mut excluded = Vec::new();
    let mut items = Vec::new();
    for case in cases {
        let (stated, reason) = declarations(case);
        if let Some(reason) = reason {
            excluded.push((case.fixture.name.as_str(), reason));
        }
        items.extend(stated);
    }
    assert_eq!(
        excluded, EXCLUDED,
        "the core fixtures without a theorem are EXCLUDED"
    );
    lx::module_tex(
        FIXTURES,
        &[term::SYNTAX, term::SEMANTICS, SYNTAX, SEMANTICS],
        items,
    )
}
