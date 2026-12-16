// The byte checks of the larger-start trial. Usage:
//   node bytes.mjs cargo-home <pinned>        prints the cargo home the pinned file was built with
//   node bytes.mjs copy <pinned> <out>        writes the pinned file with only its starting memory changed to 4,096 pages
//   node bytes.mjs same <wanted> <got>        ends with 0 when the two are equal, else names each section that differs
//   node bytes.mjs names <wanted> <got>       prints each function name that differs
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";

const PINNED = "f76fa2aacdc96a0a977395b9889b0eb659942d0fbfe7af4d0aac62c18b25d6d5";
const PAGES = 4096, PAGE = 65536;
const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
const load = (path) => { const bytes = readFileSync(path); return bytes[0] === 0x1f ? gunzipSync(bytes) : bytes; };
const pinned = (path) => { const bytes = load(path); if (sha256(bytes) !== PINNED) throw new Error("not the pinned LexLean"); return bytes; };
const read = (bytes, p) => { let r = 0, s = 0, b; do { b = bytes[p++]; r += (b & 127) * 2 ** s; s += 7; } while (b & 128); return [r, p]; };
const leb = (n, size = 0) => { const o = []; do { o.push(n % 128); n = Math.floor(n / 128); } while (n || o.length < size); return Buffer.from(o.map((b, i) => (i < o.length - 1 ? b | 128 : b))); };
/** Every section: its kind (a custom one by its name), where its body starts, and how long it is. */
function sections(bytes) {
  const found = [];
  for (let p = 8; p < bytes.length;) {
    const id = bytes[p], [length, at] = read(bytes, p + 1);
    let kind = String(id);
    if (id === 0) { const [n, q] = read(bytes, at); kind = `custom ${bytes.toString("utf8", q, q + n)}`; }
    found.push({ kind, at, length }); p = at + length;
  }
  return found;
}

/** The pinned bytes with the memory's starting size, and the five constants that say where it ends, set for `PAGES`. */
function startingLarger(bytes) {
  const all = sections(bytes), memory = all.find((s) => s.kind === "5"), code = all.find((s) => s.kind === "10");
  const [from] = read(bytes, memory.at + 2), body = Buffer.concat([Buffer.from([1, 0]), leb(PAGES)]);
  if (from !== 1377 || body.length !== memory.length) throw new Error("an unexpected memory section");
  const copy = Buffer.from(bytes), end = Buffer.concat([Buffer.from([0x41]), leb(from * PAGE, 5)]);
  body.copy(copy, memory.at);
  let changed = 0;
  for (let i = bytes.indexOf(end, code.at); i >= 0 && i < code.at + code.length; i = bytes.indexOf(end, i + 1)) { leb(PAGES * PAGE, 5).copy(copy, i + 1); changed += 1; }
  if (changed !== 5) throw new Error(`the old end of memory stands ${changed} times, not 5`);
  return copy;
}

const [what, one, two] = process.argv.slice(2);
if (what === "cargo-home") {
  const homes = new Set([...pinned(one).toString("latin1").matchAll(/\/home\/[A-Za-z0-9._-]+\/\.cargo(?=\/registry\/)/g)].map((m) => m[0]));
  if (homes.size !== 1) throw new Error(`${homes.size} cargo homes, not 1`);
  console.log([...homes][0]);
} else if (what === "copy") {
  writeFileSync(two, startingLarger(pinned(one)));
} else if (what === "same") {
  const a = load(one), b = load(two);
  console.log(`wanted ${sha256(a)}, ${a.length} bytes\ngot    ${sha256(b)}, ${b.length} bytes`);
  if (a.equals(b)) { console.log("equal"); process.exit(0); }
  const left = sections(a), right = sections(b);
  for (let i = 0; i < Math.max(left.length, right.length); i += 1) {
    const l = left[i], r = right[i];
    if (!l || !r || l.kind !== r.kind) { console.log(`section ${i}: ${l?.kind ?? "none"} against ${r?.kind ?? "none"}`); continue; }
    const x = a.subarray(l.at, l.at + l.length), y = b.subarray(r.at, r.at + r.length);
    let n = 0; for (let k = 0; k < Math.min(x.length, y.length); k += 1) n += x[k] !== y[k];
    if (!x.equals(y)) console.log(`section ${l.kind}: ${x.length} against ${y.length} bytes, ${n} places differ`);
  }
  console.log("DIFFERENT"); process.exit(1);
} else if (what === "names") {
  const names = (bytes) => {
    const { at, length } = sections(bytes).find((s) => s.kind === "custom name"), found = new Map();
    let [n, p] = read(bytes, at); p += n;
    while (p < at + length) {
      const id = bytes[p], [size, from] = read(bytes, p + 1);
      if (id === 1) { let [count, q] = read(bytes, from); while (count-- > 0) { const [index, a] = read(bytes, q), [l, b] = read(bytes, a); found.set(index, bytes.toString("utf8", b, b + l)); q = b + l; } }
      p = from + size;
    }
    return found;
  };
  const a = names(load(one)), b = names(load(two));
  console.log(`${a.size} and ${b.size} function names`);
  for (const [index, name] of a) if (b.get(index) !== name) console.log(`function ${index}\n  wanted ${name}\n  got    ${b.get(index)}`);
} else throw new Error("cargo-home, copy, same or names");
