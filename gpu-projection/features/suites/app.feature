Feature: app

  The GPU projection in app/: one integer model of a shader, printed as WGSL,
  GLSL ES 3.00 and JavaScript, with a host that draws it on the device.

  @GPU-01 @build
  Scenario: Shader values are words and every operation is defined
    Given the model in app/src/Gpu/Word.lex.tex and app/src/Gpu/Ir.lex.tex
    When prism-code check has Lean's kernel prove Gpu.Proofs.divisor_is_never_zero, Gpu.Proofs.shift_is_in_range, Gpu.Proofs.texel_is_in_range and Gpu.Proofs.values_are_words
    Then no division by zero, out-of-range shift or out-of-range texel fetch reaches the target

  @GPU-02 @build
  Scenario: Lowering keeps the gradient's values
    Given the Immersive gradient program for display-p3 at 16 bits
    When prism-code check has Lean's kernel prove Gpu.Validate.immersive_lowers_exactly
    Then the lowered code computes the same 63 values as the model at the sample pixel

  @GPU-03 @build
  Scenario: The gradient colour is the golden value
    Given the Immersive gradient program for display-p3 at 16 bits
    When prism-code check has Lean's kernel prove Gpu.Validate.immersive_colour_is_golden
    Then the colour at the sample pixel is 56927, 38021, 26462

  @GPU-04 @open
  Scenario: The device draws the model's words
    Given the published shaders loaded by their BLAKE3 kappa
    When the host runs the probe pass on WebGPU and on WebGL 2
    Then the number of words that differ from the model is reported
