#!/usr/bin/env bash
# Run every measurement of the proof-on-save prototype in turn; each heavy step takes the lock on its own.
set -u
W=$HOME/proofs-work
T=/mnt/c/Users/pavel/Desktop/HOLOGRAM/LexLean-proofs/tooling/proof-obligations
MNIST="/mnt/c/Users/pavel/AppData/Roaming/Claude/scratch-workspaces/f995b0d2-7c83-4476-a8b3-b293bd80afc0/94082d3e-f9ad-4d89-ac49-aae0dab20f24/scratch-2026-12-03-e80aca/browser-test/projects/mnist"
PROD=/mnt/c/Users/pavel/Desktop/HOLOGRAM/LexLean-proofs/examples/production
mkdir -p $W/tools && cp $T/*.sh $T/*.py $T/*.mjs $W/tools/
export LEXLEAN=$HOME/targets-prefix/release/lexlean
until [ -x $W/delta-replay/.lake/build/bin/delta-replay ]; do sleep 10; done
: tab path already measured
: 
echo "== MNIST"
bash $W/tools/run.sh mnist "$MNIST" Mnist.Scenarios src/Mnist/Scenarios.lex.tex conv1_kernel_3 Mnist.Scenarios.conv1_kernel_3 > $W/run-mnist.log 2>&1
echo "== production"
bash $W/tools/run.sh prod "$PROD" Production.Main src/Main.lex.tex quadruple_three Production.Main.quadruple_three > $W/run-prod.log 2>&1
echo "ALL DONE"
