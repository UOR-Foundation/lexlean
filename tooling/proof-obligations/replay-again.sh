#!/usr/bin/env bash
# Rerun only the kernel replays of an existing run (run.sh's replays.sh), after copying any .ir file the reused
# modules of its "new" build lack from its "old" build. For runs made before elaborate.py copied .ir files.
#
#   replay-again.sh NAME     (a run in ~/proofs-work/run-NAME)
set -u
W=$HOME/proofs-work/run-$1
[ -f "$W/replays.sh" ] || { echo "no replays.sh in $W"; exit 1; }
( cd "$W/old/build" && find . -name '*.ir' ) | while read -r f; do
  [ -e "$W/new/build/$f" ] || cp -p "$W/old/build/$f" "$W/new/build/$f"
done
f=$(df -m --output=avail /mnt/c | tail -1 | tr -d ' '); [ "$f" -ge 6000 ] || { echo "DISK HOLD: $f MB free"; exit 9; }
while [ -n "$(find ~/lexlean-priority -mmin -90 -size +0 2>/dev/null)" ]; do sleep 30; done; flock ~/lexlean-heavy.lock systemd-run --user --scope -q -p MemoryMax=${MEM:-4G} -p MemorySwapMax=0 \
  bash "$W/replays.sh" > "$W/replays.log" 2>&1
grep -a -v '^delta ' "$W/replays.log" | cut -c1-400
