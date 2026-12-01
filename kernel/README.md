# kernel

A slice of LexLean's kernel as language-1.2 source (issue 92): a function from a media type and a κ-label, or a seed,
to a facet or a refusal, shaped as `Studio.PrismGeneration` of verdant-studio is. It is a draft for the maintainer to
correct, and it is not part of any gate.

`src/Generation.lex.tex` routes over what the workspace already has as language-1.2 source: the standard library's
`Text`, `Numeral`, `Json` and `JsonRead`, the `kappa` project's `Json` and `Label`, and the bootstrap project's
`SurfaceModule`, `SemanticRead` and `SemanticPrint`.

## A seed in

- `generate` takes a request, which is a media type, a tab, then the seed.
- The seed is admitted when it is one JSON document, or a semantic module of language 1.2: a `.lex.tex` document
  whose body `SurfaceModule` locates, or that body alone, which `SemanticRead` reads.
- Its canonical form is `canonicalJson` of the `kappa` project (the canonical JSON of uor-addr). Every facet is
  generated from that form and from nothing else.
- `route` sends a media type to its generator: `application/json` is the canonical form; `application/x-tex` is the
  notation of SPEC.md §17.21 that `SemanticPrint` writes of it, the body of a `semanticmodule`; `kappa` is its
  κ-label; and `application/x.lexlean.bundle` is its bundle. The empty media type lists the facets.
- `conforms` judges an artifact against a media type. A notation conforms when it reads and writes back to itself.
- Every other outcome is a refusal that names its rule.

A module has no κ when its form holds what the canonical JSON of the `kappa` project refuses (SPEC.md `KA-03`): a
number that is no integer, a repeated member name, or a scalar outside ASCII and Latin-1. The kernel refuses such a
seed by that rule. Two modules of the repository are so refused, `bootstrap/src/RustPackage.lex.tex` and
`examples/collections/src/Main.lex.tex`, each for the letter κ in a string.

## A κ in

- `generateFrom` takes a store and a request, which is a media type, a tab, then a κ-label. The seed's bytes do not
  travel: the store holds the form.
- A store is entries. An entry is a media type, a tab, the κ-label of its content, a tab, the content's length in
  decimal, a line feed, the content, and a line feed.
- The kernel does not trust a store. It answers from an entry only when the content has the label asked for and is a
  canonical form; an entry that is not is refused by name, and so are a κ the store does not hold and a request that
  names no κ.
- A bundle is the entries of a form's facets: the form, and its notation when it has one. So a bundle is a store, a
  store is bundles one after another, and the bundle of a form answers that form for its κ.
- A store and a bundle are judged by two predicates. `sound` is a store's integrity: it is entries to its last byte,
  every content has the label its entry states, and every content conforms to the media type its entry states.
  `coherent` is a bundle's, which `conforms` asks: its first entry is a form, and what follows is at most one entry,
  a notation that reads back to that form. The form of one module beside the notation of another is a sound store
  and no bundle.

## What each claim covers

- **Identity is of a module's body.** A κ here is the label of the form of a `semanticmodule`. The module's name, its
  glossaries and its imports are no part of that form, so two modules with one body and different imports have one κ.
  It is no identity of a linked program, which SPEC.md §21 gives as `semantic_id` over the linked IR and the closure.
- **A module here is what the reader reads.** `SemanticRead` reads the notation of SPEC.md §17.21, whose generic form
  admits a bare word or a list as a declaration. So "a semantic module of language 1.2" in this README means a text
  that reader accepts, and no module that links: `definition{...}` and the single word `lexlean` are both read. That
  a module's declarations are well formed and resolve is the linker's judgment, which is no part of the slice.
- **A seed that is JSON is taken as a form, and never read as notation.** Every facet asks first whether the seed is
  a JSON document. A JSON array written with spaces is also notation the reader accepts; it is a form with no tree,
  and no module of one declaration.
- **A notation's conformance is its stability.** `conforms` of `application/x-tex` says the artifact reads and writes
  back to itself. That it is the notation of a given form is the other claim, which `coherent` makes of a bundle.
- **Resolution is of one entry.** `generateFrom` reads a store to the entry it answers from and judges that entry
  alone. An entry after it may be forged or cut short and the answer stands; an entry before it that is cut short
  ends the reading, and the κ is then not held. The integrity of a whole store is `sound`, which a caller asks apart.
- **The κ-label is uor-addr's label of JSON at the version this repository pins** (0.2.0, the sha256 axis, SPEC.md
  `KA-02`). uor-addr 0.4.0 makes BLAKE3 the default axis, and it has a realization for a code module's tree
  (`uor_addr::codemodule`, canonical S-expressions) that this slice does not use. Which realization and which axis a
  module's κ is, is the maintainers' to say.

## A module's code-module tree

The maintainer ruled on issue 92 that a module's κ is its label under uor-addr's code-module realization
(`uor_addr::codemodule`), through a versioned, lossless mapping from the semantic module. `src/Ccmas.lex.tex` is
that mapping, version `lexlean/ccmas/1`, and the kernel has it as two facets: `application/x.lexlean.ccmas` is the
tree, and `kappa.ccmas` is its label.

The tree is canonical S-expressions as uor-addr writes them: an atom is its length in bytes, a colon and its
bytes, and a list is its parts between parentheses, one space apart. Every value has a tag, so no atom's role is
ambiguous:

| A value of the form | Its tree |
|---|---|
| the module | `(3:mod 15:lexlean/ccmas/1 <its spec> <a declaration> ...)` |
| a string | `(3:str <the string>)` |
| an integer | `(3:int <its decimal>)` |
| a truth value | `(4:bool 4:true)` or `(4:bool 5:false)` |
| an array | `(4:list <a value> ...)` |
| an object that states a `kind` | `(4:call <the kind> (<a name> <its value>) ...)`, the members but `kind` in the byte order of their names |
| any other object | `(3:obj (<a name> <its value>) ...)`, the members in the byte order of their names |

A value that is not an object of exactly a `spec` that is a string and `declarations` that is an array has no tree.
The module's name is the mapping's own name and version, so a tree states which mapping wrote it.

What the mapping is, and what it is not:

- **It is lossless and has an inverse.** The oracle reads every tree back to the module it states and requires that
  module's tree to be the tree, byte for byte; where a module has a form, the module read back is the form.
- **It uses two of the five cases of uor-addr's grammar**: the module, and the expression (an atom, or a call). A
  declaration is a call of its kind. It does not use the function, type and constant cases, whose places are fixed
  (a name, parameters, a result, a body): a definition of language 1.2 states more than those (its axioms, whether
  it is executable, its production contract, its recursive argument), so a fixed form would lose them or refuse it.
  Whether the fixed cases should be used where they fit is the maintainers' to say, and would be another version.
- **uor-addr does not check it, and the kernel does.** `uor_addr::codemodule::address` accepts any well-formed
  S-expression, so a label under that realization is no evidence that the bytes are a tree of this mapping. `read`
  is the mapping's inverse as language-1.2 source, and `valid`, which `conforms` asks of
  `application/x.lexlean.ccmas`, holds of bytes that read as a module whose tree is those bytes. So a tree is valid
  exactly when it is what the mapping writes of some module: another version's name, a spec that is no string,
  members out of order or stated twice, a call that states its kind again, an integer that is not canonical, an
  unknown tag, a second space, a byte after the end, and the token form uor-addr also reads are all refused.
  It judges the tree and no more: that the module it states links is the linker's.
- **The label is uor-addr's.** The test builds a small program on the pinned uor-addr (0.2.0, the sha256 axis) and
  requires it to give every tree the label the kernel gives.
- **It reaches the modules the JSON label does not.** A tree's atoms are bytes, so the two modules of the
  repository that hold the letter κ in a string have a tree and a label, though `KA-03` refuses their JSON.
- **The slice's stores and bundles are still keyed by the JSON label** (`kappa`). Making the tree's label the
  identity a store resolves is the next change, which the validator now allows: a store's entry can be judged.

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

`src/Schema.lex.tex` is `schemas/semantic-module-v2.schema.json`, which gives each value of a semantic module its
position. The kernel carries it, so a request does not; `schema.py` writes the module and checks it is current.

The κ-label is `sha256:` and the lowercase hexadecimal SHA-256 of the canonical bytes. That is the label
kappa-registry gives a blob (`kappa_from_bytes`), so each content of a bundle is stored there under the label its
entry states. kappa-registry's label of a value is over dCBOR and is another label.

## Test

`test.sh` checks, builds and verifies the project, runs the built Lean module on what `test/oracle.py` writes, and
compares every answer with the oracle's. The oracle is written without the kernel:

- for a JSON seed, Python's JSON and SHA-256, and kappa-registry's own vector for the blob `hello world`;
- for a store, its own reading of the entries: a store that holds the forms, one with another content under a form's
  label, one with a content that is not canonical, one cut short, and the empty one; a bundle, a form alone, the
  form of one module with the notation of another, a notation alone, and a bundle with an entry after it; and a
  form's entry with a forged or a cut entry after it, and with a cut entry before it;
- for the code-module tree, an encoder and a decoder of its own, and uor-addr: the tree the kernel writes of every
  module is read back and written again to the same bytes, states the module's form, and has the label the pinned
  uor-addr gives it; and of twenty-seven byte strings, six that are trees and twenty-one that are none, the kernel's
  validator says what the oracle's says;
- for the lineage, the two admissions, each refusal, and the requests that are no request, judged by a table of its
  own;
- for the scope of the identity, pairs of seeds: one body under two names and two import lists, a document and its
  body, a document and its form, and two bodies;
- for a module, the committed source. `lexlean fmt --check` holds it canonical, so the notation the kernel writes of a
  committed module has to be that module's body, byte for byte, which is what the compiler writes. The form has to
  be canonical JSON that names the spec of language 1.2, the κ-label the label of the form, and the bundle the
  entries of the form and of the body.

The modules are those of language 1.2 in `bootstrap`, `kappa`, `kernel`, `stdlib`, `std-models`, `std-reasoning` and
the examples, up to 16,384 bytes each (`KERNEL_LARGEST` sets the bound): 84 modules with the two named above, and 315 cases in all. With the
bound at 32,768 the 101 modules took 67 minutes, and all but the two below were answered as the oracle answers.

Lean's `decide` does not reduce an operation on `Bytes` in the runtime of language 1.2 (the runtime's operations are
opaque), so the laws are tested by running and are not theorems of the module.

## What it costs

Run as Lean the components take time that grows faster than what they read. Of a module of 4,291 bytes, whose form is
11,693 bytes, the reader of the notation takes about 0.24 s, the canonical JSON 0.24 s, the label 0.23 s, the printer
0.006 s, and the standard library's `JsonRead` 1.7 s. So the kernel keeps the value the reader made and reads a form
back from JSON only when it has nothing else (a JSON seed, a κ from a store), the test leaves out the modules above
the bound, and it asks a module back from its JSON only up to 8,192 bytes. `test/KernelProfile.lean` times the stages.

## What it leaves out

The walk of a lineage and the running of a kernel's checks, and the generators of Lean 4 and Rust. The compiler does
not run through the kernel, and nothing here changes the compiler. The store is a value the caller holds, and no service.
The notation facet is the body of a module and not a whole document: the name, glossaries and imports of a module are
no part of its semantic form.
