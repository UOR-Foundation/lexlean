# kernel

A slice of LexLean's kernel as language-1.2 source (issue 92): a function from a media type and a κ-label, or a seed,
to a facet or a refusal, shaped as `Studio.PrismGeneration` of verdant-studio is. It is a draft for the maintainer to
correct, and it is not part of any gate.

Its subject is a semantic module of language 1.2. A module's identity, its κ, is the label uor-addr gives its
code-module tree, as the maintainer ruled on issue 92.

The modules of the project:

- `src/Ccmas.lex.tex`: the mapping from a module to its code-module tree, its inverse, and the tree's validator.
- `src/Generation.lex.tex`: the seed, the facets, the store and the bundle. It routes over what the workspace already
  has as language-1.2 source: the standard library's `Text`, `Numeral`, `Json` and `JsonRead`, the `kappa` project's
  `Json` and `Label`, and the bootstrap project's `SurfaceModule`, `SemanticRead` and `SemanticPrint`.
- `src/Lineage.lex.tex`: when a kernel is admitted, as a decision table.
- `src/Schema.lex.tex`: `schemas/semantic-module-v2.schema.json`, which gives each value of a semantic module its
  position. The kernel carries it, so a request does not; `schema.py` writes the module and checks it is current.

## A module's code-module tree

`Ccmas::tree` is the mapping, version `lexlean/ccmas/1`, from a semantic module to uor-addr's code-module
realization (`uor_addr::codemodule`). The tree is canonical S-expressions as uor-addr writes them: an atom is its
length in bytes, a colon and its bytes, and a list is its parts between parentheses, one space apart. Every value
has a tag, so no atom's role is ambiguous:

| A value of the module | Its tree |
|---|---|
| the module | `(3:mod 15:lexlean/ccmas/1 <its spec> <a declaration> ...)` |
| a string | `(3:str <the string>)` |
| an integer | `(3:int <its decimal>)` |
| a truth value | `(4:bool 4:true)` or `(4:bool 5:false)` |
| an array | `(4:list <a value> ...)` |
| an object that states a `kind` | `(4:call <the kind> (<a name> <its value>) ...)`, the members but `kind` in the byte order of their names |
| any other object | `(3:obj (<a name> <its value>) ...)`, the members in the byte order of their names |

A value that is not an object of exactly a `spec` that is a string and `declarations` that is an array has no tree.
The module's name in the tree is the mapping's own name and version, so a tree states which mapping wrote it.

- **It is lossless and has an inverse.** `Ccmas::read` reads a tree to the module it states. The oracle, with a
  reader of its own, reads every tree the kernel writes and requires the module's tree to be the tree, byte for byte.
- **uor-addr does not check it, and the kernel does.** `uor_addr::codemodule::address` accepts any well-formed
  S-expression, so a label under that realization is no evidence that bytes are a tree of this mapping.
  `Ccmas::valid` holds of bytes that read as a module whose tree is those bytes. So a tree is valid exactly when it is
  what the mapping writes of some module: another version's name, a spec that is no string, members out of order or
  stated twice, a call that states its kind again, an integer that is not canonical, an unknown tag, a second space,
  a byte after the end, and the token form uor-addr also reads are all refused.
- **The label is uor-addr's.** The κ-label is `sha256:` and the lowercase hexadecimal SHA-256 of the tree, at the
  version this repository pins (uor-addr 0.2.0, the sha256 axis, SPEC.md `KA-02`). The test builds a small program
  on that crate and requires it to give every tree the label the kernel gives. It is also the label kappa-registry
  gives a blob (`kappa_from_bytes`), so a tree is stored there under its κ. uor-addr 0.4.0 makes BLAKE3 the default
  axis; the ruling keeps the pinned version for now, and a later migration is to be recorded.
- **It uses two of the five cases of uor-addr's grammar**: the module, and the expression (an atom, or a call). A
  declaration is a call of its kind. It does not use the function, type and constant cases, whose places are fixed
  (a name, parameters, a result, a body): a definition of language 1.2 states more than those (its axioms, whether
  it is executable, its production contract, its recursive argument), so a fixed form would lose them or refuse it.
  Whether the fixed cases should be used where they fit is the maintainers' to say, and would be another version.
- **It reaches every module.** A tree's atoms are bytes. The canonical JSON of the `kappa` project refuses a scalar
  outside ASCII and Latin-1 (`KA-03`), so two modules of the repository, `bootstrap/src/RustPackage.lex.tex` and
  `examples/collections/src/Main.lex.tex`, have no canonical JSON for the letter κ in a string. Both have a tree and
  a κ.

## A seed in

- `generate` takes a request, which is a media type, a tab, then the seed.
- The seed is admitted when it states a semantic module of language 1.2: as a JSON document, or in the notation of
  SPEC.md §17.21, which is a `.lex.tex` document whose body `SurfaceModule` locates or that body alone, which
  `SemanticRead` reads.
- Every facet is generated from the module the seed states, and from nothing else:

| Media type | The facet |
|---|---|
| `application/x.lexlean.ccmas` | the module's code-module tree |
| `kappa` | the label of the tree, the module's κ |
| `application/json` | the module's canonical JSON (`canonicalJson` of the `kappa` project), or the refusal of `KA-03` |
| `application/x-tex` | the notation `SemanticPrint` writes of it, the body of a `semanticmodule` |
| `application/x.lexlean.bundle` | the entries of the tree and of the facets |

- The empty media type lists the facets. `conforms` judges an artifact against a media type.
- Every other outcome is a refusal that names its rule.

## A κ in

- `generateFrom` takes a store and a request, which is a media type, a tab, then a κ-label. The seed's bytes do not
  travel: the store holds the tree, and every facet is generated from the module the tree states.
- A store is entries. An entry is a media type, a tab, the κ-label of its content, a tab, the content's length in
  decimal, a line feed, the content, and a line feed.
- The kernel does not trust a store. It answers from an entry only when the content has the label asked for and is a
  valid tree; an entry that is not is refused by name, and so are a κ the store does not hold and a request that
  names no κ.
- A bundle is the entries of a module's tree, then of its canonical JSON where it has one, then of its notation. So
  a bundle is a store, and the bundle of a module answers every facet for its κ.
- A store and a bundle are judged by two predicates. `sound` is a store's integrity: it is entries to its last byte,
  every content has the label its entry states, and every content conforms to the media type its entry states.
  `coherent` is a bundle's, which `conforms` asks: its first entry is a valid tree under its own label, and the
  whole is exactly the bundle the kernel writes of the module that tree states. So every facet in a bundle is bound to
  its source: the tree of one module beside the facets of another, the facets in another order, and a bundle with an
  entry after it are sound stores and no bundles.

The bundle is the slice's own entry format. The ruling asks for a typed, versioned manifest that binds roles, media
types and each facet to its source; this format binds each facet to the tree by regeneration and states no roles or
versions, and the manifest's contract is not written yet.

## A kernel's lineage

`src/Lineage.lex.tex` states, as a decision table, when a kernel is admitted. It is shaped as `Studio.Kernel` of
verdant-studio is, and it is a table and no check.

- `request` takes `admit`, then a candidate, a parent, the current kernel, the lineage, a verifier, a signature and a
  verdict, each after a tab.
- A kernel is named by the κ-label of its own record, so a candidate that is no κ-label is refused.
- A kernel is keyless: a candidate that carries a signature is refused.
- A candidate whose checks did not pass is refused.
- The genesis names no parent. It is admitted when no kernel is current yet and it verified itself.
- A successor is admitted when its lineage reaches the genesis, it derives from the current kernel, and the current
  kernel verified it. A verifier outside the kernel admits no kernel.

Three of its inputs are the caller's words, which the table does not check: the verdict of the checks, whether the
lineage reaches the genesis, and who verified. So the table says what follows from them and does not establish
them. Walking a lineage back to its genesis and running the checks need a store and the kernel itself, and are a
separate item. The table makes no claim about the fixed point of issue 273 and replaces nothing.

`Studio.Kernel` also refuses a candidate that names a maintainer other than the Verdant Observer. This table has no
such rule: who maintains LexLean's kernel is the maintainers' to say.

## What each claim covers

- **Identity is of a module's body.** A κ is the label of the tree of a `semanticmodule`. The module's name, its
  glossaries and its imports are no part of it, so two modules with one body and different imports have one κ. It is
  no identity of a linked program, which SPEC.md §21 gives as `semantic_id` over the linked IR and the closure.
- **A module here is what the reader reads.** `SemanticRead` reads the notation of SPEC.md §17.21, whose generic form
  admits a bare word or a list as a declaration. So "a semantic module of language 1.2" in this README means a text
  that reader accepts, or a JSON object of a `spec` and `declarations`, and no module that links. That a module's
  declarations are well formed and resolve is the linker's judgment, which is no part of the slice.
- **A seed that is JSON is never read as notation.** A seed that is a JSON document, or begins as a JSON object
  does, states a module only as JSON. A JSON array written with spaces is also notation the reader accepts; it is
  JSON that states no module, and it is refused.
- **A tree's validity is of the tree.** `valid` says bytes are what the mapping writes of some module, and no more.
- **A notation's conformance is its stability.** `conforms` of `application/x-tex` says the artifact reads and writes
  back to itself. That it is the notation of a given module is the other claim, which `coherent` makes of a bundle.
- **Resolution is of one entry.** `generateFrom` reads a store to the entry it answers from and judges that entry
  alone. An entry after it may be forged or cut short and the answer stands; an entry before it that is cut short
  ends the reading, and the κ is then not held. The integrity of a whole store is `sound`, which a caller asks apart.

## Test

`test.sh` checks, builds and verifies the project, runs the built Lean modules on what `test/oracle.py` writes, and
compares every answer with the oracle's. The oracle is written without the kernel:

- for the tree, an encoder and a decoder of its own, Python's SHA-256, and a program on the pinned uor-addr
  (`test/ccmas-oracle`), with kappa-registry's own vector for the blob `hello world`;
- for a seed, two modules whose notation it knows by heart, each as JSON in two spellings and as notation in two,
  and the seeds that state no module;
- for the validator, twenty-seven byte strings, six that are trees and twenty-one that are none;
- for a store, its own reading of the entries: a store that holds the trees, one with another tree under a module's
  label, one with bytes that are no tree under their own true label, one cut short, and the empty one; a bundle, the
  tree alone, the tree of one module with the facets of another, the facets in another order, a facet alone, and a
  bundle with an entry after it; and a tree's entry with a forged or a cut entry after it, and with a cut entry
  before it;
- for the lineage, the two admissions, each refusal, and the requests that are no request, judged by a table of its
  own;
- for the scope of the identity, pairs of seeds: one body under two names and two import lists, a document and its
  body, two spellings of a body, a document and its JSON, and two bodies;
- for a module, the committed source. `lexlean fmt --check` holds it canonical, so the notation the kernel writes of a
  committed module has to be that module's body, byte for byte, which is what the compiler writes. Its tree has to
  read back to a module of the spec of language 1.2 and be that module's tree, its κ the label of the tree, as
  uor-addr also says, its JSON the canonical JSON of the module the tree states or the refusal of `KA-03`, and its
  bundle the entries of those.

The modules are those of language 1.2 in `bootstrap`, `kappa`, `kernel`, `stdlib`, `std-models`, `std-reasoning` and
the examples, up to 16,384 bytes each (`KERNEL_LARGEST` sets the bound), with the two that hold the letter κ:
83 modules, and 340 cases in all. The whole test takes about 36 minutes.

Lean's `decide` does not reduce an operation on `Bytes` in the runtime of language 1.2 (the runtime's operations are
opaque), so the laws are tested by running and are not theorems of the module.

## What it costs

Run as Lean the components take time that grows faster than what they read. Of a module of 4,291 bytes, whose
canonical JSON is 11,693 bytes, the reader of the notation takes about 0.24 s, the canonical JSON 0.24 s, the label
0.23 s, the printer 0.006 s, and the standard library's `JsonRead` 1.7 s. So the kernel keeps the value the reader
made, the test leaves out the modules above the bound, and it asks a module back from its JSON only up to 8,192
bytes. `test/KernelProfile.lean` times the stages.

## What it leaves out

The typed manifest of a bundle, the walk of a lineage and the running of a kernel's checks, and the generators of
Lean 4 and Rust. The compiler does not run through the kernel, and nothing here changes the compiler. The store is a
value the caller holds, and no service. The notation facet is the body of a module and not a whole document: the
name, glossaries and imports of a module are no part of its semantic form.
