// Does LexLean start and answer right in a browser, by itself and again and again in one page? One check is one
// `lexlean snapshot --all`, on prism-code's own WASI host, with no second try. Usage:
//   node alone.mjs <webkit|chromium|firefox> <prism-code package folder> <pinned file> <file under test> <way> <name=model folder>...
// The ways:
//   fresh          5 checks of each model, each in a browser of its own
//   in-a-row       3 browsers, in each 10 checks in one page and one worker, the models taking turns
//   new-worker     the same, with a new worker for each check
//   two-tabs       3 browsers, in each 5 rounds of two checks at once, one in each of two tabs. Each tab waits until the
//                  other has its memory too, so both memories are held at the same time
// Before each, two things are shown: the pinned file takes over 10 s on the first model, so WebKit's fast memories are
// off; and a model without its settings file is not counted as right. Ends with 0 only if every check starts and
// answers right.
import { createHash } from "node:crypto";
import { execSync } from "node:child_process";
import { readFileSync, readdirSync } from "node:fs";
import { createServer } from "node:http";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";

const RIGHT = { main: "cbdbfd106d2f09e1", pr449: "3e84dd13f927629f" }; // Node's answer with the pinned file
const [engine, pkg, pinnedPath, testPath, way, ...named] = process.argv.slice(2);
if (!["fresh", "in-a-row", "new-worker", "two-tabs"].includes(way) || named.length === 0) throw new Error("see the usage");
const load = (path) => { const bytes = readFileSync(path); return bytes[0] === 0x1f ? gunzipSync(bytes) : bytes; };
const SKIPPED = new Set([".lexlean", ".lake", ".prism", ".git", "target", "node_modules"]);
const filesOf = (dir, rel = "") => readdirSync(join(dir, rel), { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? (SKIPPED.has(e.name) ? [] : filesOf(dir, `${rel}/${e.name}`)) : e.isFile() ? [[`${rel}/${e.name}`, readFileSync(join(dir, rel, e.name)).toString("base64")]] : []));
const models = Object.fromEntries(named.map((one) => { const cut = one.indexOf("="); return [one.slice(0, cut), filesOf(one.slice(cut + 1))]; }));
const names = Object.keys(models);
if (names.some((name) => !RIGHT[name])) throw new Error("a model with no known answer");

const worker = `import { runWasi } from "/host.mjs";
let memory = null, module = null, waiting = 0, met = false; const models = {}, instantiate = WebAssembly.instantiate;
WebAssembly.instantiate = async (...given) => { const made = await instantiate(...given); memory = made.exports.memory; if (waiting) { met = await both(waiting); waiting = 0; } return made; };
const other = new BroadcastChannel("tabs"), seen = new Set(), me = Math.random();
other.onmessage = ({ data }) => { if (data.from !== me) seen.add(data.round); };
/** Says that this tab has its memory (or could not get it), and waits until the other tab has said so too. */
const both = async (round) => {
  const until = performance.now() + 120000;
  while (!seen.has(round) && performance.now() < until) { other.postMessage({ from: me, round }); await new Promise((next) => setTimeout(next, 20)); }
  other.postMessage({ from: me, round });
  return seen.has(round);
};
onmessage = async ({ data: { file, model, spoiled, pair } }) => {
  const said = { started: false }; waiting = pair ?? 0; met = false;
  try {
    module ??= await WebAssembly.compile(await (await fetch(file)).arrayBuffer());
    models[model] ??= await (await fetch("/model/" + model)).json();
    const files = new Map(models[model].map(([path, text]) => [path, Uint8Array.from(atob(text), (c) => c.charCodeAt(0))]));
    if (spoiled) files.delete("/lexlean.toml");
    const from = performance.now();
    try {
      const r = await runWasi(module, { files, args: ["snapshot", "--all"] });
      said.exit = r.exit; said.wrote = new TextDecoder().decode(r.stderr).slice(0, 200);
      said.answer = [...new Uint8Array(await crypto.subtle.digest("SHA-256", r.stdout))].map((b) => b.toString(16).padStart(2, "0")).join("").slice(0, 16);
    } finally { said.ms = Math.round(performance.now() - from); }
  } catch (error) { said.error = String(error?.message ?? error).slice(0, 200); }
  if (waiting) { const round = waiting; waiting = 0; met = await both(round); }
  said.met = met;
  if (memory) { said.started = true; said.pages = memory.buffer.byteLength / 65536; memory = null; }
  postMessage(said);
};`;
const served = { "/": ["text/html", "<!doctype html><title>alone</title>"], "/host.mjs": ["text/javascript", readFileSync(join(pkg, "src/journey/wasi-memory.mjs"))], "/worker.mjs": ["text/javascript", worker], "/pinned.wasm": ["application/wasm", load(pinnedPath)], "/test.wasm": ["application/wasm", load(testPath)] };
for (const name of names) served[`/model/${name}`] = ["application/json", JSON.stringify(models[name])];
const server = createServer((request, response) => { const hit = served[request.url]; response.writeHead(hit ? 200 : 404, hit ? { "content-type": hit[0] } : {}); response.end(hit?.[1]); });
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const playwright = await import(pathToFileURL(process.env.PLAYWRIGHT_MODULE ?? join(execSync("npm root -g", { encoding: "utf8" }).trim(), "playwright", "index.mjs")).href);

/** The memory of every process this one started, in MB. Linux only. */
function holds() {
  if (process.platform !== "linux") return 0;
  const parents = new Map(); let kb = 0;
  for (const pid of readdirSync("/proc").filter((n) => /^\d+$/.test(n))) try { parents.set(pid, readFileSync(`/proc/${pid}/stat`, "utf8").replace(/^.*\) /s, "").split(" ")[1]); } catch { /* ended */ }
  const ours = (pid) => { for (let p = parents.get(pid); p && p !== "0"; p = parents.get(p)) if (p === String(process.pid)) return true; return false; };
  for (const pid of parents.keys()) if (ours(pid)) try { kb += Number(/^Pss:\s+(\d+)/m.exec(readFileSync(`/proc/${pid}/smaps_rollup`, "utf8"))?.[1] ?? 0); } catch { /* ended */ }
  return Math.round(kb / 1024);
}
/** A page in a browser of its own, given as `check(file, model, options)`. */
async function inBrowser(use, tabs = 1) {
  const browser = await playwright[engine].launch();
  try {
    const context = await browser.newContext(), pages = [];
    for (let i = 0; i < tabs; i += 1) { const page = await context.newPage(); page.setDefaultTimeout(0); await page.goto(`http://localhost:${server.address().port}/`); pages.push(page); }
    return await use(async (file, model, { spoiled = false, newWorker = false, tab = 0, pair = 0 } = {}) => {
      const page = pages[tab];
      const before = holds();
      const said = await page.evaluate(({ newWorker, ...asked }) => new Promise((done) => {
        if (newWorker) { globalThis.kept?.terminate(); globalThis.kept = null; }
        const worker = globalThis.kept ??= new Worker("/worker.mjs", { type: "module" });
        const limit = setTimeout(() => done({ error: "no answer in 10 minutes" }), 600000);
        const end = (said) => { clearTimeout(limit); done(said); };
        worker.onmessage = ({ data }) => end(data); worker.onerror = (event) => end({ error: `the worker failed: ${event.message}` });
        worker.postMessage(asked);
      }), { file, model, spoiled, newWorker, pair }).catch((error) => ({ error: `the page failed: ${String(error.message).slice(0, 200)}` }));
      return { ...said, before, after: holds(), right: said.exit === 0 && said.answer === RIGHT[model] };
    });
  } finally { await browser.close().catch(() => {}); }
}
const all = [];
const say = (label, r) => console.log([label, r.started ? "started" : "DID NOT START", r.right ? "right" : "NOT RIGHT", r.ms === undefined ? "" : `${(r.ms / 1000).toFixed(2)} s`, r.pages ? `${r.pages} pages` : "", `browser holds ${r.before}, then ${r.after} MB`, r.error ?? "", r.exit ? `exit ${r.exit}: ${r.wrote.replace(/\s+/g, " ")}` : ""].filter(Boolean).join(" | "));
const count = (label, r) => { say(label, r); all.push(r); };

const slow = await inBrowser((check) => check("/pinned.wasm", names[0])); say("shown first: the pinned file", slow);
const spoiled = await inBrowser((check) => check("/test.wasm", names[0], { spoiled: true })); say("shown first: a spoiled model", spoiled);
const shown = slow.right && slow.ms > 10000 && spoiled.started && !spoiled.right;
let wanted, apart = 0;
if (way === "fresh") {
  wanted = names.length * 5;
  for (const name of names) for (let i = 1; i <= 5; i += 1) count(`${name}, browser ${i}`, await inBrowser((check) => check("/test.wasm", name)));
} else if (way === "two-tabs") {
  wanted = 30;
  for (let b = 1; b <= 3; b += 1) await inBrowser(async (check) => {
    for (let i = 1; i <= 5; i += 1) {
      const asked = [names.at(-1), i % 2 ? names.at(-1) : names[0]];
      const answers = await Promise.all(asked.map((name, tab) => check("/test.wasm", name, { tab, pair: i })));
      answers.forEach((r, tab) => { count(`browser ${b}, round ${i}, tab ${tab + 1}, ${asked[tab]}`, r); if (!r.met || !r.started) apart += 1; });
    }
  }, 2);
  console.log(apart ? `${apart} checks did not hold their memory beside the other tab's` : "in every round both tabs held their memory at the same time");
} else {
  wanted = 30;
  for (let b = 1; b <= 3; b += 1) await inBrowser(async (check) => {
    const row = [];
    for (let i = 0; i < 10; i += 1) { const r = await check("/test.wasm", names[i % names.length], { newWorker: way === "new-worker" }); count(`browser ${b}, check ${i + 1}, ${names[i % names.length]}`, r); row.push(r); }
    for (const [k, name] of names.entries()) { const own = row.filter((_, i) => i % names.length === k), [a, z] = [own[0], own.at(-1)]; console.log(`browser ${b}, ${name}, first against last: ${(a.ms / 1000).toFixed(2)} and ${(z.ms / 1000).toFixed(2)} s; browser then held ${a.after} and ${z.after} MB`); }
  });
}
server.close();
const right = all.filter((r) => r.started && r.right).length;
console.log(`${way}: ${right} of ${wanted} started and answered right; the slow state and the spoiled model were ${shown ? "shown" : "NOT SHOWN"}`);
process.exit(shown && apart === 0 && all.length === wanted && right === wanted ? 0 : 1);
