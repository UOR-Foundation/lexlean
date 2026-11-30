# kernel

A first slice of LexLean's kernel as language-1.2 source (issue 92): one function from a media type and a seed to a
facet or a refusal, shaped as `Studio.PrismGeneration` of verdant-studio is. It is a draft for the maintainer to
correct, and it is not part of any gate.

`src/Generation.lex.tex` routes over what the workspace already has as language-1.2 source: the standard library's
`Text`, `Json` and `JsonRead`, the `kappa` project's `Json` and `Label`, and the bootstrap project's `SurfaceModule`,
`SemanticRead` and `SemanticPrint`.

- `generate` takes a request, which is a media type, a tab, then the seed.
- The seed is admitted when it is one JSON document, or a semantic module of language 1.2: a `.lex.tex` document
  whose body `SurfaceModule` locates, or that body alone, which `SemanticRead` reads.
- Its canonical form is `canonicalJson` of the `kappa` project (the canonical JSON of uor-addr). Every facet is
  generated from that form and from nothing else.
- `route` sends a media type to its generator: `application/json` is the canonical form; `application/x-tex` is the
  notation of SPEC.md §17.21 that `SemanticPrint` writes of it, the body of a `semanticmodule`; and `kappa` is its
  κ-label. The empty media type lists the facets.
- `conforms` judges an artifact against a media type. A notation conforms when it reads and writes back to itself.
- Every other outcome is a refusal that names its rule.

`src/Schema.lex.tex` is `schemas/semantic-module-v2.schema.json`, which gives each value of a semantic module its
position. The kernel carries it, so a request does not; `schema.py` writes the module and checks it is current.

The κ-label is `sha256:` and the lowercase hexadecimal SHA-256 of the canonical bytes. That is the label
kappa-registry gives a blob (`kappa_from_bytes`), so the `application/json` facet is stored there under the `kappa`
facet. kappa-registry's label of a value is over dCBOR and is another label.

## Test

`test.sh` checks, builds and verifies the project, runs the built Lean module on the requests of `test/oracle.py`, and
compares every answer with the oracle's. The oracle is written without the kernel:

- for a JSON seed, Python's JSON and SHA-256, and kappa-registry's own vector for the blob `hello world`;
- for a module, the committed source. `lexlean fmt --check` holds it canonical, so the notation the kernel writes of a
  committed module has to be that module's body, byte for byte. The form has to be canonical JSON that names the
  spec of language 1.2, and the κ-label has to be the label of the form.

Lean's `decide` does not reduce an operation on `Bytes` in the runtime of language 1.2 (the runtime's operations are
opaque), so the laws are tested by running and are not theorems of the module.

## What it leaves out

A store from a κ-label to its canonical form, the bundle of every facet, the kernel's lineage, and the generators of
Lean 4 and Rust. A request carries the seed's bytes until there is a store. The notation facet is the body of a
module and not a whole document: the name, glossaries and imports of a module are no part of its semantic form.
