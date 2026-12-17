// What prism-code says when an engine refuses LexLean more memory in the middle of a model that needs more than its start.
// Usage: node middle.mjs <node|webkit|chromium|firefox> <prism-code folder> <model folder>
// Nothing is acted: LexLean's memory is given a real maximum, so the engine itself refuses to grow it. The code under
// test is the package's own lexlean-core.mjs. For `snapshot` and for `check`:
//   no maximum                        the same bytes as Node's, and the memory went past the start
//   a maximum above what it needs     the same answer again, so the maximum alone changes nothing
//   three maxima below what it needs  lexlean.wasm-memory, from one run of LexLean, and no verdict
// `snapshot` must need more than the start, or the run fails. `check` may need less; then it can't be refused in the
// middle, the run says so, and only its answers are held.
import { createHash } from "node:crypto";
import { execSync } from "node:child_process";
import { readFileSync, readdirSync } from "node:fs";
import { createServer } from "node:http";
import { join, normalize } from "node:path";
import { pathToFileURL } from "node:url";
import { gunzipSync } from "node:zlib";

const PINNED = "8f5b213ee36dd90d74191512ffd6d8e5194b27e5fcef30414ac989798c87b1e5", START = 4096;
const [engine, pkg, folder] = process.argv.slice(2);
if (!["node", "webkit", "chromium", "firefox"].includes(engine) || !folder) throw new Error("usage: <node|webkit|chromium|firefox> <prism-code folder> <model folder>");
const lexlean = gunzipSync(readFileSync(join(pkg, "wasm/pinned/96/290baea346f309cc243dd1f65a90d5504929a83b307077a6423973ca6b288a")));
if (createHash("sha256").update(lexlean).digest("hex") !== PINNED) throw new Error("not the larger-start LexLean");
const SKIPPED = new Set([".lexlean", ".lake", ".prism", ".git"]);
const filesOf = (dir, rel = "") => readdirSync(join(dir, rel), { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? (SKIPPED.has(e.name) ? [] : filesOf(dir, `${rel}/${e.name}`)) : e.isFile() ? [[`${rel}/${e.name}`, readFileSync(join(dir, rel, e.name)).toString("base64")]] : []));
const model = filesOf(folder);

// Runs in Node and in a worker: plain text, with the package's lexleanRun given.
const WORK = `
const START = ${START};
/** The bytes with the memory section's maximum set to \`pages\`; its start stays. */
function capped(bytes, pages) {
  const leb = (p) => { let n = 0, by = 1, b; do { b = bytes[p++]; n += (b & 127) * by; by *= 128; } while (b & 128); return [n, p]; };
  const enc = (n) => { const out = []; do { const low = n % 128; n = Math.floor(n / 128); out.push(n ? low | 128 : low); } while (n); return out; };
  for (let p = 8; p < bytes.length;) {
    const [size, body] = leb(p + 1);
    if (bytes[p] === 5) {
      const [start] = leb(leb(body)[1] + 1);
      if (start !== START || pages < start) throw new Error("a start of " + start + " pages cannot be capped at " + pages);
      const limits = [1, 1, ...enc(start), ...enc(pages)], section = [5, ...enc(limits.length), ...limits];
      const out = new Uint8Array(p + section.length + bytes.length - body - size);
      out.set(bytes.subarray(0, p)); out.set(section, p); out.set(bytes.subarray(body + size), p + section.length);
      return out;
    }
    p = body + size;
  }
  throw new Error("no memory section");
}
async function measure(lexleanRun, bytes, model, row) {
  const files = new Map(model.map(([path, text]) => [path, Uint8Array.from(atob(text), (c) => c.charCodeAt(0))]));
  const real = WebAssembly.instantiate.bind(WebAssembly); let made = [];
  WebAssembly.instantiate = async (...given) => { const it = await real(...given); if (it.exports?._start) made.push(it); return it; };
  const hex = async (b) => [...new Uint8Array(await crypto.subtle.digest("SHA-256", b))].map((x) => x.toString(16).padStart(2, "0")).join("").slice(0, 16);
  async function once(args, what, cap) {
    made = [];
    const at = performance.now(), module = await WebAssembly.compile(cap ? capped(bytes, cap) : bytes), said = { verb: args.at(-2), what, cap: cap ?? null };
    try { const r = await lexleanRun(module, files, args); Object.assign(said, { exit: r.exit, answer: await hex(r.stdout), retried: r.retried }); }
    catch (error) { Object.assign(said, { code: error?.code ?? null, message: String(error?.message ?? error).slice(0, 160) }); }
    Object.assign(said, { runs: made.length, pages: Math.max(0, ...made.map((i) => i.exports.memory.buffer.byteLength / 65536)), ms: Math.round(performance.now() - at) });
    made = []; await row(said); return said;
  }
  for (const args of [["snapshot", "--all"], ["--diagnostic-format", "json", "check", "--all"]]) {
    const { pages: need } = await once(args, "free");
    await once(args, "above", need + 64);
    if (need > START + 400) for (const cap of [START + 100, Math.round((START + need) / 2), need - 200]) await once(args, "below", cap);
  }
}`;
const rows = [];
const row = (r) => { rows.push(r); console.log(JSON.stringify(r)); };
async function inNode(report) {
  const { lexleanRun } = await import(pathToFileURL(join(pkg, "src/journey/lexlean-core.mjs")).href);
  const { measure } = await import(`data:text/javascript;base64,${Buffer.from(`${WORK}\nexport { measure };`).toString("base64")}`);
  await measure(lexleanRun, new Uint8Array(lexlean), model, report);
}
const expected = [];
if (engine === "node") { await inNode(row); expected.push(...rows); } else {
  // Node's answers first, in this job, to hold the browser's against.
  await inNode((r) => { expected.push(r); });
  const worker = `import { lexleanRun } from "/package/src/journey/lexlean-core.mjs";${WORK}
try { await measure(lexleanRun, new Uint8Array(await (await fetch("/lexlean.wasm")).arrayBuffer()), await (await fetch("/model.json")).json(), (line) => postMessage({ line })); postMessage({ done: true }); }
catch (error) { postMessage({ failed: String(error?.message ?? error) }); }`;
  const fixed = { "/": ["text/html", "<!doctype html><title>middle</title>"], "/worker.mjs": ["text/javascript", worker], "/lexlean.wasm": ["application/wasm", lexlean], "/model.json": ["application/json", JSON.stringify(model)] };
  const server = createServer((q, s) => {
    let hit = fixed[q.url];
    if (!hit && /^\/package\/src\/[\w/.-]+\.mjs$/.test(q.url) && !q.url.includes("..")) try { hit = ["text/javascript", readFileSync(normalize(join(pkg, q.url.slice(9))))]; } catch { /* not there */ }
    s.writeHead(hit ? 200 : 404, hit ? { "content-type": hit[0] } : {}); s.end(hit?.[1]);
  });
  await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
  const at = process.env.PLAYWRIGHT_MODULE ?? join(execSync("npm root -g", { encoding: "utf8" }).trim(), "playwright", "index.mjs");
  const browser = await (await import(pathToFileURL(at).href))[engine].launch();
  console.log(`${engine} ${browser.version()}`);
  try {
    const page = await browser.newPage();
    await page.exposeFunction("row", row);
    await page.goto(`http://localhost:${server.address().port}/`);
    await page.evaluate(() => new Promise((done, fail) => {
      const w = new Worker("/worker.mjs", { type: "module" }); let said = Promise.resolve();
      w.onmessage = ({ data }) => { said = said.then(async () => { if (data.line) await globalThis.row(data.line); if (data.failed) fail(new Error(data.failed)); if (data.done) done(); }); };
      w.onerror = (event) => fail(new Error(event.message || "the worker did not start"));
    }));
  } finally { await browser.close(); server.close(); }
}
const faults = [];
for (const verb of ["snapshot", "check"]) {
  const of = (what, list = rows) => list.filter((r) => r.verb === verb && r.what === what);
  const [free] = of("free"), [node] = of("free", expected), [above] = of("above"), below = of("below");
  if (!free || free.exit !== 0 || (verb === "snapshot" && !(free.pages > START + 400))) { faults.push(`${verb}: no right answer, or not past the start`); continue; }
  if (!node || free.answer !== node.answer) faults.push(`${verb}: not Node's answer`);
  if (above?.exit !== 0 || above.answer !== free.answer) faults.push(`${verb}: a maximum it does not reach changed the answer`);
  if (free.pages <= START + 400) console.log(`${verb}: needs ${free.pages} pages, so no refusal in the middle was tried`);
  else if (below.length !== 3) faults.push(`${verb}: ${below.length} refusals tried, not 3`);
  for (const r of below) if (r.code !== "lexlean.wasm-memory" || r.runs !== 1 || "exit" in r) faults.push(`${verb} at ${r.cap} pages: ${r.code ?? `exit ${r.exit}`}, ${r.runs} runs`);
}
console.log(faults.length ? `FAILED: ${faults.join("; ")}` : "as expected");
process.exit(faults.length ? 1 : 0);
