// The in-tab prover's path, measured under Node: Lean's kernel as wasm (the PrismPM model kernel pinned by
// prism-code's model-kernel-pins.mjs), a LexLean semantic snapshot lowered by prism-code's kernel-path, and
// verdicts kept by each theorem's Merkle key, so a second snapshot judges only theorems whose key changed.
//
//   node tab-delta.mjs PRISM_SRC KERNEL_DIR SNAPSHOT_OLD SNAPSHOT_NEW
//
// KERNEL_DIR holds lean-kernel.mjs, lean-kernel.wasm and base.ndjson (decoded). Prints one JSON object.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { join } from 'node:path';

const [prismSrc, kdir, oldPath, newPath] = process.argv.slice(2);
const core = await import(pathToFileURL(join(prismSrc, 'journey/prove-core.mjs')));
const { kappa } = await import(pathToFileURL(join(prismSrc, 'blake3.mjs')));
const factory = (await import(pathToFileURL(join(kdir, 'lean-kernel.mjs')))).default;
const wasm = readFileSync(join(kdir, 'lean-kernel.wasm'));
const baseText = readFileSync(join(kdir, 'base.ndjson'), 'utf8');
const enc = new TextEncoder();
const hash = (s) => kappa(enc.encode(s));
const out = {};
let peak = 0;
const rss = () => { const r = process.memoryUsage().rss; peak = Math.max(peak, r); return Math.round(r / 1048576); };
const now = () => performance.now();

let t = now();
const k = await core.openKernel({ factory, wasm, baseText, resettable: true });
out.open_ms = Math.round(now() - t); out.heap_mb_after_library = Math.round(k.memory().length / 1048576); out.rss_mb_after_open = rss();

const snapOld = JSON.parse(readFileSync(oldPath, 'utf8'));
const snapNew = JSON.parse(readFileSync(newPath, 'utf8'));
let pOld, pNew;
try {
  t = now(); pOld = core.planOnce(snapOld, k.library, { hash }); out.lower_ms = Math.round(now() - t);
  pNew = core.planOnce(snapNew, k.library, { hash });
} catch (e) {
  out.refusal = String(e.message); console.log(JSON.stringify(out, null, 1)); process.exit(0);
}
out.theorems = pOld.theorems.length;
out.covered = pOld.theorems.filter((th) => !th.status).length;
out.declarations = pOld.declarations;
const keysOld = new Map(pOld.theorems.map((th) => [th.name, th.key]));
out.changed_keys = pNew.theorems.filter((th) => keysOld.get(th.name) !== th.key).map((th) => th.name);

// Cold: every theorem judged, verdicts kept by key.
const known = new Map();
k.reset(); t = now();
const cold = await core.proveSnapshot(snapOld, k, { known });
out.cold = { ms: Math.round(now() - t), ok: cold.ok, judged: cold.judged, statuses: Object.fromEntries(cold.theorems.map((th) => [th.name, th.status])), per_theorem_ms: Object.fromEntries(cold.theorems.map((th) => [th.name, th.ms])) };
out.rss_mb_after_cold = rss();

// Warm: the edited snapshot, only unseen keys judged (today's proveSnapshot re-checks every definition each time).
k.reset(); t = now();
const warm = await core.proveSnapshot(snapNew, k, { known });
out.warm = { ms: Math.round(now() - t), ok: warm.ok, judged: warm.judged, remembered: warm.remembered, judged_names: warm.theorems.filter((th) => !th.remembered).map((th) => `${th.name}: ${th.status}`) };

// The definitions alone, then a kept image of them: a theorem judged against the image checks only its own lines.
k.reset(); t = now();
const defs = k.check(pNew.text);
out.definitions_only = { ms: Math.round(now() - t), exit: defs.exit, bytes: pNew.text.length };
const image = k.memory();
out.image_mb = Math.round(image.length / 1048576);
t = now();
const k2 = await core.openKernel({ factory, wasm, baseText, image, resettable: true });
out.resume_ms = Math.round(now() - t); out.resumed = k2.resumed; out.set_aside = k2.setAside ?? null;
out.against_image = {};
for (const name of out.changed_keys.length ? out.changed_keys : pNew.theorems.filter((th) => !th.status).slice(0, 3).map((th) => th.name)) {
  const th = pNew.theorems.find((x) => x.name === name);
  if (th.status) { out.against_image[name] = { skipped: th.status }; continue; }
  const file = pNew.file([name]);
  k2.reset(); t = now();
  const r = k2.check(file.proofs);
  out.against_image[name] = { ms: Math.round(now() - t), exit: r.exit, axioms: r.axioms[name] ?? null, declared: th.declared, proof_bytes: file.proofs.length, output: r.exit ? r.output.slice(-200) : undefined };
  // Planted: the same proof lines held to a different statement must be refused.
}
out.rss_mb_peak = Math.max(rss(), Math.round(peak / 1048576));
console.log(JSON.stringify(out, null, 1));
