import LexLeanKernel.Generation
import LexLeanKappa.Label

/-! Runs the kernel's generation on the requests `oracle.py requests` writes, and prints what `oracle.py` prints.

    cases REQUESTS REPO OUT

Of a document it also writes the three facets to `OUT/<n>.tex`, `OUT/<n>.json` and `OUT/<n>.kappa`, which
`oracle.py documents` judges against the committed source. -/

open LexLeanKernel.Generation

def shown (text : String) : String :=
  ((text.replace "\\" "\\\\").replace "\n" "\\n").replace "\t" "\\t"

def unshown (text : String) : String := Id.run do
  let mut out := ""
  let mut escaped := false
  for c in text.toList do
    if escaped then
      out := out.push (if c == 'n' then '\n' else if c == 't' then '\t' else c)
      escaped := false
    else if c == '\\' then escaped := true
    else out := out.push c
  return out

def said (bytes : ByteArray) : String :=
  match String.fromUTF8? bytes with
  | some text => text
  | none => "<not UTF-8>"

def mark (mediaType : ByteArray) (artifact : ByteArray) : String :=
  if conforms mediaType artifact then "1" else "0"

def yes (holds : Bool) : String := if holds then "1" else "0"

def ask (mediaType : String) (seed : ByteArray) : ByteArray :=
  generate ((mediaType ++ "\t").toUTF8 ++ seed)

def main (args : List String) : IO Unit := do
  let lines := (← IO.FS.lines (args[0]!)).toList
  let repo := args[1]!
  let out := args[2]!
  -- the label of a blob in kappa-registry (`kappa_from_bytes`, its conformance test `blob_kappa_is_sha256`)
  let registry := said (LexLeanKappa.Label.kappaLabel "hello world".toUTF8)
  IO.println s!"registry {registry}"
  for line in lines do
    if line.startsWith "seed " then
      let seed := (unshown (String.ofList (line.toList.drop 5))).toUTF8
      let form := ask "application/json" seed
      IO.println s!"fixed {if ask "application/json" form == form then "True" else "False"} {if ask "kappa" seed == ask "kappa" form then "True" else "False"}"
    else if line.startsWith "document " then
      let parts := line.splitOn " "
      let n := parts[1]!
      let path := parts[2]!
      let source := ((← IO.FS.readFile s!"{repo}/{path}").replace "\r\n" "\n").toUTF8
      let written := ask "application/x-tex" source
      let form := ask "application/json" source
      let label := ask "kappa" source
      IO.FS.writeBinFile s!"{out}/{n}.tex" written
      IO.FS.writeBinFile s!"{out}/{n}.json" form
      IO.FS.writeBinFile s!"{out}/{n}.kappa" label
      IO.println s!"document {n} {path} {mark texType written}{yes (ask "application/x-tex" written == written)}{yes (ask "kappa" written == label)}{yes (ask "kappa" form == label)}{yes (ask "application/x-tex" form == written)}"
    else
      let answer := generate (unshown line).toUTF8
      IO.println s!"{line} => {mark jsonType answer}{mark texType answer}{mark kappaKey answer} {shown (said answer)}"
