import LexLeanKernel.Generation
import LexLeanKernel.Lineage
import LexLeanStd.Blake3

/-! Runs the kernel on what `oracle.py REPO requests` writes, and prints what `oracle.py REPO` prints.

    cases REQUESTS REPO OUT

Of a document it also writes the facets to `OUT/<n>.ccmas`, `OUT/<n>.kappa`, `OUT/<n>.tex`, `OUT/<n>.json` and
`OUT/<n>.bundle`, which `oracle.py REPO documents OUT` judges against the committed source. -/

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

def marks (artifact : ByteArray) : String :=
  String.join ([treeType, jsonType, texType, manifestType, kappaKey, bundleType].map (mark · artifact))

def ask (mediaType : String) (seed : ByteArray) : ByteArray :=
  generate ((mediaType ++ "\t").toUTF8 ++ seed)

def askFrom (store : ByteArray) (mediaType : String) (label : ByteArray) : ByteArray :=
  generateFrom store ((mediaType ++ "\t").toUTF8 ++ label)

def after (line : String) (count : Nat) : String := String.ofList (line.toList.drop count)

def main (args : List String) : IO Unit := do
  let lines := (← IO.FS.lines (args[0]!)).toList
  let repo := args[1]!
  let out := args[2]!
  -- the label of no bytes, which is the first test vector of the BLAKE3 specification
  IO.println s!"vector {said (LexLeanStd.Blake3.blake3Label ByteArray.empty)}"
  let mut store := ByteArray.empty
  let mut kept := ByteArray.empty
  let mut environment := ByteArray.empty
  for line in lines do
    if line.startsWith "seed " then
      let seed := (unshown (after line 5)).toUTF8
      let label := ask "kappa" seed
      let held := ask "application/x.lexlean.bundle" seed
      let flags := [ask "kappa" (ask "application/json" seed) == label,
        askFrom held "application/x.lexlean.ccmas" label == ask "application/x.lexlean.ccmas" seed,
        askFrom held "application/x-tex" label == ask "application/x-tex" seed]
      IO.println s!"fixed {String.join (flags.map yes)}"
    else if line.startsWith "store " || line == "store" then
      store := (unshown (after line 6)).toUTF8
      IO.println s!"store {yes (sound store)}{mark bundleType store}"
    else if line.startsWith "environment " || line == "environment" then
      environment := (unshown (after line 12)).toUTF8
    else if line.startsWith "linked " then
      let request := after line 7
      let answer := generateLinked environment (unshown request).toUTF8
      IO.println s!"linked {request} => {yes (conformsLinked linkedType answer)} {shown (said answer)}"
    else if line.startsWith "record " || line == "record" then
      let stated := after line 7
      IO.println s!"record {stated} => {yes (conformsLinked linkedType (unshown stated).toUTF8)}"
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
    else if line.startsWith "manifest " || line == "manifest" then
      let stated := after line 9
      IO.println s!"manifest {stated} => {mark manifestType (unshown stated).toUTF8}"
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
      let (shaped, label, form, held, listed) := match admitted source with
        | some seed => (route treeType seed, route kappaKey seed, route jsonType seed, route bundleType seed, route manifestType seed)
        | none => (ByteArray.empty, ByteArray.empty, ByteArray.empty, ByteArray.empty, ByteArray.empty)
      IO.FS.writeBinFile s!"{out}/{n}.manifest" listed
      IO.FS.writeBinFile s!"{out}/{n}.ccmas" shaped
      IO.FS.writeBinFile s!"{out}/{n}.kappa" label
      IO.FS.writeBinFile s!"{out}/{n}.tex" written
      IO.FS.writeBinFile s!"{out}/{n}.json" form
      IO.FS.writeBinFile s!"{out}/{n}.bundle" held
      let always := [conforms texType written, ask "kappa" written == label, conforms treeType shaped, conforms bundleType held,
        askFrom held "application/x-tex" label == written, askFrom held "application/x.lexlean.ccmas" label == shaped]
      let more := if small then [ask "kappa" form == label] else []
      IO.println s!"document {n} {path} {String.join ((always ++ more).map yes)}"
      (← IO.getStdout).flush
    else
      let answer := generate (unshown line).toUTF8
      IO.println s!"{line} => {marks answer} {shown (said answer)}"
