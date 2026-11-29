// Runs the wasm build of the qt entry's search check in headless Chromium and prints its lines.
//   node qt-wasm/check/searchcheck.mjs <check dir> small|large <store> <port>
// <check dir> holds searchcheck.js/.wasm, qtloader.js, index.html and search-cases.json (check.sh
// puts them there). It is served by harness/web/server.mjs with the store at /store/, as the app is.
// Exit 0 only when every case and the folder summary agree with corpus/search.py's.
import { spawn } from "node:child_process";
import path from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT || "playwright");
const here = path.dirname(fileURLToPath(import.meta.url));
const [dir, set, store, port = "8831"] = process.argv.slice(2);
if (!dir || !set || !store) {
  console.error("usage: searchcheck.mjs <check dir> small|large <store> [port]");
  process.exit(2);
}
const server = spawn(process.execPath, [path.join(here, "../../harness/web/server.mjs"), dir, port, "--store", store],
  { stdio: ["ignore", "pipe", "inherit"] });
await new Promise((ok) => server.stdout.once("data", ok));

const browser = await chromium.launch();
let code = 1;
try {
  const page = await browser.newPage();
  const done = new Promise((ok, fail) => {
    page.on("console", (m) => {
      const t = m.text();
      console.log(t);
      const end = t.match(new RegExp(`^${set}: (\\d+)/(\\d+) cases agree, summary (\\w+)`));
      if (end) ok(end[1] === end[2] && end[3] === "agrees" ? 0 : 1);
      if (/^searchcheck (failed|exited)/.test(t)) ok(1);
    });
    page.on("pageerror", (e) => fail(e));
  });
  await page.goto(`http://127.0.0.1:${port}/?set=${set}`);
  code = await Promise.race([done, new Promise((ok) => setTimeout(() => ok(124), 300_000))]);
  if (code === 124) console.log("searchcheck: no result within 300 s");
} finally {
  await browser.close();
  server.kill();
}
process.exit(code);
