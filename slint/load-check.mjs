// The web build tells a store it could not read from a store with no mail, and does not wait on
// the optional flags.json (PR #20 review).
//   node slint/load-check.mjs [dist, default builds/slint-wasm] [port, default 8893]
// Serves the dist with harness/web/server.mjs, behind a small proxy that can hold flags.json open,
// four times: Inbox.mbox missing (HTTP 404); all four mbox files empty (HTTP 200, no flags.json,
// which is optional); and the empty mboxes again with flags.json never answering, and with its
// headers sent and its body never finished. Headless Chromium opens each with one draft kept in
// localStorage from an earlier visit; the window is a canvas, so its text is read from screenshots
// with tesseract, and its folders are clicked where tesseract finds their names. The kept draft
// joins the Drafts folder only when the page puts the worker's store in place (`app::set_store`),
// so the case first waits for it there: a page that never applies the worker's result fails, even
// where the empty list it starts with reads the same. Then the Inbox must say "Could not read the
// mail" for the 404 and "No conversations match" for the others, each without the other's text.
// A worker that never answers within 30 s fails the case. In the two flags.json cases, the proxy
// must have received the worker's flags.json request and still be holding it, unanswered, when the
// worker answers: a worker that skips that request, or gets its answer elsewhere, fails them.
// Needs harness/web's `npm ci`, Chromium (PLAYWRIGHT_BROWSERS_PATH) and tesseract with English
// data. Run it off-screen; Chromium loads only from 127.0.0.1. Exit 0 when every case reads as
// expected.
import { spawn, execFileSync } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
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
// flags: "absent" is a 404, "silent" never answers, "stalled" sends its headers and one byte.
const cases = [
  { name: "Inbox.mbox answers 404", store: store("missing", folders.slice(1)), flags: "absent", want: failed, not: empty },
  { name: "every mbox answers an empty 200", store: store("empty", folders), flags: "absent", want: empty, not: failed },
  { name: "flags.json never answers", store: store("silent", folders), flags: "silent", want: empty, not: failed },
  { name: "flags.json never finishes its body", store: store("stalled", folders), flags: "stalled", want: empty, not: failed },
];

// A draft an earlier visit kept (web.rs's DRAFTS prefix), as the composer writes one.
const kept = { key: "mail-draft:000000000001-0000000000000001", subject: "Picnic on Saturday" };
const keptRaw = [
  "From: Me <me@example.com>", "To: Ada <ada@example.com>", `Subject: ${kept.subject}`,
  "Date: Thu, 03 Dec 2026 10:00:00 +0000", "Message-ID: <load-check@example.com>", "MIME-Version: 1.0",
  "Content-Type: text/plain; charset=utf-8", "", "Bring the blanket.", "",
].join("\r\n");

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

// Passes every request through to server.mjs at `backend`, except flags.json when it is to hang.
// `holding()` counts the flags.json requests it has received and not answered.
async function front(at, backend, flags) {
  const held = new Set();
  const proxy = http.createServer((req, res) => {
    if (flags !== "absent" && new URL(req.url, "http://x").pathname.endsWith("/store/flags.json")) {
      held.add(res);
      if (flags === "stalled") {
        res.writeHead(200, { "content-type": "application/json", "cache-control": "no-store" });
        res.write("{");
      }
      return;
    }
    const up = http.request({ host: "127.0.0.1", port: backend, path: req.url, method: req.method, headers: req.headers }, (r) => {
      res.writeHead(r.statusCode, r.headers);
      r.pipe(res);
    });
    up.on("error", () => res.destroy());
    req.pipe(up);
  });
  await new Promise((resolve) => proxy.listen(at, "127.0.0.1", resolve));
  const close = () => {
    for (const res of held) res.destroy();
    proxy.closeAllConnections();
    proxy.close();
  };
  const holding = () => [...held].filter((res) => !res.writableFinished).length;
  return { close, holding };
}

// The canvas's words and where they are, in CSS pixels.
function read(shot) {
  const tsv = execFileSync("tesseract", [shot, "-", "-l", "eng", "tsv"], { stdio: ["ignore", "pipe", "ignore"] }).toString();
  const boxes = tsv
    .split("\n")
    .slice(1)
    .map((l) => l.split("\t"))
    .filter((c) => c.length >= 12 && c[11].trim())
    .map((c) => ({ text: c[11].trim(), x: +c[6] + +c[8] / 2, y: +c[7] + +c[9] / 2 }));
  return { text: boxes.map((b) => b.text).join(" "), boxes };
}

// Screenshots until `done(text)`, at most 30 s; clicks the folder named `folder` first, and again
// whenever it was not found yet.
async function until(page, shot, done, folder) {
  let seen = { text: "", boxes: [] };
  let clicked = !folder;
  for (let t = 0; t < 30; t++) {
    await page.screenshot({ path: shot });
    seen = read(shot);
    if (!clicked) {
      // The folder column is 220 points wide.
      const at = seen.boxes.find((b) => b.x < 220 && words(b.text) === words(folder));
      if (at) {
        await page.mouse.click(at.x, at.y);
        clicked = true;
        continue;
      }
    }
    if (clicked && done(words(seen.text))) break;
    await page.waitForTimeout(1000);
  }
  return clicked ? words(seen.text) : `(no ${folder} folder found) ${words(seen.text)}`;
}

const browser = await chromium.launch();
let ok = true;
try {
  for (const [i, c] of cases.entries()) {
    const server = await serve(c.store, port + 100 + i);
    const { close, holding } = await front(port + i, port + 100 + i, c.flags);
    try {
      // One pixel per point: at two, this build draws the window at twice its size, cropped, and
      // its input stays at one, so a click would land elsewhere than the word it aims at.
      const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 });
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
      await page.addInitScript(({ key, raw }) => localStorage.setItem(key, raw), { key: kept.key, raw: keptRaw });
      await page.goto(`http://127.0.0.1:${port + i}/`);
      const shot = path.join(work, `${i}.png`);
      // The worker answers within seconds on the empty stores, and 5 s after its mboxes when
      // flags.json hangs; 30 s covers a loaded machine.
      const replied = await page
        .waitForFunction(() => window.__storeReplied === true, null, { timeout: 30000 })
        .then(() => true, () => false);
      if (!replied) {
        ok = false;
        console.log(`FAIL ${c.name}: the store worker did not answer within 30 s`);
        await page.close();
        continue;
      }
      // Without this, a worker that never asked the proxy for flags.json would pass the case.
      const flagsHeld = holding();
      if (c.flags !== "absent" && flagsHeld < 1) {
        ok = false;
        console.log(`FAIL ${c.name}: the proxy never received a flags.json request to hold before the worker answered`);
        await page.close();
        continue;
      }
      const drafts = await until(page, shot, (text) => text.includes(words(kept.subject)), "Drafts");
      if (!drafts.includes(words(kept.subject))) {
        ok = false;
        console.log(`FAIL ${c.name}: the page did not put the worker's store in place: Drafts lacks the kept draft, reads ${JSON.stringify(drafts.slice(0, 300))}`);
        await page.close();
        continue;
      }
      const inbox = await until(page, shot, (text) => text.includes(words(c.want)), "Inbox");
      const pass = inbox.includes(words(c.want)) && !inbox.includes(words(c.not));
      ok &&= pass;
      const flagsNote = c.flags === "absent" ? "" : `the proxy held ${flagsHeld} flags.json request(s) unanswered; `;
      console.log(`${pass ? "PASS" : "FAIL"} ${c.name}: ${flagsNote}Drafts has the kept draft; the Inbox wants "${c.want}", reads ${JSON.stringify(inbox.slice(0, 300))}`);
      await page.close();
    } finally {
      close();
      server.kill();
    }
  }
} finally {
  await browser.close();
  fs.rmSync(work, { recursive: true, force: true });
}
process.exit(ok ? 0 : 1);
