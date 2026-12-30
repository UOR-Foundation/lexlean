Feature: cli-api

  The command-line interface and the stable public Rust API (§23, §24).

  @CL-01 @build
  Scenario: Global options and upward project discovery obey the exact CLI contract.
    Given the nat-add-zero example project and an unrelated empty working directory
    When `lexlean --project <config> check` runs from the empty directory, then bare `check`, then `--frobnicate check`, then `--help`
    Then the `--project` run exits 0
    And the bare `check` and the `--frobnicate` runs both exit 2
    And `--help` exits 0 and mentions `--project` and `--diagnostic-format`

  @CL-02 @build
  Scenario: Init creates the complete canonical skeleton only in an absent or empty destination and never overwrites.
    Given an empty temporary directory
    When `lexlean init . --name fresh --module-prefix Fresh` runs and then `init . --name again --module-prefix Again` runs in the same directory
    Then the first init exits 0 and writes `lexlean.toml`, `lexlean.lock`, `lean-toolchain`, `src/Main.lex.tex`, and `.gitignore`
    And the generated skeleton loads and checks successfully
    And the second init exits 2 without overwriting

  @CL-03 @build
  Scenario: Lock check, local update, and explicit network acquisition obey their exact mutually exclusive behavior.
    Given the nat-add-zero example project with a current lock
    When `lock --check --allow-network`, `lock --check`, and after changing `max_diagnostics` from 256 to 128 `lock --check`, `lock`, and `lock --check` run in turn
    Then the combined `--check --allow-network` invocation exits 2
    And the initial `lock --check` exits 0 while the drifted `lock --check` exits nonzero
    And plain `lock` exits 0 and the following `lock --check` exits 0

  @CL-04 @build
  Scenario: Check runs through linked IR and emits no build artifacts.
    Given the nat-add-zero example project with no `.lexlean/build` directory
    When `lexlean check` runs
    Then the exit code is 0
    And `.lexlean/build` still does not exist

  @CL-05 @build
  Scenario: Build emits the fixed build-ID artifact set without running Lean or claiming verification.
    Given the nat-add-zero example project with `ELAN_HOME` pointed at an empty directory
    When lexlean build runs through the engine
    Then the build succeeds and reports a build ID
    And no Lean toolchain was required

  @CL-06 @build
  Scenario: Verify runs the complete fixed verification pipeline and accepts no output or suppression option.
    Given the nat-add-zero example project
    When `verify --output elsewhere`, `verify --skip-probe`, and `verify --fast` each run
    Then every invocation exits 2

  @CL-07 @build
  Scenario: Format and format-check are idempotent and preserve linked IR.
    Given the already-canonical nat-add-zero example with its `src/Main.lex.tex` bytes and semantic ID recorded
    When `lexlean fmt` runs and then `lexlean fmt --check` runs
    Then both exit 0
    And `src/Main.lex.tex` is byte-identical to the recorded bytes
    And the semantic ID after formatting equals the recorded one

  @CL-08 @build
  Scenario: Clean removes only the validated configured build root and no source or external cache.
    Given a built nat-add-zero example project with an extra `src/keep.txt` file
    When `lexlean clean` runs, then `.lexlean` is replaced by a symlink to a directory holding `precious.txt` and `clean` runs again
    Then the first clean exits 0, removes `.lexlean`, and leaves `src/keep.txt` in place
    And the second clean exits nonzero
    And `precious.txt` in the symlink target survives

  @CL-09 @build
  Scenario: Explain prints exactly one registered diagnostic entry and rejects unknown codes.
    Given the nat-add-zero example project
    When `lexlean explain LLL1004` runs and then `lexlean explain` runs with an unregistered code
    Then the first exits 0 and prints `LLL1004` with `Unknown non-whitespace primitive atom`
    And the first output does not mention LLL1005
    And the second exits 2

  @CL-10 @build
  Scenario: All, explicit-files, and entrypoint selections return sorted project result sets including import closure.
    Given the nat-add-zero example extended with `src/Helper.lex.tex` and `\importmodule{Helper}` in `Main`
    When `--diagnostic-format json check` runs with no selection, with `--all`, and with `src/Main.lex.tex`
    Then every run exits 0
    And each JSON `modules` list is exactly `Helper` then `Main`

  @CL-11 @build
  Scenario: Every command maps failures to the exact documented exit code.
    Given four example copies mutated for a config error, a language error, an empty `ELAN_HOME`, and a git lexicon source at `https://example.invalid/repo.git`
    When `check`, `check`, `verify`, and `lock` run over the respective copies
    Then the unknown `mystery` key in `lexlean.toml` exits 2
    And the `banana number` statement exits 1, the empty toolchain verify exits 3, and the network lock exits 4
    And the internal error class maps to exit code 70

  @CL-12 @build
  Scenario: Human and canonical-JSON output modes obey exact stream, color, and cardinality rules.
    Given the nat-add-zero example with `natural number` changed to `banana number`
    When `--diagnostic-format json check` runs and then `--color never check` runs
    Then the JSON run leaves stderr empty and prints exactly one JSON object on stdout
    And the human run writes diagnostics to stderr
    And neither human stream contains an ANSI escape byte

  @CL-13 @build
  Scenario: The public Engine exposes exactly the stable load, lock, check, snapshot, build, verify, and format entry points.
    Given the source of `crates/lexlean/src/api.rs`
    When the `pub fn` names inside `impl Engine` are collected and sorted
    Then the list is exactly `build`, `check`, `format`, `load`, `lock`, `snapshot`, and `verify`

  @CL-14 @build
  Scenario: Every public multi-module operation returns a ProjectResultSet or VerifiedProject rather than a singular unit.
    Given the nat-add-zero example project with its single `Main` module
    When the engine checks and then builds the entrypoints
    Then the check result set has exactly one unit keyed `Main`
    And the build result set also has a unit keyed `Main`

  @CL-15 @build
  Scenario: Public requests cannot override backends, toolchain, verification stages, limits, policies, or fixed artifact sets.
    Given the source of `crates/lexlean/src/api.rs`
    When the `pub` fields of each request struct are read
    Then `CheckRequest`, `BuildRequest`, and `VerifyRequest` have exactly `selection`
    And `FormatRequest` has exactly `selection` and `check_only`
    And `LockRequest` has exactly `check_only` and `allow_network`

  @CL-16 @build
  Scenario: Every public failure is a LexLeanError and malformed user input cannot panic.
    Given six malformed `src/Main.lex.tex` payloads including invalid UTF-8, 64 NUL bytes, a truncated environment, a 5000-parenthesis title, a missing operand, and stray braces
    When each is written into a fresh example copy and checked under `catch_unwind`
    Then no input panics
    And every input is rejected with a LexLeanError
    And no rejection maps to exit code 70

  @CL-17 @build
  Scenario: Environment variables cannot alter semantic project configuration.
    Given a baseline build ID of the nat-add-zero example
    When a fresh copy is built with `LEXLEAN_MODULE_PREFIX=Hijacked`, `LEXLEAN_LIMITS=0`, and `LC_ALL=C` set
    Then the build succeeds
    And its build ID equals the baseline

  @CL-18 @build
  Scenario: Version output reports the compiler version, every supported language in ascending order each followed by its compiler-semantics ID, and the Lean toolchain exactly.
    Given the repository root as the working directory, the compiler's supported languages, and the version report of SPEC.md §30.3
    When `lexlean --version` runs
    Then the exit code is 0
    And stdout is exactly the `lexlean` line with the compiled-in version, then for each of the languages 1.0, 1.1 and 1.2 a `language` line and a `compiler-semantics` line with that language's ID, then the `lean-toolchain` line
    And stdout is the §30.3 report with the compiled-in version and each language's ID in place of its placeholders

  @CL-19 @build
  Scenario: Snapshot returns a stable owned canonical semantic envelope without writing artifacts or invoking a backend.
    Given the nat-add-zero example project with its complete file set recorded
    When the Engine snapshots the entrypoint selection twice
    Then both canonical snapshots and snapshot IDs are byte-identical and validate against `semantic-snapshot.schema.json`
    And the snapshot round-trips through its public owned DTO and the project file set remains unchanged

  @CL-20 @build
  Scenario: Language-1.1 init creates and verifies a declarative Lake workspace containing no source Lean module.
    Given an empty temporary directory
    When `lexlean init . --language 1.1` creates a project and its entrypoint is checked
    Then the project contains `.lex.tex`, canonical TOML, and an exact lock but no `.lean` or `lakefile.lean`
    And its generated module verifies in the confined content-addressed workspace when the pinned Lean tools are available

  @CL-21 @build
  Scenario: Native diagnostics distinguish package-import cycles and unqualified cross-package term ambiguities without changing diagnostic wire bytes.
    Given genuine package-import cycle and unqualified cross-package term ambiguity projects
    When the public Engine checks their source and returns native diagnostics
    Then typed details identify the actual import walk or sorted candidates and source range
    And exact package identities and validated reverse import reachability distinguish connected and disconnected packages independent of source order
    And module, denotation, binder, notation, and segmentation failures are not misclassified
    And repaired and explicitly qualified projects pass while existing diagnostic JSON bytes remain unchanged

  @CL-22 @build
  Scenario: A host that embeds the library ends every child process group the library started and has not seen exit through the public function `lexlean::verify::end_live_children`, which installs no signal handler, alters no signal disposition, never signals the host's own process or group, reports each group as ended, already gone, or failing with the OS error, and refuses a later child start with LLV7018 until the host re-enables it, and the `lexlean` executable ends its interrupted children through the same function.
    Given the source of `crates/lexlean/src/verify/lifeline.rs` and the registered error model
    When the public functions are resolved at their documented path and the kill path is counted
    Then `end_live_children` and `allow_children` are public at `lexlean::verify` with the documented per-group outcome type
    And the process group is signalled in exactly one place and the executable's interrupt thread ends the live groups through the public function
    And LLV7018 is registered in the environment class with exit code 3

  @CL-23 @build
  Scenario: lexlean production targets prints the canonical target-descriptor document in either output mode, production build --request publishes the bundle its request names and reports the bundle and the project's source, semantic, build, and attestation IDs in its command result, production verify-artifact replays a bundle with no project, and each maps a malformed request, a refused request, and a rejected replay to the exact exit code of its registered class.
    Given the production example and the lexlean executable
    When each production subcommand runs in human and JSON mode on valid and refused inputs
    Then the descriptor document, the command results, and the replay summary are exact
    And each refusal exits with the code of its registered class

  @CL-24 @build
  Scenario: lexlean migrate --to 1.2 migrates a language-1.1 data-form project to language 1.2 in one command: it rewrites every module to the authoring notation through lexlean::sdk::to_notation with the same declarations, names, statements, and axiom policies, moves the builtin glossary references of every source and the imports of every path lexicon package to 1.2.0, rewrites the language row, and regenerates the lock as lexlean/lock/4, so the result checks, has a current lock, and is canonical; --check proves the migration and writes nothing; and a project that is not language 1.1 is refused with LLC0103 and a module that is not a language-1.1 data-form semantic module, a data form that is not canonical JSON included, with LLP2003, each leaving every file of the project unchanged.
    Given the language-1.1 data-form example with a path lexicon package, the language-1.2 example, and a language-1.1 project whose module the notation cannot express
    When the example is migrated with --check and then without it, and each of the others is migrated
    Then --check writes nothing, the migration leaves a language-1.2 project that checks, locks, and formats canonically with the same modules, and the refused projects are refused with LLC0103 and LLP2003 and left unchanged

  @CL-26 @build
  Scenario: lexlean snapshot writes the semantic snapshot of a selection: in human mode its stdout is exactly the snapshot's canonical file bytes, the bytes Engine::snapshot serializes, whose κ-label is the snapshot ID, with the source and semantic IDs check reports; in json mode it prints one command result as check does, named snapshot; a project check refuses gives the same exit code and diagnostics and no snapshot; it writes nothing; and the executable built for wasm32-wasip1 and run by a WASI host prints the same bytes on every example that checks.
    Given every example project that checks, one whose module check refuses, and the lexlean executable built for wasm32-wasip1 run by Node's node:wasi
    When lexlean snapshot runs in human and json mode on each, natively and under the WASI host
    Then human mode prints exactly the canonical snapshot bytes with check's IDs, json mode prints check's command result named snapshot, a refused project prints no snapshot and check's diagnostics, nothing is written, and the WASI bytes equal the native bytes

  @CL-28 @build
  Scenario: lexlean lean-modules prints, on each module of its document, the axiom-policy table verification's policy stage evaluates: every declaration that stage holds, in its order, with its policy kind, its axioms, and its rule (document, core, semantic, model with the generated declarations it governs, or runtime); a verification of the same project attests exactly those rows in that order, a core row only where the audit reports its name; and the executable built for wasm32-wasip1 prints the same table.
    Given every example project that checks, and three that between them use the document, semantic, model, and runtime rules, verified with the pinned Lean
    When lexlean lean-modules prints each one's document
    Then every policy row has a kind, its axioms, and a rule, a model names its generated declarations, and each verification attests exactly the printed rows in their order

  @CL-27 @build
  Scenario: lexlean lean-modules prints the Lean modules a build of a selection elaborates and takes no lock and writes nothing: in human mode its stdout is the canonical lexlean/lean-modules/1 document, whose project modules are exactly the Lean files lexlean build publishes under the same build ID, byte for byte, after the shipped text-laws and runtime modules they import, each module after every module it imports, with the compiler semantics ID and pinned Lean toolchain of the build manifest; in json mode it prints one command result named lean-modules with check's IDs and that build ID; a project check refuses gives the same exit code and diagnostics and no document; and the executable built for wasm32-wasip1 and run by a WASI host, where build is refused, prints the same bytes on every example that checks.
    Given every example project that checks, one whose module check refuses, and the lexlean executable built for wasm32-wasip1 run by Node's node:wasi
    When lexlean lean-modules runs in human and json mode on each, natively and under the WASI host, and lexlean build runs natively on the same project
    Then the document's project modules are the Lean files build publishes under its build ID with the manifest's toolchain and compiler, the shipped modules are the compiler's own and precede their importers, json mode prints check's IDs and the build ID, a refused project prints no document and check's diagnostics, nothing is written, and the WASI bytes equal the native bytes

  @CL-25 @build
  Scenario: The lexlean executable builds for wasm32-wasip1 with the pinned toolchain and, run by a WASI host, gives the native executable's exit code and JSON output for check on every single-step check fixture and every example; there a module with two names of one file is refused with LLC0104, nesting beyond the depth its linked stack hosts is refused with LLS8002, and a command that changes the project is refused with LLV7010 and leaves the project unchanged.
    Given the lexlean executable built for wasm32-wasip1 from this tree and Node's node:wasi over the real file system
    When check runs natively and under the WASI host on every single-step check fixture and every example, on a project whose module has a second name by a hard link, and on a project nested just within and just beyond the depth the WASI stack hosts, and fmt runs under the WASI host
    Then every exit code and JSON output is the native one
    And the hard-linked module is refused with LLC0104 on both hosts
    And fmt is refused with LLV7010 and leaves every file of the project as it was
    And nesting within the hosted depth checks as it does natively, and nesting beyond it is LLS8002 on WASI

  @CL-29 @build
  Scenario: lexlean production project --request renders the packages its request names and certifies nothing: in human mode its stdout is the canonical lexlean/production-projection/1 document, which states certified false, the project's source and semantic IDs, and each package file by its bundle-relative path with its length, its κ-label, and its text, and in JSON mode its command result lists those paths; each file is byte for byte the file production build publishes for the same request, with or without the request's evidence, which it does not read; it runs no Lean, takes no lock, and writes nothing; it refuses a request as production build does, with the exit code of the refusal's class; and the executable built for wasm32-wasip1 prints the same document.
    Given the production example, its certified bundle, and the lexlean executable built for wasm32-wasip1 run by Node's node:wasi
    When lexlean production project runs in human and JSON mode on the request of that bundle with and without evidence, on refused requests, and under the WASI host
    Then every projected file is the bundle's, nothing is written, each refusal exits with the code of its class, and both hosts print one document

  @CL-30 @build
  Scenario: lexlean serve answers one request for each line of its stdin in one process: a request is a lexlean/serve-request/1 object that names files by κ-label, the media types wanted, parameters, and an id, and its answer is one line, the canonical lexlean/serve-answer/1 object, which echoes the id and holds one facet for each media type in the request's order, each with the spec its body states, the body, and the body's κ-label; the body of the command-result, semantic-snapshot, and lean-modules facet is byte for byte the stdout of lexlean check in JSON mode, lexlean snapshot, and lexlean lean-modules for the selection the parameters name, and an empty list of media types is answered with the lexlean/serve-facets/1 list of the facets on offer; a project that is refused is an answer whose facet without a body says so and whose refused member is check's command result; a line that is not a request, a media type not on offer, and the reserved member supply are answered as LLC0001 in serve's own command result and the process goes on; it takes no lock and writes nothing; the end of stdin ends it with exit code 0; and the executable built for wasm32-wasip1 and run by a WASI host answers the same lines with the same bytes.
    Given the nat-add-zero example, a copy whose module check refuses, and the lexlean executable built for wasm32-wasip1 run by Node's node:wasi
    When lexlean serve reads requests for each facet, for every selection, for the list of facets, for a refused project, and lines that are no request, natively and under the WASI host
    Then every body is the stdout of its separate command under its own κ-label, the list names every facet, the refused project and each refused line is an answer, nothing is written, and the WASI lines equal the native lines

  @CL-31 @build
  Scenario: lexlean fmt --stdout prints the canonical source of a selection and rewrites nothing: in human mode its stdout is the canonical lexlean/formatted-source/1 document, which gives each module of the project in the selection by its name and source path with its canonical text, the κ-label of that text, and whether the file already holds it, and in JSON mode it prints one command result named fmt with those modules; each text is byte for byte what lexlean fmt then writes at that path, proved to preserve linked IR as fmt proves it; it takes no lock and writes nothing; it refuses a project as fmt does, with the same exit code and diagnostics and no document, and refuses --check beside it as LLC0001; and the executable built for wasm32-wasip1 and run by a WASI host, where fmt is refused, prints the same bytes.
    Given example projects of languages 1.0, 1.1, and 1.2, one whose module has CRLF line ends, one whose module fmt refuses, and the lexlean executable built for wasm32-wasip1 run by Node's node:wasi
    When lexlean fmt --stdout runs in human and JSON mode on each, then lexlean fmt, natively, and fmt --stdout under the WASI host
    Then each printed text is the file fmt writes with its κ-label and whether the file held it, the refused project prints no document and fmt's diagnostics, nothing is written, and the WASI bytes equal the native bytes

  @CL-32 @build
  Scenario: lexlean build --stdout prints the output files of a build of a selection and publishes nothing: in human mode its stdout is the canonical lexlean/build-files/1 document, which states the source, semantic, and build IDs and gives each output row of the build manifest, in the manifest's order, by its kind, path, byte length, and κ-label with the text of the file, each byte for byte the file lexlean build then publishes at that path under that build ID; --kind, which may repeat, keeps the rows of the named kinds and changes nothing else, and a kind no manifest has, or --kind without --stdout, is LLC0001; in JSON mode it prints one command result named build with check's IDs and that build ID and names no artifact; it takes no lock and writes nothing; a project check refuses gives the same exit code and diagnostics and no document; and the executable built for wasm32-wasip1 and run by a WASI host, where build is refused, prints the same bytes.
    Given example projects of languages 1.0, 1.1, and 1.2, one whose module check refuses, and the lexlean executable built for wasm32-wasip1 run by Node's node:wasi
    When lexlean build --stdout runs in human and JSON mode, with and without --kind, on each, then lexlean build, natively, and build --stdout under the WASI host
    Then the printed files are the manifest's output rows and the files build publishes under the same build ID, --kind keeps exactly the named kinds, the refused project prints no document and check's diagnostics, nothing is written, and the WASI bytes equal the native bytes

  @CL-33 @build
  Scenario: The global option --explain-diagnostics adds to a JSON command result the member explanations, an object with one member for each distinct diagnostic code the result reports, named by the code and holding exactly the text lexlean explain prints for it: every other member of the result, the exit code, and stderr are those of the same command without the option; a result that reports no diagnostic has the empty object; a usage error of a command line that holds the option has the entry of LLC0001; without the option no result has the member; in human mode the option changes nothing; and the executable built for wasm32-wasip1 and run by a WASI host prints the same result.
    Given the nat-add-zero example, a copy whose module check refuses, and the lexlean executable built for wasm32-wasip1 run by Node's node:wasi
    When check runs in JSON and human mode with and without --explain-diagnostics on each, and on a command line check refuses, natively and under the WASI host
    Then each JSON result with the option is the result without it plus explanations holding the explain text of exactly the codes reported, human mode is unchanged, and the WASI results equal the native results

  @CL-34 @build
  Scenario: lexlean lexicon prints entries of the project's lexicon, the packages the current lock pins, and checks no module, takes no lock, and writes nothing: in human mode its stdout is the canonical lexlean/lexicon-entries/1 document, which lists every package with its version, manifest κ-label, and tree κ-label, the values a build's lexicon closure records, and each selected entry by its qualified ID with its package, version, category, frame, surface arity, canonical signature and that signature's κ-label, precedence and associativity where the entry states them, and its surface forms, as the entry's file states them; with no option every entry is selected, --entry selects by qualified ID and an ID the lexicon does not hold is LLC0001, --search selects the entries whose qualified ID or a form's surface contains the text, and with both an entry must satisfy both; in JSON mode it prints one command result named lexicon; a project whose lock check refuses gives check's exit code and diagnostics and no document; and the executable built for wasm32-wasip1 and run by a WASI host prints the same bytes.
    Given the nat-add-zero example, its built lexicon closure, a copy with no lock, and the lexlean executable built for wasm32-wasip1 run by Node's node:wasi
    When lexlean lexicon runs in human and JSON mode with no option, with --entry, with --search, and with both, natively and under the WASI host
    Then the document lists the closure's packages and entries with the closure's κ-labels, the entry add reads as its file states it, each option selects exactly its entries, an unknown ID is LLC0001, the project with no lock is refused as check refuses it, nothing is written, and the WASI bytes equal the native bytes

  @CL-35 @build
  Scenario: An answer of lexlean serve is a function of what the compiler read: its request member is the κ-label of the canonical lexlean/serve-question/1 object of the compiler, the media types, the parameters, the κ-label of every file read, every path looked for with whether it was there, and the κ-label of the module paths found beneath the source roots, so the id, a file the compiler does not read, and a path the request names that does not exist change neither the label nor the answer, and another selection, a changed module, a module the walk of the roots finds, and a file that is looked for and absent each change the label, whether that file is the project configuration, the lock, a workspace pin, an entry module, the manifest or an entry of a lexicon package, a model artifact, the workspace file, or the configuration of a source package; each module read is listed with its name, its path, and source, the κ-label of its file, and the answer states beside the label, in no body, what it was computed over: read, every path the compiler read or looked for with the κ-label of the bytes read or present or absent, and listed, the module paths found, so a host that holds the same labels holds the same answer; a file read whose bytes are not the label the request names for it is reported in mismatches by its path with the label given, when the request names the path, and the label found, a path the request names that is looked for and absent is reported with the label given alone, and then no facet is answered; and the executable built for wasm32-wasip1 gives the same question the same label and the same answer.
    Given the nat-add-zero, language-1.2, models, and helpdesk examples and the lexlean executable built for wasm32-wasip1 run by Node's node:wasi
    When lexlean serve answers one question under another id, with a file it does not read added, changed, and named but absent, with another selection, with a module the selection does not reach, with a changed module, with each kind of file the compiler looks for removed and put back, and with labels that are stale or missing
    Then the label and the answer change exactly when what the compiler read changes, each mismatch names its path with the label given and the label found, and the WASI label and answer equal the native ones

  @CL-36 @build
  Scenario: lexlean serve keeps nothing that can change an answer from one request to the next: over a planted run that begins with a line that is no request, breaks a module, sends such a line again, restores the module, adds and changes a file the compiler does not read, and adds a module, one kept process answers each request with exactly the bytes a process of its own gives, and requests that ask one question have one answer; the executable built for wasm32-wasip1 exports memory, _start, and __main_void, and one instance of it entered once for each request, first through _start and then through __main_void, with the request waiting on its stdin and the end of input after it, returns 0 from every call, a refusal among them, without calling proc_exit or trapping, and writes at each call the one answer a fresh instance and the native process give.
    Given the nat-add-zero example, a planted run of ten steps, two of them lines that are no request, and the lexlean executable built for wasm32-wasip1 run by Node's node:wasi
    When each request of the run is answered by a process of its own, by one kept process, by a fresh WASI instance, and by one kept WASI instance entered once for each request
    Then all four give the same bytes at every step, requests that ask one question have one answer, the module exports memory, _start, and __main_void, and every call of the kept instance, the first a refusal, returns 0 and none calls proc_exit

  @CL-37 @build
  Scenario: lexlean serve answers application/vnd.lexlean.production-projection+json with the document lexlean production project prints for the production request held inline at params.request, byte for byte, its files in path order: the request is part of the question, so another request is another question; beside the diagnostics both facets come from one check of the project; times are given only when asked for and are no part of the question; a module that appears where the compiler looks is another question; a request the project cannot meet, such as an unknown root, is a refused facet stated as the projection's own command result; the facet without params.request, params.request without the facet, or a request that is not an object is a line that is no request; and the WASI instance gives the same answer.
    Given the production example, production requests for two of its roots and for one, and the lexlean executable built for wasm32-wasip1 run by Node's node:wasi
    When serve is asked for the projection facet alone, beside the diagnostics, with times, for another request, after a module appears, for an unknown root, and without its parameter
    Then the body is production project's stdout in path order, both facets share one check, times change no label, each new request or module is a new question, an unknown root is refused as LLC0202, a malformed request is LLC0001, nothing is written, and WASI answers alike

  @CL-38 @build
  Scenario: lexlean serve keeps the check of a project and selection from one request to the next and uses it again only while every file it read holds the same κ-label, every path it looked for is still there or still absent, the source roots list the same modules and the loaded project is the same: a repeated request is answered with no check made and with the bytes a fresh process gives, its timing showing checks 0; an edited module, a module that appears beneath a source root, and a changed configuration are each checked again and answered as a fresh process answers; and elaborations counts the checks the answer is computed from, kept or made, so no answer depends on what was asked before.
    Given the production example and one serve process kept across the requests, with times asked for
    When the same request is sent twice, then after a module is edited, after a module appears beneath a source root, and after the configuration changes
    Then the repeat makes no check and gives the same answer, each change is checked again, and every answer is the one a fresh process gives

  @CL-39 @build
  Scenario: lexlean production run runs a production root on Bytes arguments, each given as hex or as @path for the bytes of a file, with the reference interpreter and writes the bytes it returns, and a definition that is no production root is refused as LLC0202; lexlean serve answers every media type it does not offer itself with the generator named at params.generator, a production root of a media type and a seed, run on the hex seed at params.seed: the facet's spec is lexlean/generated/1, its body is byte for byte what production run writes, as body when it is UTF-8 and as body_hex otherwise, and kappa is the κ-label of those bytes; the seed is part of the question; a media type the router lacks is answered with what the router returns for it; with no media types the router's own list, its answer for the empty media type, follows the list of serve's facets as text/vnd.lexlean.generator-facets; times carry the interpreter's steps and are no part of the question; a generator that is no production root is a refused facet stated as production run's command result; and a generated media type without params.generator, a generator without a seed, and a seed that is not hex are lines that are no request; and on WASI production run writes the same bytes and the serve instance gives the same answers and steps.
    Given a language-1.2 project whose root routes image/svg+xml, application/octet-stream, and the empty media type to bytes, and the lexlean executable built for wasm32-wasip1 run by Node's node:wasi
    When production run and serve are asked for each media type, for another seed, for a media type the router lacks, for no media type, with times, for a definition that is no root, and with malformed generator parameters
    Then each body is production run's stdout under the κ-label of its bytes, as hex when it is not UTF-8, the seed changes the question, the router's own answers and list are bodies, times carry steps, a definition that is no root is refused as LLC0202, malformed parameters are LLC0001, and WASI answers alike with the same steps

  @CL-40 @build
  Scenario: lexlean serve resumes a kept check that no longer holds: a module whose step is unchanged, a step being keyed by the language, configuration, lock, lexicon closure, model artifacts, limits and selection and by its module's name, normalized source, import keys and glossary uses, is not linked again while every module before it in order is the kept check's: an edit to the last module in order links one module again, a module added or removed and a changed configuration link what a fresh check would, a refused check keeps nothing, and every answer is byte for byte the one a fresh process gives, the reuse showing only as modules_checked in timing.
    Given the models example and one serve process kept across the requests, with times asked for
    When the same request is sent twice, then after the last module in order is edited, the first is edited, a module is added and imported, it is removed, the configuration changes, a module is refused while it links, and the first is edited again
    Then the repeat makes no check, the last module's edit links one module, the first module's edit links it, the module that imports it and the module with production roots, a new configuration is refused for its stale lock as a fresh process refuses it, an added module links with the module importing it, a refused check keeps nothing, and every answer is the one a fresh process gives

  @CL-41 @build
  Scenario: lexlean production project answers a request naming `ts-std` with each package's `lexlean-package.json` (LexLean's manifest), npm's `package.json` (an ES module, private, with no dependencies), and `src/index.ts`, one ECMAScript module of the erasable TypeScript subset printed from the imperative core, while a Rust package keeps `package.json` as LexLean's manifest; and every package manifest is the canonical manifest byte for byte whether it is written whole or with its program's canonical bytes spliced in.
    Given the production example, whose roots declare `ts-std`
    When lexlean production project answers a request naming `rust-std` and `ts-std`
    Then each `ts-std` package holds its three files, each Rust package keeps its layout, and every manifest equals its canonical bytes

  @CL-48 @build
  Scenario: lexlean serve keeps the bodies of its most recent answers and gives them again for the same media types and params only while every file the answer read, beneath the working directory or above it, holds the same κ-label, every path it looked for is still there or still absent, and the source roots list the same modules: a repeated question makes no check and computes no body, a refusal is kept as an answer is, and a changed file, a module that appears, another question and a configuration changed above the working directory are answered as a fresh process answers them, so every answer is byte for byte the one a fresh process gives, natively and on WASI, the reuse showing only as kept in timing.
    Given the production example and one serve process kept across the requests, with times asked for, natively and as one kept WASI instance
    When the same question is asked twice, a module is broken and asked about twice, it is restored, another question is asked and then the first again, a module appears, the configuration changes, and a configuration above the working directory changes
    Then a repeated question is answered from kept bodies with no check, each change is answered anew, a refusal is kept as an answer is, two questions are kept at once, and every answer is the one a fresh process gives

  @CL-49 @build
  Scenario: On wasm32-wasip1 a kept instance of lexlean serve that answers the check and the projection of the production example holds at most 3584 pages of linear memory, 224 MiB, after every call, its first included, and holds after the last of a run of saves the pages it held after the first: what serve keeps from one request to the next is bounded, its most recent answers and checks, and every answer is byte for byte the one a fresh process gives.
    Given the production example and one kept WASI instance of serve, asked for the check and the projection
    When the example is asked about twice and then eight saves, each a new definition in the main module, are each asked about twice
    Then every call returns the answer a fresh process gives, the instance never holds more than 3584 pages, and after the last save it holds the pages it held after the first

  @CL-50 @build
  Scenario: lexlean serve does not link again a module of a kept check that has no production root while its own step is unchanged, each module it imports is the kept check's or was linked again to the same interface, which is its Lean name, its declarations, and its semantic declarations but the body of a definition and the proof of a theorem, its imports come in the same order, the next local identity is what it was, and what it counted still fits the limits; a module with production roots reads every module before it and is linked again when any of them is: an edit to a body links its module and the modules with production roots after it, an edit that adds or renames a declaration links also the modules that import its module, a module refused for a name that went is refused as a fresh process refuses it, and every answer is byte for byte the one a fresh process gives, natively and on WASI, the reuse showing only as modules_checked in timing.
    Given the models example and one serve process kept across the requests, with times asked for, natively and as one kept WASI instance
    When the same request is sent twice, then after the body of a definition is changed in a module another imports, a definition is added to it, a body is changed and a definition added in a module two others import, a definition another module reads is renamed, and a definition is added to a module one other imports
    Then the repeat links nothing, a body edit links its module and the module with production roots, an added definition links also the modules that import its module, the renamed definition is refused as a fresh process refuses it and nothing is kept, and every answer is the one a fresh process gives

  @CL-53 @build
  Scenario: lexlean serve keeps, from a check refused while it links, the modules it linked or took from a kept check before the module it refused, and the next check of the same project and selection takes them as it takes those of an accepted kept check: the edit that fixes it links only that module and what reads it, and every answer is byte for byte the one a fresh process gives, natively and on WASI, the reuse showing only as modules_checked in timing.
    Given the models example and one serve process kept across the requests, with times asked for, natively and as one kept WASI instance
    When a body is changed and the last module is refused for a missing name, it is restored, then a module early in the order is refused, and it is restored
    Then the fix links only that module and what reads it, and every answer is the one a fresh process gives

  @CL-55 @build
  Scenario: The facets of one lexlean serve request share a check refused for its project and selection as they share an accepted one: the answer to a refused request is computed from one check, so its elaborations reads 1 where it read one for each facet that asked, the second facet makes no check and links no module, and every other member of every answer is byte for byte what it was, the same in a kept process, a kept WASI instance and a process of its own.
    Given the models example and one serve process kept across the requests, with times asked for, natively and as one kept WASI instance
    When the check and the snapshot are asked of the example with `Main` refused for a missing name, twice, and then of the example
    Then each answer is the one a process of its own gives, each states one elaboration, and in a refused request the second facet makes no check and links no module
  @CL-56 @build
  Scenario: lexlean production project answers `js-std`: each root's package holds LexLean's manifest `lexlean-package.json` (`lexlean/js-package/1`), npm's `package.json` (a private ES module with no dependencies whose export is `./src/index.js`), and `src/index.js`, one ECMAScript module printed by the generic printer from the js-std language module with no build step needed; two projections give the same bytes, on Node.js the example's theorems and boundary cases hold and an argument outside its type is refused with a `TypeError`, every committed calculus fixture that renders on `ts-std` renders on `js-std`, each whose interpreter outcome is a value or overflow gives that outcome, and `js.rs` holds no JavaScript text.
    Given the production example's six roots, the committed calculus fixtures, and Node.js
    When production project is asked for js-std twice, the six packages are run on the example's theorems, and every fixture is rendered on js-std and run
    Then each package holds exactly its three files, both runs give the same bytes, every theorem and refusal holds, every observable fixture equals the interpreter, and js.rs holds no JavaScript text

  @CL-57 @build
  Scenario: lexlean production project answers `js-std` for a root of the type `Option S -> LexLeanStd.View::Event -> S * List LexLeanStd.View::Request` with `src/browser.js` beside `src/index.js`, the runner the module `language/js-1.2/JsBrowser.lex.tex` states, byte for byte, and gives no other target and no other root a runner; on Node.js with a document of its own the runner renders the app's first view, feeds a click and an input back as `handler`, keeps the elements the next view keeps, posts to the parent and broadcasts the bytes the step names, logs its lines, delivers a message only as bytes from an origin the step accepted and a broadcast only from a channel it listens to, stops at an overflow and stays stopped, and stops listening when stopped.
    Given the browser-app fixture, whose step is of a browser app's type, beside the standard library, and Node.js
    When production project is asked for js-std and ts-std for its step, and the js-std package's runner is started on a page of its own
    Then only the js-std package holds src/browser.js, it is the runner module's text, and every check of the page holds
