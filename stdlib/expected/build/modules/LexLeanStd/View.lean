module
public import Init
set_option autoImplicit false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000000
set_option linter.constructorNameAsVariable false
namespace LexLeanStd.View

public inductive Attribute where
  | «attribute» (_ : String) (_ : String)
  | on (_ : String) (_ : Nat)

public inductive Node where
  | element (_ : String) (_ : List (Attribute)) (_ : List (Node))
  | text (_ : String)

public inductive Request where
  | render (_ : Node)
  | post (_ : String) (_ : String) (_ : ByteArray)
  | accept (_ : String)
  | listen (_ : String)
  | broadcast (_ : String) (_ : ByteArray)
  | log (_ : String)
  | fetch (_ : String) (_ : String) (_ : String) (_ : ByteArray)

public inductive Event where
  | start
  | handler (_ : Nat) (_ : String)
  | message (_ : String) (_ : ByteArray)
  | broadcast (_ : String) (_ : ByteArray)
  | fetched (_ : String) (_ : Nat) (_ : ByteArray)
  | progress (_ : String) (_ : Nat) (_ : Nat)

end LexLeanStd.View
