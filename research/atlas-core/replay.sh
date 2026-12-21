#!/bin/sh
# Run from any checkout. Use a temporary project so build cannot alter evidence.
set -eu
cd "$(dirname "$0")"
test "$(git rev-parse HEAD:research/atlas-core/app)" = f607ba45cf7d999603107cc07608eba6b94017f4
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
git archive HEAD:research/atlas-core | tar -x -C "$tmp"
cd "$tmp"
for step in check build verify; do
  npx --yes prism-code@0.11.8 "$step" --json > "$tmp/$step.json"
  node - "$step" <<'JS'
const assert = require('node:assert/strict')
const step = process.argv[2]
const report = JSON.parse(require('node:fs').readFileSync(step + '.json', 'utf8'))
assert.equal(report.ok, true)
assert.equal(report.command, step)
assert.deepEqual(report.diagnostics, [])
const s = report.summary
assert.deepEqual([s.modulesChecked, s.theoremsDeclared, s.theoremsVerified], [24, 167, 167])
if (step !== 'check') {
  assert.deepEqual([s.vectorsPassed, s.vectorsTotal], [1, 1])
  assert.equal(s.address, 'blake3:14c3fe8078c9091cdf0aa2eded3756c621e993bce41a88cbab5c14bf1dde18df')
}
console.log(step, report.summary)
JS
done
