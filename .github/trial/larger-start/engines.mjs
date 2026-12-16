// Times `lexlean snapshot --all` with the pinned file and with the larger start on the same models, in Node or a browser.
// Usage: node engines.mjs <node|webkit|chromium|firefox> <prism-code package folder> <pinned> <larger> <name=model folder>... [--rounds N] [--slow]
// Ends with 0 only if every run ends with exit 0, both files answer alike, and a model spoiled on purpose is seen.
// A model named `past` must need more than 4,096 pages. Each row also gives the memory the browser's processes hold
// (Linux, shared pages split) before the instance, at its start and at its end.
// --slow: WebKit's fast memories are off, so the pinned file must be slow (over 10 s) and the larger start not (under 5 s);
// for `past` only the pinned file is held to a time.
import { createHash } from "node:crypto";
import { execSync } from "node:child_process";
import { readFileSync, readdirSync } from "node:fs";
import { createServer } from "node:http";
import { platform } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";

const LEXLEAN_SHA256 = "f76fa2aacdc96a0a977395b9889b0eb659942d0fbfe7af4d0aac62c18b25d6d5"; // prism-code 0.11.14's pin
const argv = process.argv.slice(2);
const roundsAt = argv.indexOf("--rounds");
const ROUNDS = roundsAt < 0 ? 2 : Number(argv.splice(roundsAt, 2)[1]);
const slowAt = argv.indexOf("--slow"), SLOW = slowAt >= 0 && argv.splice(slowAt, 1).length === 1;
const [engine, pkg, pinnedPath, largerPath, ...named] = argv;
if (!["node", "webkit", "chromium", "firefox"].includes(engine) || !pkg || !largerPath || named.length === 0) throw new Error("usage: <node|webkit|chromium|firefox> <prism-code folder> <pinned> <larger> <name=model folder>... [--rounds N] [--slow]");
const load = (path) => { const bytes = readFileSync(path); return bytes[0] === 0x1f ? gunzipSync(bytes) : bytes; };
const wasm = load(pinnedPath), larger = load(largerPath);
if (createHash("sha256").update(wasm).digest("hex") !== LEXLEAN_SHA256) throw new Error("not the pinned LexLean");

// prism-code's own WASI host, with its one entry made a loop: `_start` first, `__main_void` after. One time round is
// the host as it ships.
const shipped = readFileSync(join(pkg, "src/journey/wasi-memory.mjs"), "utf8");
const from = shipped.indexOf("  let exit = 0;\n  try {\n    instance.exports._start();");
const to = shipped.indexOf("  const join = (chunks)");
if (from < 0 || to < from || /^import /m.test(shipped)) throw new Error("wasi-memory.mjs is not the file this was written for");
const made = "  const instance = await WebAssembly.instantiate(module,";
if (shipped.split(made).length !== 2) throw new Error("wasi-memory.mjs is not the file this was written for");
const host = `${shipped.slice(0, from).replace(made, `  await globalThis.MARK("before");\n${made}`)}  const runs = [];
  await globalThis.MARK("start");
  for (let i = 0; i < globalThis.TIMES; i += 1) {
    out[1].length = 0; out[2].length = 0;
    const at = performance.now();
    let exit = 0;
    try { if (i === 0) instance.exports._start(); else instance.exports.__main_void(); } catch (error) {
      if (!(error instanceof WasiExit)) { runs.push({ ms: Math.round(performance.now() - at), trap: String(error.message), errors: out[2].slice() }); break; }
      exit = error.code;
    }
    runs.push({ ms: Math.round(performance.now() - at), exit, pages: memory.buffer.byteLength / 65536, chunks: out[1].slice(), errors: out[2].slice() });
  }
  await globalThis.MARK("end");
  globalThis.RUNS = runs;
  const exit = 0;
${shipped.slice(to)}`;

const work = `
const digest = async (chunks) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", await new Blob(chunks).arrayBuffer()))].map((b) => b.toString(16).padStart(2, "0")).join("").slice(0, 16);
async function measure({ runWasi, wasm, larger, models, rounds, row }) {
  for (const [name, files] of models) {
    const spoiled = new Map(files); spoiled.delete("/lexlean.toml");
    for (const [way, bytes, given, times] of [["pinned", wasm, files, rounds], ["larger start", larger, files, rounds], ["spoiled on purpose", larger, spoiled, 1]]) {
      const module = await WebAssembly.compile(bytes);
      for (let i = 0; i < (name === "past" ? 1 : times); i += 1) {
        globalThis.TIMES = 1; globalThis.HELD = {};
        try { await runWasi(module, { files: given, args: ["snapshot", "--all"] }); } catch (error) { row({ name, way, end: "threw " + error.message }); continue; }
        const [run] = globalThis.RUNS;
        row({ name, way, held: globalThis.HELD, ms: run.ms, end: run.trap ? "TRAP " + run.trap : "exit " + run.exit, pages: run.pages, answer: run.chunks ? await digest(run.chunks) : "", wrote: run.exit === 0 ? "" : (await new Blob(run.errors).text()).trim().replace(/\\s+/g, " ").slice(0, 300) });
      }
    }
  }
}`;

const SKIPPED = new Set([".lexlean", ".lake", ".prism", ".git", "target", "node_modules"]);
const filesOf = (dir, rel = "") => readdirSync(join(dir, rel), { withFileTypes: true }).flatMap((entry) => (entry.isDirectory() ? (SKIPPED.has(entry.name) ? [] : filesOf(dir, `${rel}/${entry.name}`)) : entry.isFile() ? [[`${rel}/${entry.name}`, readFileSync(join(dir, rel, entry.name))]] : []));
const models = named.map((one) => { const cut = one.indexOf("="); return [one.slice(0, cut), filesOf(one.slice(cut + 1))]; });
const rows = [];
const row = (r) => { rows.push(r); console.log([r.name, r.way, r.ms === undefined ? "" : `${r.ms} ms`, r.end, r.pages ? `${r.pages} pages` : "", r.held?.end ? `holds ${r.held.before}, ${r.held.start}, ${r.held.end} MB` : "", r.answer, r.wrote ? `LexLean wrote: ${r.wrote}` : ""].filter(Boolean).join(" | ")); };

/** The memory of every process this one started, in MB: the browser's, while one runs. Linux only. */
function browserHolds() {
  if (platform() !== "linux") return 0;
  const parents = new Map();
  for (const pid of readdirSync("/proc").filter((n) => /^\d+$/.test(n))) try { parents.set(pid, readFileSync(`/proc/${pid}/stat`, "utf8").replace(/^.*\) /s, "").split(" ")[1]); } catch { /* it has ended */ }
  const ours = (pid) => { for (let p = parents.get(pid); p && p !== "0"; p = parents.get(p)) if (p === String(process.pid)) return true; return false; };
  let kb = 0;
  for (const pid of parents.keys()) if (ours(pid)) try { kb += Number(/^Pss:\s+(\d+)/m.exec(readFileSync(`/proc/${pid}/smaps_rollup`, "utf8"))?.[1] ?? 0); } catch { /* it has ended, or is not ours to read */ }
  return Math.round(kb / 1024);
}

if (engine === "node") {
  globalThis.MARK = async (when) => { globalThis.HELD[when] = Math.round(process.memoryUsage().rss / 2 ** 20); };
  const asModule = (text) => import(`data:text/javascript;base64,${Buffer.from(text).toString("base64")}`);
  const { runWasi } = await asModule(host);
  const { measure } = await asModule(`${work}\nexport { measure };`);
  await measure({ runWasi, wasm, larger, models: models.map(([name, files]) => [name, new Map(files.map(([path, bytes]) => [path, new Uint8Array(bytes)]))]), rounds: ROUNDS, row });
} else {
  const worker = `import { runWasi } from "/host.mjs";${work}
const bytesOf = async (path) => new Uint8Array(await (await fetch(path)).arrayBuffer());
let go; onmessage = ({ data }) => go(data);
globalThis.MARK = async (when) => { const mb = new Promise((done) => { go = done; }); postMessage({ mark: when }); globalThis.HELD[when] = await mb; };
const raw = (text) => Uint8Array.from(atob(text), (c) => c.charCodeAt(0));
try {
  const models = (await (await fetch("/models.json")).json()).map(([name, files]) => [name, new Map(files.map(([path, text]) => [path, raw(text)]))]);
  await measure({ runWasi, wasm: await bytesOf("/lexlean.wasm"), larger: await bytesOf("/larger.wasm"), models, rounds: ${ROUNDS}, row: (line) => postMessage({ line }) });
  postMessage({ done: true });
} catch (error) { postMessage({ line: { name: "the page", way: "failed", end: String(error?.message ?? error) }, done: true }); }`;
  const served = {
    "/": ["text/html", "<!doctype html><title>compare</title>"], "/host.mjs": ["text/javascript", host], "/worker.mjs": ["text/javascript", worker],
    "/lexlean.wasm": ["application/wasm", wasm], "/larger.wasm": ["application/wasm", larger],
    "/models.json": ["application/json", JSON.stringify(models.map(([name, files]) => [name, files.map(([path, bytes]) => [path, bytes.toString("base64")])]))],
  };
  const server = createServer((request, response) => { const hit = served[request.url]; response.writeHead(hit ? 200 : 404, hit ? { "content-type": hit[0] } : {}); response.end(hit?.[1]); });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  const at = process.env.PLAYWRIGHT_MODULE ?? join(execSync("npm root -g", { encoding: "utf8" }).trim(), "playwright", "index.mjs");
  const playwright = await import(pathToFileURL(at).href);
  const browser = await playwright[engine].launch();
  console.log(`${engine} ${browser.version()}`);
  const page = await browser.newPage();
  await page.exposeFunction("row", (line) => row(line));
  await page.exposeFunction("holds", browserHolds);
  await page.goto(`http://localhost:${server.address().port}/`);
  await page.evaluate(() => new Promise((done, fail) => {
    const worker = new Worker("/worker.mjs", { type: "module" });
    let said = Promise.resolve(); // one line after another, and all of them before the end
    worker.onmessage = ({ data }) => { if (data.mark) { globalThis.holds().then((mb) => worker.postMessage(mb), fail); return; } said = said.then(() => data.line && globalThis.row(data.line)).then(() => { if (data.done) done(); }, fail); };
    worker.onerror = (event) => fail(new Error(event.message));
  }));
  await browser.close();
  server.close();
}
const faults = [];
for (const [name] of models) {
  const of = (way) => rows.filter((r) => r.name === name && r.way === way), both = [...of("pinned"), ...of("larger start")];
  if (of("pinned").length !== (name === "past" ? 1 : ROUNDS) || of("larger start").length !== of("pinned").length) faults.push(`${name}: a run is missing`);
  if (both.some((r) => r.end !== "exit 0")) faults.push(`${name}: a run did not end with exit 0`);
  if (new Set(both.map((r) => r.answer)).size !== 1) faults.push(`${name}: the answers differ`);
  if (name === "past" && both.some((r) => !(r.pages > 4096))) faults.push("past: it needs no more than 4,096 pages");
  const spoiled = of("spoiled on purpose");
  if (spoiled.length !== 1 || spoiled[0].end === "exit 0" || spoiled[0].answer === both[0]?.answer) faults.push(`${name}: the spoiled model is not seen`);
  if (SLOW && of("pinned").some((r) => !(r.ms > 10000))) faults.push(`${name}: the slow state did not show`);
  if (SLOW && name !== "past" && of("larger start").some((r) => !(r.ms < 5000))) faults.push(`${name}: the larger start is slow`);
}
if (rows.some((r) => r.way === "failed")) faults.push("the page failed");
console.log(faults.length ? `FAILED: ${faults.join("; ")}` : "as expected");
process.exit(faults.length ? 1 : 0);
