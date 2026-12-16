// Publishes what the model prints, each object under its BLAKE3 kappa. It decides nothing: the model names every
// request ('M000'), answers each, and prints the page; this file only hashes and writes bytes.
// Usage: node tools/publish.mjs <prism-code package dir> <holo> <out dir>
import { readFile, writeFile, mkdir, cp } from 'node:fs/promises';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const [pkg, holoPath, out] = process.argv.slice(2);
const { loadArchive } = await import(pathToFileURL(join(pkg, 'src/index.mjs')).href);
const { blake3Hex } = await import(pathToFileURL(join(pkg, 'src/blake3.mjs')).href);
const holo = await readFile(holoPath);
const app = await loadArchive(holo);
const ask = async (request) => new Uint8Array(await app.dispatch(new TextEncoder().encode(request)));
await mkdir(join(out, 'kappa'), { recursive: true });
const put = async (bytes) => { const k = blake3Hex(bytes); await writeFile(join(out, 'kappa', k), bytes); return k; };
const timings = {};
const manifest = {};
for (const request of new TextDecoder().decode(await ask('M000')).split('\n')) {
  const begun = performance.now();
  const bytes = await ask(request);
  timings[request] = Math.round(performance.now() - begun);
  manifest[request] = await put(bytes);
}
const manifestKappa = await put(new TextEncoder().encode(JSON.stringify(manifest)));
const hostKappa = await put(await ask('H000'));
const page = await ask('X' + hostKappa + manifestKappa);
await writeFile(join(out, 'index.html'), page);
await put(page);
await writeFile(join(out, 'app.holo'), holo);
await cp(join(pkg, 'src'), join(out, 'prism'), { recursive: true });
console.log(JSON.stringify({ hostKappa, manifestKappa, objects: Object.keys(manifest).length + 3, timings }, null, 1));
