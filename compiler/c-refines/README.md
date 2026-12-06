# c-core refinement lemmas (Phase 2, tier 3)

C's runtime never wraps a signed value: every operation is preceded by a range
test on exact values. These modules prove those tests and the no-undefined-behaviour
obligations that need no Int product or division law. Each proof is `linear_arithmetic`
and each module verifies on its own (`lexlean verify src/<Module>.lex.tex`).

| Module | Theorems | What it proves |
|---|---|---|
| `CNat` | 7 | `ll_nat_add`'s test `a > UINT64_MAX - b` is exactly overflow; the sum is exact and in range when it passes; `UINT64_MAX - b` does not wrap; `ll_nat_sub` is the saturating subtraction and stays in range |
| `CInt` | 12 | `ll_i64_add_fits`, `ll_i64_sub_fits` and the negation test hold exactly when the result is a 64-bit signed value; each guarded operation and the guard's own `INT64_MAX - b`, `INT64_MIN - b`, `INT64_MAX + b`, `INT64_MIN + b` are defined; the add guard decides `addSpec` |
| `CNarrowU` | 3 | `u8`, `u16`, `u32` sums widened to 64 bits do not wrap |
| `CNarrowS` | 9 | `i8`, `i16`, `i32` sums, differences and negations widened to 64 bits are defined |
| `CShift` | 8 | a shift count taken modulo the width (8, 16, 32, 64) is below it, and unchanged when the guard `n < width` holds |

Unsigned 64-bit values are stated over Int with `0 <= x <= UINT64_MAX` until the core
has a Nat-to-Int bridge. `inLong` and `addSpec` repeat shared-arith's Word64 word for word.
Division, remainder, multiplication and the bit items wait on the Int laws.
