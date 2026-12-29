import LexLeanKernel.Generation
import LexLeanKappa.Label
import LexLeanKappa.Json
import LexLeanStd.Json
import LexLeanStd.JsonRead
import LexLeanBoot.SemanticRead
import LexLeanBoot.SemanticPrint

/-! Times each stage of the kernel's path from a module to its facets, on one document.

    profile DOCUMENT -/

open LexLeanKernel.Generation

@[noinline] def timed {α β : Type} (name : String) (size : β → Nat) (work : α → β) (given : α) : IO β := do
  let start ← IO.monoMsNow
  let value := work given
  let count := size value
  IO.println s!"  ... {name} gave {count}"
  let stop ← IO.monoMsNow
  IO.println s!"{stop - start} ms  {name}"
  return value

def main (args : List String) : IO Unit := do
  let source := ((← IO.FS.readFile (args[0]!)).replace "\r\n" "\n").toUTF8
  IO.println s!"{source.size} bytes  {args[0]!}"
  let shape ← timed "schema: readJson" (fun v => if v.isSome then 1 else 0) (fun (_ : Unit) => schema) ()
  let some shape := shape | IO.println "no schema"
  let body ← timed "moduleBody" (·.size) moduleBody source
  let read ← timed "SemanticRead.parseSemanticModule" (fun v => match v with | .ok _ => 1 | .error _ => 0)
    (fun text => LexLeanBoot.SemanticRead.parseSemanticModule shape text spec) body
  let .ok value := read | IO.println "not read"
  let loose ← timed "Json.writeJson" (·.size) LexLeanStd.Json.writeJson value
  if args.length > 1 then IO.FS.writeBinFile (args[1]!) loose
  let form ← timed "kappa Json.canonicalJson" (fun v => (v.getD ByteArray.empty).size) LexLeanKappa.Json.canonicalJson loose
  let some form := form | IO.println "not canonical"
  let _ ← timed "kappa Label.kappaLabel" (·.size) LexLeanKappa.Label.kappaLabel form
  let again ← timed "JsonRead.readJson" (fun v => if v.isSome then 1 else 0) LexLeanStd.JsonRead.readJson form
  let some again := again | IO.println "not read again"
  let _ ← timed "SemanticPrint.printSemanticModule" (fun v => match v with | .ok t => t.size | .error _ => 0)
    (LexLeanBoot.SemanticPrint.printSemanticModule shape) again
  let _ ← timed "generate application/x-tex (the whole path)" (·.size) generate ("application/x-tex\t".toUTF8 ++ source)
