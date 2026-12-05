// The page's own fetchStore (index.html, from `const folders` up to the start-up function), run
// with a fake file system whose second write fails half way: the attempt must close every stream
// it opened and remove what it wrote, and call storeFailed, so the list offers Retry; and a retry
// with a working file system must then install the whole store and call storeArrived once.
// The fake keeps Emscripten's stream API (open, write, close) and its writeFile as the packaged
// inbox.js has it: open, write, then close, so a write that throws leaves that stream open.
//   node qt-wasm/store-write-check.mjs [index.html]
import fs from "node:fs";
import path from "node:path";
import vm from "node:vm";

const page = process.argv[2] ?? path.join(path.dirname(new URL(import.meta.url).pathname), "index.html");
const html = fs.readFileSync(page, "utf8");
const from = html.indexOf("const folders");
const to = html.indexOf("(async () => {", from);
if (from < 0 || to < 0) throw new Error(`${page}: no fetchStore section`);

const files = new Map();
const open = new Set(); // streams opened and not yet closed
let failOnWrite = 2;
let writes = 0;
const calls = [];
const FS = {
  open(p, flags) {
    if (flags !== "w") throw new Error(`FS error: flags ${flags}`);
    files.set(p, new Uint8Array(0));
    const stream = { path: p };
    open.add(stream);
    return stream;
  },
  write(stream, bytes, offset, length) {
    if (!open.has(stream)) throw new Error("FS error: closed stream");
    writes += 1;
    if (writes === failOnWrite) {
      files.set(stream.path, bytes.subarray(offset, offset + 1)); // half written, then the heap cannot grow
      throw new Error("FS error: out of memory");
    }
    files.set(stream.path, bytes.subarray(offset, offset + length));
    return length;
  },
  close(stream) {
    if (!open.delete(stream)) throw new Error("FS error: closed twice");
  },
  writeFile(p, bytes) {
    const stream = FS.open(p, "w");
    FS.write(stream, bytes, 0, bytes.byteLength);
    FS.close(stream);
  },
  unlink(p) {
    if (!files.delete(p)) throw new Error(`FS error: no ${p}`);
  },
};
const app = {
  FS,
  storeArrived: () => calls.push("storeArrived"),
  storeFailed: (why) => calls.push(`storeFailed: ${why}`),
};
const fetch = async (url) => ({ ok: true, status: 200, arrayBuffer: async () => new TextEncoder().encode(url).buffer });
const context = vm.createContext({ fetch, AbortController, console: { error() {} }, TextEncoder, Uint8Array, Error, String, Promise });
vm.runInContext(html.slice(from, to), context, { filename: page });
context.fake = app;
vm.runInContext("app = fake", context);

let ok = true;
const expect = (what, good) => {
  console.log(`${good ? "ok" : "FAIL"}: ${what}`);
  if (!good) ok = false;
};
// A rejection here is what the page would only log: nothing tells the app.
await vm.runInContext("fetchStore()", context).catch((e) => calls.push(`rejected: ${e.message}`));
expect(`a failed write calls storeFailed (${JSON.stringify(calls)})`, calls.length === 1 && calls[0].startsWith("storeFailed"));
expect(`a failed write leaves no file behind (${[...files.keys()]})`, files.size === 0);
expect(`a failed write leaves no stream open (${[...open].map((s) => s.path)})`, open.size === 0);

calls.length = 0;
failOnWrite = 0;
await vm.runInContext("fetchStore()", context);
expect(`Retry calls storeArrived once (${JSON.stringify(calls)})`, calls.length === 1 && calls[0] === "storeArrived");
expect(`Retry installs every folder and flags.json (${files.size})`, files.size === 5);
expect(`Retry leaves no stream open (${open.size})`, open.size === 0);

console.log(ok ? "store-write: ok" : "store-write: FAIL");
process.exit(ok ? 0 : 1);
