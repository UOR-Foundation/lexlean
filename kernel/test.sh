#!/usr/bin/env bash
# Test the kernel's generation: check, build and verify the project with the repository's compiler, then run the built
# Lean module on every request of test/oracle.py and compare each answer with the oracle's, which is written without the
# kernel: Python's JSON and SHA-256, and for the notation the committed source of modules of the repository.
#
#   kernel/test.sh [OUT_DIR]        (OUT_DIR defaults to target/kernel-test; LEXLEAN names the binary;
#                                    KERNEL_VERIFY=0 leaves out `lexlean verify`)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
repo="$(cd "$here/.." && pwd)"
out="${1:-$repo/target/kernel-test}"; mkdir -p "$out"; out="$(cd "$out" && pwd)"
lexlean="${LEXLEAN:-$repo/target/release/lexlean}"

python3 "$here/schema.py" --check
(cd "$here" && "$lexlean" fmt --check && "$lexlean" lock --check && "$lexlean" check && "$lexlean" build)
if [ "${KERNEL_VERIFY:-1}" != 0 ]; then (cd "$here" && "$lexlean" verify); fi
built="$(ls -td "$here/.lexlean/build"/*/ | head -1)"

# the runtime the generated Lean imports, built from its own project
rt="$out/runtime"; rm -rf "$rt"; cp -r "$repo/language/runtime-1.2/library" "$rt"; rm -rf "$rt/.lexlean"
(cd "$rt" && "$lexlean" lock >/dev/null && "$lexlean" build >/dev/null)
rt_built="$(ls -td "$rt/.lexlean/build"/*/ | head -1)"

lean="$out/lean"; rm -rf "$lean/gen"; mkdir -p "$lean/gen"
cp -r "$built/modules/." "$rt_built/modules/." "$lean/gen/"
cp "$here/lean-toolchain" "$lean/lean-toolchain"
cp "$here/test/KernelCases.lean" "$lean/KernelCases.lean"
cat > "$lean/lakefile.toml" <<EOF
name = "kernel_cases"
defaultTargets = ["cases"]

[[lean_lib]]
name = "Gen"
srcDir = "gen"
globs = ["LexLeanRuntime.+", "LexLeanStd.+", "LexLeanKappa.+", "LexLeanBoot.+", "LexLeanKernel.+"]

[[lean_exe]]
name = "cases"
root = "KernelCases"
EOF
python3 "$here/test/oracle.py" "$repo" requests > "$out/requests.txt"
python3 "$here/test/oracle.py" "$repo" > "$out/expected.txt"
(cd "$lean" && { lake build cases > "$out/lake.log" 2>&1 || { grep -E "error" -A4 "$out/lake.log" | head -40; exit 1; }; }
  ./.lake/build/bin/cases "$out/requests.txt" "$repo" "$out" > "$out/answered.txt")
# the label uor-addr itself gives each code-module tree, where cargo is at hand
labeller=""
if command -v cargo >/dev/null; then
  rm -rf "$out/ccmas-oracle"; cp -r "$here/test/ccmas-oracle" "$out/ccmas-oracle"; cp "$repo/Cargo.lock" "$out/ccmas-oracle/Cargo.lock"
  (cd "$out/ccmas-oracle" && CARGO_TARGET_DIR="$out/ccmas-oracle-target" cargo build --release > "$out/cargo.log" 2>&1)     || { tail -20 "$out/cargo.log"; exit 1; }
  labeller="$out/ccmas-oracle-target/release/ccmas-oracle"
fi
python3 "$here/test/oracle.py" "$repo" documents "$out" $labeller
if diff -q "$out/expected.txt" "$out/answered.txt" >/dev/null; then
  echo "kernel: all $(wc -l < "$out/expected.txt") cases identical"
else
  diff "$out/expected.txt" "$out/answered.txt" | head -20
  echo "kernel: the kernel and the oracle differ"; exit 1
fi
