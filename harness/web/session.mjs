// The mail session of SPEC §9 in a browser, measured the way `ljos bench`
// measures it natively, as far as a browser allows.
//
//   node session.mjs --url http://127.0.0.1:8700/ --browser chromium|firefox
//        [--repeat 3] [--session ../session.json] [--out report.json] [--name solid] [--gpu]
//
// --gpu (Chromium only): draw on the machine's GPU, through ANGLE on EGL (Mesa's radeonsi here),
// instead of headless Chromium's default software path (SwiftShader). The report's `renderer` is
// the WebGL renderer string each launch saw, so a run that fell back to software shows it.
//
// Per repeat, two fresh browsers: one for startup alone (so the probe click
// that finds the first answering frame does not change what the session
// sees), and one for the session.
//
// - first contentful paint: the page's own paint entry, from navigation start.
// - first answering frame: from navigation start to the first frame painted
//   after a probe click on list row 0 changed the document; clicked every
//   50 ms from the first paint until one does. This is "the data is in and the
//   app answers", the web's nearest to the bench's resize answer.
// - a step's lag: from its first input event's timestamp to the first
//   animation frame after a document change; its settle: to the last such
//   frame before 500 ms without change, or the next step. Changes are seen by
//   a MutationObserver, the input, scroll and focusin events (a field's echo, a
//   scroll and a focus ring change no node), and every frame in which a finite
//   CSS or Web Animation runs (an exit animation changes no node until it ends).
// - frames: requestAnimationFrame intervals while a step runs; the loop is
//   stopped for the idle step, so it costs nothing there.
// - idle CPU and memory: the whole browser's process tree, from /proc, over
//   the last 8 s of the 10 s idle step; PSS summed from smaps_rollup.
// - transfer: the encoded body bytes of every response (gzip from server.mjs) but the mail
//   store's; `store` is those (the mbox files, flags.json, remote images), the same for every entry.
//
// --canvas (Chromium only; for UIs drawn into a canvas: egui, Iced, Slint, Flutter, Qt for wasm).
// Their pixels change with no change to the document, so a MutationObserver sees nothing. With
// --canvas a "change" is instead a composited frame whose pixels differ from the one before: a
// CDP screencast (PNG, 1280x800, every frame) runs while the page is measured, each frame's
// pixels are hashed, and a frame whose hash differs is stamped at its compositor timestamp,
// moved onto the page's performance.now() clock. Lag, settle, the startup probe's answer and
// the frame counts then follow the same rules as for DOM entries. The screencast stops for the
// idle step, so idle CPU and memory do not include it. Any pixel change counts for lag, so a
// caret appearing or a running animation is a change, as it is for the native bench's screencopy;
// a step's settle leaves out changes that are only a caret's blink (one box at most 4 × 48 px),
// which never stop and would otherwise make settle measure the blink (FAIRNESS C4).
// The wheel run's px_per_notch is null (no element scrolls). Without the flag nothing here
// changes: DOM entries are measured exactly as before.
import { chromium, firefox } from "playwright";
import { createHash } from "node:crypto";
import zlib from "node:zlib";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const args = Object.fromEntries(process.argv.slice(2).reduce((a, x, i, all) => {
  if (x.startsWith("--")) a.push([x.slice(2), all[i + 1] && !all[i + 1].startsWith("--") ? all[i + 1] : true]);
  return a;
}, []));
const url = args.url;
if (!url) throw new Error("--url is required");
const browserName = args.browser || "chromium";
const repeat = Number(args.repeat || 3);
const session = JSON.parse(fs.readFileSync(args.session || path.join(here, "..", "session.json"), "utf8"));
const W = 1280, H = 800;
const engine = { chromium, firefox }[browserName];
const gpu = Boolean(args.gpu);
if (gpu && browserName !== "chromium") throw new Error("--gpu is for chromium only");
const canvas = Boolean(args.canvas);
if (canvas && browserName !== "chromium") throw new Error("--canvas is for chromium only");
const launchOptions = { headless: true, args: gpu ? ["--enable-gpu", "--ignore-gpu-blocklist", "--use-gl=angle", "--use-angle=gl-egl"] : [] };

const keyName = (k) => k.replace(/^Ctrl\+/, "Control+").replace(/^Return$/, "Enter")
  .replace(/^BackSpace$/, "Backspace").replace(/^Down$/, "ArrowDown").replace(/^Up$/, "ArrowUp");

const probe = () => {
  const f = (window.__f = { muts: 0, seen: 0, changes: [], frames: [], inputs: [], armed: false });
  new MutationObserver(() => { f.muts++; }).observe(document, { subtree: true, childList: true, attributes: true, characterData: true });
  for (const type of ["pointerdown", "keydown"]) {
    addEventListener(type, (e) => f.inputs.push(e.timeStamp), true);
  }
  // A field's typed text, a scroll and a moved focus (its ring, its caret) are painted without a
  // change to the document; the frame after them is their answer too.
  for (const type of ["input", "scroll", "focusin"]) {
    addEventListener(type, () => { f.muts++; }, true);
  }
  // An exit (or any) animation moves pixels with no change to the document until it ends, and a
  // Web Animation fires no event. Each frame in which a finite animation runs is a change, as the
  // same motion is in a native screencopy; one that repeats forever (a spinner) is left out, as
  // it would never let a step settle.
  const moving = () => {
    if (!document.getAnimations) return false;
    for (const a of document.getAnimations()) {
      if (a.playState === "running" && a.effect?.getComputedTiming().iterations !== Infinity) return true;
    }
    return false;
  };
  const tick = (t) => {
    f.frames.push(t);
    if (moving()) f.muts++;
    // A frame's own time is when it began, which can be before the input
    // it answers; a change is stamped when its frame's callbacks run.
    if (f.muts !== f.seen) { f.changes.push(performance.now()); f.seen = f.muts; }
    if (f.armed) requestAnimationFrame(tick);
  };
  window.__arm = (on) => {
    const was = f.armed;
    f.armed = on;
    if (on && !was) requestAnimationFrame(tick);
  };
  window.__arm(true);
};

function tree(root) {
  const kids = new Map();
  for (const d of fs.readdirSync("/proc")) {
    if (!/^\d+$/.test(d)) continue;
    try {
      const stat = fs.readFileSync(`/proc/${d}/stat`, "utf8");
      const ppid = Number(stat.slice(stat.lastIndexOf(")") + 2).split(" ")[1]);
      if (!kids.has(ppid)) kids.set(ppid, []);
      kids.get(ppid).push(Number(d));
    } catch { /* gone */ }
  }
  const out = [root];
  for (let i = 0; i < out.length; i++) out.push(...(kids.get(out[i]) || []));
  return out;
}
function cpuTicks(pids) {
  let t = 0;
  for (const p of pids) {
    try {
      const s = fs.readFileSync(`/proc/${p}/stat`, "utf8");
      const f = s.slice(s.lastIndexOf(")") + 2).split(" ");
      t += Number(f[11]) + Number(f[12]);
    } catch { /* gone */ }
  }
  return t;
}
function memory(pids) {
  let pss = 0, rss = 0;
  for (const p of pids) {
    try {
      const s = fs.readFileSync(`/proc/${p}/smaps_rollup`, "utf8");
      pss += Number(/^Pss:\s+(\d+)/m.exec(s)?.[1] || 0);
      rss += Number(/^Rss:\s+(\d+)/m.exec(s)?.[1] || 0);
    } catch { /* gone */ }
  }
  return { pss_kib: pss, rss_kib: rss };
}
const HZ = 100;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const pct = (xs, p) => { if (!xs.length) return null; const s = [...xs].sort((a, b) => a - b); return s[Math.min(s.length - 1, Math.floor(p * s.length))]; };

async function open() {
  const browser = await engine.launch(launchOptions);
  const context = await browser.newContext({ viewport: { width: W, height: H }, deviceScaleFactor: 1, locale: "en-US", reducedMotion: "no-preference", colorScheme: "light" });
  await context.addInitScript(probe);
  const page = await context.newPage();
  // The mail store (store/…) is the same bytes for every entry and is counted apart (SPEC §10).
  let transfer = 0, requests = 0, store = 0, storeOpen = 0;
  const isStore = (req) => { try { return new URL(req.url()).pathname.includes("/store/"); } catch { return false; } };
  page.on("request", (req) => { if (isStore(req)) storeOpen++; });
  page.on("requestfailed", (req) => { if (isStore(req)) storeOpen--; });
  page.on("requestfinished", async (req) => {
    try {
      const s = await req.sizes(), n = s.responseBodySize + s.responseHeadersSize;
      if (isStore(req)) store += n; else { transfer += n; requests++; }
    } catch { /* */ }
    if (isStore(req)) storeOpen--;
  });
  const errors = [];
  // A sandboxed message frame refuses scripts, the probe's own and a hostile message's alike, and
  // says so on the console. That is the sanitiser working, not an error: it is counted apart.
  let blocked = 0;
  page.on("pageerror", (e) => errors.push(String(e)));
  page.on("console", (m) => {
    if (m.type() !== "error") return;
    if (/^Blocked script execution in '[^']*' because the document's frame is sandboxed/.test(m.text())) blocked++;
    else errors.push(m.text());
  });
  const pixels = canvas ? await screencast(page) : null;
  // The store's bytes are read once no store request is in flight (at most 60 s), not at a fixed
  // moment: a page that answers before its mbox has arrived still downloads all of it.
  const storeDone = async () => { for (let i = 0; i < 600 && storeOpen > 0; i++) await sleep(100); return storeOpen <= 0; };
  return { browser, page, errors, sizes: () => ({ transfer, requests, store, store_complete: storeOpen <= 0, blocked_scripts: blocked }), storeDone, pixels };
}

// A screencast PNG's pixels: 8-bit RGB or RGBA, not interlaced, as Chromium encodes them.
function pixelsOf(b64) {
  const b = Buffer.from(b64, "base64");
  const w = b.readUInt32BE(16), h = b.readUInt32BE(20), type = b[25];
  const bpp = type === 6 ? 4 : 3;
  const idat = [];
  for (let o = 8; o < b.length;) {
    const n = b.readUInt32BE(o), kind = b.toString("latin1", o + 4, o + 8);
    if (kind === "IDAT") idat.push(b.subarray(o + 8, o + 8 + n));
    o += 12 + n;
  }
  const raw = zlib.inflateSync(Buffer.concat(idat)), row = w * bpp, out = Buffer.alloc(row * h);
  for (let y = 0; y < h; y++) {
    const f = raw[y * (row + 1)], src = raw.subarray(y * (row + 1) + 1, (y + 1) * (row + 1));
    const cur = out.subarray(y * row, (y + 1) * row), up = y ? out.subarray((y - 1) * row, y * row) : null;
    for (let i = 0; i < row; i++) {
      const a = i >= bpp ? cur[i - bpp] : 0, u = up ? up[i] : 0, c = up && i >= bpp ? up[i - bpp] : 0;
      let v = src[i];
      if (f === 1) v += a;
      else if (f === 2) v += u;
      else if (f === 3) v += (a + u) >> 1;
      else if (f === 4) { const p = a + u - c, pa = Math.abs(p - a), pb = Math.abs(p - u), pc = Math.abs(p - c); v += pa <= pb && pa <= pc ? a : pb <= pc ? u : c; }
      cur[i] = v & 255;
    }
  }
  return { w, h, bpp, data: out };
}

// Whether every pixel that differs between two frames lies in one caret-sized box (at most 4 px
// wide and 48 px tall): a text caret blinking, which shows no work and never stops.
function caretOnly(a, b) {
  if (!a || !b || a.w !== b.w || a.h !== b.h || a.bpp !== b.bpp) return false;
  let x0 = Infinity, x1 = -1, y0 = Infinity, y1 = -1;
  const row = a.w * a.bpp;
  for (let y = 0; y < a.h; y++) {
    if (a.data.subarray(y * row, (y + 1) * row).equals(b.data.subarray(y * row, (y + 1) * row))) continue;
    for (let x = 0; x < a.w; x++) {
      const i = (y * a.w + x) * a.bpp;
      if (a.data[i] !== b.data[i] || a.data[i + 1] !== b.data[i + 1] || a.data[i + 2] !== b.data[i + 2]) {
        if (x < x0) x0 = x; if (x > x1) x1 = x; if (y < y0) y0 = y; if (y > y1) y1 = y;
        if (x1 - x0 >= 4 || y1 - y0 >= 48) return false;
      }
    }
  }
  return x1 >= 0;
}

// --canvas: the epoch-ms stamps of composited frames whose pixels changed. Each changed frame's
// PNG is kept so that, after the measuring, a change that is only a caret's blink can be told
// apart (`work`); nothing is decoded while a step is timed.
async function screencast(page) {
  const cdp = await page.context().newCDPSession(page);
  const stamps = [], shots = [];
  let last = null, on = false;
  cdp.on("Page.screencastFrame", (e) => {
    cdp.send("Page.screencastFrameAck", { sessionId: e.sessionId }).catch(() => {});
    const h = createHash("sha1").update(e.data).digest("hex");
    if (h !== last) { last = h; stamps.push(e.metadata.timestamp * 1000); shots.push(e.data); }
  });
  const start = () => { if (!on) { on = true; return cdp.send("Page.startScreencast", { format: "png", maxWidth: W, maxHeight: H, everyNthFrame: 1 }); } };
  const stop = () => { if (on) { on = false; return cdp.send("Page.stopScreencast"); } };
  await start();
  // performance.now() of the current document for each epoch stamp. Frames composited before the
  // document's navigation began (the blank page before it) are not the document's.
  const changes = async () => {
    const origin = await page.evaluate(() => performance.timeOrigin);
    return stamps.map((t) => t - origin).filter((t) => t >= 0);
  };
  // The changes that are not a caret's blink: each frame against the changed frame before it.
  const work = async () => {
    const origin = await page.evaluate(() => performance.timeOrigin);
    const out = [];
    let prev = null;
    for (let i = 0; i < stamps.length; i++) {
      let cur = null;
      try { cur = pixelsOf(shots[i]); } catch { /* unreadable: counted as work */ }
      if (!(cur && caretOnly(prev, cur))) out.push(stamps[i] - origin);
      prev = cur;
    }
    return out.filter((t) => t >= 0);
  };
  return { start, stop, changes, work };
}

// The message header (SPEC §2: x 700–1280, y 100–196), whose pixels change when row 0 opens.
const HEADER = { x: 700, y: 100, width: 580, height: 96 };
// What the header shows: its pixels' hash, and whether it holds a message's ink (at least INKED
// pixels off its most common colour). An empty pane, or a canvas going from blank to its
// background, changes the hash with no message in it; a pane's border line is under INKED.
const INKED = 500;
const header = (page) => page.screenshot({ clip: HEADER, animations: "allow", caret: "initial" })
  .then((b) => {
    let inked = false;
    try {
      const { data, bpp } = pixelsOf(b.toString("base64"));
      const count = new Map();
      for (let i = 0; i < data.length; i += bpp) {
        const c = (data[i] << 16) | (data[i + 1] << 8) | data[i + 2];
        count.set(c, (count.get(c) || 0) + 1);
      }
      inked = data.length / bpp - Math.max(...count.values()) >= INKED;
    } catch { /* unreadable: not counted as opened */ }
    return { hash: createHash("sha1").update(b).digest("hex"), inked };
  }).catch(() => null);

// The first frame painted after a probe click on list row 0 opened its message, clicked every 50 ms
// until one does (at most 30 s); null if none did. "Opened" is the message header's pixels changing
// within 500 ms of the click, against the header just before it, to one with a message's ink in it
// (`header`): any change at all would count a
// pressed state, a focus ring or a canvas's first redraw on a list that has no rows yet, and a
// canvas UI changes pixels for all of them. The answer is the first change after that click, as
// before. The header is grabbed only after a click that changed something, so the clicks keep
// their 50 ms pace while nothing answers. The 30 s is one deadline for the clicks and the header
// polls together. A header that is still not a message's is the next click's "before"; one that
// opened after its own click's polls ended counts for that click, so a slow opening is not lost
// by becoming the baseline the next clicks on the same row are compared with.
async function answers(page, pixels) {
  const opens = (now, was) => now != null && was != null && now.hash !== was.hash && now.inked;
  const deadline = Date.now() + 30000;
  let shown = await header(page);
  while (Date.now() < deadline) {
    const before = pixels ? 0 : await page.evaluate(() => window.__f.changes.length);
    await page.mouse.click(0.3594 * W, 0.15 * H);
    await sleep(50);
    const at = await page.evaluate(() => window.__f.inputs.at(-1));
    if (at == null) continue;
    const ready = pixels
      ? (await pixels.changes()).find((t) => t >= at)
      : await page.evaluate(([n, at]) => window.__f.changes.slice(n).find((t) => t >= at) ?? null, [before, at]);
    if (ready == null) continue;
    let opened = false;
    for (let j = 0; j < 10 && !opened && Date.now() < deadline; j++) {
      opened = opens(await header(page), shown);
      if (!opened) await sleep(50);
    }
    if (opened) return ready;
    const now = await header(page);
    if (opens(now, shown)) return ready;
    shown = now;
  }
  return null;
}

// The screencast's first frames can be the page before this navigation, stamped before the new
// page's time origin; the first frame of this page is the first change at or after 0.
const firstOf = (changes) => changes.find((t) => t >= 0) ?? null;

// The machine's 1-minute load average, read as each record (startup, session run, wheel run) starts
// and again once its browser is closed, so a record taken on a busy machine shows it.
const loadAverage = () => { try { return parseFloat(fs.readFileSync("/proc/loadavg", "utf8")); } catch { return null; } };

async function startup() {
  const load_average = loadAverage();
  const { browser, page, errors, sizes, storeDone, pixels } = await open();
  await page.goto(url, { waitUntil: "commit" });
  let fcp = null, firstFrame = null;
  if (pixels) {
    // Chromium gives some WebGL canvases (Slint's) no first-contentful-paint at all, and waiting
    // out the timeout would stand in for the answer below. A canvas UI is up at its first changed
    // frame too, whichever comes first.
    for (let i = 0; i < 3000 && fcp == null && firstFrame == null; i++) {
      fcp = await page.evaluate(() => performance.getEntriesByName("first-contentful-paint")[0]?.startTime ?? null).catch(() => null);
      firstFrame = firstOf(await pixels.changes().catch(() => []));
      if (fcp == null && firstFrame == null) await sleep(10);
    }
  } else {
    fcp = await page.waitForFunction(() => performance.getEntriesByName("first-contentful-paint")[0]?.startTime, null, { timeout: 30000, polling: 10 })
      .then((h) => h.jsonValue()).catch(() => null);
  }
  const ready = await answers(page, pixels);
  await page.waitForLoadState("load").catch(() => {});
  await sleep(500);
  await storeDone();
  if (pixels && fcp == null) fcp = await page.evaluate(() => performance.getEntriesByName("first-contentful-paint")[0]?.startTime ?? null).catch(() => null);
  if (pixels && firstFrame == null) firstFrame = firstOf(await pixels.changes().catch(() => []));
  const out = { load_average, fcp_ms: fcp, first_frame_ms: firstFrame, input_ready_ms: ready, ...sizes(), errors };
  await browser.close();
  out.load_average_end = loadAverage();
  return out;
}

// SPEC §9 starts the session once the program is up. A page that loads its store after its first
// paint is up when it answers, and the session cannot probe for that without changing what its
// first step measures. So this waits until one and a half times the repeat's own measured answer
// time (startup's input_ready_ms, from another fresh page) has passed, then for 500 ms without a
// change (at most 10 s more), so the first step's click lands on the list, not on a page still
// filling it. (Still is not enough alone: a page parsing in a worker changes nothing meanwhile.)
async function upAndStill(page, pixels, ready) {
  const now = () => page.evaluate(() => performance.now());
  const changes = async () => (pixels ? await pixels.changes() : await page.evaluate(() => window.__f.changes));
  while (ready != null && (await now()) < 1.5 * ready) await sleep(25);
  const t0 = await now();
  for (;;) {
    const t = await now(), last = (await changes()).at(-1) ?? 0;
    if (t - last >= 500 || t - t0 >= 10000) return;
    await sleep(25);
  }
}

async function run(ready) {
  const load_average = loadAverage();
  const { browser, page, errors, sizes, pixels } = await open();
  await page.goto(url, { waitUntil: "load" });
  await upAndStill(page, pixels, ready);
  // The browser is this script's child; the script itself is left out.
  const pids = () => tree(process.pid).slice(1);
  const marks = [];
  let idle = null;
  for (const step of session) {
    const t = await page.evaluate(() => performance.now());
    if (step.name) marks.push({ name: step.name, at: t });
    if (step.name === "idle") {
      await page.evaluate(() => window.__arm(false));
      if (pixels) await pixels.stop();
      await sleep(2000);
      const p = pids(), c0 = cpuTicks(p), w0 = Date.now();
      await sleep(Math.max(0, (step.wait || 10000) - 2000));
      const p2 = pids();
      idle = { cpu_percent: ((cpuTicks(p2) - c0) / HZ) / ((Date.now() - w0) / 1000) * 100, ...memory(p2), processes: p2.length };
      continue;
    }
    if (step.click) await page.mouse.click(step.click[0] * W, step.click[1] * H);
    if (step.key) {
      for (let i = 0; i < (step.repeat || 1); i++) {
        await page.keyboard.press(keyName(step.key));
        if (step.every && i + 1 < (step.repeat || 1)) await sleep(step.every);
      }
    }
    if (step.type) await page.keyboard.type(step.type, { delay: 80 });
    if (step.wait) await sleep(step.wait);
    // The next step starts after the bench's own gap between inputs.
    if (!step.wait) await sleep(step.type ? 600 : 250);
  }
  const end = await page.evaluate(() => performance.now());
  const f = await page.evaluate(() => ({ changes: window.__f.changes, frames: window.__f.frames, inputs: window.__f.inputs }));
  // A canvas step settles at its last change that is not a caret's blink (a DOM caret changes no
  // node, so a DOM step's settle never counted it); its lag is still its first change of any kind.
  f.work = f.changes;
  if (pixels) { f.changes = await pixels.changes(); f.work = await pixels.work(); }
  const steps = marks.filter((m) => m.name !== "idle").map((m, i, all) => {
    const until = all[i + 1]?.at ?? end;
    const input = f.inputs.find((t) => t >= m.at && t < until) ?? m.at;
    const changes = f.changes.filter((t) => t >= input && t < until);
    let settle = changes[0];
    for (const c of f.work.filter((t) => t >= input && t < until)) { if (c - settle >= 500) break; settle = Math.max(settle, c); }
    const frames = f.frames.filter((t) => t >= m.at && t < until);
    const gaps = frames.slice(1).map((t, j) => t - frames[j]);
    // Every input's own lag (each key of a typed word): to the first change before the next input.
    const ins = f.inputs.filter((t) => t >= m.at && t < until);
    const lags = ins.map((t, j) => f.changes.find((c) => c >= t && c < (ins[j + 1] ?? until)))
      .map((c, j) => (c === undefined ? null : c - ins[j])).filter((x) => x !== null);
    return {
      name: m.name,
      ...(args.trace ? { trace: {
        at: m.at, until, inputs: f.inputs.filter((t) => t >= m.at && t < until),
        changes: f.changes.filter((t) => t >= m.at - 50 && t < until).slice(0, 20),
      } } : {}),
      lag_ms: changes.length ? changes[0] - input : null,
      settle_ms: changes.length ? settle - input : null,
      lags_ms: lags,
      p95_ms: pct(gaps, 0.95), max_ms: gaps.length ? Math.max(...gaps) : null,
      long: gaps.filter((g) => g > 50).length, frames: frames.length,
    };
  });
  const out = { load_average, steps, idle, ...sizes(), errors };
  await browser.close();
  out.load_average_end = loadAverage();
  return out;
}

// SPEC §9's separate wheel run, as the bench's `scroll` gesture does it
// natively: 10 notches down and 10 up, 50 ms apart, over the list's centre,
// in a fresh browser. A notch is the browser's own wheel event (deltaY 100,
// pixel mode); the distance it scrolled the list is recorded beside the
// frame times, as toolkits disagree on it.
async function wheel() {
  const load_average = loadAverage();
  const { browser, page, errors, pixels } = await open();
  await page.goto(url, { waitUntil: "load" });
  // Up when it answers a click on row 0, as at startup; a selected row does not change a scroll.
  await answers(page, pixels);
  await upAndStill(page, pixels, null);
  const x = 0.36 * W, y = 0.5 * H;
  await page.mouse.move(x, y);
  const offset = () => page.evaluate(([x, y]) => {
    for (let e = document.elementFromPoint(x, y); e; e = e.parentElement) {
      const s = getComputedStyle(e);
      if (e.scrollHeight > e.clientHeight + 1 && /(auto|scroll)/.test(s.overflowY)) return e.scrollTop;
    }
    return document.scrollingElement ? document.scrollingElement.scrollTop : null;
  }, [x, y]);
  const top0 = await offset();
  const t0 = await page.evaluate(() => performance.now());
  for (let i = 0; i < 10; i++) { await page.mouse.wheel(0, 100); await sleep(50); }
  await sleep(300);
  const top1 = await offset();
  for (let i = 0; i < 10; i++) { await page.mouse.wheel(0, -100); await sleep(50); }
  await sleep(500);
  const t1 = await page.evaluate(() => performance.now());
  const frames = (await page.evaluate(() => window.__f.frames)).filter((t) => t >= t0 && t <= t1);
  const gaps = frames.slice(1).map((t, j) => t - frames[j]);
  const out = {
    load_average,
    frames: frames.length, p50_ms: pct(gaps, 0.5), p95_ms: pct(gaps, 0.95), p99_ms: pct(gaps, 0.99),
    max_ms: gaps.length ? Math.max(...gaps) : null, long: gaps.filter((g) => g > 50).length,
    // A canvas UI scrolls inside its own drawing: no element's offset says how far.
    px_per_notch: !canvas && top0 != null && top1 != null ? (top1 - top0) / 10 : null, errors,
  };
  // What the accessibility tree exposes of the list, read here because this page shows the whole
  // Inbox (the session's ends on a search with its one result archived), after the timing is done.
  // A row's line is `- option "…"`, or quoted whole (`- 'option "…"'`) when its name needs it.
  const a11y = await page.locator("body").ariaSnapshot().catch((e) => `(no snapshot: ${e})`);
  out.a11y_rows = (a11y.match(/^\s*- '?(option|row|listitem|treeitem)\b/gm) || []).length;
  if (args.trace) out.a11y_head = a11y.slice(0, 1500);
  await browser.close();
  out.load_average_end = loadAverage();
  return out;
}

const report = { name: args.name || url, browser: browserName, gpu, canvas, renderer: null, version: null, url, repeat, startups: [], runs: [], wheels: [] };
for (let r = 0; r < repeat; r++) {
  report.startups.push(await startup());
  const ready = report.startups.at(-1).input_ready_ms;
  report.runs.push(await run(ready));
  report.wheels.push(await wheel());
  console.error(`${report.name} ${browserName} #${r}: fcp ${report.startups.at(-1).fcp_ms?.toFixed(0)} ms, answers ${report.startups.at(-1).input_ready_ms?.toFixed(0)} ms, idle ${report.runs.at(-1).idle?.cpu_percent?.toFixed(2)} %, wheel p95 ${report.wheels.at(-1).p95_ms?.toFixed(1)} ms, ${report.wheels.at(-1).px_per_notch} px/notch`);
}
{
  const b = await engine.launch(launchOptions);
  report.version = b.version();
  const p = await b.newPage();
  report.renderer = await p.evaluate(() => {
    const c = document.createElement("canvas");
    const g = c.getContext("webgl2") || c.getContext("webgl");
    if (!g) return "no WebGL";
    const e = g.getExtension("WEBGL_debug_renderer_info");
    return e ? g.getParameter(e.UNMASKED_RENDERER_WEBGL) : g.getParameter(g.RENDERER);
  });
  await b.close();
}
const text = JSON.stringify(report, null, 1);
if (args.out) fs.writeFileSync(args.out, text); else console.log(text);
