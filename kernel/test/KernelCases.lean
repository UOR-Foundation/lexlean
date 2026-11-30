import LexLeanKernel.Generation
import LexLeanKappa.Label

/-! Runs the kernel's generation on the requests `oracle.py requests` writes, and prints what `oracle.py` prints. -/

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

def main (args : List String) : IO Unit := do
  let lines := (← IO.FS.lines (args.head!)).toList
  -- the label of a blob in kappa-registry (`kappa_from_bytes`, its conformance test `blob_kappa_is_sha256`)
  let registry := said (LexLeanKappa.Label.kappaLabel "hello world".toUTF8)
  IO.println s!"registry {registry}"
  for line in lines do
    if line.startsWith "seed " then
      let seed := unshown (String.ofList (line.toList.drop 5))
      let form := generate ("application/json\t" ++ seed).toUTF8
      let again := generate (("application/json\t").toUTF8 ++ form)
      let label := generate ("kappa\t" ++ seed).toUTF8
      let labelAgain := generate (("kappa\t").toUTF8 ++ form)
      IO.println s!"fixed {if again == form then "True" else "False"} {if label == labelAgain then "True" else "False"}"
    else
      let request := unshown line
      let answer := generate request.toUTF8
      IO.println s!"{line} => {mark jsonType answer}{mark texType answer}{mark kappaKey answer} {shown (said answer)}"
