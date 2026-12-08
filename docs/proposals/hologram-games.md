# Console games as projections of LexLean models: prototype report and proposal

Written 2026-12-08 for owner and maintainer review. This document is descriptive. It changes no normative text, adds no register row and claims no conformance. It reports what a prototype outside this repository does, what was measured, and the one language matter that decides how far the approach can go. Every number below was measured on one Windows 11 machine in a Chromium browser pane; none is a guarantee.

## 1. Summary

A games page was built outside the compiler. Each game on it is a content-addressed record that names a LexLean 1.2 model, the TypeScript projected from that model, and, for a console game, a console engine and a game file. Sixteen consoles play. The page opens a game in one press and shows its first picture in 22 to 98 ms once the pieces are on the device.

What is a projection of a LexLean model today, and what is not:

| Part of a game | Source | Status |
| --- | --- | --- |
| The console's description: name, picture size, frame rate, file types, key and pad bindings | a LexLean model, one per console | projected to TypeScript by an unreleased build; no certificate |
| The game loop's state: paused or running, frame count, what a key press does | the same model (`start`, `step`, `runs`, `view`) | projected, same build |
| The catalogue of titles and the list of systems | two LexLean models | projected, same build |
| Two games with no console (a lantern game, a terraced scene) | LexLean models, complete | projected, same build |
| The processor of each console (Z80, 6502, 65816, 68000, ARM7, MIPS and others) | compiled open-source engines (libretro cores built with Emscripten) | not a projection; outside LexLean |

The last row is the gap. Section 5 says what would close it.

## 2. What "projected" means here

The models were projected by build `8cc842abbc` of this repository, compiled to WebAssembly, with the `ts-std` production target. That build is unreleased and the projection carries no certificate. Nothing here was checked by `lexlean verify`, and no theorem about a console is claimed beyond the small arithmetic facts each model states (for example, that a picture 320 wide is 20 tiles of 16 across). The word used throughout is "projected", never "verified" or "certified".

## 3. The shape of a console model

Each console is one model of about 4 KB. All sixteen share the same five definitions and differ in one constructor application and one theorem. The PlayStation model's description of the console, abridged:

```
inductive{
  name: Console,
  type_parameters: [],
  parameters: [],
  constructors: [{name: console, fields: [String, Nat, Nat, Nat, Nat, Nat, (List String), (List Bind)]}]
}

definition{
  name: console,
  parameters: [],
  result: Console,
  body: (ctor Console.console "PlayStation" 320 240 16 5994 60
    (cons ".exe" (cons ".chd" (cons ".pbp" (cons ".iso" (cons ".bin" (nil String))))))
    (cons (ctor Bind.button "z" 2) (cons (ctor Bind.button "x" 1) (nil Bind)))),
  executable: true,
  production: {effects: [allocation], targets: [ts-std]}
}
```

The fields are: name, picture width, picture height, tile size, frame rate in hundredths of a hertz, a lead count of frames, the file endings the console takes, and the bindings from keys and pad buttons to the console's button bits. The page reads these from the projected code and holds no console-specific constant of its own. Adding a console whose engine exists is a copy of one model with those values replaced.

The sixteen consoles: Game Boy, NES, Super NES, Mega Drive, Game Boy Advance, Master System, Game Gear, SG-1000, Atari 2600, PC Engine, Atari Lynx, Atari 7800, WonderSwan, Neo Geo Pocket, Virtual Boy, PlayStation.

## 4. What was measured

| Measure | Result |
| --- | --- |
| Consoles that play | 16 |
| Games on the shelf | 23 (2 model-only, 10 free games, 11 one-colour demonstration cartridges made for the prototype) |
| First picture after a press, pieces on the device | 22 to 98 ms |
| First picture, PlayStation, nothing on the device | 278 ms |
| PlayStation engine speed unthrottled | 178 frames a second |
| Edit: the kept LexLean build ready in the tab | 81 to 535 ms |
| Titles indexed by file hash for the sixteen consoles | 35,724 |
| Titles indexed over all 114 systems | 190,169 |
| Prototype tests | 7 of 7 and 124 of 126; the two failures are saved-state replay on Mega Drive and PlayStation |

Limits of the evidence: Atari Lynx, Atari 7800 and WonderSwan engines start but have run no game. No PlayStation disc image was tried, only a 4 KB program. The page's animations were not observed, because the browser pane was hidden during the checks. Arcade systems are indexed but have no engine built.

Editing works on the model, not on code: pressing Edit on a playing game shows its model text; each change is projected again in the tab by the kept build, and the running game takes the new code without restarting.

## 5. The language matter: arrays in production

A console's processor is a loop that reads and writes memory by position. Language 1.2 has `array{element: T}` with `array_from_list`, `array_to_list` and `array_set`, and `Bytes` with `index`. On `release/v0.5` the three array primitives and `type.array` are formal-only: the conformance production cases list them as having no production realization, so a model that uses them does not project to `ts-std` or to Rust. `Bytes` has no write.

Consequence: a processor cannot be written as a LexLean model and projected today. A list-based memory would project, at linear cost per read, which is unusable at 60 frames a second for even the smallest console (a Game Boy runs about 70,000 clock cycles a frame).

Proposal, for the maintainers to accept, reshape or decline:

| # | Decision | Recommendation |
| --- | --- | --- |
| G1 | Give `array{element: T}` and its three primitives a production realization in `ts-std` (typed arrays) and in Rust | Yes. This is the single change that moves a processor from "compiled engine" to "projected model". It belongs with the production work already described for arrays in `verified-arrays.md`, decision D3 |
| G2 | First processor to write as a model once G1 lands | The Game Boy's (Sharp LR35902): the smallest instruction set of the sixteen, with public test programs that give a pass or fail picture |
| G3 | Whether console models belong in this repository as examples | Maintainers' call. They use only Language 1.2 forms and the `ts-std` target. As examples they would enter the full gate and `verify-examples`; they have not been run through it |
| G4 | The page code (JavaScript) and the engines | Keep outside this repository. They are consumers of projected code, not part of the compiler |

Nothing in this document asks for a new target, a specification change or a release. G1 is a request to schedule production for a type the language already has.

## 6. Licences of what the prototype uses

No commercial game, game-site link or publisher artwork was fetched or stored. Game titles and file hashes come from the libretro database (No-Intro, Redump and arcade lists), CC-BY-SA-4.0; they name games and hold none. The ten free games are GPL-2.0, GPL-3.0, MIT or zlib, each from its author's own repository. The engines are open source; Snes9x and Genesis Plus GX carry non-commercial licences, several others are GPL, and one glue file is MIT. None of that material is in this repository or added by this document.

## 7. What is left to the owners

- G1 to G4 above.
- Whether a certificate-bearing projection of the console models is wanted once the `ts-std` target is released; until then every statement here stays at "projected".
- Where the prototype's source should live. It sits outside this repository and is not added by this change.
