// A static server for the production builds: gzip for every compressible
// file, as a real deployment would serve them, so transfer size means the
// same thing for every framework. node server.mjs <dir> <port> [--isolate] [--store <mail store>]
// --store serves a mail store (corpus/generate.py's output) at /store/, beside the page, the
// same for every entry (SPEC §1): store/<Folder>.mbox, store/flags.json, store/remote/<name>.
// --isolate adds COOP/COEP, so the page is cross-origin isolated (SharedArrayBuffer, threads):
// Flutter's skwasm renderer runs multi-threaded only then. Off unless asked.
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

const argv = process.argv.slice(2);
const flagAt = (name) => argv.indexOf(name);
const isolate = flagAt("--isolate") >= 0;
const storeAt = flagAt("--store");
const store = storeAt >= 0 ? path.resolve(argv[storeAt + 1]) : null;
const [dir, port = "8700"] = argv.filter((a, i) => !a.startsWith("--") && (storeAt < 0 || i !== storeAt + 1));
const root = path.resolve(dir);
const types = {
  ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".mjs": "text/javascript",
  ".css": "text/css", ".json": "application/json", ".wasm": "application/wasm",
  ".png": "image/png", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".woff": "font/woff",
  ".ttf": "font/ttf", ".otf": "font/otf", ".ico": "image/x-icon", ".txt": "text/plain", ".map": "application/json",
  ".mbox": "application/mbox", ".jpg": "image/jpeg",
};
const packed = new Set([".html", ".js", ".mjs", ".css", ".json", ".wasm", ".svg", ".txt", ".ttf", ".otf", ".map", ".mbox"]);
const cache = new Map();

http.createServer((req, res) => {
  let p = decodeURIComponent(new URL(req.url, "http://x").pathname);
  // /store/… and <any sub-path>/store/… (a page served under run/<entry>/ asks relative to itself).
  const at = store ? p.indexOf("/store/") : -1;
  const base = at >= 0 ? store : root;
  let file = at >= 0 ? path.join(store, p.slice(at + "/store/".length)) : path.join(root, p);
  if (!file.startsWith(base)) { res.writeHead(403).end(); return; }
  try {
    if (fs.statSync(file).isDirectory()) file = path.join(file, "index.html");
  } catch {
    // A single-page app's routes all serve its index.
    file = path.extname(p) ? file : path.join(root, "index.html");
  }
  fs.readFile(file, (err, body) => {
    if (err) { res.writeHead(404).end(); return; }
    const ext = path.extname(file);
    const headers = { "content-type": types[ext] || "application/octet-stream", "cache-control": "no-store" };
    if (isolate) Object.assign(headers, { "cross-origin-opener-policy": "same-origin", "cross-origin-embedder-policy": "require-corp" });
    if (packed.has(ext) && /\bgzip\b/.test(req.headers["accept-encoding"] || "")) {
      // Keyed on the bytes too: a rebuilt dist keeps its paths (index.html), and must not get the old body.
      let hit = cache.get(file);
      if (!hit || !hit.body.equals(body)) { hit = { body, gz: zlib.gzipSync(body, { level: 6 }) }; cache.set(file, hit); }
      const gz = hit.gz;
      headers["content-encoding"] = "gzip";
      res.writeHead(200, headers).end(gz);
    } else {
      res.writeHead(200, headers).end(body);
    }
  });
}).listen(Number(port), "127.0.0.1", () => console.log(`serving ${root} on http://127.0.0.1:${port}/${isolate ? " (cross-origin isolated)" : ""}${store ? `, ${store} at /store/` : ""}`));
