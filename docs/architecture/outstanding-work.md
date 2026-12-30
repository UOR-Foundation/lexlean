# Repository-wide outstanding work reconciliation

Snapshot: 2026-12-07. Complete direct open inventory: 108 issues and 56 PRs, 164 combined per repository metadata. The [contributor campaign inventory](campaign-reconciliation.md) already binds 41 PR heads; this record maps the remaining 15 PRs and all 108 issues. Together these records cover the entire outstanding inventory, not the entire historical repository. Classification is proposed; a link is not acceptance or proof of duplicate work. Preserve original issue bodies, discussions and unresolved criteria. Review affected domains through the [single owner register](../README.md).

## Repository governance, CI, release and provenance

Proposed domains: governance, qualification. #530 is the existing Foundation standards remediation lane; #637 holds CI improvements. #128 depends on #106 and #468, not a version-label change. Retain #583 independent consumer attestation and #555 audit dispositions. Reconcile branch rules to the active organization policy before activation.

| Issue | Title | Author |
| --- | --- | --- |
| [#637](https://github.com/UOR-Foundation/lexlean/issues/637) | CI continuous improvement register: unresolved, unimproved and deferred processes | Knapp-Kevin |
| [#583](https://github.com/UOR-Foundation/lexlean/issues/583) | Release provenance: attest published binaries and SBOM against the qualified source and workflow | Knapp-Kevin |
| [#555](https://github.com/UOR-Foundation/lexlean/issues/555) | External read-only audit: branch qualification, canonical JSON and equation integrity (2026-11-15) | Knapp-Kevin |
| [#530](https://github.com/UOR-Foundation/lexlean/issues/530) | Bring LexLean up to the repository standards | afflom |
| [#468](https://github.com/UOR-Foundation/lexlean/issues/468) | [v0.5] Adopt PrismPM's Prism factory for development, CI and release tooling | afflom |
| [#404](https://github.com/UOR-Foundation/lexlean/issues/404) | Forward-merge accumulated release/v0.4 backlog into release/v0.5 | afflom |
| [#260](https://github.com/UOR-Foundation/lexlean/issues/260) | Publish the lexlean crate to crates.io (#5 is closed, the crate is absent) | afflom |
| [#128](https://github.com/UOR-Foundation/lexlean/issues/128) | [0.5.0] Release 0.5.0 | afflom |
| [#15](https://github.com/UOR-Foundation/lexlean/issues/15) | [v0.4] Release program: general formal programming, verified production compilation, and models/reasoning | afflom |

| Additional PR | Exact head | Target | State |
| --- | --- | --- | --- |
| [#712](https://github.com/UOR-Foundation/lexlean/pull/712) | `c95516e2e17a6d32edcfc75f4911c387f1e89e74` | `release/v0.5` | draft |
| [#628](https://github.com/UOR-Foundation/lexlean/pull/628) | `b144167f1ec39b18a78d7e03864331febedd69d2` | `release/v0.5` | draft |
| [#548](https://github.com/UOR-Foundation/lexlean/pull/548) | `4353bcdd7affe4149cffc9bd804127cd2dfce725` | `release/v0.4` | ready |

## Compiler, language semantics and general tooling

Proposed domains: compiler, language-contract. #707 remains a downstream acceptance handoff, not an architecture-change request. Check delivered CLI/lexicon/diagnostic scope against exact current normative rows before closing stale issues. Preserve specific compiler and parser defects.

| Issue | Title | Author |
| --- | --- | --- |
| [#707](https://github.com/UOR-Foundation/lexlean/issues/707) | Pinned 0.4.0: measured polymorphic recursion emits out-of-scope type parameters in decreasing_by | Knapp-Kevin |
| [#671](https://github.com/UOR-Foundation/lexlean/issues/671) | migrate: accept language-1.2 projects in semantic-module/2 data form | humuhumu33 |
| [#669](https://github.com/UOR-Foundation/lexlean/issues/669) | build and fmt without changing the project: declarations, maps and canonical text for a read-only host | humuhumu33 |
| [#667](https://github.com/UOR-Foundation/lexlean/issues/667) | A command to read and search a lexicon | humuhumu33 |
| [#666](https://github.com/UOR-Foundation/lexlean/issues/666) | Make the module SDK (assemble, read_module, write_module, declaration_spans) reachable from the CLI or as exports | humuhumu33 |
| [#665](https://github.com/UOR-Foundation/lexlean/issues/665) | check: let JSON diagnostics carry each code's explain entry | humuhumu33 |
| [#552](https://github.com/UOR-Foundation/lexlean/issues/552) | lexlean fmt renumbers core nodes but not the bare node numbers of eqn_info | afflom |
| [#434](https://github.com/UOR-Foundation/lexlean/issues/434) | SM-39: isolate language-1.2 decimal formatting from parsing axioms | afflom |
| [#380](https://github.com/UOR-Foundation/lexlean/issues/380) | Language 1.2: a default arm, or several constructors on one arm, for `match` | afflom |
| [#379](https://github.com/UOR-Foundation/lexlean/issues/379) | Language 1.2: structural equality for first-order document types | afflom |
| [#316](https://github.com/UOR-Foundation/lexlean/issues/316) | Glossary document denotations cannot name semantic-module declarations | afflom |

| Additional PR | Exact head | Target | State |
| --- | --- | --- | --- |
| [#538](https://github.com/UOR-Foundation/lexlean/pull/538) | `adb823c10be8a858720ff63613a2b4985f92fe51` | `release/v0.5` | draft |
| [#437](https://github.com/UOR-Foundation/lexlean/pull/437) | `4d12ca546c9bc1b435f1e76038523d1c4cdb6f02` | `release/v0.5` | ready |

## Production architecture, targets and optimality

Proposed domains: compiler, language-contract, verification. #106 remains the accepted completion-plan tracker and #128 release criterion; distinguish certified targets, uncertified experiments, machine contracts and runtime effects. #682/#699 require decision recovery. #675 is a certificate granularity request, not automatic authorization to weaken preservation. Coordinate #684's generator design rather than build competing runtime shapes.

| Issue | Title | Author |
| --- | --- | --- |
| [#699](https://github.com/UOR-Foundation/lexlean/issues/699) | linear_arithmetic: simplify after the case split, and Int laws for the runtime registry | humuhumu33 |
| [#695](https://github.com/UOR-Foundation/lexlean/issues/695) | Request: a pinnable pre-release of `release/v0.5` with `serve`, for hosts that run LexLean in a browser tab | humuhumu33 |
| [#694](https://github.com/UOR-Foundation/lexlean/issues/694) | `verify`: certificate A of a production root that multiplies by a large `Nat` literal exhausts memory, then fails with "(kernel) deep recursion detected" | humuhumu33 |
| [#684](https://github.com/UOR-Foundation/lexlean/issues/684) | Proposal: Verdant generators as production facets, halved recursion, laws as regression vectors | humuhumu33 |
| [#682](https://github.com/UOR-Foundation/lexlean/issues/682) | The imperative core: one correspondence, many machines (TypeScript, Python, C) | humuhumu33 |
| [#675](https://github.com/UOR-Foundation/lexlean/issues/675) | Certify artifacts once as a unit: certificates grow ~1 KB per parameter | humuhumu33 |
| [#546](https://github.com/UOR-Foundation/lexlean/issues/546) | #116 follow-up: render a bounded production root without overflow checks (plain Item/Machine constructors) | afflom |
| [#494](https://github.com/UOR-Foundation/lexlean/issues/494) | Build and run `check` on wasm32-wasip1 (six gated sites) | humuhumu33 |
| [#427](https://github.com/UOR-Foundation/lexlean/issues/427) | LM-10–12: production text components and the text-models example | afflom |
| [#426](https://github.com/UOR-Foundation/lexlean/issues/426) | RB-24: certified command-root Rust driver | afflom |
| [#387](https://github.com/UOR-Foundation/lexlean/issues/387) | Production export: one package with several roots, sharing one runtime | afflom |
| [#385](https://github.com/UOR-Foundation/lexlean/issues/385) | `lexlean emit`: evaluate a pure root of file data and write the files inside the project, with `--check` for drift | afflom |
| [#383](https://github.com/UOR-Foundation/lexlean/issues/383) | Command roots: streaming stdio requests, as a follow-up to #271 | afflom |
| [#249](https://github.com/UOR-Foundation/lexlean/issues/249) | v0.5: proof-language step for fuel arithmetic under symbolic depth (nested-key equation theorems of SP-25) | afflom |
| [#164](https://github.com/UOR-Foundation/lexlean/issues/164) | production: a generated rust-std package can need more rustc stack than a default Windows thread gives (found by #160) | afflom |
| [#125](https://github.com/UOR-Foundation/lexlean/issues/125) | [0.5.0] Self-application: the compiler carries its own optimality certificate | afflom |
| [#123](https://github.com/UOR-Foundation/lexlean/issues/123) | [0.5.0] Bridge from certified cost to measured wall time | afflom |
| [#122](https://github.com/UOR-Foundation/lexlean/issues/122) | [0.5.0] Universal lower-bound library generated from the Atlas (universal data handles) | afflom |
| [#121](https://github.com/UOR-Foundation/lexlean/issues/121) | [0.5.0] Production export requires a global_optimal certificate | afflom |
| [#120](https://github.com/UOR-Foundation/lexlean/issues/120) | [0.5.0] The realization universe of a production root, defined by grammar before optimization | afflom |
| [#119](https://github.com/UOR-Foundation/lexlean/issues/119) | [0.5.0] Machine contracts for production targets with exact instruction semantics | afflom |
| [#116](https://github.com/UOR-Foundation/lexlean/issues/116) | [0.5.0] Discharge the overflow effect with a kernel-checked bound | afflom |
| [#115](https://github.com/UOR-Foundation/lexlean/issues/115) | [0.5.0] Content-addressed artifacts as compile-time constants of production roots | afflom |
| [#106](https://github.com/UOR-Foundation/lexlean/issues/106) | [0.5.0] Completion plan: optimal compilation for every production root | afflom |
| [#30](https://github.com/UOR-Foundation/lexlean/issues/30) | [v0.4] Add language-model semantic components and compositional text-processing pipeline | afflom |

| Additional PR | Exact head | Target | State |
| --- | --- | --- | --- |
| [#549](https://github.com/UOR-Foundation/lexlean/pull/549) | `ceac92f88ea0ddc2eaa057b4d25b98ea0b047b66` | `release/v0.5` | draft |
| [#542](https://github.com/UOR-Foundation/lexlean/pull/542) | `09c771164098002f387dbad43a9494dc93465428` | `release/v0.5` | draft |
| [#247](https://github.com/UOR-Foundation/lexlean/pull/247) | `266b3b7418899a511ae15e5f25fa619782dffe54` | `release/v0.4` | draft |
| [#239](https://github.com/UOR-Foundation/lexlean/pull/239) | `a29e1eb1eaecd8e4c00b4a51877b5b2dde6ba3a9` | `release/v0.5` | draft |

## Incremental runtime, platform and cache

Proposed domains: compiler, verification, qualification. Cross-link #568 and #705 from the contributor campaign record; reconcile #391's replay optimization with the pinned kernel boundary. #558 combines process store and certificate naming; #537/#559 may overlap across release lines. Exact source equivalence and complete acceptance needed, not title matching.

| Issue | Title | Author |
| --- | --- | --- |
| [#670](https://github.com/UOR-Foundation/lexlean/issues/670) | verify: certificate A fails on Windows under long project paths (MAX_PATH) | humuhumu33 |
| [#668](https://github.com/UOR-Foundation/lexlean/issues/668) | Check one changed module without reading every module again | humuhumu33 |
| [#454](https://github.com/UOR-Foundation/lexlean/issues/454) | LexLeanRuntime.Laws loops forever when Lean 4.32.1 emits C for it (breaks Prism app builds, PP5007) | maurathat |
| [#391](https://github.com/UOR-Foundation/lexlean/issues/391) | Proposal: the kernel checks a replayed module once, in leanchecker (§22.3, §22.4) | humuhumu33 |

| Additional PR | Exact head | Target | State |
| --- | --- | --- | --- |
| [#558](https://github.com/UOR-Foundation/lexlean/pull/558) | `c06c769c044335a3e87d5d1ac96ee255687f493b` | `claude/evaluation-proof` | ready |
| [#537](https://github.com/UOR-Foundation/lexlean/pull/537) | `2e508ce9a661b98e1b31f9943e74dcf5b9ea979b` | `main` | ready |
| [#481](https://github.com/UOR-Foundation/lexlean/pull/481) | `40c9f6a586f4a78e366fd284a92d9a7deced0387` | `release/v0.4` | draft |
| [#439](https://github.com/UOR-Foundation/lexlean/pull/439) | `15c667bd36604c94c28e39502edec3fcad38e0ce` | `release/v0.5` | draft |

## Content identity, library imports and proof blocks

Proposed domains: language-contract, verification, compiler. Resolve explicit #342/#343 overlapping phase/supersession request. #333 and #334–341 remain scoped import obligations; #343 and #344–360 contain block-specific obligations. Preserve distinct trust levels and digest boundary; do not assume loaded imports are replayed or content IDs prove binding. #440's BLAKE3 sub-capability exists; SHA-512 and strict Ed25519 scope not established delivered.

| Issue | Title | Author |
| --- | --- | --- |
| [#691](https://github.com/UOR-Foundation/lexlean/issues/691) | Addressed, undecoded artifacts: check κ and length only, for model-weight-sized data | humuhumu33 |
| [#440](https://github.com/UOR-Foundation/lexlean/issues/440) | stdlib: BLAKE3, SHA-512 and Ed25519 signature verification | maurathat |
| [#438](https://github.com/UOR-Foundation/lexlean/issues/438) | SL-15: certified incremental SHA-256 for future replay-cache streaming | afflom |
| [#360](https://github.com/UOR-Foundation/lexlean/issues/360) | Proof blocks: acceptance run, measurements report and owner decisions | humuhumu33 |
| [#359](https://github.com/UOR-Foundation/lexlean/issues/359) | Proof blocks: Phase 6, non-Lean blocks (HACL* WebAssembly imported claim, LRAT certificate-checked) | humuhumu33 |
| [#358](https://github.com/UOR-Foundation/lexlean/issues/358) | Proof blocks: Phase 5, maturity check of CSLib, ArkLib, VCV-io, CompPoly, SampCert | humuhumu33 |
| [#356](https://github.com/UOR-Foundation/lexlean/issues/356) | Proof blocks: Phase 3, Aeneas or Hax feasibility probe for the BLAKE3 compression | humuhumu33 |
| [#355](https://github.com/UOR-Foundation/lexlean/issues/355) | LexLean blocks 6/6: per-definition certificates | humuhumu33 |
| [#354](https://github.com/UOR-Foundation/lexlean/issues/354) | LexLean blocks 5/6: per-declaration interface and body digests emitted by the compiler | humuhumu33 |
| [#353](https://github.com/UOR-Foundation/lexlean/issues/353) | LexLean blocks 4/6: name certificate modules by content, not by project semantic ID | humuhumu33 |
| [#352](https://github.com/UOR-Foundation/lexlean/issues/352) | LexLean blocks 3/6: build the preservation library once per compiler and toolchain, as a block | humuhumu33 |
| [#351](https://github.com/UOR-Foundation/lexlean/issues/351) | LexLean blocks 2/6: kind = "block" import pinned by DigestSet, replayed and bound inside verify | humuhumu33 |
| [#350](https://github.com/UOR-Foundation/lexlean/issues/350) | LexLean blocks 1/6: keep all four Lean outputs in verified/ | humuhumu33 |
| [#349](https://github.com/UOR-Foundation/lexlean/issues/349) | Proof blocks: Phase 2, Batteries and a Mathlib slice as blocks, glossary from block interfaces | humuhumu33 |
| [#348](https://github.com/UOR-Foundation/lexlean/issues/348) | Proof blocks: Phase 1 demo, Lean core and Std lemmas as blocks, BLAKE3 G inverse, bv_decide axioms | humuhumu33 |
| [#347](https://github.com/UOR-Foundation/lexlean/issues/347) | Proof blocks: decomposer, reuse across apps, substitution by interface digest | humuhumu33 |
| [#346](https://github.com/UOR-Foundation/lexlean/issues/346) | Proof blocks: composer, manifest pinned by DigestSet, module-name clashes | humuhumu33 |
| [#345](https://github.com/UOR-Foundation/lexlean/issues/345) | Proof blocks: store and resolver with five-step self-verification and planted rejections | humuhumu33 |
| [#344](https://github.com/UOR-Foundation/lexlean/issues/344) | Proof blocks: design document docs/proposals/proof-blocks.md and block schema | humuhumu33 |
| [#343](https://github.com/UOR-Foundation/lexlean/issues/343) | Proof blocks: existing Lean libraries as content-addressed, self-verifying pieces for Prism apps (tracking) | humuhumu33 |
| [#342](https://github.com/UOR-Foundation/lexlean/issues/342) | Proof library import: reuse existing formal proofs, deep-linked by content address (phased) | humuhumu33 |
| [#341](https://github.com/UOR-Foundation/lexlean/issues/341) | Mathlib import: design document docs/proposals/mathlib-import.md | humuhumu33 |
| [#340](https://github.com/UOR-Foundation/lexlean/issues/340) | Mathlib import: acceptance demo, BLAKE3 G inverse proved for all UInt32 | humuhumu33 |
| [#339](https://github.com/UOR-Foundation/lexlean/issues/339) | Mathlib import: axiom audit and status wording for imported declarations | humuhumu33 |
| [#338](https://github.com/UOR-Foundation/lexlean/issues/338) | Mathlib import: content-addressed replay cache (DigestSet Merkle DAG) | humuhumu33 |
| [#337](https://github.com/UOR-Foundation/lexlean/issues/337) | Mathlib import: targeted imports, closure replay, byte-reproducibility | humuhumu33 |
| [#336](https://github.com/UOR-Foundation/lexlean/issues/336) | Mathlib import: specialisation wrappers in the host library and signature probe | humuhumu33 |
| [#335](https://github.com/UOR-Foundation/lexlean/issues/335) | Mathlib import: generate a glossary of kind=lean entries from Mathlib modules | humuhumu33 |
| [#334](https://github.com/UOR-Foundation/lexlean/issues/334) | Mathlib import: pin Mathlib, config entry, lock rows, explicit deps fetch | humuhumu33 |
| [#333](https://github.com/UOR-Foundation/lexlean/issues/333) | Mathlib import: seamless, fast, precise (tracking) | humuhumu33 |
| [#291](https://github.com/UOR-Foundation/lexlean/issues/291) | Proof forms: discharge a conditional lemma from a hypothesis of the statement | afflom |
| [#222](https://github.com/UOR-Foundation/lexlean/issues/222) | Certificate generator: a derived _unsafe_rec row depends on propext once six expr:call elements join the table of correspondCrate (LLV7013) | afflom |
| [#420](https://github.com/UOR-Foundation/lexlean/issues/420) | Move the Lean pin from v4.32.1 to v4.33.1 | humuhumu33 |

| Additional PR | Exact head | Target | State |
| --- | --- | --- | --- |
| [#482](https://github.com/UOR-Foundation/lexlean/pull/482) | `6a7668285b34ea99f8b32f5cf743b44b07a1c505` | `codex/rule30-native-v05` | draft |

## Self-hosting, standard library and bootstrap

Proposed domains: bootstrap, compiler, verification. #27/#92/#269 and subitems are different levels of the bootstrap program, not independent competing architectures. Preserve fixed-point and oracle-retirement requirements; #592 consolidation remains pending qualification.

| Issue | Title | Author |
| --- | --- | --- |
| [#425](https://github.com/UOR-Foundation/lexlean/issues/425) | BS-24: certified generic authoring notation | afflom |
| [#424](https://github.com/UOR-Foundation/lexlean/issues/424) | BS-23: certified authoring-notation layout algebra | afflom |
| [#423](https://github.com/UOR-Foundation/lexlean/issues/423) | BS-22: certified authoring-notation lexer and quotation | afflom |
| [#412](https://github.com/UOR-Foundation/lexlean/issues/412) | Self-hosting: BS-21 structural grammar as certified language-1.2 source | afflom |
| [#388](https://github.com/UOR-Foundation/lexlean/issues/388) | Standard library: a TOML subset reader and printer | afflom |
| [#381](https://github.com/UOR-Foundation/lexlean/issues/381) | utf8_decode, split_exact, format_decimal and String length force Classical.choice on every caller | afflom |
| [#376](https://github.com/UOR-Foundation/lexlean/issues/376) | prim equal on Bytes does not reduce in a verified module, contrary to §17.14; measured cause also covers utf8_encode, join and format_decimal | afflom |
| [#306](https://github.com/UOR-Foundation/lexlean/issues/306) | [v0.5] #91 H7: the runtime's walks as kernel-checked theorems (H7-0, H7a, H7b, H7c) | afflom |
| [#301](https://github.com/UOR-Foundation/lexlean/issues/301) | Verified modules cannot evaluate or reason about utf8_encode/utf8_decode | afflom |
| [#277](https://github.com/UOR-Foundation/lexlean/issues/277) | Self-hosting: performance feasibility of the self-compiled compiler, measured early with a budget for the fixed point | humuhumu33 |
| [#276](https://github.com/UOR-Foundation/lexlean/issues/276) | Self-hosting: the standard-library members the compiler needs (canonical JSON, sorting, hex and decimal, maps and sets) | humuhumu33 |
| [#275](https://github.com/UOR-Foundation/lexlean/issues/275) | Self-hosting: GNAF certification and the target calculus's evaluator and realization library as language-1.2 source | humuhumu33 |
| [#274](https://github.com/UOR-Foundation/lexlean/issues/274) | Self-hosting: the driver (CLI, configuration, lock, fmt, API and SDK, diagnostics) as language-1.2 source | humuhumu33 |
| [#273](https://github.com/UOR-Foundation/lexlean/issues/273) | Self-hosting: the bootstrap fixed point (stage 1, stage 2, byte-identical) and removal of the Rust compiler | humuhumu33 |
| [#272](https://github.com/UOR-Foundation/lexlean/issues/272) | Self-hosting: complete the certified Rust packager beyond the BS-15 first slice | humuhumu33 |
| [#271](https://github.com/UOR-Foundation/lexlean/issues/271) | Self-hosting: the effects boundary, a typed minimal entry for a production root (arguments, files, child processes, exit) | humuhumu33 |
| [#270](https://github.com/UOR-Foundation/lexlean/issues/270) | Self-hosting: the Lean and LaTeX backends and the verification driver as language-1.2 source | humuhumu33 |
| [#269](https://github.com/UOR-Foundation/lexlean/issues/269) | Self-hosting: the front end after the primitive scanner (grammar, surface, lexicon, link, elaboration) as language-1.2 source | humuhumu33 |
| [#268](https://github.com/UOR-Foundation/lexlean/issues/268) | Self-hosting: production lowering, eligibility, LCNF extraction and preservation as language-1.2 source | humuhumu33 |
| [#267](https://github.com/UOR-Foundation/lexlean/issues/267) | Self-hosting: certificate generation (A, B, E) as language-1.2 source | humuhumu33 |
| [#92](https://github.com/UOR-Foundation/lexlean/issues/92) | [v0.4] #27 stage 8: the production compiler authored in .lex.tex and compiled by LexLean to production software | afflom |
| [#27](https://github.com/UOR-Foundation/lexlean/issues/27) | [v0.4] Author the production compiler itself in LexLean and verify the generated Lean implementation | afflom |

## Specification evidence and external use cases

Proposed domains: language-contract, verification, governance. Consumer research and external cross-references are not new normative requirements; retain the R2 evidence distinction. #179's falsifiability claims must remain tied to actual tests.

| Issue | Title | Author |
| --- | --- | --- |
| [#641](https://github.com/UOR-Foundation/lexlean/issues/641) | Cross-reference: one kernel-checked Atlas object now ties the Atlas sources together (atlas-core) | humuhumu33 |
| [#638](https://github.com/UOR-Foundation/lexlean/issues/638) | README leads with English sentence notation; complex public sources use a different form | wwwportal |
| [#435](https://github.com/UOR-Foundation/lexlean/issues/435) | LexLean: Architectural Foundations, Formal Legal Semantics, and Verification Mechanics in Computational Law | MrButtonPusher |
| [#179](https://github.com/UOR-Foundation/lexlean/issues/179) | [v0.5] Plant evidence states what it shows: generator refusals by locus, SP-16's forged-program plant, the SM-32 records (follow-up to #167) | humuhumu33 |

| Additional PR | Exact head | Target | State |
| --- | --- | --- | --- |
| [#544](https://github.com/UOR-Foundation/lexlean/pull/544) | `0b04329481c2dcb66b706213f48515ba23aca2fa` | `release/v0.5` | draft |

## Disposition rules

A tracking issue and its scoped acceptance children are not automatically duplicates. An explicit supersession requires a scope-to-scope comparison, preservation of outstanding obligations, a governing decision and closure evidence. A source branch containing an earlier head does not demonstrate behavioral preservation. Never close defect reports merely to lower the ratchet. Candidate #712 is included at its pre-update observed head, not as a claim of self-referential current acceptance. Reconcile changes since this snapshot before applying dispositions.
