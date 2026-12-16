// Does LexLean with the larger start answer every model exactly as the pinned file does? Runs `check --all` and
// `snapshot --all` with both, on prism-code's own WASI host, and compares exit code, output and error output. Usage:
//   node answers.mjs <prism-code package folder> <pinned> <larger> <tree=folder>... [--only text]
// Ends with 0 only if every pair is equal for what the pinned file reads, the spoiled models are refused, one model needs more than 4,096 pages and
// is still answered, and a difference made on purpose is seen. Changes nothing on disk.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";

const SKIPPED = new Set([".lexlean", ".lake", ".prism", ".git", "target", "node_modules"]);
const walk = (dir, rel = "") => readdirSync(join(dir, rel), { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? (SKIPPED.has(e.name) ? [] : walk(dir, `${rel}/${e.name}`)) : e.isFile() ? [`${rel}/${e.name}`] : []));
const load = (path) => { const bytes = readFileSync(path); return bytes[0] === 0x1f ? gunzipSync(bytes) : bytes; };
const short = (bytes) => createHash("sha256").update(bytes).digest("hex").slice(0, 16);
const SPOILED = {
  "settings file missing": (files) => files.delete("/lexlean.toml"),
  "lock missing": (files) => files.delete("/lexlean.lock"),
  "a source cut in half": (files) => { const [path] = [...files.keys()].filter((p) => p.endsWith(".lex.tex")).sort(); files.set(path, files.get(path).slice(0, files.get(path).length >> 1)); },
};

if (process.argv[2] === "--past") { // --past <prism-code folder> <pinned> <folder>...: the folder that needs the fewest pages above 4,096
  const [pkg, pinned, ...folders] = process.argv.slice(3), found = [];
  for (const folder of folders) {
    const r = JSON.parse(spawnSync(process.execPath, [fileURLToPath(import.meta.url), "--one", pkg, pinned, folder, "snapshot"], { encoding: "utf8", timeout: 20 * 60 * 1000 }).stdout);
    console.error(`${folder}: ${r.end}, ${r.pages} pages`);
    if (r.end === "exit 0" && r.pages > 4096) found.push([r.pages, folder]);
  }
  if (!found.length) throw new Error("no model needs more than 4,096 pages");
  console.log(found.sort((x, y) => x[0] - y[0])[0][1]);
  process.exit(0);
}

if (process.argv[2] === "--one") { // one run in a process of its own, so that its memory goes with it
  const [pkg, wasm, folder, command, spoil] = process.argv.slice(3);
  const { runWasi } = await import(pathToFileURL(join(pkg, "src/journey/wasi-memory.mjs")).href);
  const files = new Map(walk(folder).map((path) => [path, new Uint8Array(readFileSync(join(folder, path)))]));
  if (spoil) SPOILED[spoil](files);
  let memory; const instantiate = WebAssembly.instantiate;
  WebAssembly.instantiate = async (...given) => { const made = await instantiate(...given); memory = (made.instance ?? made).exports.memory; return made; };
  const at = performance.now(); let end, out = "", err = "";
  try { const r = await runWasi(new WebAssembly.Module(load(wasm)), { files, args: [command, "--all"] }); end = `exit ${r.exit ?? r.code}`; out = r.stdout; err = r.stderr; } catch (error) { end = `threw ${error.message}`; }
  console.log(JSON.stringify({ end, out: short(out), outBytes: out.length, err: short(err), errText: String(typeof err === "string" ? err : Buffer.from(err)).slice(0, 160), pages: memory ? memory.buffer.byteLength / 65536 : null, ms: Math.round(performance.now() - at) }));
  process.exit(0);
}

const argv = process.argv.slice(2), onlyAt = argv.indexOf("--only"), only = onlyAt < 0 ? "" : argv.splice(onlyAt, 2)[1];
const [pkg, pinned, larger, ...trees] = argv;
const run = (...given) => {
  const r = spawnSync(process.execPath, [fileURLToPath(import.meta.url), "--one", pkg, ...given], { encoding: "utf8", timeout: 20 * 60 * 1000 });
  try { return JSON.parse(r.stdout); } catch { return { end: `no answer: ${r.error?.code ?? r.signal ?? r.status}`, failed: true }; }
};
const equal = (a, b) => !a.failed && !b.failed && !a.end.startsWith("threw") && a.end === b.end && a.out === b.out && a.err === b.err;
const unread = (a) => a.failed || a.end.startsWith("threw");
const needs = new Map();
let bad = 0, past = 0, pairs = 0, beyond = 0, first;
const compare = (name, folder, command, spoil) => {
  const a = run(pinned, folder, command, ...(spoil ? [spoil] : [])), b = run(larger, folder, command, ...(spoil ? [spoil] : []));
  if (!spoil && unread(a)) { beyond += 1; console.log(["not read by the pinned file", name, command, a.end, `the larger start: ${b.end}`].join(" | ")); return; }
  if (!spoil && a.end === "exit 0") needs.set(name, Math.max(needs.get(name) ?? 0, a.pages));
  const same = equal(a, b), refused = !spoil || (same && a.end !== "exit 0");
  pairs += 1; if (!same || !refused) bad += 1;
  if (same && a.end === "exit 0" && a.pages > 4096) past += 1;
  console.log([same && refused ? "equal" : "NOT EQUAL", name, command, spoil ?? "", a.end === b.end ? a.end : `${a.end} against ${b.end}`, `${a.outBytes} bytes ${a.out}${same ? "" : ` against ${b.out}`}`, `${a.pages} and ${b.pages} pages`, `${a.ms} and ${b.ms} ms`, a.end === "exit 0" ? "" : a.errText?.replace(/\s+/g, " ")].filter(Boolean).join(" | "));
};
for (const tree of trees) {
  const cut = tree.indexOf("="), label = tree.slice(0, cut), root = tree.slice(cut + 1);
  for (const toml of walk(root).filter((p) => p.endsWith("/lexlean.toml")).sort()) {
    const folder = dirname(join(root, toml)), name = `${label}:${relative(root, folder).replaceAll("\\", "/") || "."}`;
    if (!name.includes(only)) continue;
    if (name.endsWith("ui/app")) first ??= [name, folder];
    for (const command of ["check", "snapshot"]) compare(name, folder, command);
  }
}
if (!first) throw new Error("no interface model among the folders");
for (const spoil of Object.keys(SPOILED)) compare(...first, "check", spoil);
const seen = !equal(run(pinned, first[1], "snapshot"), run(larger, first[1], "snapshot", "a source cut in half"));
console.log(`${pairs} pairs, ${bad} not equal or not refused; ${beyond} more not read by the pinned file itself; ${past} answered with more than 4,096 pages; a difference made on purpose is ${seen ? "seen" : "NOT SEEN"}`);
console.log(`pages each model needs with the pinned file (64 KiB each, start 1,377):\n${[...needs].sort((x, y) => y[1] - x[1]).map(([name, pages]) => `${String(pages).padStart(6)}  ${Math.ceil(pages / 16)} MB  ${name}`).join("\n")}`);
process.exit(bad === 0 && seen && (past > 0 || only) ? 0 : 1);
