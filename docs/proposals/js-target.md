# A JavaScript target: design

Draft for owner acceptance, written 2026-12-01, against `release/v0.5` at `ef26cc2a7`. Normative text is `SPEC.md`; this document explains and asks. It is a proposal only: it adds this one file and changes no specification text, register row, language data, compiler code, or generated document. No prototype has been run for it. Every claim about LexLean below cites the section it rests on; every claim about JavaScript cites the standard or is marked as an assumption to check.

It is the companion of the WebAssembly target proposal (`docs/proposals/wasm-target.md`, pull request #654). The two share their method, and section 7 says how to choose between them. Where this document reuses a mechanism from that one, it names it rather than repeating it.

## 1. Summary

LexLean realizes a production root only as Rust (`rust-core`, `rust-std`, §17.13). The proposal is a fourth realization of the same calculus (§17.14): JavaScript source text, as one ECMAScript module, that every browser, Node.js, Deno, and Bun can load with no build step.

1. One new target profile, `js-std` (allocation, 64-bit widths), admitting exactly what `rust-std` admits.
2. A machine model `JsSyntax` and `JsSemantics` in `compiler/`, written as LexLean. It covers a closed, small subset of ECMAScript and mirrors `RustSyntax` and `RustSemantics`.
3. A renderer from a target program to a closed JavaScript AST, printed in one fixed layout. Every construct carries its calculus origin, as in the Rust backend (§17.16).
4. Certificate B for `js-std`, by the `Corr` route of §17.17: soundness is proved once, and each root only checks decidable side conditions.
5. Certificate R, the round trip, as in the WebAssembly proposal: a parser for the subset, and one theorem that parsing a rendering gives back the canonical program. For a target whose output is source text, this is the first round-trip theorem LexLean would hold.
6. A typed boundary for callers: a generated TypeScript declaration file, and an exported entry that checks every argument at run time before the program sees it.

**What it buys.** A model becomes a readable library that any JavaScript program can import and call, with its meaning proved on a model of the language. It also becomes the first source-text target of the recipe, which section 9 needs for Java.

**What it costs.** `nat`, `int`, and the 64-bit widths become `BigInt`, which is slow. The machine model is transcribed from ECMA-262, a much larger and less formal specification than WebAssembly's. Engines' agreement with it stays evidence, as `rustc`'s does.

Decisions that need the owners, with a recommendation on each (reasons in section 8):

| # | Decision | Recommendation |
| --- | --- | --- |
| D1 | Whether JavaScript source is a target of its own | Yes, after or beside WebAssembly, for interoperability and readable output, not for speed |
| D2 | Profiles | `js-std` only. A heap-free `js-core` has no use, since every JavaScript value lives on a collected heap |
| D3 | Representation of `nat`, `int`, `u64`, `i64` | `BigInt`, range-checked after every operation. Widths of 32 bits and below as `Number`, which is exact there |
| D4 | The JavaScript subset | Strict-mode module code with `const`, function declarations, `return`, `if`, `===`, the integer operators, frozen object literals, and calls. Nothing else: no `let`, `var`, loops, `this`, classes, `arguments`, `eval`, getters, prototypes, exceptions, or `async` |
| D5 | Function values | Defunctionalized into one ADT per function type, as in Rust (§17.14). No JavaScript closures |
| D6 | Where the machine model lives | `compiler/JsSyntax.lex.tex` and `compiler/JsSemantics.lex.tex`, source under §17.21. ECMA-262 is an authority row, never a LexLean claim |
| D7 | What the engines' agreement is | `build` evidence: a differential across V8, SpiderMonkey, JavaScriptCore, and engine262, plus the test262 cases for the subset. Never called proved |
| D8 | Certificate R | Yes. It needs the renderer and the parser as LexLean definitions, the same move the WebAssembly proposal makes |
| D9 | Caller boundary | A generated `.d.ts` file, and run-time checks of every argument at the exported entry. A value that fails them is a typed refusal, never coerced |

## 2. What exists

These are the facts of `docs/proposals/wasm-target.md` section 2, which hold unchanged here:

- two targets, `rust-core` and `rust-std` (§17.13);
- one closed calculus of immutable values (§17.14);
- certificates A, B, and E (§17.17);
- the target descriptor (§24.7);
- `check` as WASI (`CL-25`);
- command roots (`RB-24`).

Nothing in the tree renders JavaScript.

## 3. Why JavaScript, and why not only WebAssembly

- **Callers.** A WebAssembly module's exports take numbers and references. A caller who holds a JavaScript object needs glue to convert it, and that glue would be unproved code beside the model. A JavaScript module's exports take JavaScript values directly, so the only unproved code at the boundary is the engine itself.
- **Readability.** The output is source a reviewer can read beside the model, and it carries the origin of every function. A binary module needs a tool to be read.
- **Reach.** The same file runs in a browser and in every server runtime, with no instantiation step and no toolchain.
- **A source-text target.** Certificate R for a printed language, with its printer and parser, is the part Java needs and WebAssembly does not exercise (section 9).

**Why WebAssembly still comes first.** Its machine model is smaller and is already formal. Its 64-bit integers are native, and its speed is closer to Rust's. The JavaScript target trades those for reach and readability.

## 4. Non-goals

- Running JavaScript that LexLean did not write, or saying anything about it.
- Floating point (see `docs/proposals/floating-point.md`). No `Number` that is not an exact integer is ever produced.
- Speed comparable to `rust-std` or WebAssembly.
- Interoperating with objects the program did not build, beyond the checked entry of D9.
- New effects. Network, timers and concurrency are the separate gap named in section 8 of the WebAssembly proposal, unchanged here.

## 5. Design

### 5.1 Registry row

One row is added to `language/production-1.2.toml`. This changes the language-1.2 compiler-semantics ID (§17.13).

| Target | `allocation` | `natural_bits` | `integer_bits` | Admits |
| --- | --- | --- | --- | --- |
| `js-std` | true | 64 | 64 | exactly the programs `rust-std` admits |

### 5.2 Representation

| Calculus | JavaScript |
| --- | --- |
| `unit` | `undefined` |
| `bool` | `true`, `false` |
| `ordering` | `-1`, `0`, `1` |
| `u8`..`u32`, `i8`..`i32` | `Number`, range-checked after every operation; exact, since every such value is below 2^53 |
| `nat`, `u64`, `int`, `i64` | `BigInt`, range-checked against the target width after every operation |
| `R<T>` (fallible) | a frozen `{ok: true, v}` or the one frozen `OVERFLOW` value of the runtime |
| ADT | a frozen object `{t: <constructor index>, f0, f1, ...}`. A match reads `t` |
| `string` | a JavaScript string. No string primitive uses JavaScript's code-unit `length`, indexing, or comparison. Each is a runtime helper that computes the unit and the order §17.14 defines |
| `bytes` | a `Uint8Array` that generated code never writes after building it. The AST has no node that writes an element (section 5.3) |
| `list` | a frozen cons object `{h, t}`, or `null` for the empty list |
| `option`, `pair` | as ADTs of one fixed shape |
| function value | defunctionalized (D5): an ADT per function type and one `apply` function that dispatches on `t` |

Arithmetic never relies on JavaScript's coercions: every operator in the subset has operands of one representation, and the static rules of the AST (section 5.3) enforce that. Overflow returns `OVERFLOW`, which every caller tests and returns, exactly like `?` in Rust. Recursion is ordinary calls. No engine but one implements proper tail calls (an assumption to check), so the target, like Rust, makes no tail-call or stack-depth guarantee. Stack exhaustion is the `recursion` effect's abort (§17.13), never an observable value.

### 5.3 The machine model

`compiler/JsSyntax.lex.tex` defines the closed AST of D4. Identifiers are generated from a closed kind and an index, as in §17.16, and the export name is the one the package manifest declares. `compiler/JsSemantics.lex.tex` defines a fuel-indexed evaluator over it, with an outcome of value, `OVERFLOW`, or exhausted. Each rule cites the ECMA-262 algorithm it was transcribed from.

The subset is chosen so that every rule is a short algorithm in ECMA-262 with no observable dependence on the host:

- no property lookup through a prototype (every object read is an own data property of a frozen object the program built);
- no implicit conversion;
- no exception;
- no global object.

The printer writes `"use strict"` and freezes every object it builds, and the model treats a write to a frozen object as unreachable, because the AST cannot express one.

### 5.4 Renderer and canonical text

`lexlean::calculus::js` lowers a program to the AST, checks it, then prints it in one fixed layout. The layout is fixed in:

- indentation;
- line breaks;
- one declaration per line;
- function order as program order;
- number literals in canonical decimal with an `n` suffix for `BigInt`;
- string literals by LexLean's own escaper, as in §17.16 (printable ASCII as itself, `"` and `\` escaped, every other scalar as `\u{..}`).

No byte depends on a formatter or on the Unicode tables of the host. The module's identity is the κ-label of its bytes. One leading comment names the root, the semantic ID, and the κ-label of the lowered program. It is the only comment, and certificate R reads it.

### 5.5 Certificate B for `js-std`

The module `LexLeanPreserve.C<hex>.R<i>.JsStd` proves `∀ n f, FunSemJs program module n f`, with the shape of `FunSem` (§17.17). If the calculus evaluates `f` at fuel `n` to an observation other than `stuck`, then `JsSemantics`, invoked on the module's function for `f` with the represented arguments, ends in an outcome that realizes it. The proof follows the existing route: an inductive `CorrJs` with one constructor per lowering shape, `sound` proved once by induction, and a derivation per root.

**What stays evidence.** Two things are not proved:

1. **The transcription.** That `JsSemantics` matches ECMA-262 for the subset is checked by running test262's cases for the subset's features against the LexLean evaluator. That is `build` evidence, and the subset of test262 used is listed by κ-label.
2. **The engines.** That V8, SpiderMonkey and JavaScriptCore run the module as ECMA-262 says is `build` evidence, from a differential of every fixture with an observable outcome across those engines and engine262, an implementation written to follow the specification step by step.

ECMA-262 is prose algorithms, not a formal semantics, so this gap is wider than WebAssembly's. The subset of D4 is what keeps it reviewable.

### 5.6 Certificate R for source text

```lean
theorem roundtrip : ∀ p, Valid p → parse (print (render p)) = some (canon p)
```

`print` is the printer of section 5.4. `parse` accepts exactly the text the printer can write, and nothing that differs from it by a space. Every other text is refused with a registered diagnostic (R5). The four consequences are those of the WebAssembly proposal's section 5.6:

- printing is injective;
- the target text and the canonical programs are in bijection on the printer's image;
- with certificate A, the meaning of a root can be recovered from its text alone;
- `render`, `print`, and `parse` must be LexLean definitions, so the Rust renderer is held to them by a differential.

### 5.7 The caller boundary

The package carries the module, a `.d.ts` declaring the entry's parameter and result types as TypeScript types, and `package.json` with no dependencies. The entry checks every argument against its calculus type at run time, and refuses one that fails the check with a typed refusal naming the parameter. The checks:

- `BigInt` in range;
- integer `Number` in range;
- string well formed (no lone surrogate);
- an object with exactly the fields of a constructor, frozen;
- a list built of such objects.

TypeScript's own checking is a convenience for callers and no part of any claim.

### 5.8 Commands

A command root (`RB-24`) is exported as `step(state, event)`, which returns `[state, request]`. The host driver of the WebAssembly proposal (its section 5.7) serves it unchanged: the same driver file, pinned by label, the same mapping of `files` and refusal of `process` in a browser. The same command can therefore be compared across `rust-std`, `wasm-gc` and `js-std` by replaying one transcript.

## 6. Phases

Each lands as its own pull request, with its register rows, scenarios and failing tests first.

| Phase | Delivers | Exit condition |
| --- | --- | --- |
| 0. Spike | A hand-written `JsSyntax` and `JsSemantics` for `Number`, `BigInt`, `if`, and calls; 10 fixtures rendered by a scratch printer and run in three engines and engine262 | Outcomes equal the calculus's on every fixture; kernel cost of one certificate B measured; `BigInt` slowdown against `rust-std` measured |
| 1. `js-std` first-order | Registry row, renderer, model, `CorrJs`, certificate B, engine differential | Every first-order `rust-std` fixture certified on `js-std` |
| 2. Heap values | Strings, bytes, lists, ADTs, function values | Every `rust-std` fixture certified on `js-std`; `helpdesk` (`EX-09`) runs from its `.js` file |
| 3. Certificate R | Printer and parser as LexLean; `roundtrip` proved once | `roundtrip` kernel-checked with an exact axiom set; planted printer defects refused |
| 4. Boundary and commands | `.d.ts`, entry checks, shared host driver | A command's transcript equal on `rust-std` and `js-std` |

## 7. Choosing between the two proposals

| Need | Target |
| --- | --- |
| Speed close to native, smallest trust gap | WebAssembly (`wasm-gc`) |
| Called from JavaScript objects with no glue | JavaScript (`js-std`) |
| Output a reviewer reads beside the model | JavaScript |
| Runs with no heap | WebAssembly (`wasm-core`) |
| First step toward Java | JavaScript, for its source-text certificate R |

Both can be eligible for the same root at once. A root's report then lists both targets, and the transcripts of one command can be compared across them.

## 8. Reasons for the recommendations

- **D1.** Reach and readability are real needs that WebAssembly does not meet, and the method costs little once it exists for WebAssembly.
- **D2.** A `js-core` would admit no program `js-std` refuses and would run no differently.
- **D3.** `BigInt` is the only exact 64-bit integer in JavaScript. `Number` is exact only to 2^53, which is above every width of 32 bits and below.
- **D4.** Each excluded feature brings host-dependent or coercing behaviour into the model. The calculus needs none of them.
- **D5.** It reuses the proved correspondence of the Rust backend. JavaScript closures would need a model of environments and capture for no gain the calculus can observe.
- **D6, D7.** This is the same boundary `AGENTS.md` and §17.14 draw: a cited standard and a compiler's agreement are evidence, never proof.
- **D8.** A round trip on source text is the claim that "one model, many languages" can actually check.
- **D9.** A boundary that coerces would let a caller's value change meaning silently.

## 9. Toward Java

Java source is the next text target. It reuses the parts of this one that a printed language needs:

- the closed-AST printer;
- the parser for certificate R;
- the caller boundary.

It adds a machine model transcribed from the Java Language Specification. Its machine is in one respect closer to the calculus than JavaScript's: it has 64-bit `long` with `Math.addExact` and its kin for checked arithmetic.

## 10. Open questions

1. The measured `BigInt` cost on the `production-coverage` fixtures, which decides whether D3 needs a faster representation for values proved to fit in 2^53.
2. Which engines implement proper tail calls, so the statement that the target guarantees none stays accurate.
3. The exact test262 subset that covers D4, and whether engine262's version pins cleanly.
4. Whether the frozen-object representation measurably slows engines, against unfrozen objects the AST still never writes.
