import LexLeanKernel.Generation
import LexLeanKernel.Lineage
import LexLeanKappa.Label

/-! Runs the kernel's generation on what `oracle.py REPO requests` writes, and prints what `oracle.py REPO` prints.

    cases REQUESTS REPO OUT

Of a document it also writes the facets to `OUT/<n>.tex`, `OUT/<n>.json`, `OUT/<n>.kappa` and `OUT/<n>.bundle`, which
`oracle.py REPO documents OUT` judges against the committed source. -/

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

def yes (holds : Bool) : String := if holds then "1" else "0"

def mark (mediaType : ByteArray) (artifact : ByteArray) : String :=
  yes (conforms mediaType artifact)

def ask (mediaType : String) (seed : ByteArray) : ByteArray :=
  generate ((mediaType ++ "\t").toUTF8 ++ seed)

def askFrom (store : ByteArray) (mediaType : String) (label : ByteArray) : ByteArray :=
  generateFrom store ((mediaType ++ "\t").toUTF8 ++ label)

def after (line : String) (count : Nat) : String := String.ofList (line.toList.drop count)

def main (args : List String) : IO Unit := do
  let lines := (← IO.FS.lines (args[0]!)).toList
  let repo := args[1]!
  let out := args[2]!
  -- the label of a blob in kappa-registry (`kappa_from_bytes`, its conformance test `blob_kappa_is_sha256`)
  IO.println s!"registry {said (LexLeanKappa.Label.kappaLabel "hello world".toUTF8)}"
  let mut store := ByteArray.empty
  let mut kept := ByteArray.empty
  for line in lines do
    if line.startsWith "seed " then
      let seed := (unshown (after line 5)).toUTF8
      let form := ask "application/json" seed
      let label := ask "kappa" seed
      let held := ask "application/x.lexlean.bundle" seed
      IO.println s!"fixed {yes (ask "application/json" form == form)}{yes (ask "kappa" form == label)}{yes (askFrom held "application/json" label == form)}"
    else if line.startsWith "store " || line == "store" then
      store := (unshown (after line 6)).toUTF8
      IO.println s!"store {yes (sound store)}{mark bundleType store}"
    else if line.startsWith "first " then
      kept := ask "kappa" (unshown (after line 6)).toUTF8
    else if line.startsWith "second " then
      IO.println s!"pair {yes (ask "kappa" (unshown (after line 7)).toUTF8 == kept)}"
    else if line.startsWith "judge " || line == "judge" then
      let asked := after line 6
      IO.println s!"judge {asked} => {shown (said (LexLeanKernel.Lineage.request (unshown asked).toUTF8))}"
    else if line.startsWith "tree " || line == "tree" then
      let stated := after line 5
      IO.println s!"tree {stated} => {mark treeType (unshown stated).toUTF8}"
    else if line.startsWith "at " then
      let request := after line 3
      IO.println s!"at {request} => {shown (said (generateFrom store (unshown request).toUTF8))}"
    else if line.startsWith "document " then
      let parts := line.splitOn " "
      let n := parts[1]!
      let small := parts[2]! == "small"
      let path := parts[3]!
      let source := ((← IO.FS.readFile s!"{repo}/{path}").replace "\r\n" "\n").toUTF8
      let written := ask "application/x-tex" source
      -- the other facets from one admission of the document, as `generate` routes them
      let (form, label, held) := match admitted source with
        | some seed => (route jsonType seed, route kappaKey seed, route bundleType seed)
        | none => (ByteArray.empty, ByteArray.empty, ByteArray.empty)
      IO.FS.writeBinFile s!"{out}/{n}.tex" written
      IO.FS.writeBinFile s!"{out}/{n}.json" form
      IO.FS.writeBinFile s!"{out}/{n}.kappa" label
      IO.FS.writeBinFile s!"{out}/{n}.bundle" held
      let shaped := ask "application/x.lexlean.ccmas" source
      IO.FS.writeBinFile s!"{out}/{n}.ccmas" shaped
      IO.FS.writeBinFile s!"{out}/{n}.ccmaskappa" (if small then ask "kappa.ccmas" source else ByteArray.empty)
      if form.isEmpty then
        IO.println s!"document {n} {path} unaddressed {shown (said written)}"
        continue
      let always := [conforms texType written, ask "kappa" written == label, conforms bundleType held, conforms treeType shaped]
      let more := if small then [ask "kappa" form == label, ask "application/x-tex" form == written,
        askFrom held "application/x-tex" label == written, askFrom held "application/json" label == form] else []
      IO.println s!"document {n} {path} {String.join ((always ++ more).map yes)}"
      (← IO.getStdout).flush
    else
      let answer := generate (unshown line).toUTF8
      IO.println s!"{line} => {mark jsonType answer}{mark texType answer}{mark kappaKey answer}{mark bundleType answer}{mark treeType answer} {shown (said answer)}"
