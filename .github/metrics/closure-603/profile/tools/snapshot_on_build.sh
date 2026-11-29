#!/bin/bash
# Hardlink a case's differential workspace (sources and built harness
# binaries) the moment its build marker appears, before the case deletes it.
LOG=$1; PREFIX=$2; OUT=$3
until grep -q "rustc built the packages" "$LOG" 2>/dev/null; do sleep 1; done
D=$(ls -d /tmp/lexlean-bootstrap-$PREFIX-* | head -1)
mkdir -p "$OUT/bin" && cp -al "$D/h" "$D/p" "$OUT/" && cp "$D/Cargo.toml" "$D/Cargo.lock" "$OUT/"
for f in "$D"/target/debug/run_*; do [ -f "$f" ] && [ -x "$f" ] && ln "$f" "$OUT/bin/"; done
echo "snapshot $(ls $OUT/h | wc -l) harnesses, $(ls $OUT/bin | wc -l) binaries from $D"
