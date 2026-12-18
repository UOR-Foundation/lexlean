# ADR-0010: Facts for `linear_arithmetic`, and a two-sided product law

Status: Proposed. Not accepted. The repository owner accepts or rejects this
record; acceptance of the decision does not admit a pull request, which also
needs an independent exact-revision approval under
[ADR-0001](ADR-0001-architecture-admission.md).

## Context and alternatives

A bound on a sum of products, such as "a dot product of signed bytes with
inputs within a stated limit fits a fixed width", is proved by induction over
the row. The step needs three things together: the bound on one product, the
induction hypothesis at the rest of the row, and linear arithmetic over both.

The proof forms cannot state that step:

- `linear_arithmetic` ends in `omega`. It names prior document definitions to
  unfold and nothing else, so no law, no prior theorem and no instance of the
  induction hypothesis reaches `omega`. A hypothesis that is in the context
  does not help when its premise is not arithmetic, such as `within limit rest
  = true`: `omega` cannot discharge it.
- `law` and `apply` lower to one `exact`, so they prove a statement that is
  exactly the law or the theorem at its arguments, and nothing that combines
  it with another fact.
- `simplify` uses a hypothesis as a rewrite rule, which closes equations and
  not inequalities over sums.

No registered law bounds a product of two signed unknowns either.
[ADR-0007](ADR-0007-multiplication-order-laws.md) added
`int_mul_le_mul_right`, which needs the common factor nonnegative.

The alternatives are:

- add a nonlinear arithmetic procedure, which widens the proof kinds and the
  trusted automation;
- add a general tactic block, which the language forbids (§16.12);
- let `linear_arithmetic` state named facts before its fixed script, and add
  one law that bounds a product on both sides.

## Decision

1. `linear_arithmetic` takes an optional list `facts`. A fact is one of
   `law{name, type_arguments, arguments}`, a registered law that takes no
   premise theorem; `apply{theorem, type_arguments, arguments}`, a prior
   theorem; or `hypothesis{name, arguments}`, a hypothesis a `cases` or
   `induction` branch binds. Each is checked as the `law` and `apply` proofs
   check theirs. The script introduces the goal, states each fact as
   `llFact1`, `llFact2`, ..., clears every hypothesis a fact names, runs the
   first rewriting, rewrites each fact with the context so that a premise the
   context holds becomes `True` and is dropped, and continues as it always
   has. With no fact the script is the one it has always been, byte for byte.
2. `LexLeanRuntime.Laws` gains `int_mul_within (a b p q : Int) : -p <= a ->
   a <= p -> -q <= b -> b <= q -> -(p * q) <= a * b /\ a * b <= p * q`, proved
   from Lean's core, registered with no premise.

Constraints:

- A fact adds no claim. What it states is the law's, the theorem's or the
  hypothesis's own statement at the given arguments, and Lean checks the
  application. The proof still carries no tactic name, option or lemma of the
  author's choosing.
- No Mathlib import and no nonlinear procedure is added. `omega` is still the
  only decision procedure, and it still reads a product of two unknowns as an
  atom: the law is what relates the atoms.
- The discharge step is `simp only [*, eq_self, true_implies]` at the facts
  alone. It can use every hypothesis in the context as a rewrite rule, which
  is why a hypothesis a fact names is cleared first: an instance of the
  induction hypothesis would otherwise be rewritten to `True` by the
  hypothesis it is an instance of.
- The schema `lexlean/semantic-module/3` gains one optional field. Every
  committed module is unchanged.

## Consequences

- `linear_arithmetic` is wider than ADR-0007 left it: a proof can now bring a
  chosen fact into the arithmetic. This is the reason for a record.
- A proof that states facts depends on the axioms of those facts as well as on
  those of the script.
- The names `llFact1`, `llFact2`, ... are reserved in a proof that states
  facts.

## Disposition

Proposed. No issue or pull request is closed by this record.
