// The in-tab prover's cost per theorem, on models its lowering covers: the semantic snapshot a holo v6 carries.
//
//   node tab-holo.mjs PRISM_SRC KERNEL_DIR HOLO...
//
// Lean's kernel as wasm (KERNEL_DIR: lean-kernel.mjs, lean-kernel.wasm, base.ndjson decoded), opened as a tab opens
// it. For each holo:
//   whole       definitions and every covered proof in one check: what Run and Publish pay today;
//   definitions the definitions alone, whose memory is then kept as an image;
//   resume      a kernel opened from that image;
//   alone       each covered theorem's proof lines alone against that image: accepted only if the kernel keeps
//               what an earlier check declared;
//   per theorem the definitions and one theorem's proof in one check, the kernel reset to its library between;
//   keyed       proveSnapshot twice with verdicts kept by Merkle key: the second run judges nothing;
//   planted     one theorem's statement changed (its first numeral, plus one): its key moves, it alone is judged
//               again, and the kernel, or the planner before it, refuses it.
// Prints one JSON line per holo. Reads the holos; writes nothing.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { join, basename } from 'node:path';

const [prismSrc, kdir, ...holos] = process.argv.slice(2);
const at = (p) => pathToFileURL(join(prismSrc, p));
const core = await import(at('journey/prove-core.mjs'));
const { kappa } = await import(at('blake3.mjs'));
const { parseArchive, asBytes } = await import(at('archive.mjs'));
const factory = (await import(pathToFileURL(join(kdir, 'lean-kernel.mjs')))).default;
const wasm = readFileSync(join(kdir, 'lean-kernel.wasm'));
const baseText = readFileSync(join(kdir, 'base.ndjson'), 'utf8');
const enc = new TextEncoder();
const hash = (s) => kappa(enc.encode(s));
const ms = (t) => Math.round((performance.now() - t) * 10) / 10;
const rss = () => Math.round(process.memoryUsage().rss / 1048576);
const median = (xs) => { const s = [...xs].sort((a, b) => a - b); return s.length ? s[Math.floor(s.length / 2)] : null; };

let t = performance.now();
const k = await core.openKernel({ factory, wasm, baseText, resettable: true });
console.log(JSON.stringify({ open_ms: ms(t), heap_mb: Math.round(k.memory().length / 1048576), rss_mb: rss() }));

/** The first numeral found in a statement, plus one: a claim that no longer holds, or holds by another proof. */
function plant(value) {
  let done = false;
  const walk = (v) => {
    if (done || v === null || typeof v !== 'object') return v;
    if (Array.isArray(v)) return v.map(walk);
    const out = {};
    for (const [key, inner] of Object.entries(v)) {
      if (!done && (key === 'value' || key === 'literal' || key === 'nat' || key === 'int') && (typeof inner === 'number' || (typeof inner === 'string' && /^\d+$/.test(inner)))) {
        done = true;
        out[key] = typeof inner === 'number' ? inner + 1 : String(BigInt(inner) + 1n);
      } else out[key] = walk(inner);
    }
    return out;
  };
  const planted = walk(value);
  return done ? planted : null;
}

for (const path of holos) {
  const row = { holo: basename(path) };
  try {
    const parsed = parseArchive(asBytes(readFileSync(path)));
    const section = parsed.sections.find((s) => s.kind === 'snapshot');
    if (!section) { row.refusal = `a holo v${parsed.format} with no snapshot`; console.log(JSON.stringify(row)); continue; }
    const snapshot = JSON.parse(new TextDecoder().decode(section.body));
    row.spec = snapshot.spec;
    const p = core.planOnce(snapshot, k.library, { hash });
    const covered = p.theorems.filter((th) => !th.status);
    Object.assign(row, { theorems: p.theorems.length, covered: covered.length, declarations: p.declarations });
    if (!covered.length) { console.log(JSON.stringify(row)); continue; }
    const names = covered.map((th) => th.name);

    k.reset(); t = performance.now();
    const whole = k.check(p.file(names).text);
    row.whole = { ms: ms(t), exit: whole.exit };

    k.reset(); t = performance.now();
    const defs = k.check(p.text);
    row.definitions = { ms: ms(t), exit: defs.exit, bytes: p.text.length };
    if (defs.exit !== 0) { console.log(JSON.stringify(row)); continue; }
    const image = k.memory();
    t = performance.now();
    const k2 = await core.openKernel({ factory, wasm, baseText, image, resettable: true });
    row.resume = { ms: ms(t), resumed: k2.resumed, image_mb: Math.round(image.length / 1048576) };
    // Does the kernel keep what a check declared? Each theorem's proof lines alone against the image of the definitions.
    const alone = [];
    for (const name of names) {
      const f = p.file([name]);
      k2.reset(); t = performance.now();
      const r = k2.check(f.proofs);
      alone.push({ name: name.split('.').pop(), ms: ms(t), exit: r.exit, said: r.exit ? r.output.slice(-140) : undefined });
    }
    row.proof_alone_against_image = { accepted: alone.filter((x) => x.exit === 0).length, of: alone.length, said: alone.find((x) => x.said)?.said };
    // What a host can do with this kernel: the definitions and one theorem's proof in one check, from the library's image.
    const per = [];
    for (const name of names) {
      const f = p.file([name]);
      k.reset(); t = performance.now();
      const r = k.check(f.text);
      per.push({ name: name.split('.').pop(), ms: ms(t), exit: r.exit });
    }
    row.per_theorem = { accepted: per.filter((x) => x.exit === 0).length, of: per.length, each_ms: per.map((x) => x.ms), median_ms: median(per.map((x) => x.ms)) };

    // Verdicts kept by key: a second run of the same snapshot judges nothing.
    const known = new Map();
    k.reset(); t = performance.now();
    const cold = await core.proveSnapshot(snapshot, k, { known });
    row.keyed_cold = { ms: ms(t), ok: cold.ok, judged: cold.judged, statuses: cold.theorems.map((th) => `${th.name.split('.').pop()}: ${th.status}`) };
    k.reset(); t = performance.now();
    const warm = await core.proveSnapshot(snapshot, k, { known });
    row.keyed_repeat = { ms: ms(t), ok: warm.ok, judged: warm.judged, remembered: warm.remembered };

    // Planted: one theorem's statement changed.
    const edited = structuredClone(snapshot);
    let target = null;
    for (const m of edited.modules) {
      for (const d of m.semantic?.declarations ?? []) {
        if (target || d.kind !== 'theorem') continue;
        const full = `${m.lean_module}.${d.name}`;
        if (!names.includes(full)) continue;
        const statement = plant(d.statement);
        if (statement) { d.statement = statement; target = full; }
      }
    }
    if (target) {
      k.reset(); t = performance.now();
      const after = await core.proveSnapshot(edited, k, { known });
      const judged = after.theorems.filter((th) => !th.remembered).map((th) => ({ name: th.name.split('.').pop(), status: th.status }));
      row.planted = { theorem: target.split('.').pop(), ms: ms(t), ok: after.ok, judged: after.judged, remembered: after.remembered, judged_now: judged };
    } else row.planted = 'no covered theorem states a numeral';
    row.rss_mb = rss();
  } catch (e) { row.refusal = String(e?.message ?? e); }
  console.log(JSON.stringify(row));
}
