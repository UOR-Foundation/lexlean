#!/usr/bin/env bash
# Proof-on-save prototype: one theorem edit, re-checked by Lean's kernel on the delta only.
#
#   run.sh NAME PROJECT_DIR LEAN_MODULE EDIT_FILE THEOREM_SRC THEOREM
#
# NAME         label for ~/proofs-work/run-NAME (an existing run with a finished "old" build is resumed)
# PROJECT_DIR  a LexLean project (copied; the original is not touched)
# LEAN_MODULE  the Lean module the edit lands in (e.g. Mnist.Scenarios)
# EDIT_FILE    the .lex.tex file to edit, relative to the project
# THEOREM_SRC  the theorem's name in the source; edit.py swaps its equation's sides
# THEOREM      the full Lean name of the edited theorem (for the planted defect)
#
# Heavy steps (elaboration, the kernel replays, verify) each run alone under ~/lexlean-heavy.lock,
# capped at 6 GB. The four kernel replays are one step: together they take seconds.
set -u
[ -f ~/.cargo/env ] && . ~/.cargo/env
NAME=$1 PROJ=$2 MOD=$3 EDIT_FILE=$4 THM_SRC=$5 THM=$6
HERE=$(cd "$(dirname "$0")" && pwd)
LEXLEAN=${LEXLEAN:-$HOME/targets-proofs/release/lexlean}
DR=${DELTA_REPLAY:-$HOME/proofs-work/delta-replay/.lake/build/bin/delta-replay}
TC=$HOME/.elan/toolchains/leanprover--lean4---v4.32.2
export PATH=$TC/bin:$PATH
W=$HOME/proofs-work/run-$NAME
guard() { local f; f=$(df -m --output=avail /mnt/c | tail -1 | tr -d ' '); [ "$f" -ge 4000 ] || { echo "DISK GUARD: $f MB free, stopping"; exit 9; }; }
heavy() { guard; while [ -n "$(find ~/lexlean-priority -mmin -90 -size +0 2>/dev/null)" ]; do sleep 30; done; flock ~/lexlean-heavy.lock systemd-run --user --scope -q -p MemoryMax=${MEM:-6G} -p MemorySwapMax=0 "$@"; }
# Wall time is measured inside the lock (the wait for it is not counted).
timed() { local label=$1; shift; heavy /usr/bin/time -f "$label peak_kb=%M wall_s=%e rc=%x" "$@"; }
# A light step (a LexLean check-sized command, about a second): capped, not queued on the lock.
light() { local label=$1; shift; guard; systemd-run --user --scope -q -p MemoryMax=2G -p MemorySwapMax=0 /usr/bin/time -f "$label peak_kb=%M wall_s=%e rc=%x" "$@"; }
olean() { echo "$1/build/$(echo "$2" | tr . /).olean"; }

if grep -q elaborate_total_ms "$W/elab-old.log" 2>/dev/null; then
  echo "== resuming: the old build is complete"; cd "$W"; rm -rf new proj
  cp -r "$PROJ" proj; rm -rf proj/.lexlean proj/.lake
  tail -1 elab-old.log
else
  rm -rf "$W"; mkdir -p "$W"; cp -r "$PROJ" "$W/proj"; rm -rf "$W/proj/.lexlean" "$W/proj/.lake"
  cd "$W"
  echo "== before the edit: Lean modules, elaborated in full (the cached environment)"
  light lean-modules-old $LEXLEAN --project proj/lexlean.toml lean-modules --all > lm-old.json || exit 1
  timed elaborate-old python3 "$HERE/elaborate.py" lm-old.json old > elab-old.log 2>&1 || { tail -20 elab-old.log; exit 1; }
  tail -2 elab-old.log
fi
echo "== lexlean $($LEXLEAN --version | head -1)"

echo "== the edit: $EDIT_FILE"
python3 "$HERE/edit.py" "$W/proj/$EDIT_FILE" "$THM_SRC" || exit 1
light lean-modules-new $LEXLEAN --project proj/lexlean.toml lean-modules --all > lm-new.json || exit 1
python3 - <<'PY'
import json
a = {m["lean_module"]: m["kappa"] for m in json.load(open("lm-old.json"))["modules"]}
b = {m["lean_module"]: m["kappa"] for m in json.load(open("lm-new.json"))["modules"]}
print("modules whose text changed:", sorted(k for k in b if a.get(k) != b[k]))
PY

echo "== after the edit: elaborate only modules whose text or imports changed (module cutoff)"
timed elaborate-new python3 "$HERE/elaborate.py" lm-new.json new --reuse old lm-old.json > elab-new.log 2>&1 || { tail -20 elab-new.log; exit 1; }
grep '"reused": false' elab-new.log; tail -2 elab-new.log

echo "== kernel replays, one locked step: leanchecker on the module; delta; planted; no edit"
cat > replays.sh <<EOF
set -u
[ -f ~/.cargo/env ] && . ~/.cargo/env
export LEAN_PATH=$W/new/build
echo "-- leanchecker $MOD (verify's replay stage, whole module)"
/usr/bin/time -f "leanchecker-module peak_kb=%M wall_s=%e rc=%x" leanchecker "$MOD"
echo "-- delta replay, with --full for comparison"
/usr/bin/time -f "delta-replay peak_kb=%M wall_s=%e rc=%x" $DR --module "$MOD" --old "$(olean $W/old "$MOD")" --new "$(olean $W/new "$MOD")" --full
echo "-- planted: $THM's proof replaced by True.intro"
/usr/bin/time -f "delta-replay-planted peak_kb=%M wall_s=%e rc=%x" $DR --module "$MOD" --old "$(olean $W/old "$MOD")" --new "$(olean $W/new "$MOD")" --plant "$THM"
echo "-- no edit: old against old"
export LEAN_PATH=$W/old/build
/usr/bin/time -f "delta-replay-noop peak_kb=%M wall_s=%e rc=%x" $DR --module "$MOD" --old "$(olean $W/old "$MOD")" --new "$(olean $W/old "$MOD")"
EOF
heavy bash replays.sh > replays.log 2>&1; grep -v '^delta ' replays.log | cut -c1-400

if [ "${SKIP_VERIFY:-0}" != 1 ]; then
  echo "== full lexlean verify of the edited project (today's cost)"
  ( cd proj && light lock $LEXLEAN --project lexlean.toml lock >/dev/null; timed verify-full $LEXLEAN --project lexlean.toml verify --all > ../verify.log 2>&1 ); tail -8 verify.log
fi
echo "== done"
