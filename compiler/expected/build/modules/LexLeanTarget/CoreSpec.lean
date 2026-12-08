module
public import Init
public import LexLeanRuntime.Portable
public import LexLeanRuntime.Collections
set_option autoImplicit false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000000
set_option linter.constructorNameAsVariable false
namespace LexLeanTarget.CoreSpec

@[expose] public def intWithin (low : Int) (high : Int) (number : Int) : Bool := ((!(LexLeanCollections.lessThan (number) (low) : Bool)) && (!(LexLeanCollections.lessThan (high) (number) : Bool)))

@[expose] public def inNat64 (number : Nat) : Bool := (LexLeanCollections.lessThan (number) (18446744073709551616) : Bool)

@[expose] public def inInt64 (number : Int) : Bool := intWithin ((LexLeanRuntime.negate ((9223372036854775808 : Int)) : Int)) ((9223372036854775807 : Int)) (number)

@[expose] public def inU8 (number : Int) : Bool := intWithin ((0 : Int)) ((255 : Int)) (number)

@[expose] public def inU16 (number : Int) : Bool := intWithin ((0 : Int)) ((65535 : Int)) (number)

@[expose] public def inU32 (number : Int) : Bool := intWithin ((0 : Int)) ((4294967295 : Int)) (number)

@[expose] public def inU64 (number : Int) : Bool := intWithin ((0 : Int)) ((18446744073709551615 : Int)) (number)

@[expose] public def inI8 (number : Int) : Bool := intWithin ((LexLeanRuntime.negate ((128 : Int)) : Int)) ((127 : Int)) (number)

@[expose] public def inI16 (number : Int) : Bool := intWithin ((LexLeanRuntime.negate ((32768 : Int)) : Int)) ((32767 : Int)) (number)

@[expose] public def inI32 (number : Int) : Bool := intWithin ((LexLeanRuntime.negate ((2147483648 : Int)) : Int)) ((2147483647 : Int)) (number)

@[expose] public def natAdd (a : Nat) (b : Nat) : Option (Nat) := (if inNat64 ((a + b)) then (Option.some ((a + b)) : Option (Nat)) else (Option.none : Option (Nat)))

@[expose] public def natSub (a : Nat) (b : Nat) : Nat := (LexLeanRuntime.subtract (a) (b) : Nat)

@[expose] public def natMul (a : Nat) (b : Nat) : Option (Nat) := (if inNat64 ((LexLeanRuntime.multiply (a) (b) : Nat)) then (Option.some ((LexLeanRuntime.multiply (a) (b) : Nat)) : Option (Nat)) else (Option.none : Option (Nat)))

@[expose] public def natQuot (a : Nat) (b : Nat) (zero : Nat) : Nat := (LexLeanRuntime.quotient (a) (b) (zero) : Nat)

@[expose] public def natRem (a : Nat) (b : Nat) (zero : Nat) : Nat := (LexLeanRuntime.remainder (a) (b) (zero) : Nat)

@[expose] public def intChecked (number : Int) : Option (Int) := (if inInt64 (number) then (Option.some (number) : Option (Int)) else (Option.none : Option (Int)))

@[expose] public def intAdd (a : Int) (b : Int) : Option (Int) := intChecked ((LexLeanRuntime.subtract (a) ((LexLeanRuntime.negate (b) : Int)) : Int))

@[expose] public def intSub (a : Int) (b : Int) : Option (Int) := intChecked ((LexLeanRuntime.subtract (a) (b) : Int))

@[expose] public def intMul (a : Int) (b : Int) : Option (Int) := intChecked ((LexLeanRuntime.multiply (a) (b) : Int))

@[expose] public def intNeg (a : Int) : Option (Int) := intChecked ((LexLeanRuntime.negate (a) : Int))

@[expose] public def intQuot (a : Int) (b : Int) (zero : Int) : Option (Int) := intChecked ((LexLeanRuntime.quotient (a) (b) (zero) : Int))

@[expose] public def intRem (a : Int) (b : Int) (zero : Int) : Option (Int) := intChecked ((LexLeanRuntime.remainder (a) (b) (zero) : Int))

end LexLeanTarget.CoreSpec
