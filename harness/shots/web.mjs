// Screenshots of the web entries, for the site, taken from the site itself.
//
//   python3 bin/site.py <site>            assemble the site first
//   node harness/shots/web.mjs <site> [entry,entry…] [--out <dir>] [--base <url>]
//
// It serves <site> with harness/web/server.mjs (unless --base names a running copy, such as the
// deployed site), opens run/<entry>/ in Chromium at 1280x800, light, and drives it with the
// session's own clicks (SPEC §9), as harness/shots/native.py does for the native entries:
//
//   row 0    [0.3594, 0.1500]   -> <out>/<entry>/light.png
//   settings [0.0859, 0.9550]   -> <out>/<entry>/settings-light.png
//   close    [0.6406, 0.6850]
//   theme    [0.9703, 0.0350]   -> <out>/<entry>/dark.png
//
// Because every build runs from run/<entry>/, a picture is also a check that it works under a
// sub-path. PLAYWRIGHT_BROWSERS_PATH names the browsers. --out defaults to screenshots/ in the repository.
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, "..", "..");
// Playwright as harness/web installed it (npm ci there), or from PLAYWRIGHT_FROM, a directory
// whose node_modules has it.
const require = createRequire(path.join(process.env.PLAYWRIGHT_FROM ?? path.join(repo, "harness", "web"), "package.json"));
const { chromium } = require("playwright");

const args = process.argv.slice(2);
const opt = (name, dflt) => { const i = args.indexOf(name); if (i < 0) return dflt; const v = args[i + 1]; args.splice(i, 2); return v; };
const out = path.resolve(opt("--out", path.join(repo, "screenshots")));
let base = opt("--base", null);
const site = path.resolve(args[0] ?? "_site");
const entries = JSON.parse(readFileSync(path.join(site, "data", "entries.json"), "utf8")).entries;
const names = args[1] ? args[1].split(",") : entries.filter((e) => e.kind === "web" && e.run !== false).map((e) => e.id);
const W = 1280, H = 800;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

let server = null;
if (!base) {
  const port = 8700 + Math.floor(Math.random() * 200);
  server = spawn(process.execPath, [path.join(repo, "harness", "web", "server.mjs"), site, String(port)], { stdio: "ignore" });
  base = `http://127.0.0.1:${port}/`;
  for (let i = 0; i < 100; i++) { try { await fetch(base); break; } catch { await sleep(50); } }
}
if (!base.endsWith("/")) base += "/";

// Waits until two screenshots 400 ms apart are the same (an animation or a load has finished).
async function still(page, limit = 15000) {
  const t0 = Date.now();
  let last = null;
  while (Date.now() - t0 < limit) {
    const buf = (await page.screenshot()).toString("base64");
    if (buf === last) return true;
    last = buf;
    await sleep(400);
  }
  return false;
}

// Mean grey level of the page, 0–255, the same test native.py makes.
async function luminance(page) {
  return page.evaluate(async (png) => {
    const img = new Image();
    img.src = "data:image/png;base64," + png;
    await img.decode();
    const c = new OffscreenCanvas(img.width, img.height);
    const g = c.getContext("2d");
    g.drawImage(img, 0, 0);
    const d = g.getImageData(0, 0, img.width, img.height).data;
    let s = 0, n = 0;
    for (let i = 0; i < d.length; i += 4 * 7) { s += d[i] + d[i + 1] + d[i + 2]; n += 3; }
    return s / n;
  }, (await page.screenshot()).toString("base64"));
}

// Whether the point (fx, fy) falls inside the element.
async function hits(locator, fx, fy) {
  const b = await locator.boundingBox();
  return b != null && fx * W >= b.x && fx * W <= b.x + b.width && fy * H >= b.y && fy * H <= b.y + b.height;
}

const browser = await chromium.launch();
const failed = [];
for (const name of names) {
  console.log(`== ${name}`);
  const context = await browser.newContext({ viewport: { width: W, height: H }, deviceScaleFactor: 1, locale: "en-US", reducedMotion: "no-preference", colorScheme: "light" });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("response", (r) => { if (r.status() >= 400) errors.push(`${r.status()} ${r.url()}`); });
  const save = async (shot) => {
    const dir = path.join(out, name);
    mkdirSync(dir, { recursive: true });
    const file = path.join(dir, shot + ".png");
    await page.screenshot({ path: file });
    console.log(`  ${file} (${Math.round(statSync(file).size / 1024)} KB)`);
  };
  const click = async (fx, fy) => { await page.mouse.click(fx * W, fy * H); await sleep(300); await still(page); };
  try {
    await page.goto(`${base}run/${name}/`, { waitUntil: "load", timeout: 30000 });
    await sleep(1000);
    await still(page, 30000);
    if ((await luminance(page)) < 110) { console.log("  starts dark: toggling to light first"); await click(0.9703, 0.035); await page.mouse.move(W - 5, H - 5); await still(page); }
    await click(0.3594, 0.15);
    await page.mouse.move(W - 5, H - 5);
    await still(page);
    await save("light");
    await click(0.0859, 0.955);
    await save("settings-light");
    // The dialog's Close button, where the session clicks it unless an entry put it elsewhere
    // (Declare's is right of that point): then the button itself, found by its name, or, on a
    // canvas where it has no name, at the entry's close_at.
    const entry = entries.find((e) => e.id === name) ?? {};
    const close = page.getByRole("button", { name: /^close$/i });
    if (entry.close_at) await page.mouse.click(entry.close_at[0] * W, entry.close_at[1] * H);
    else if (await close.count() === 1 && !(await hits(close, 0.6406, 0.685))) await close.click();
    else await page.mouse.click(0.6406 * W, 0.685 * H);
    await sleep(300);
    await still(page);
    await click(0.9703, 0.035);
    await page.mouse.move(W - 5, H - 5);
    await still(page);
    await save("dark");
    if ((await luminance(page)) >= 110) throw new Error("dark.png is not dark");
    if (errors.length) console.log("  errors:\n    " + errors.join("\n    "));
  } catch (e) {
    console.log(`  failed: ${e.message}`);
    if (errors.length) console.log("  errors:\n    " + errors.join("\n    "));
    failed.push(name);
  }
  await context.close();
}
await browser.close();
server?.kill();
if (failed.length) { console.error(`web.mjs: no pictures of ${failed.join(", ")}`); process.exit(1); }
