#!/bin/bash
# Interleaved matched matrix: every repetition runs every variant, in order,
# from a fresh target directory, on the same 208-chunk subset.
S=/tmp/claude-0/-home-user-lexlean/bdf97b23-631c-520a-b062-fb15e30bf139/scratchpad
OUT=$S/exp-out/matrix; mkdir -p $OUT
for rep in 1 2 3; do
  for v in base debug:none group:4 group:16 group:64; do
    python3 -I $S/prof-tools/exp_group.py $S/bs36-workspace $OUT $v $rep 2 \
      boot_print_at_std:0-159 boot_print_semantic_module_std:0-47 >> $OUT/results.jsonl 2>> $OUT/errors.log
  done
done
echo MATRIX-DONE >> $OUT/results.jsonl
