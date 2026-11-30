# kernel

A first slice of LexLean's kernel as language-1.2 source (issue 92): one function from a media type and a seed to a
facet or a refusal, shaped as `Studio.PrismGeneration` of verdant-studio is. It is a draft for the maintainer to
correct, and it is not part of any gate.

`src/Generation.lex.tex` imports the standard library's `Text` and the `kappa` project's `Json` and `Label`:

- `generate` takes a request, which is a media type, a tab, then the seed.
- The seed is admitted when it is one JSON document, and its canonical form is `canonicalJson` of the `kappa` project
  (the canonical JSON of uor-addr). Every facet is generated from that form and from nothing else.
- `route` sends a media type to its generator: `application/json` is the canonical form, `application/x-tex` is the
  data form of SPEC.md §17.11 around it, and `kappa` is its κ-label. The empty media type lists the facets.
- `conforms` judges an artifact against a media type.
- Every other outcome is a refusal that names its rule.

The κ-label is `sha256:` and the lowercase hexadecimal SHA-256 of the canonical bytes. That is the label
kappa-registry gives a blob (`kappa_from_bytes`), so the `application/json` facet is stored there under the `kappa`
facet. kappa-registry's label of a value is over dCBOR and is another label.

## Test

`test.sh` checks, builds and verifies the project, runs the built Lean module on the requests of `test/oracle.py`, and
compares every answer with the oracle's. The oracle is written without the kernel, with Python's JSON and SHA-256, and
it carries kappa-registry's own vector for the blob `hello world`.

Lean's `decide` does not reduce an operation on `Bytes` in the runtime of language 1.2, so the laws are tested by
running and are not theorems of the module.

## What it leaves out

A store from a κ-label to its canonical form, the bundle of every facet, the kernel's lineage, and every generator of
the compiler (LaTeX, Lean 4, Rust). A request carries the seed's bytes until there is a store.
