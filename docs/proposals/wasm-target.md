# A WebAssembly target: design

Draft for owner acceptance, written 2026-12-01, against `release/v0.5` at `ef26cc2a7`. Normative text is `SPEC.md`; this document explains and asks. It is a proposal only: it adds this one file and changes no specification text, register row, language data, compiler code, or generated document. No prototype has been run for it. Every claim about LexLean below cites the section it rests on; every claim about WebAssembly cites the standard or is marked as an assumption to check.

## 1. Summary

LexLean realizes a production root on two machine profiles, `rust-core` and `rust-std` (§17.13). Both end in Rust text that the pinned `rustc` compiles. So a model cannot become a running program without a native Rust toolchain, and the whole chain from model to running program cannot run in a browser tab.

The proposal is a third realization of the same calculus (§17.14): WebAssembly, written directly as module bytes, with no compiler after LexLean.

1. Two new target profiles, `wasm-core` (no heap, the analogue of `rust-core`) and `wasm-gc` (heap values as WebAssembly GC structs and arrays, the analogue of `rust-std`).
2. A machine model `WasmSyntax` and `WasmSemantics` in `compiler/`, written as LexLean, covering exactly the instructions the renderer emits. It mirrors `RustSyntax` and `RustSemantics`.
3. A renderer from a target program to a closed WebAssembly AST, then to canonical binary bytes. It adds no new meaning: every construct carries its calculus origin, as the Rust backend's does (§17.16).
4. Certificate B for each wasm profile: per root, a kernel-checked theorem that the module computes the lowered program. It reuses the `Corr` pattern of §17.17: soundness is proved once, by induction, and each root only checks decidable side conditions.
5. A new certificate R, the round trip: a decoder from the rendered module back to the target program, and one theorem, proved once, that decoding a rendering gives back the program it was rendered from. This is the precise, provable form of "bijective" (section 5.6).
6. Command roots (`RB-24`) run in a browser through a small host driver written in JavaScript, which carries out the `files` requests over the browser's private file system and refuses `process` requests.

**What it buys.** A model can be checked, proved, rendered, and run in one browser tab, with no Rust toolchain and no Node.js. The machine the certificates speak of is a transcription of a standard with a formal specification, not of a compiler's behaviour, so the gap that remains is smaller than the one in Rust's `rustc` evidence (section 5.5).

**What it does not buy.** It adds no input or output beyond what `LexLeanStd.Host` already models (files and child processes). Sockets, timers and concurrency are a separate gap, the larger one, and need their own proposal (section 8).

Decisions that need the owners, with a recommendation on each (reasons in section 7):

| # | Decision | Recommendation |
| --- | --- | --- |
| D1 | Whether WebAssembly is a target of its own, not Rust compiled to wasm | Yes. Only a direct target removes the native toolchain from the build |
| D2 | Profiles | `wasm-core` first, then `wasm-gc`. No linear-memory heap profile |
| D3 | Which WebAssembly | Core 3.0, restricted to: integer instructions, multi-value results, GC structs and arrays, and `return_call` once a root needs it. No floats, SIMD, threads, exceptions, or `memory64` |
| D4 | Function values | Defunctionalized into one ADT per function type, as in Rust (§17.14). No `funcref` or `call_ref` |
| D5 | Where the machine model lives | `compiler/WasmSyntax.lex.tex` and `compiler/WasmSemantics.lex.tex`, source under §17.21, beside the Rust machine |
| D6 | What the engines' agreement is | `build` evidence, as `rustc`'s is: a differential across V8, SpiderMonkey, JavaScriptCore, and the reference interpreter. Never called proved |
| D7 | Certificate R (round trip) | Yes, for the wasm profiles first. It makes no claim about modules LexLean did not write |
| D8 | Who writes the renderer | Rust in `lexlean::calculus::wasm` first, like the Rust backend. Move it to a LexLean module once certificate R needs the renderer as a definition (section 5.6) |
| D9 | The browser host driver | Handwritten JavaScript outside every identity, like `lean/wasm-prover/driver/`, and pinned by its BLAKE3 label in the target descriptor's `runtime` |

## 2. What exists

- **Targets.** Language 1.2 registers `rust-core` and `rust-std` and nothing else (§17.13). The name `rust-wasm` appears only in conformance cases, where it is refused as an unregistered target (`crates/conformance/src/cases/production.rs`). No Java, JavaScript, or WebAssembly descriptor exists.
- **Calculus.** One closed calculus of immutable values with no mutable state, references, or aliasing; monomorphic functions; exhaustive matches; checked arithmetic (§17.14). This is the only input a backend reads, so a new backend needs no change to the language.
- **Preservation.** Certificate A relates the root to its lowered program; certificate B relates the program to the crate on the declared Rust machine; certificate E states the exported entry's result (§17.17). Agreement between `rustc` and that machine is `build` evidence, not proof (§17.14).
- **Target descriptor.** `lexlean/target-descriptor/2` pins a target by `id`, `allocation`, `natural_bits`, `integer_bits`, and the BLAKE3 labels of its `renderer` and `runtime` (`api/schemas/target-descriptor.schema.json`, §24.7).
- **Browser.** `check` already builds for `wasm32-wasip1` and runs under any WASI host, browser workers included (`CL-25`, §8). A WebAssembly prover runs Lean's elaborator and kernel in a browser worker (`lean/wasm-prover/`), and, on the default branch but not yet on this line, phase 0 of kernel-term emission lets Lean's kernel judge proofs in a tab without the elaborator (`docs/kernel-terms/DESIGN.md` there). Native `verify` still starts `lean` and `leanchecker` as child processes.
- **Commands.** A `rust-std` root of type `Option S -> Host::Event -> S * Host::Request` is a command, and its driver is the LexLean module `RuntimeHost` (`RB-24`). The requests cover files and child processes only.

## 3. Why a direct target

**Not Rust compiled to wasm.** A `rust-std` crate can already be built for `wasm32-unknown-unknown`. That keeps `rustc` and LLVM in the build, which a tab cannot run, and it adds a second unproved compiler stage (LLVM's code generation) to the one certificate B already leaves open. A direct target removes both.

**Not JavaScript.** JavaScript numbers are binary64 floats, so `nat` and `int` would have to be `BigInt` or emulated. The language has no small formal specification to transcribe. A WebAssembly module, by contrast, has 64-bit integers, a validation algorithm, and a formal specification that the standard itself states ([WebAssembly 3.0](https://webassembly.org/news/2025-09-17-wasm-3.0/)).

**Why GC and not linear memory.** The calculus's values are immutable trees (§17.14). WebAssembly GC gives immutable structs and arrays that the engine allocates and frees. A linear-memory heap would need an allocator, and a collector or reference counting, written by us and proved by us. That is a large proof obligation the calculus does not ask for. GC and tail calls are part of WebAssembly 3.0 and shipped in the three main engines. The exact first versions are an assumption to check before D3 is fixed ([web.dev](https://web.dev/blog/wasmgc-wasm-tail-call-optimizations-baseline), [caniuse](https://caniuse.com/mdn-webassembly_tail-calls)).

## 4. Non-goals

- Running WebAssembly that LexLean did not write, or saying anything about it.
- Floating point (see `docs/proposals/floating-point.md`), SIMD, threads, shared memory, exceptions.
- A stable ABI for the exported functions beyond the one entry the package manifest declares, as in Rust (§17.14).
- New effects. Sockets, timers and an event loop are section 8.
- Changing certificate A or the lowering. Every wasm root reuses the program certificate A already speaks of.

## 5. Design

### 5.1 Registry rows

Two rows are added to `language/production-1.2.toml`. Like every registry change, this changes the language-1.2 compiler-semantics ID (§17.13).

| Target | `allocation` | `natural_bits` | `integer_bits` | Admits |
| --- | --- | --- | --- | --- |
| `wasm-core` | false | 64 | 64 | exactly the programs `rust-core` admits |
| `wasm-gc` | true | 64 | 64 | exactly the programs `rust-std` admits |

Equal admission is deliberate. A root eligible for `rust-std` is then eligible for `wasm-gc` with no new disposition in the construct table, and the eligibility report gains a target without changing its closure.

### 5.2 Representation

| Calculus | WebAssembly |
| --- | --- |
| `unit` | no value (empty result) |
| `bool`, `ordering` | `i32` (0/1; 0/1/2 for less/equal/greater) |
| `u8`..`u32`, `i8`..`i32` | `i32`, kept in range after every operation |
| `nat`, `u64` | `i64` read as unsigned |
| `int`, `i64` | `i64` |
| `R<T>` (fallible) | two results, `(i32 status, T)`, by multi-value. `Err(Overflow)` is status 1 |
| ADT | one GC struct type per constructor, each a subtype of one base struct with an immutable `i32` tag. A match reads the tag, then casts |
| `string`, `bytes` | immutable `(array i8)`. A string is its UTF-8 bytes, which the calculus already makes canonical |
| `list` | an immutable cons struct (head, tail). The contiguous-run layout of `rust-std` is a later optimization, not a first step |
| `option`, `pair` | as ADTs of one fixed shape |
| function value | defunctionalized: one ADT per function type, and one `apply` function that dispatches on its tag (D4) |

Checked arithmetic is written as explicit comparisons before the operation, since WebAssembly integer operations wrap. That is the same discipline the Rust renderer gets from `checked_*`. Overflow never traps. It returns status 1, which the caller propagates, exactly like `?` in Rust. Out-of-fuel and stack exhaustion stay non-observable, as in §17.14.

### 5.3 The machine model

`compiler/WasmSyntax.lex.tex` defines the closed AST: module, types, functions, and only the instructions of section 5.2. `compiler/WasmSemantics.lex.tex` defines a fuel-indexed evaluator over it, with an outcome type of value, trap, or exhausted. It is the analogue of `RustSemantics::invoke` (§17.17). Each instruction's rule is transcribed from the corresponding reduction rule of the WebAssembly 3.0 specification, and each transcribed rule names the section it came from, so a reviewer can compare them line by line. The specification is cited as an authority row in `model/authorities.toml` (`some-true`), never restated as a LexLean claim, as Lean's guarantees are (`AGENTS.md`).

### 5.4 Renderer and canonical bytes

`lexlean::calculus::wasm` lowers a program to the closed AST and checks it, then prints the binary encoding. As in the Rust backend, the AST has no node for arbitrary bytes, every construct carries its calculus origin, and there is one fixed layout:

- section order;
- type indices in first-use order;
- function indices in program order;
- LEB128 always minimal;
- no custom sections except one `lexlean.origin` section that maps each function to its calculus function.

The bytes therefore depend only on the program, and the module's identity is the κ-label of those bytes. The module must also pass the engine's own `WebAssembly.validate`, and a module that fails it is the internal error `LLI9001`.

### 5.5 Certificate B for the wasm profiles

The module `LexLeanPreserve.C<hex>.R<i>.WasmCore` or `.WasmGc` proves, for the program and the module as literals:

```lean
theorem root : ∀ n f, FunSemWasm program module n f
```

`FunSemWasm` has the shape of `FunSem` (§17.17). If the calculus evaluates `f` at fuel `n` to an observation other than `stuck`, then the machine, invoked on the module's function for `f` with the encoded arguments, ends in an outcome that realizes it: the value with status 0, or status 1 for `overflow`. The proof follows certificate B's existing route. An inductive `CorrWasm` has one constructor per lowering shape, each with decidable side conditions. `sound` is proved once, by induction on fuel and derivations. Each root needs only a derivation that the side conditions hold.

**What stays evidence.** Two things are not proved:

1. **The transcription.** That `WasmSemantics` matches the specification is a cited standard. It is checked by running the standard's test suite, for the instructions in scope, against the LexLean evaluator. That is `build` evidence.
2. **The engine.** That a browser's engine runs the module as the specification says is `build` evidence. It comes from a differential of every fixture, with an observable outcome, across V8, SpiderMonkey, JavaScriptCore, and the specification's reference interpreter.

The Rust backend has the same two gaps, but its machine model has no formal specification to be checked against, and its compiler is the much larger `rustc` and LLVM. Here the gap is smaller.

### 5.6 Certificate R: what "bijective" can mean

The rendering is a function from valid programs to modules. Certificate R states that it loses nothing:

```lean
theorem roundtrip : ∀ p, Valid p → decode (render p) = some (canon p)
```

`decode` reads the AST and the `lexlean.origin` section back into a program. `canon` is the canonical form of §17.14. Four consequences follow:

- `render` is injective on canonical programs, because two programs with the same module have the same decoding.
- On the image of `render` (the modules LexLean writes), `render` and `decode` are mutually inverse. That is a bijection between canonical programs and their modules, and it is the most a bijection can claim. An arbitrary module is outside the image: `decode` refuses it with a registered diagnostic and never guesses (R5).
- Combined with certificate A, the root's meaning can be recovered from the module's bytes alone.
- `render` and `decode` must be LexLean definitions for the kernel to state R about them. So the renderer starts in Rust (D8, for speed of landing) and moves to a language-1.2 module in `compiler/` before certificate R. The Rust renderer then becomes an implementation that a differential holds to the LexLean one, as the bootstrap components are held to their oracle (`BS-01`..`BS-06`).

The same theorem shape applies unchanged to any later target (section 9). That is what "one model, projected into any language" can claim and prove.

### 5.7 Commands in a browser

A command root (`RB-24`) is exported as `step(state, event) -> (state, request)`. The host driver is a small JavaScript file pinned by label (D9). It loops: it calls `step`, carries out the request, and turns the result into the next event. The driver maps requests as follows:

- **`files`:** the browser's origin-private file system. Paths are resolved within it, so the authority is narrower than on a native host. That difference is stated in the descriptor's `statement` and never hidden.
- **`process`:** refused with the existing refusal arms (`processOff`), since a tab cannot start a process.
- **`exit`:** ends the loop with its code.

The driver is the only unproved code that performs effects. Its correctness is evidence: a recorded event and request transcript is replayed against the same root on `rust-std`, and the two transcripts must be equal.

### 5.8 The browser-only pipeline

With this target, every step runs in a tab:

1. `check`, as WASI.
2. Proofs judged by Lean's kernel as WebAssembly.
3. Lowering and rendering, inside the same `lexlean` WASI module, so no toolchain runs.
4. `WebAssembly.instantiate`.

Two parts still need the native toolchain. Certificates A, B and R are elaborated by Lean, so `verify` is still native until the in-tab prover or kernel-term emission can judge them. Until then a tab can run a module whose certificates were verified elsewhere, bound to it by κ-label. It cannot claim to have verified them itself, since R9 requires Lean elaboration for verified status.

## 6. Phases

Each phase lands as its own pull request, with its register rows, scenarios and failing tests first.

| Phase | Delivers | Exit condition |
| --- | --- | --- |
| 0. Spike | A hand-written `WasmSyntax` and `WasmSemantics` for `i32`/`i64`, `call`, `if`, and `block`; 10 `rust-core` fixtures rendered by a scratch renderer and run in Node and one browser | Outcomes equal the calculus's on every fixture; measured kernel cost of one certificate B |
| 1. `wasm-core` | Registry row, renderer, machine model, `CorrWasm`, certificate B, engine differential | Every `rust-core` fixture of §17.14 certified on `wasm-core` |
| 2. `wasm-gc` | GC representation of section 5.2, lists and strings | Every `rust-std` fixture certified on `wasm-gc`; `helpdesk` (`EX-09`) runs in a tab |
| 3. Certificate R | Renderer and decoder as LexLean; `roundtrip` proved once; Rust renderer held to it by differential | `roundtrip` kernel-checked with an exact axiom set; planted renderer defects refused |
| 4. Browser commands | Host driver, OPFS files, transcript replay | A command root's transcript equal on `rust-std` and `wasm-gc` |
| 5. In-tab build | Renderer inside the `wasm32-wasip1` executable | A tab goes from source to a running module with no network and no native process |

## 7. Reasons for the recommendations

- **D1.** Only a direct target removes the native toolchain. Rust to wasm keeps `rustc` and LLVM and so adds trust rather than removing it.
- **D2.** `wasm-core` is small enough to prove the method end to end. A linear-memory heap would need a proved allocator, which the calculus's immutable values do not need.
- **D3.** Each feature included is one LexLean has a use for today. Everything excluded is either outside the calculus (floats, threads) or not needed by it (exceptions, since overflow is a value).
- **D4.** Defunctionalization is what the Rust backend already proves sound. `call_ref` would need a new correspondence and a typed function-reference model for no gain the calculus can observe.
- **D6.** This is the same honesty boundary §17.14 already draws for `rustc`.
- **D7.** Certificate R is cheap once the renderer is a LexLean definition, and it is the only statement that makes "bijective" checkable.
- **D9.** The driver performs effects, so it cannot be proved inside the calculus. Pinning it by label keeps it visible and stops it from changing silently.

## 8. The larger gap: effects for a general runtime

Replacing a general-purpose runtime such as Node.js needs sockets, timers, and many requests in flight at once. `LexLeanStd.Host` models only files and child processes, and the registry has no network, clock, or concurrency effect (§17.13). The command shape `Option S -> Event -> S * Request` is already an event loop with a pure core, so the extension is natural. It still needs its own design, which this document does not attempt:

- new request constructors and effects (`net`, `clock`);
- a request carrying a correlation ID, so several can be outstanding;
- how a theorem states a property of the transcript (for example, every request is answered or cancelled).

This target is the precondition for that work, not a substitute for it.

## 9. Further targets

A Java (JVM bytecode) or JavaScript target is then the same recipe:

- a registry row;
- a closed AST and a machine model transcribed from that platform's specification, the JVM's from the Java Virtual Machine Specification;
- a renderer with origins;
- a `Corr` proved once;
- certificate B;
- certificate R.

Nothing in the calculus or in certificate A changes. The cost of each target is its machine model and its correspondence, and the WebAssembly target is the cheapest place to establish that cost.

## 10. Open questions

1. The exact first engine versions with GC and `return_call`, to fix in D3 (section 3).
2. Whether a mechanized WebAssembly semantics exists that the transcription in section 5.3 could be checked against, besides the standard's test suite.
3. The kernel cost of certificate B with the GC rules, measured in phase 0 before phase 2 is planned.
4. Whether the OPFS narrowing of `files` (section 5.7) needs its own effect name rather than a statement in the descriptor.

Sources: [WebAssembly 3.0 announcement](https://webassembly.org/news/2025-09-17-wasm-3.0/), [WasmGC and tail calls Baseline](https://web.dev/blog/wasmgc-wasm-tail-call-optimizations-baseline), [caniuse: Wasm tail calls](https://caniuse.com/mdn-webassembly_tail-calls).
