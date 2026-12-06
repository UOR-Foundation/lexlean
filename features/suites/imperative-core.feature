Feature: imperative-core

  The imperative core between the calculus and every language, the language modules printed from it, and its per-function cache (§17.24).

  @IC-01 @build
  Scenario: The imperative core lowers every committed target fixture, and its checker holds the lowering to its shape: every branch of a joined condition or switch ends in a give to its join, a next stands only in the tail of a looped function with one operand per parameter, and a let is marked fallible exactly when its right-hand side can overflow; on every fixture whose calculus outcome is a value or overflow, the core's reference interpreter observes the same outcome.
    Given every committed fixture under `compiler/fixtures/`
    When each is lowered to the core and checked, and run by the calculus interpreter and by the core's interpreter
    Then every lowering passes the checker and every value or overflow outcome is the same

  @IC-02 @build
  Scenario: The core states the liveness and storage facts every language reads: for every committed fixture, each local an exit returns is marked as its last read, each drop set names only heap locals, and each ADT of the program has a record with its constructors' field counts, its heap bit, and, per field, whether the field can hold its own ADT.
    Given every committed fixture under `compiler/fixtures/`
    When each is lowered to the core
    Then every returned local is a last read, every drop is a heap local, and every ADT has its record

  @IC-03 @build
  Scenario: The generic printer prints a core program from a language module's rows alone: over the `ts-std` module it reproduces the hand-written `ts-std` printer byte for byte on every committed fixture that printer renders.
    Given the `ts-std` language module and every committed fixture
    When each fixture is printed by the generic printer and by the hand-written printer
    Then the two texts are equal wherever the hand-written printer renders

  @IC-04 @build
  Scenario: A printed core function is cached under the κ-label of its language module, of the program's records and function-type heap bits, of its index, and of the core function: printing a program twice gives the same bytes and the same provenance, each provenance range is exactly its function's text, and changing a record's heap bit changes every key.
    Given the `ts-std` language module and every committed fixture with a record
    When each is printed twice, and again after a record's heap bit is changed
    Then the two prints are equal with equal provenance, each range is its function, and the changed record changes every key
