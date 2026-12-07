module
public import Init
public import LexLeanTarget.TargetSyntax
set_option autoImplicit false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000000
set_option linter.constructorNameAsVariable false
namespace LexLeanTarget.CoreSyntax

public inductive Atom where
  | var (_ : Nat)
  | lit (_ : LexLeanTarget.TargetSyntax.Ty) (_ : LexLeanTarget.TargetSyntax.Value)

public inductive Rhs where
  | atom (_ : Atom)
  | prim (_ : LexLeanTarget.TargetSyntax.Prim) (_ : List (LexLeanTarget.TargetSyntax.Ty)) (_ : List (Atom))
  | call (_ : Nat) (_ : List (Atom))
  | make (_ : LexLeanTarget.TargetSyntax.Ty) (_ : LexLeanTarget.TargetSyntax.Shape) (_ : List (Atom))
  | closure (_ : Nat) (_ : List (Atom))
  | first (_ : Atom)
  | second (_ : Atom)
  | field (_ : Atom) (_ : Nat)

public inductive ArmShape where
  | value (_ : LexLeanTarget.TargetSyntax.Shape)
  | closure (_ : Nat) (_ : Nat)

mutual
public inductive Stmt where
  | «let» (_ : Nat) (_ : LexLeanTarget.TargetSyntax.Ty) (_ : Rhs) (_ : Bool)
  | cond (_ : Atom) (_ : List (Stmt)) (_ : List (Stmt))
  | condJoin (_ : Nat) (_ : LexLeanTarget.TargetSyntax.Ty) (_ : Atom) (_ : List (Stmt)) (_ : List (Stmt))
  | switch (_ : Atom) (_ : LexLeanTarget.TargetSyntax.Ty) (_ : List (Arm))
  | switchJoin (_ : Nat) (_ : LexLeanTarget.TargetSyntax.Ty) (_ : Atom) (_ : LexLeanTarget.TargetSyntax.Ty) (_ : List (Arm))
  | next (_ : List (Atom))
  | ret (_ : Atom)
  | give (_ : Nat) (_ : Atom)
  | unreachable

public inductive Arm where
  | arm (_ : ArmShape) (_ : List (Nat)) (_ : List (LexLeanTarget.TargetSyntax.Ty)) (_ : List (Stmt))
end

public structure Function where
  parameters : List (Nat)
  types : List (LexLeanTarget.TargetSyntax.Ty)
  result : LexLeanTarget.TargetSyntax.Ty
  fallible : Bool
  looped : Bool
  recursive : Bool
  body : List (Stmt)

public structure Program where
  adts : List (LexLeanTarget.TargetSyntax.Adt)
  functions : List (Function)
  calculus : Nat

end LexLeanTarget.CoreSyntax
