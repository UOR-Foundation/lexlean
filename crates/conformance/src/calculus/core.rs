//! The core fixture modules of the `compiler` project: for each fixture, its
//! program lowered to the imperative core
//! (`lexlean::calculus::imperative::lower`) as a `CoreSyntax.Program`, the
//! core evaluation of its entry on its arguments (`<id>Run`, by
//! `CoreSemantics.run`), and the theorem `<id>Outcome` that the kernel
//! reduces that evaluation to the fixture's expected outcome. The core counts
//! no steps, so a value or an overflow is stated with zero steps: the
//! observation, not the cost, is what the lowering preserves.
//!
//! `CoreFixtures` states the fixtures `TargetFixtures` states, and
//! `CoreReasoningFixtures` those `ReasoningFixtures` states, so neither
//! module outgrows the project's file limit. `CoreHeavyFixtures` states the
//! fixtures [`ISOLATED`] names apart from both: the kernel's check of each
//! needs more memory than all the others of its module together, so those
//! modules verify within a bounded check and the costly ones are checked on
//! their own.
//!
//! A fixture has no theorem, only its program and its evaluation, when
//! ([`EXCLUDED`] names each, with its reason):
//!
//! - its program reaches a kernel-opaque primitive, which Lean's kernel does
//!   not reduce (the same fixtures have no theorem in `TargetFixtures`):
//!   `byte-compare`, `byte-order`, `decimal`, `decimal-overflow`,
//!   `decimal-overflow-wide`, `fixed-decimal-{i8,i16,i32,i64,u8,u16,u32,u64}`
//!   and `split-and-join`. Lean's evaluator, not its kernel, decides these
//!   (TC-04): a regression vector each, not a proof;
//! - its expected outcome is exhaustion, which is no observation, and which
//!   the core's fuel, a bound on the evaluation's depth and not a step
//!   count, does not reproduce: `sum-to-exhausted`.
//!
//! [`fuel`] is the fuel each evaluation is stated at: the fixture's own
//! where the core's evaluation ends within it, else the first doubling of it
//! that does. `structural::run` is the core's fuel convention transcribed,
//! so a theorem here is never one the kernel would refuse for want of fuel,
//! and the writer refuses a fixture whose transcribed outcome is not the
//! stated one.

use lexlean::calculus::imperative::{lower, Arm, ArmShape, Atom, CoreProgram, Function, Rhs, Stmt};
use lexlean::calculus::{structural, term, Outcome};
use serde_json::{json, Value as Json};

use super::{identifier, kernel_reducible, reasoning, Case, RUN_AXIOMS, TARGET_FIXTURES};
use crate::lx;

/// The module stating the fixtures of `TargetFixtures` in the core.
pub const FIXTURES: &str = "CoreFixtures";
/// The module stating the fixtures of `ReasoningFixtures` in the core.
pub const REASONING: &str = "CoreReasoningFixtures";
/// The module stating the fixtures [`ISOLATED`] names in the core.
pub const HEAVY: &str = "CoreHeavyFixtures";
/// The fixtures stated in [`HEAVY`] rather than in [`FIXTURES`] or
/// [`REASONING`]: each alone takes the kernel more than 4 GiB to check.
/// `fixed-checked-wide` from two of its checked 64-bit products with large
/// negative values; `reasoning-plan-5` on its own, though
/// `reasoning-plan-2`, the same plan at another size, does not.
pub const ISOLATED: [&str; 2] = ["fixed-checked-wide", "reasoning-plan-5"];
/// The core fixture modules.
pub const MODULES: [&str; 3] = [FIXTURES, HEAVY, REASONING];
/// The module defining the core syntax.
pub const SYNTAX: &str = "CoreSyntax";
/// The module defining the core evaluation.
pub const SEMANTICS: &str = "CoreSemantics";

/// The core module stating a fixture: [`HEAVY`] for those [`ISOLATED`]
/// names, else the one named after the module that states it in the
/// calculus.
#[must_use]
pub fn fixture_module(fixture: &str) -> &'static str {
    if ISOLATED.contains(&fixture) {
        HEAVY
    } else if super::fixture_module(fixture) == TARGET_FIXTURES {
        FIXTURES
    } else {
        debug_assert_eq!(super::fixture_module(fixture), reasoning::FIXTURES);
        REASONING
    }
}

/// Every fixture with no core theorem, and why.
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
            vec![
                term::nat(*name),
                term::ty(ty),
                rhs(right),
                boolean(*fallible),
            ],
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

/// How many times a fixture's fuel is doubled, at most, to find the fuel
/// its core evaluation ends within.
const FUEL_DOUBLINGS: u32 = 24;

/// The transcribed core evaluation of a fixture at `fuel`, on a stack sized
/// for an evaluation that recurses once per unit of it.
fn transcribed(case: &Case, core: &CoreProgram, fuel: u64) -> Outcome {
    let fixture = &case.fixture;
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(1 << 30)
            .spawn_scoped(scope, || {
                structural::run(core, fuel, fixture.entry, &fixture.arguments)
            })
            .expect("thread")
            .join()
            .expect("the transcribed evaluation ends")
    })
}

/// The fuel a fixture's core evaluation is stated at: the fixture's own
/// where the evaluation ends within it, else the first doubling of it that
/// does. Exhaustion is no observation, and more fuel changes no other
/// outcome, so the choice states nothing about the lowering. A fixture
/// whose expected outcome is exhaustion keeps its own fuel.
///
/// # Panics
///
/// Panics when the transcribed core evaluation is not the fixture's
/// expected observation, or does not end within the doublings tried: a
/// lowering defect, never a reason to drop the fixture.
#[must_use]
pub fn fuel(case: &Case, core: &CoreProgram) -> u64 {
    let fixture = &case.fixture;
    if fixture.expected == Outcome::Exhausted {
        return fixture.fuel;
    }
    let expected = observation(&fixture.expected);
    let mut fuel = fixture.fuel;
    for _ in 0..=FUEL_DOUBLINGS {
        let observed = transcribed(case, core, fuel);
        if observed != Outcome::Exhausted {
            assert_eq!(
                observed, expected,
                "fixture {}: the core evaluates {observed:?} at fuel {fuel}, the fixture states {expected:?}",
                fixture.name
            );
            return fuel;
        }
        fuel = fuel.saturating_mul(2);
    }
    panic!(
        "fixture {}: the core evaluation does not end within fuel {fuel}",
        fixture.name
    );
}

/// Why a fixture has no core theorem, or `None` when it has one.
#[must_use]
pub fn exclusion(case: &Case) -> Option<&'static str> {
    if case.fixture.expected == Outcome::Exhausted {
        Some(EXHAUSTED)
    } else if kernel_reducible(&case.fixture) {
        None
    } else {
        Some(OPAQUE)
    }
}

/// A fixture lowered to the core.
///
/// # Panics
///
/// Panics when the fixture does not lower, which every fixture does.
#[must_use]
pub fn lowered(case: &Case) -> CoreProgram {
    lower(&case.fixture.program)
        .unwrap_or_else(|reason| panic!("fixture {} does not lower: {reason}", case.fixture.name))
}

/// The declarations stating one fixture in the core, and why it has no
/// theorem, if it has none.
fn declarations(case: &Case) -> (Vec<Json>, Option<&'static str>) {
    let fixture = &case.fixture;
    let id = identifier(&fixture.name);
    let lowered = lowered(case);
    let program_name = format!("{id}Program");
    let run_name = format!("{id}Run");
    let run = json!({"kind": "call", "function": term::member(SEMANTICS, "run"), "arguments": [
        term::nat(fuel(case, &lowered)),
        {"kind": "call", "function": {"name": program_name}, "arguments": []},
        term::nat(fixture.entry),
        term::list(&target("Value"), fixture.arguments.iter().map(term::value).collect())
    ]});
    let mut out = vec![
        json!({"kind": "definition", "name": program_name, "parameters": [], "result": core("Program"), "body": program(&lowered)}),
        json!({"kind": "definition", "name": run_name, "parameters": [], "result": term::named(term::SEMANTICS, "Outcome"), "body": run, "axioms": RUN_AXIOMS}),
    ];
    let excluded = exclusion(case);
    if excluded.is_none() {
        out.push(
            json!({"kind": "theorem", "name": format!("{id}Outcome"), "parameters": [],
            "axioms": RUN_AXIOMS,
            "statement": {"kind": "eq",
                "left": {"kind": "call", "function": {"name": run_name}, "arguments": []},
                "right": term::outcome(&observation(&fixture.expected))},
            "proof": {"kind": "reflexivity"}}),
        );
    }
    (out, excluded)
}

/// The core fixture module `name`, one of [`MODULES`]: every fixture it
/// states, lowered.
///
/// # Panics
///
/// Panics when the module's fixtures without a theorem are not exactly
/// those [`EXCLUDED`] names.
#[must_use]
pub fn module(name: &str, cases: &[Case]) -> String {
    assert!(MODULES.contains(&name), "{name} is a core fixture module");
    let stated = |fixture: &str| fixture_module(fixture) == name;
    let mut excluded = Vec::new();
    let mut items = Vec::new();
    for case in cases.iter().filter(|case| stated(&case.fixture.name)) {
        let (declared, reason) = declarations(case);
        if let Some(reason) = reason {
            excluded.push((case.fixture.name.as_str(), reason));
        }
        items.extend(declared);
    }
    let expected: Vec<(&str, &str)> = EXCLUDED
        .into_iter()
        .filter(|(fixture, _)| stated(fixture))
        .collect();
    assert_eq!(
        excluded, expected,
        "the fixtures of {name} without a theorem are those EXCLUDED names"
    );
    lx::module_tex(
        name,
        &[term::SYNTAX, term::SEMANTICS, SYNTAX, SEMANTICS],
        items,
    )
}
