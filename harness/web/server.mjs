// A static server for the production builds: gzip for every compressible
// file, as a real deployment would serve them, so transfer size means the
// same thing for every framework. node server.mjs <dir> <port> [--isolate]
// --isolate adds COOP/COEP, so the page is cross-origin isolated (SharedArrayBuffer, threads):
// Flutter's skwasm renderer runs multi-threaded only then. Off unless asked.
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

const [dir, port = "8700", flag] = process.argv.slice(2);
const isolate = flag === "--isolate";
const root = path.resolve(dir);
const types = {
  ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".mjs": "text/javascript",
  ".css": "text/css", ".json": "application/json", ".wasm": "application/wasm",
  ".png": "image/png", ".svg": "image/svg+xml", ".woff2": "font/woff2", ".woff": "font/woff",
  ".ttf": "font/ttf", ".otf": "font/otf", ".ico": "image/x-icon", ".txt": "text/plain", ".map": "application/json",
};
const packed = new Set([".html", ".js", ".mjs", ".css", ".json", ".wasm", ".svg", ".txt", ".ttf", ".otf", ".map"]);
const cache = new Map();

http.createServer((req, res) => {
  let p = decodeURIComponent(new URL(req.url, "http://x").pathname);
  let file = path.join(root, p);
  if (!file.startsWith(root)) { res.writeHead(403).end(); return; }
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
}).listen(Number(port), "127.0.0.1", () => console.log(`serving ${root} on http://127.0.0.1:${port}/${isolate ? " (cross-origin isolated)" : ""}`));
