import Lean.CoreM
import Lean.Replay
import Lean.Util.FoldConsts

/-!
# Delta replay (proof-on-save prototype)

Re-checks with Lean's kernel only the constants of one module that changed
between two builds of it, against an environment that holds everything else.

    delta-replay --module M --old OLD.olean --new NEW.olean [--plant NAME] [--full]

* The environment of M's imports is loaded from their `.olean` files, as
  `leanchecker M` loads it: imports are trusted, exactly as in `verify`.
* The *base*: M's constants that did not change, and do not reach a changed
  one, are replayed first. In a host this is the kept environment (a cached
  verdict per key); here it is replayed so that the delta has something to be
  checked against, and its time is reported apart.
* The *delta*: every constant of NEW whose type or value differs from OLD (or
  is new), plus every constant of M that reaches one of those. Only these are
  sent to the kernel in the timed step.
* `--plant NAME` replaces the value of theorem NAME in the delta with
  `True.intro`, so the kernel must refuse it: the verdict is the kernel's.
* `--full` also replays all of NEW's constants in one step (what
  `leanchecker M` does), for the time and the verdict to compare.

For each theorem of the delta it prints the axioms its accepted proof rests
on, read from the replayed environment, for the axiom audit.
-/

open Lean

def readParts (mFile : System.FilePath) : IO (Array (ModuleData × CompactedRegion)) := do
  unless (← mFile.pathExists) do
    throw <| IO.userError s!"object file '{mFile}' does not exist"
  let mut fnames := #[mFile]
  let sFile := OLeanLevel.server.adjustFileName mFile
  if (← sFile.pathExists) then
    fnames := fnames.push sFile
    let pFile := OLeanLevel.private.adjustFileName mFile
    if (← pFile.pathExists) then
      fnames := fnames.push pFile
  readModuleDataParts fnames

def constantsOf (parts : Array (ModuleData × CompactedRegion)) : IO (Std.HashMap Name ConstantInfo) := do
  if h : parts.size = 0 then throw <| IO.userError "no module data" else
  let last := parts[parts.size - 1].1
  let mut m : Std.HashMap Name ConstantInfo := {}
  for n in last.constNames, ci in last.constants do
    m := m.insert n ci
  return m

/-- Same kernel content: kind, universe parameters, type and value. -/
def sameConstant (a b : ConstantInfo) : Bool :=
  a.levelParams == b.levelParams && a.type == b.type && a.value? (allowOpaque := true) == b.value? (allowOpaque := true)
    && (match a, b with
        | .inductInfo x, .inductInfo y => x.ctors == y.ctors && x.numParams == y.numParams && x.numIndices == y.numIndices
        | .ctorInfo _, .ctorInfo _ | .recInfo _, .recInfo _ | .axiomInfo _, .axiomInfo _
        | .defnInfo _, .defnInfo _ | .thmInfo _, .thmInfo _ | .opaqueInfo _, .opaqueInfo _
        | .quotInfo _, .quotInfo _ => true
        | _, _ => false)

/-- The axioms a constant rests on in `env`, as `#print axioms` collects them. -/
partial def axiomsOf (env : Environment) (root : Name) : Array Name := Id.run do
  let mut seen : NameSet := {}
  let mut out : NameSet := {}
  let mut stack := #[root]
  while true do
    let some n := stack.back? | break
    stack := stack.pop
    if seen.contains n then continue
    seen := seen.insert n
    match env.find? n with
    | some (.axiomInfo _) => out := out.insert n
    | some ci =>
      for u in ci.getUsedConstantsAsSet do stack := stack.push u
      match ci with
      | .inductInfo i => stack := stack ++ i.ctors.toArray
      | .ctorInfo c => stack := stack.push c.induct
      | .recInfo r => stack := stack ++ r.all.toArray
      | _ => pure ()
    | none => pure ()
  return out.toArray.qsort Name.lt

unsafe def main (args : List String) : IO UInt32 := do
  initSearchPath (← findSysroot)
  let mut module : Name := .anonymous
  let mut oldFile : System.FilePath := ""
  let mut newFile : System.FilePath := ""
  let mut plant : Option Name := none
  let mut full := false
  let mut rest := args
  while true do
    match rest with
    | "--module" :: m :: tl => module := m.toName; rest := tl
    | "--old" :: f :: tl => oldFile := f; rest := tl
    | "--new" :: f :: tl => newFile := f; rest := tl
    | "--plant" :: n :: tl => plant := some n.toName; rest := tl
    | "--full" :: tl => full := true; rest := tl
    | [] => break
    | a :: _ => throw <| IO.userError s!"unknown argument {a}"
  let t0 ← IO.monoMsNow
  let newParts ← readParts newFile
  let oldParts ← readParts oldFile
  let newC ← constantsOf newParts
  let oldC ← constantsOf oldParts
  -- Changed: new, or different from the old build.
  let mut changed : NameSet := {}
  for (n, ci) in newC.toList do
    match oldC[n]? with
    | some o => unless sameConstant o ci do changed := changed.insert n
    | none => changed := changed.insert n
  -- Delta: changed, and everything of the module that reaches a changed constant.
  let mut delta := changed
  let mut grew := true
  while grew do
    grew := false
    for (n, ci) in newC.toList do
      if delta.contains n then continue
      if ci.getUsedConstantsAsSet.toList.any delta.contains then
        delta := delta.insert n; grew := true
  let t1 ← IO.monoMsNow
  -- The environment of the module's imports, as leanchecker builds it.
  if h : newParts.size = 0 then throw <| IO.userError "no module data" else
  let (mod, _) := newParts[0]
  let (_, s) ← importModulesCore mod.imports |>.run
  let env ← finalizeImport s mod.imports {} 0 false false (isModule := true)
  let t2 ← IO.monoMsNow
  let mut base : Std.HashMap Name ConstantInfo := {}
  let mut deltaMap : Std.HashMap Name ConstantInfo := {}
  for (n, ci) in newC.toList do
    if delta.contains n then deltaMap := deltaMap.insert n ci else base := base.insert n ci
  if let some p := plant then
    match deltaMap[p]? with
    | some (.thmInfo v) => deltaMap := deltaMap.insert p (.thmInfo { v with value := mkConst ``True.intro })
    | _ => throw <| IO.userError s!"--plant {p}: not a theorem of the delta"
  let envBase ← env.replay base
  let t3 ← IO.monoMsNow
  IO.println s!"module={module} constants={newC.size} changed={changed.size} delta={deltaMap.size} base={base.size}"
  for n in (delta.toArray.qsort Name.lt) do IO.println s!"delta {n}"
  let mut rc : UInt32 := 0
  let mut tDelta : Nat := 0
  try
    let t4 ← IO.monoMsNow
    let envDelta ← envBase.replay deltaMap
    tDelta := (← IO.monoMsNow) - t4
    IO.println "verdict delta: accepted by Lean's kernel"
    for n in (delta.toArray.qsort Name.lt) do
      if let some (.thmInfo _) := envDelta.find? n then
        IO.println s!"axioms {n}: {(axiomsOf envDelta n).toList}"
  catch e =>
    IO.println s!"verdict delta: refused by Lean's kernel: {e}"
    rc := 1
  IO.println s!"diff_ms={t1 - t0} import_ms={t2 - t1} base_replay_ms={t3 - t2} delta_replay_ms={tDelta}"
  if full then
    let t5 ← IO.monoMsNow
    try
      discard <| env.replay newC
      IO.println s!"verdict full: accepted by Lean's kernel full_replay_ms={(← IO.monoMsNow) - t5}"
    catch e =>
      IO.println s!"verdict full: refused by Lean's kernel: {e} full_replay_ms={(← IO.monoMsNow) - t5}"
  return rc
