#!/usr/bin/env bash
# One cargo step of the proof-obligations prototype, alone under the shared lock.
#
#   cargo-step.sh NAME CARGO_ARGS...
#
# Syncs the prototype's files from the Windows worktree into ~/proofs-work/src (WSL git cannot read a
# Windows worktree), then runs `cargo CARGO_ARGS` there with 3 jobs, no incremental state and no debug
# info, capped at 6 GB. The step starts only if 6,000 MB of disk are free when it gets the lock, and
# stops below 4,000 MB. The target directory is CARGO_TARGET_DIR, or ~/targets-proofs. Writes ~/proofs-work/NAME.log and, when
# cargo exits 0, ~/proofs-work/NAME.done; a step whose marker exists is not run again.
set -u
[ -f ~/.cargo/env ] && . ~/.cargo/env
NAME=$1; shift
W=$HOME/proofs-work
T=/mnt/c/Users/pavel/Desktop/HOLOGRAM/LexLean-proofs
[ -e "$W/$NAME.done" ] && { echo "$NAME: already done"; exit 0; }
guard() { local f; f=$(df -m --output=avail /mnt/c | tail -1 | tr -d ' '); [ "$f" -ge 4000 ] || { echo "DISK GUARD: $f MB free, stopping"; exit 9; }; }
guard
for f in crates/lexlean/src/artifact/obligations.rs crates/lexlean/src/artifact/mod.rs crates/lexlean/src/api.rs \
         crates/lexlean/src/cli.rs crates/lexlean/tests/obligations.rs; do
  cp "$T/$f" "$W/src/$f"
done
cd "$W/src"
export CARGO_BUILD_JOBS=${JOBS:-3} MEM=${MEM:-6G} CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_DEBUG=0
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/targets-proofs}
( while sleep 30; do guard >/dev/null || { pkill -f "targets-proofs"; exit 9; }; done ) &
G=$!
while [ -n "$(find ~/lexlean-priority -mmin -90 -size +0 2>/dev/null)" ]; do sleep 30; done; flock ~/lexlean-heavy.lock bash -c 'f=$(df -m --output=avail /mnt/c | tail -1 | tr -d " "); [ "$f" -ge 6000 ] || { echo "DISK HOLD: $f MB free at the lock, not started"; exit 9; }
  name=$1; shift
  exec systemd-run --user --scope -q -p MemoryMax=$MEM -p MemorySwapMax=0 /usr/bin/time -f "$name peak_kb=%M wall_s=%e rc=%x" cargo "$@"' step "$NAME" "$@" > "$W/$NAME.log" 2>&1
rc=$?
kill $G 2>/dev/null
[ $rc -eq 0 ] && touch "$W/$NAME.done"
echo "$NAME rc=$rc"; tail -5 "$W/$NAME.log"
exit $rc
