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
- A bundle conforms when it is entries to its last byte, every content has the label its entry states, and every
  content conforms to the media type its entry states.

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
  label, one with a content that is not canonical, one cut short, and the empty one;
- for a module, the committed source. `lexlean fmt --check` holds it canonical, so the notation the kernel writes of a
  committed module has to be that module's body, byte for byte, which is what the compiler writes. The form has to
  be canonical JSON that names the spec of language 1.2, the κ-label the label of the form, and the bundle the
  entries of the form and of the body.

The modules are those of language 1.2 in `bootstrap`, `kappa`, `kernel`, `stdlib`, `std-models`, `std-reasoning` and
the examples, up to 16,384 bytes each (`KERNEL_LARGEST` sets the bound): 82 modules, and 213 cases in all. With the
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

The kernel's lineage, and the generators of Lean 4 and Rust. The store is a value the caller holds, and no service.
The notation facet is the body of a module and not a whole document: the name, glossaries and imports of a module are
no part of its semantic form.
