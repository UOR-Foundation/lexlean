#!/usr/bin/env bash
# The landing gate of CL-45 on a tree given as a tar archive, each heavy step alone under the shared lock.
#
#   gate-cl45.sh ARCHIVE.tar
#
# Unpacks the archive into ~/proofs-work/v05 (a git repository of its own, so what the steps write can be
# carried back as a patch), then runs, one lock hold each: validate-model --write; fmt --check; clippy on the
# two crates; the cases CL-30, CL-45, RP-11 and the BDD parts check; the conformance tests of the cases this
# change touches. Each step writes ~/proofs-work/v05-gate/NAME.log and NAME.done; a step already done is not
# run again. The written files are left as a patch at ~/proofs-work/v05-gate/written.patch.
set -u
[ -f ~/.cargo/env ] && . ~/.cargo/env
ARCHIVE=$1
W=$HOME/proofs-work
T=$W/v05
G=$W/v05-gate
MEM=${MEM:-4G}
mkdir -p "$G"
guard() { local f; f=$(df -m --output=avail /mnt/c | tail -1 | tr -d ' '); [ "$f" -ge 6000 ] || { echo "DISK HOLD: $f MB free"; exit 9; }; }
if [ ! -e "$G/unpacked.done" ]; then
  rm -rf "$T"; mkdir -p "$T"; tar -xf "$ARCHIVE" -C "$T"
  ( cd "$T" && git init -q && git add -A && git -c user.name=gate -c user.email=gate@localhost commit -q -m base )
  touch "$G/unpacked.done"
fi
cd "$T"
export CARGO_BUILD_JOBS=${JOBS:-2} CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_TARGET_DIR=$HOME/targets-proofs RUST_TEST_THREADS=2
step() {
  local name=$1; shift
  [ -e "$G/$name.done" ] && { echo "$name: already done"; return 0; }
  guard
  while [ -n "$(find ~/lexlean-priority -mmin -90 -size +0 2>/dev/null)" ]; do sleep 30; done; flock ~/lexlean-heavy.lock systemd-run --user --scope -q -p MemoryMax=$MEM -p MemorySwapMax=0 \
    /usr/bin/time -f "$name peak_kb=%M wall_s=%e rc=%x" "$@" > "$G/$name.log" 2>&1
  local rc=$?
  [ $rc -eq 0 ] && touch "$G/$name.done"
  echo "$name rc=$rc"; grep -a -E "^error|^warning|panicked|test result|FAILED|R[0-9]+:|rc=" "$G/$name.log" | tail -12
  return $rc
}
step model-write cargo xtask validate-model --write
step fmt cargo fmt --all -- --check
step clippy cargo clippy --locked -p lexlean -p repo-conformance --all-targets -- -D warnings
step validate-model cargo xtask validate-model
step cases cargo test --locked -p repo-conformance --test conformance -- --exact \
  conformance_cl_30 conformance_cl_35 conformance_cl_45 conformance_rp_11 conformance_ns_01
git -C "$T" add -A && git -C "$T" diff --cached --binary > "$G/written.patch"
echo "written: $(git -C "$T" diff --cached --stat | tail -1)"
echo "GATE DONE"
