// The web build tells a store it could not read from a store with no mail, does not wait on the
// optional flags.json, and does not wait forever on a required mbox that stops sending (PR #20
// review).
//   node slint/load-check.mjs [dist, default builds/slint-wasm] [port, default 8893] [case names…]
// Serves the dist with harness/web/server.mjs, behind a small proxy that can hold flags.json or
// Inbox.mbox open, seven times: Inbox.mbox missing (HTTP 404); all four mbox files empty (HTTP
// 200, no flags.json, which is optional); the empty mboxes again with flags.json never answering,
// and with its headers sent and its body never finished; Inbox.mbox never answering, and sending
// its 200 and half its body and then nothing; and Inbox.mbox sent in slices 5 s apart, longer in
// all than the worker's stall window (STALL_MS in store-worker.rs, `stallMs` here) but never
// quiet for as long. Names after the port run only the cases whose names contain one of them; a
// name no case contains is refused, with the list of cases, before anything starts.
// Headless Chromium opens each with one draft kept in
// localStorage from an earlier visit; the window is a canvas, so its text is read from screenshots
// with tesseract, and its folders are clicked where tesseract finds their names. The kept draft
// joins the Drafts folder only when the page puts the worker's store in place (`app::set_store`),
// so the case first waits for it there: a page that never applies the worker's result fails, even
// where the empty list it starts with reads the same. Then the Inbox must say "Could not read the
// mail" for the 404 and the two stalled Inboxes, the trickled message's subject for the slow one,
// and "No conversations match" for the others, each without the failure's or the empty list's
// text. A worker that never answers within the case's time fails it: 30 s, and 90 s where the
// worker has to outwait the stall window or the slices. In the flags.json and stalled Inbox cases,
// the proxy must have received the worker's request and still be holding it, unanswered, when the
// worker answers: a worker that skips that request, or gets its answer elsewhere, fails them. In
// the flags.json cases that request must also still be open when the worker's counts reach the
// proxy, before its answer reaches the page: a worker that closed it first, and so did not go on
// without flags while the request still hung, fails them (PR #20 review). In
// the stalled Inbox cases the worker must also have closed (aborted) that request before its
// answer reaches the page: the page ends the worker once it has the store, which would close the
// request anyway, so only a close the proxy sees before the answer is forwarded is the worker's
// own (PR #20 review). The slow Inbox must have been sent whole, over more than the stall window,
// before the worker posts its answer: the probe notes when the worker called postMessage
// (`postedAt`), a second before the answer reaches the page, and the slow Inbox's last byte must
// have gone out by then (PR #20 review; both clocks are this machine's).
// The proxy also serves the worker's script with a probe before it (`workerProbe`), which counts the
// worker's body reads and its live wasm-bindgen callbacks: those the glue registers for finalization
// and has not unregistered or seen finalized. Between the worker's first store request and its
// answer that count may grow by the case's `allowance`, however many body parts the worker read:
// two where flags.json is held open (the callbacks of that one request, which the worker leaves
// pending when it goes without flags), none anywhere else, the stalled Inboxes included, whose
// request the worker aborts. A worker that keeps something per read fails, as 8e2bde0's did with
// two callbacks per wait that its timer lost, and so does one whose abort does nothing (PR #20
// review).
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

const dist = path.resolve(process.argv[2] || path.join(repo, "builds/slint-wasm"));
const port = Number(process.argv[3] || 8893);
const only = process.argv.slice(4);
// store-worker.rs's STALL_MS.
const stallMs = 30000;
const folders = ["Inbox", "Sent", "Archive", "Drafts"];
const failed = "Could not read the mail";
const empty = "No conversations match";

let work;
function store(name, files) {
  const dir = path.join(work, name);
  fs.mkdirSync(dir);
  for (const f of files) fs.writeFileSync(path.join(dir, `${f}.mbox`), "");
  return dir;
}
// One message for Inbox.mbox when the proxy sends it itself, slowly or in part.
const slow = { subject: "Lanterns by the harbour" };
const slowRaw = Buffer.from([
  "From ada@example.com Thu Dec 03 09:00:00 2026", "From: Ada <ada@example.com>", "To: Me <me@example.com>",
  `Subject: ${slow.subject}`, "Date: Thu, 03 Dec 2026 09:00:00 +0000", "Message-ID: <slow@example.com>",
  "MIME-Version: 1.0", "Content-Type: text/plain; charset=utf-8", "", "They light up at six.", "", "",
].join("\n"));
// Slices of the slow Inbox and the time between them: 9 slices, 40 s in all, 5 s at most quiet.
const slices = 9;
const sliceGapMs = 5000;

// flags: "absent" is a 404, "silent" never answers, "stalled" sends its headers and one byte.
// inbox: "served" is server.mjs's file, "silent" never answers, "stalled" sends a 200 and half its
// body, "trickled" sends all of it in `slices` slices `sliceGapMs` apart.
// allowance: the live callbacks the worker may have gained between its first store request and its
// answer. Every request but a held flags.json has ended by then, answered, failed or aborted, and
// a request that has ended keeps nothing: 0. A held flags.json is still pending when the worker
// goes without it, and its fetch keeps the two callbacks wasm-bindgen's JsFuture registers until
// the promise settles: 2. The stalled Inboxes get 0: the worker's stall window aborts that
// request, which settles its promise.
const all = [
  { name: "Inbox.mbox answers 404", store: () => store("missing", folders.slice(1)), flags: "absent", inbox: "served", want: failed, not: empty, allowance: 0 },
  { name: "every mbox answers an empty 200", store: () => store("empty", folders), flags: "absent", inbox: "served", want: empty, not: failed, allowance: 0 },
  { name: "flags.json never answers", store: () => store("silent", folders), flags: "silent", inbox: "served", want: empty, not: failed, allowance: 2 },
  { name: "flags.json never finishes its body", store: () => store("stalled", folders), flags: "stalled", inbox: "served", want: empty, not: failed, allowance: 2 },
  { name: "Inbox.mbox never answers", store: () => store("inbox-silent", folders), flags: "absent", inbox: "silent", want: failed, not: empty, allowance: 0 },
  { name: "Inbox.mbox never finishes its body", store: () => store("inbox-stalled", folders), flags: "absent", inbox: "stalled", want: failed, not: empty, allowance: 0 },
  { name: "Inbox.mbox arrives slowly but keeps moving", store: () => store("inbox-trickled", folders), flags: "absent", inbox: "trickled", want: slow.subject, not: failed, allowance: 0 },
];
const unknown = only.filter((o) => !all.some((c) => c.name.includes(o)));
if (unknown.length) {
  console.error(`no case is named ${unknown.map((o) => JSON.stringify(o)).join(", ")}; the cases are:\n${all.map((c) => `  ${c.name}`).join("\n")}`);
  process.exit(2);
}
const cases = all.filter((c) => !only.length || only.some((o) => c.name.includes(o)));
work = fs.mkdtempSync(path.join(os.tmpdir(), "slint-load-check-"));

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

// Runs in the store worker before wasm-bindgen's glue. It counts the callbacks the glue registers
// with a FinalizationRegistry (one per Rust closure handed to JS, unregistered when Rust lets go
// of it) that are neither unregistered nor finalized, notes that count at the worker's first store
// request, and counts body reads. The worker's answer goes to the page a second late: first the
// counts go to the proxy's /__probe, taken once requests the worker stopped waiting for (the other
// mboxes when one fails) have had time to settle and run their callbacks. `postedAt` is when the
// worker posted, before that second.
function workerProbe() {
  const Registry = self.FinalizationRegistry;
  const send = self.fetch.bind(self);
  const answer = self.postMessage.bind(self);
  const live = new Set();
  let atRequest = null;
  let reads = 0;
  self.FinalizationRegistry = class extends Registry {
    constructor(cleanup) {
      super((held) => {
        live.delete(held);
        cleanup(held);
      });
    }
    register(target, held, token) {
      live.add(held);
      return super.register(target, held, token);
    }
    unregister(token) {
      live.delete(token);
      return super.unregister(token);
    }
  };
  const read = ReadableStreamDefaultReader.prototype.read;
  ReadableStreamDefaultReader.prototype.read = function (...args) {
    reads++;
    return read.apply(this, args);
  };
  self.fetch = function (input, init) {
    if (atRequest === null && String(input?.url ?? input).includes("store/")) atRequest = live.size;
    return send(input, init);
  };
  self.postMessage = function (...args) {
    const postedAt = Date.now();
    setTimeout(() => {
      const counts = JSON.stringify({ atRequest, atAnswer: live.size, reads, postedAt });
      send("/__probe", { method: "POST", body: counts }).finally(() => answer(...args));
    }, 1000);
  };
}

// Passes every request through to server.mjs at `backend`, except flags.json and Inbox.mbox when
// the case has them hang or trickle, and the worker's script, which it sends with `workerProbe`
// before it. `holding(file)` counts the requests for that file it has received and not finished
// answering; `released(file)` those the page closed first; `trickle` says when the slow Inbox
// started and finished; `probe()` is the last counts the worker sent, with `inboxClosed`, how many
// Inbox.mbox requests the page had closed when they came, and `flagsOpen`, how many flags.json
// requests were still open then, neither closed nor answered: the probe holds the worker's answer
// until it has sent them, so that is before the answer reaches the page.
async function front(at, backend, flags, inbox) {
  const held = [];
  const trickle = { start: 0, end: 0 };
  let counts = null;
  const released = (file) => held.filter((h) => h.file === file && h.released).length;
  const open = (file) => held.filter((h) => h.file === file && !h.released && !h.res.writableFinished).length;
  const hold = (file, res) => {
    const h = { file, res, released: false };
    res.on("close", () => (h.released = !res.writableFinished));
    held.push(h);
  };
  const proxy = http.createServer((req, res) => {
    const p = new URL(req.url, "http://x").pathname;
    if (p === "/__probe") {
      const body = [];
      req.on("data", (d) => body.push(d));
      req.on("end", () => {
        counts = { ...JSON.parse(Buffer.concat(body).toString()), inboxClosed: released("Inbox.mbox"), flagsOpen: open("flags.json") };
        res.end();
      });
      return;
    }
    if (p.endsWith("/store-worker.js")) {
      const headers = { ...req.headers };
      delete headers["accept-encoding"];
      http
        .get({ host: "127.0.0.1", port: backend, path: req.url, headers }, (r) => {
          const body = [Buffer.from(`(${workerProbe})();\n`)];
          r.on("data", (d) => body.push(d));
          r.on("end", () => {
            const sent = Buffer.concat(body);
            const h = { ...r.headers, "content-length": sent.length };
            delete h["content-encoding"];
            delete h.etag;
            res.writeHead(r.statusCode, h);
            res.end(sent);
          });
        })
        .on("error", () => res.destroy());
      return;
    }
    if (flags !== "absent" && p.endsWith("/store/flags.json")) {
      hold("flags.json", res);
      if (flags === "stalled") {
        res.writeHead(200, { "content-type": "application/json", "cache-control": "no-store" });
        res.write("{");
      }
      return;
    }
    if (inbox !== "served" && p.endsWith("/store/Inbox.mbox")) {
      hold("Inbox.mbox", res);
      if (inbox === "silent") return;
      res.writeHead(200, { "content-type": "application/mbox", "content-length": slowRaw.length, "cache-control": "no-store" });
      if (inbox === "stalled") {
        res.write(slowRaw.subarray(0, slowRaw.length >> 1));
        return;
      }
      trickle.start = Date.now();
      const step = Math.ceil(slowRaw.length / slices);
      const send = (i) => {
        if (res.destroyed) return;
        const part = slowRaw.subarray(i * step, (i + 1) * step);
        if (i + 1 < slices) {
          res.write(part);
          setTimeout(() => send(i + 1), sliceGapMs);
        } else {
          res.end(part, () => (trickle.end = Date.now()));
        }
      };
      send(0);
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
    for (const { res } of held) res.destroy();
    proxy.closeAllConnections();
    proxy.close();
  };
  const holding = (file) => held.filter((h) => h.file === file && !h.res.writableFinished).length;
  return { close, holding, released, trickle, probe: () => counts };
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

// PLAYWRIGHT may name the package relative to where the check is run from.
const { chromium } = require(path.resolve(process.env.PLAYWRIGHT || path.join(repo, "harness/web/node_modules/playwright")));
const browser = await chromium.launch();
let ok = true;
try {
  for (const [i, c] of cases.entries()) {
    const server = await serve(c.store(), port + 100 + i);
    const { close, holding, released, trickle, probe } = await front(port + i, port + 100 + i, c.flags, c.inbox);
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
      // flags.json hangs; 30 s covers a loaded machine. A stalled Inbox takes the stall window and
      // the slow one 40 s before the worker can answer: those get 90 s.
      const waitMs = c.inbox === "served" ? 30000 : 3 * stallMs;
      const asked = Date.now();
      const replied = await page
        .waitForFunction(() => window.__storeReplied === true, null, { timeout: waitMs, polling: 100 })
        .then(() => true, () => false);
      const tookMs = Date.now() - asked;
      if (!replied) {
        ok = false;
        console.log(`FAIL ${c.name}: the store worker did not answer within ${waitMs / 1000} s (Inbox.mbox held: ${holding("Inbox.mbox")}, flags.json held: ${holding("flags.json")})`);
        await page.close();
        continue;
      }
      // Without these, a worker that never asked the proxy for the held file would pass the case.
      const flagsHeld = holding("flags.json");
      if (c.flags !== "absent" && flagsHeld < 1) {
        ok = false;
        console.log(`FAIL ${c.name}: the proxy never received a flags.json request to hold before the worker answered`);
        await page.close();
        continue;
      }
      const flagsOpen = probe()?.flagsOpen;
      if (c.flags !== "absent" && !(flagsOpen >= 1)) {
        ok = false;
        console.log(`FAIL ${c.name}: the flags.json request was already closed when the worker answered (open: ${flagsOpen}, held: ${flagsHeld}, closed: ${released("flags.json")})`);
        await page.close();
        continue;
      }
      const inboxHeld = holding("Inbox.mbox");
      if ((c.inbox === "silent" || c.inbox === "stalled") && inboxHeld < 1) {
        ok = false;
        console.log(`FAIL ${c.name}: the proxy never received an Inbox.mbox request to hold before the worker answered`);
        await page.close();
        continue;
      }
      const trickledMs = trickle.end - trickle.start;
      const postedAt = probe()?.postedAt;
      if (c.inbox === "trickled" && !(trickle.end && trickledMs > stallMs && trickle.end <= postedAt)) {
        ok = false;
        const posted = postedAt ? `${postedAt - trickle.start} ms after the first slice` : "at no time the probe saw";
        console.log(`FAIL ${c.name}: the worker answered before the slow Inbox was sent whole over more than ${stallMs / 1000} s (sent ${trickle.end ? `in ${trickledMs} ms` : "in part"}, the worker posted ${posted})`);
        await page.close();
        continue;
      }
      const counts = probe();
      const grew = counts && counts.atRequest !== null ? counts.atAnswer - counts.atRequest : null;
      if (grew === null || grew > c.allowance) {
        ok = false;
        console.log(`FAIL ${c.name}: ${grew === null ? `the worker's probe sent ${JSON.stringify(counts)}` : `the worker kept ${grew} callbacks past its first store request (${c.allowance} allowed), after ${counts.reads} body reads`}`);
        await page.close();
        continue;
      }
      if ((c.inbox === "silent" || c.inbox === "stalled") && counts.inboxClosed < 1) {
        ok = false;
        console.log(`FAIL ${c.name}: the worker answered with its Inbox.mbox request still open; it never aborted it (kept ${grew} callbacks, ${counts.reads} body reads)`);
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
      const flagsNote = c.flags === "absent" ? "" : `the proxy held ${flagsHeld} flags.json request(s) unanswered, ${flagsOpen} still open when the worker answered; `;
      const inboxNote = {
        served: "",
        silent: `the proxy held ${inboxHeld} Inbox.mbox request(s) unanswered, the worker closed ${counts.inboxClosed} before its answer; `,
        stalled: `the proxy held ${inboxHeld} Inbox.mbox request(s) with half the body sent, the worker closed ${counts.inboxClosed} before its answer; `,
        trickled: `the proxy sent Inbox.mbox in ${slices} slices over ${trickledMs} ms, the worker posted ${postedAt - trickle.end} ms after the last; `,
      }[c.inbox];
      const probeNote = `the worker read ${counts.reads} body parts and kept ${grew} callbacks past its first store request (${c.allowance} allowed); `;
      console.log(`${pass ? "PASS" : "FAIL"} ${c.name}: the worker answered after ${tookMs} ms; ${probeNote}${flagsNote}${inboxNote}Drafts has the kept draft; the Inbox wants "${c.want}", reads ${JSON.stringify(inbox.slice(0, 300))}`);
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
