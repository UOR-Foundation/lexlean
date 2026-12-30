// Which snapshots prism-code's in-tab lowering covers, and what Lean's kernel (wasm) costs per theorem on them.
//   node tab-probe.mjs PRISM_SRC KERNEL_DIR SNAPSHOT...
// For each snapshot: lower it; check its definitions once; keep that image; then check each covered theorem's
// proof lines alone against the image (reset between), and once more all theorems with definitions (today's path).
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { join, basename } from 'node:path';

const [prismSrc, kdir, ...snaps] = process.argv.slice(2);
const core = await import(pathToFileURL(join(prismSrc, 'journey/prove-core.mjs')));
const { kappa } = await import(pathToFileURL(join(prismSrc, 'blake3.mjs')));
const factory = (await import(pathToFileURL(join(kdir, 'lean-kernel.mjs')))).default;
const wasm = readFileSync(join(kdir, 'lean-kernel.wasm'));
const baseText = readFileSync(join(kdir, 'base.ndjson'), 'utf8');
const enc = new TextEncoder();
const hash = (s) => kappa(enc.encode(s));
const ms = (t) => Math.round(performance.now() - t);
let t = performance.now();
const k = await core.openKernel({ factory, wasm, baseText, resettable: true });
console.log(JSON.stringify({ open_ms: ms(t), heap_mb: Math.round(k.memory().length / 1048576), rss_mb: Math.round(process.memoryUsage().rss / 1048576) }));
for (const path of snaps) {
  const row = { snapshot: basename(path) };
  let p;
  try { p = core.planOnce(JSON.parse(readFileSync(path, 'utf8')), k.library, { hash }); } catch (e) { row.refusal = e.message; console.log(JSON.stringify(row)); continue; }
  const covered = p.theorems.filter((th) => !th.status);
  Object.assign(row, { theorems: p.theorems.length, covered: covered.length, declarations: p.declarations });
  if (!covered.length) { console.log(JSON.stringify(row)); continue; }
  // Today's path: definitions and every proof in one check.
  k.reset(); t = performance.now();
  const whole = k.check(p.file(covered.map((th) => th.name)).text);
  row.whole = { ms: ms(t), exit: whole.exit };
  // Definitions once, then a kept image.
  k.reset(); t = performance.now();
  const defs = k.check(p.text);
  row.definitions = { ms: ms(t), exit: defs.exit };
  if (defs.exit !== 0) { row.definitions.output = defs.output.slice(-200); console.log(JSON.stringify(row)); continue; }
  const image = k.memory();
  t = performance.now();
  const k2 = await core.openKernel({ factory, wasm, baseText, image, resettable: true });
  row.resume = { ms: ms(t), resumed: k2.resumed, image_mb: Math.round(image.length / 1048576), set_aside: k2.setAside ?? null };
  const per = [];
  for (const th of covered) {
    const f = p.file([th.name]);
    k2.reset(); t = performance.now();
    const r = k2.check(f.proofs);
    per.push({ name: th.name.split('.').pop(), ms: ms(t), exit: r.exit, axioms: r.axioms[th.name] ?? null, out: r.exit ? r.output.slice(-160) : undefined });
  }
  row.per_theorem_against_image = per;
  row.rss_mb = Math.round(process.memoryUsage().rss / 1048576);
  console.log(JSON.stringify(row));
}
