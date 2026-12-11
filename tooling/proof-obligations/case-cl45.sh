#!/usr/bin/env bash
# Run the CL-45 case alone, its WASI half included, on the gate's tree (~/proofs-work/v05) after copying in the
# case file from the Windows worktree. One lock hold, capped at MEM (6G): the case builds lexlean for
# wasm32-wasip1 (release) and runs it under Node. Writes ~/proofs-work/v05-gate/case-cl45.log.
set -u
[ -f ~/.cargo/env ] && . ~/.cargo/env
W=$HOME/proofs-work
T=/mnt/c/Users/pavel/Desktop/HOLOGRAM/LexLean-proofs
G=$W/v05-gate
f=$(df -m --output=avail /mnt/c | tail -1 | tr -d ' '); [ "$f" -ge 6000 ] || { echo "DISK HOLD: $f MB free"; exit 9; }
cp "$T/crates/conformance/src/cases/wasi.rs" "$W/v05/crates/conformance/src/cases/wasi.rs"
cd "$W/v05"
export CARGO_BUILD_JOBS=${JOBS:-2} CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_TARGET_DIR=$HOME/targets-proofs RUST_TEST_THREADS=1
while [ -n "$(find ~/lexlean-priority -mmin -90 -size +0 2>/dev/null)" ]; do sleep 30; done; flock ~/lexlean-heavy.lock systemd-run --user --scope -q -p MemoryMax=${MEM:-6G} -p MemorySwapMax=0 \
  /usr/bin/time -f "case-cl45 peak_kb=%M wall_s=%e rc=%x" \
  cargo test --locked -p repo-conformance --test conformance -- --exact conformance_cl_45 --nocapture \
  > "$G/case-cl45.log" 2>&1
rc=$?
grep -a -E "CL-45|test result|panicked|rc=" "$G/case-cl45.log" | tail -12
pgrep -f "kept.mjs" >/dev/null && echo "WARNING: a node kept host is still running"
exit $rc
