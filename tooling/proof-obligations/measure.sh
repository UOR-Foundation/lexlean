#!/usr/bin/env bash
# The whole of the prototype's evidence, in order, each heavy step alone under the shared lock and capped (MEM, 4G):
#   1. the facet's test on the branch head;
#   2. MNIST and the production example: one theorem edited, elaborated, then Lean's kernel on the whole module, on
#      the delta only, on the delta with a planted proof, and with no edit; then `lexlean verify --all`;
#   3. the declaration IDs (SPEC 21.9) held to the kernel constants that changed.
# Rerunnable: a finished step leaves a marker or a finished "old" build and is not repeated.
set -u
[ -f ~/.cargo/env ] && . ~/.cargo/env
export MEM=${MEM:-4G} JOBS=${JOBS:-2}
T=/mnt/c/Users/pavel/Desktop/HOLOGRAM/LexLean-proofs/tooling/proof-obligations
W=$HOME/proofs-work
export LEXLEAN=${LEXLEAN:-$HOME/targets-prefix/release/lexlean}
MNIST="/mnt/c/Users/pavel/AppData/Roaming/Claude/scratch-workspaces/f995b0d2-7c83-4476-a8b3-b293bd80afc0/94082d3e-f9ad-4d89-ac49-aae0dab20f24/scratch-2026-12-03-e80aca/browser-test/projects/mnist"
PROD=/mnt/c/Users/pavel/Desktop/HOLOGRAM/LexLean-proofs/examples/production

echo "== 1. the facet's test"
bash $T/cargo-step.sh test-obligations-head test --locked -p lexlean --test obligations

echo "== 2. native kernel runs"
bash $T/all.sh > $W/all.log 2>&1; cat $W/all.log

echo "== 3. declaration IDs against the kernel's delta"
ids() { # NAME PROJECT EDIT_FILE THEOREM_SRC: builds of the project before and after the edit, for their declarations files
  local d=$W/ids-$1; rm -rf $d; mkdir -p $d; cp -r "$2" $d/old; rm -rf $d/old/.lexlean $d/old/.lake; cp -r $d/old $d/new
  python3 $T/edit.py $d/new/$3 $4 >/dev/null
  for v in old new; do ( cd $d/$v && $LEXLEAN --project lexlean.toml lock >/dev/null 2>&1; $LEXLEAN --project lexlean.toml build --all >/dev/null 2>&1 ); done
}
ids mnist "$MNIST" src/Mnist/Scenarios.lex.tex conv1_kernel_3
ids prod "$PROD" src/Main.lex.tex quadruple_three
for n in mnist prod; do
  echo "-- $n"; python3 $T/crosscheck.py $W/ids-$n/old $W/ids-$n/new $W/run-$n/replays.log x; echo "crosscheck-$n rc=$?"
done
echo "MEASURE DONE"
