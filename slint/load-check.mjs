// The web build tells a store it could not read from a store with no mail (PR #20 review).
//   node slint/load-check.mjs [dist, default builds/slint-wasm] [port, default 8893]
// Serves the dist with harness/web/server.mjs twice: once with Inbox.mbox missing (HTTP 404) and
// once with all four mbox files empty (HTTP 200, no flags.json, which is optional). Headless
// Chromium opens each; the window is a canvas, so its text is read from a screenshot with
// tesseract. The first must say "Could not read the mail" and the second "No conversations match",
// each without the other's text. Each case reads the canvas only after the store worker has
// answered, so the empty list the window starts with cannot pass for an empty store; a worker that
// never answers within 30 s fails the case. Needs harness/web's `npm ci`, Chromium (PLAYWRIGHT_BROWSERS_PATH)
// and tesseract with English data. Run it off-screen; Chromium loads only from 127.0.0.1.
// Exit 0 when both cases read as expected.
import { spawn, execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, "..");
const require = createRequire(import.meta.url);
// PLAYWRIGHT may name the package relative to where the check is run from.
const { chromium } = require(path.resolve(process.env.PLAYWRIGHT || path.join(repo, "harness/web/node_modules/playwright")));

const dist = path.resolve(process.argv[2] || path.join(repo, "builds/slint-wasm"));
const port = Number(process.argv[3] || 8893);
const folders = ["Inbox", "Sent", "Archive", "Drafts"];
const failed = "Could not read the mail";
const empty = "No conversations match";

const work = fs.mkdtempSync(path.join(os.tmpdir(), "slint-load-check-"));
function store(name, files) {
  const dir = path.join(work, name);
  fs.mkdirSync(dir);
  for (const f of files) fs.writeFileSync(path.join(dir, `${f}.mbox`), "");
  return dir;
}
const cases = [
  { name: "Inbox.mbox answers 404", store: store("missing", folders.slice(1)), want: failed, not: empty },
  { name: "every mbox answers an empty 200", store: store("empty", folders), want: empty, not: failed },
];

// Words only, lower case: tesseract's line breaks and stray marks do not decide a case.
const words = (s) => s.toLowerCase().replace(/[^a-z]+/g, " ").trim();

async function serve(storeDir, at) {
  const server = spawn(process.execPath, [path.join(repo, "harness/web/server.mjs"), dist, String(at), "--store", storeDir], {
    stdio: ["ignore", "pipe", "inherit"],
  });
  await new Promise((resolve, reject) => {
    server.stdout.on("data", (d) => d.toString().includes("serving") && resolve());
    server.on("exit", (code) => reject(new Error(`server.mjs exited ${code}`)));
  });
  return server;
}

const browser = await chromium.launch();
let ok = true;
try {
  for (const [i, c] of cases.entries()) {
    const server = await serve(c.store, port + i);
    try {
      // Twice the pixels per point, so tesseract reads the 13 px list text.
      const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 2 });
      // Every worker the page starts marks the page when it posts or fails, before the app sees it.
      await page.addInitScript(() => {
        const Base = window.Worker;
        window.Worker = class extends Base {
          constructor(...args) {
            super(...args);
            const done = () => (window.__storeReplied = true);
            this.addEventListener("message", done);
            this.addEventListener("error", done);
          }
        };
      });
      await page.goto(`http://127.0.0.1:${port + i}/`);
      const shot = path.join(work, `${i}.png`);
      let text = "";
      // The worker answers within seconds on the empty stores; 30 s covers a loaded machine.
      const replied = await page
        .waitForFunction(() => window.__storeReplied === true, null, { timeout: 30000 })
        .then(() => true, () => false);
      if (!replied) {
        ok = false;
        console.log(`FAIL ${c.name}: the store worker did not answer within 30 s`);
        await page.close();
        continue;
      }
      // Two frames for the window to draw what the worker sent.
      await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
      for (let t = 0; t < 30 && !words(text).includes(words(c.want)); t++) {
        await page.waitForTimeout(1000);
        await page.screenshot({ path: shot });
        text = execFileSync("tesseract", [shot, "-", "-l", "eng"], { stdio: ["ignore", "pipe", "ignore"] }).toString();
      }
      const pass = words(text).includes(words(c.want)) && !words(text).includes(words(c.not));
      ok &&= pass;
      console.log(`${pass ? "PASS" : "FAIL"} ${c.name}: wants "${c.want}", reads ${JSON.stringify(words(text).slice(0, 300))}`);
      await page.close();
    } finally {
      server.kill();
    }
  }
} finally {
  await browser.close();
  fs.rmSync(work, { recursive: true, force: true });
}
process.exit(ok ? 0 : 1);
