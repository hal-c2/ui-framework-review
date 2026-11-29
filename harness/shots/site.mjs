// Checks the results site, local or deployed: every page and every Run link, light and dark.
//
//   node harness/shots/site.mjs <url | site dir> [--out <dir>] [--narrow]
//
// A directory is served with harness/web/server.mjs. It opens index.html, results.html, every
// entry's page and every web build under run/<entry>/ in Chromium, in light and in dark, saves a
// screenshot of each to <out> (default: a directory of its own under TMPDIR), and fails when a
// page throws, a request fails, a table stays empty or a build shows nothing. --narrow uses a
// 390 px wide phone viewport, and also fails when a page scrolls sideways.
// PLAYWRIGHT_FROM and PLAYWRIGHT_BROWSERS_PATH as for web.mjs.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, "..", "..");
const require = createRequire(path.join(process.env.PLAYWRIGHT_FROM ?? path.join(repo, "harness", "web"), "package.json"));
const { chromium } = require("playwright");

const args = process.argv.slice(2);
const flag = (name) => { const i = args.indexOf(name); if (i < 0) return false; args.splice(i, 1); return true; };
const opt = (name, dflt) => { const i = args.indexOf(name); if (i < 0) return dflt; const v = args[i + 1]; args.splice(i, 2); return v; };
const narrow = flag("--narrow");
const out = path.resolve(opt("--out", mkdtempSync(path.join(os.tmpdir(), "site-check-"))));
let base = args[0] ?? "_site";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

let server = null;
if (existsSync(base) && statSync(base).isDirectory()) {
  const port = 8900 + Math.floor(Math.random() * 90);
  server = spawn(process.execPath, [path.join(repo, "harness", "web", "server.mjs"), path.resolve(base), String(port)], { stdio: "ignore" });
  base = `http://127.0.0.1:${port}/`;
  for (let i = 0; i < 100; i++) { try { await fetch(base); break; } catch { await sleep(50); } }
}
if (!base.endsWith("/")) base += "/";
mkdirSync(out, { recursive: true });

const { entries } = await (await fetch(base + "data/entries.json")).json();
const pages = [
  ["index", "", "table tbody tr"],
  ["results", "results.html", "table tbody tr"],
  // An entry with no picture (not built, or not run off-screen) says why on its page instead.
  ...entries.map((e) => [e.id, `${e.id}.html`, e.pictures?.length ? ".shots img" : "body"]),
  ...entries.filter((e) => e.kind === "web" && e.run !== false).map((e) => [`run-${e.id}`, `run/${e.id}/`, null]),
];
const viewport = narrow ? { width: 390, height: 844 } : { width: 1280, height: 800 };
const browser = await chromium.launch();
const problems = [];
for (const scheme of ["light", "dark"]) {
  const context = await browser.newContext({ viewport, colorScheme: scheme, deviceScaleFactor: 1 });
  for (const [name, url, must] of pages) {
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(String(e)));
    page.on("response", (r) => { if (r.status() >= 400) errors.push(`${r.status()} ${r.url()}`); });
    try {
      await page.goto(base + url, { waitUntil: "load", timeout: 30000 });
      if (must) await page.waitForSelector(must, { timeout: 15000 });
      await sleep(name.startsWith("run-") ? 2500 : 500);
      if (must) {
        const broken = await page.$$eval("img", (imgs) => imgs.filter((i) => i.complete && i.naturalWidth === 0 && i.loading !== "lazy").map((i) => i.src));
        errors.push(...broken.map((s) => `image did not load: ${s}`));
      } else {
        const text = await page.evaluate(() => document.body.innerText.trim().length);
        const canvas = await page.$$eval("canvas", (c) => c.length);
        if (!text && !canvas) errors.push("the build shows nothing");
      }
      if (narrow && must) {
        const wide = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
        if (wide > 0) errors.push(`scrolls sideways by ${wide} px`);
      }
      await page.screenshot({ path: path.join(out, `${name}-${scheme}${narrow ? "-narrow" : ""}.png`), fullPage: !!must });
    } catch (e) {
      errors.push(e.message.split("\n")[0]);
    }
    // A Dioxus build built for the root asks for its stylesheet there too; its page says so.
    // winit on the web (Slint, Iced) throws this on purpose to leave its start-up call; it is not a fault.
    const real = errors.filter((x) => !(name === "run-dioxus" && /\/assets\/main-[^/]*\.css$/.test(x) && !x.includes("/run/dioxus/")))
      .filter((x) => !x.includes("Using exceptions for control flow, don't mind me. This isn't actually an error!"));
    console.log(`${real.length ? "FAIL" : "ok  "} ${scheme} ${url || "index"}${real.length ? "\n       " + real.join("\n       ") : ""}`);
    if (real.length) problems.push(`${scheme} ${url}`);
    await page.close();
  }
  await context.close();
}
await browser.close();
server?.kill();
console.log(`screenshots in ${out}`);
if (problems.length) { console.error(`site.mjs: ${problems.length} page(s) failed`); process.exit(1); }
