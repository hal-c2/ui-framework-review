// The page's start-up order and its store error, checked in headless Chromium on the packaged build.
//   node qt-wasm/order-check.mjs <build dir> <store> [port] [out dir]
//   PLAYWRIGHT   the playwright module (default: "playwright")
// It serves <build dir> with harness/web/server.mjs (--store <store> --isolate), then:
// 1. order: the canvas's first WebGL draw call comes before the first store request, the app's
//    first-frame signal comes before it too, and the store arrives (Mail.storeArrived is called).
// 2. error: flags.json is answered 503 once (a route in this script; the server is untouched).
//    The first attempt's mbox requests are held unanswered, so they are still open when flags.json
//    fails: the page must cancel them before it tells the app (no second download beside a dying
//    one). The app is told (Mail.storeFailed, with the URL and status), the list's Retry is clicked,
//    the store is fetched again and arrives.
// 3. write: the second write of the store into Emscripten's file system writes half its bytes and
//    throws (the real FS.write, wrapped by this script). The app is told (Mail.storeFailed), no
//    stream on a /store path is left open and /store is empty; Retry then brings the store in.
// With an out dir, it saves a picture after each part. Exit 0 only when both parts pass.
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT || "playwright");
const here = path.dirname(fileURLToPath(import.meta.url));
const [dir, store, port = "8832", out] = process.argv.slice(2);
if (!dir || !store) {
  console.error("usage: order-check.mjs <build dir> <store> [port] [out dir]");
  process.exit(2);
}
if (out) fs.mkdirSync(out, { recursive: true });
const origin = `http://127.0.0.1:${port}`;

// Before the page's own scripts: the time of the first draw call on any WebGL context, of every
// store request the page makes, and of the app's calls back into the page. The module is caught
// when the page's preRun sets firstFrame on it (index.html); storeArrived and storeFailed are
// wrapped once the first frame is signalled, before the page calls either. The module itself is
// kept as window.__module for part 3, which sets window.__failWrite before the page loads.
const probe = () => {
  const t = (window.__order = { firstDraw: null, firstFrame: null, store: [], arrived: 0, failed: [] });
  for (const C of [window.WebGLRenderingContext, window.WebGL2RenderingContext]) {
    if (!C) continue;
    for (const name of ["drawArrays", "drawElements", "drawArraysInstanced", "drawElementsInstanced", "drawRangeElements"]) {
      const f = C.prototype[name];
      if (typeof f !== "function") continue;
      C.prototype[name] = function (...a) {
        t.firstDraw ??= performance.now();
        return f.apply(this, a);
      };
    }
  }
  const fetch0 = window.fetch;
  window.fetch = function (input, init) {
    const url = typeof input === "string" || input instanceof URL ? String(input) : input.url;
    if (/(^|\/)store\//.test(new URL(url, location.href).pathname)) t.store.push({ url, at: performance.now() });
    return fetch0.call(this, input, init);
  };
  Object.defineProperty(Object.prototype, "firstFrame", {
    configurable: true,
    set(signal) {
      const m = this;
      Object.defineProperty(m, "firstFrame", {
        configurable: true, writable: true, enumerable: true,
        value: () => {
          t.firstFrame ??= performance.now();
          window.__module = m;
          if (window.__failWrite) {
            const write = m.FS.write;
            let n = 0;
            m.FS.write = (stream, buffer, offset, length, ...rest) => {
              if (!window.__failWrite || !stream.path?.startsWith("/store/") || ++n !== window.__failWrite) {
                return write(stream, buffer, offset, length, ...rest);
              }
              write(stream, buffer, offset, Math.floor(length / 2), ...rest);
              throw new Error(`injected: ${stream.path} half written`);
            };
          }
          const arrived = m.storeArrived, failed = m.storeFailed;
          m.storeArrived = () => { t.arrived++; return arrived(); };
          m.storeFailed = (why) => { t.failed.push(why); return failed(why); };
          return signal();
        },
      });
    },
  });
};

const server = spawn(process.execPath, [path.join(here, "../harness/web/server.mjs"), dir, port, "--store", store, "--isolate"],
  { stdio: ["ignore", "pipe", "inherit"] });
await new Promise((ok) => server.stdout.once("data", ok));

const browser = await chromium.launch();
const fails = [];
const check = (ok, what) => {
  console.log(`${ok ? "ok  " : "FAIL"} ${what}`);
  if (!ok) fails.push(what);
};
const open = async () => {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
  page.on("pageerror", (e) => console.log(`pageerror: ${e.message}`));
  page.on("console", (m) => m.type() === "error" && console.log(`console.error: ${m.text()}`));
  await page.addInitScript(probe);
  return page;
};
const state = (page) => page.evaluate(() => window.__order);
const until = async (page, test, what, ms = 120_000) => {
  try {
    await page.waitForFunction(test, null, { timeout: ms, polling: 100 });
    return true;
  } catch {
    check(false, `${what} within ${ms / 1000} s`);
    return false;
  }
};

try {
  {
    const page = await open();
    await page.goto(`${origin}/`);
    if (await until(page, () => window.__order.arrived > 0, "the store arrives")) {
      const s = await state(page);
      const first = Math.min(...s.store.map((r) => r.at));
      console.log(`order: first draw ${s.firstDraw?.toFixed(1)} ms, first-frame signal ${s.firstFrame?.toFixed(1)} ms, ` +
        `first store request ${first.toFixed(1)} ms (${s.store.length} requests)`);
      check(s.firstDraw !== null && s.firstDraw < first, "the first WebGL draw comes before the first store request");
      check(s.firstFrame !== null && s.firstFrame <= first, "the first-frame signal comes before the first store request");
      check(s.store.some((r) => r.url.endsWith("flags.json")) && s.store.filter((r) => r.url.endsWith(".mbox")).length === 4,
        "flags.json and the four mbox files are requested");
      check(s.failed.length === 0 && s.arrived === 1, "Mail.storeArrived once, Mail.storeFailed never");
      await page.waitForTimeout(1500);
      if (out) await page.screenshot({ path: path.join(out, "1-store-arrived.png") });
    }
    await page.close();
  }
  {
    const page = await open();
    let refused = 0, retried = false;
    const aborted = [];
    page.on("requestfailed", (r) => {
      if (r.url().endsWith(".mbox") && /ERR_ABORTED/.test(r.failure()?.errorText ?? "")) aborted.push(r.url());
    });
    // Held, never answered: only the page's own cancel ends them.
    await page.route("**/store/*.mbox", (route) => (retried ? route.fallback() : undefined));
    await page.route("**/store/flags.json", (route) => {
      if (refused++ === 0) return route.fulfill({ status: 503, body: "busy" });
      return route.fallback();
    });
    await page.goto(`${origin}/`);
    if (await until(page, () => window.__order.failed.length > 0, "the app is told the store failed")) {
      const s = await state(page);
      check(s.failed.length === 1 && /store\/flags\.json: HTTP 503/.test(s.failed[0]),
        `Mail.storeFailed says which request failed ("${s.failed[0]}")`);
      check(s.arrived === 0, "nothing arrives while flags.json fails");
      await page.waitForTimeout(1500);
      check(aborted.length === 4, `the failed attempt cancels its four open mbox requests (${aborted.length} cancelled)`);
      if (out) await page.screenshot({ path: path.join(out, "2-store-error.png") });
      // Retry is centred under the message in the list: SPEC §2 puts the list at x 220–700, from
      // y 88 (under its header) to 800, so its centre is (460, 444); the 32 px button sits below
      // a one-line message (about 19 px) and 12 px of spacing, centred on (460, 460).
      retried = true;
      await page.mouse.click(460, 460);
      if (await until(page, () => window.__order.arrived > 0, "the store arrives after Retry")) {
        const t = await state(page);
        check(t.store.filter((r) => r.url.endsWith("flags.json")).length === 2, "Retry fetched flags.json again");
        check(t.failed.length === 1 && t.arrived === 1, "Retry: Mail.storeArrived once, no second failure");
        await page.waitForTimeout(1500);
        if (out) await page.screenshot({ path: path.join(out, "3-after-retry.png") });
      }
    }
    await page.close();
  }
  {
    const page = await open();
    await page.addInitScript(() => (window.__failWrite = 2));
    // The /store streams still open, and what /store holds, on the real file system.
    const fsState = () => page.evaluate(() => {
      const FS = window.__module.FS;
      return {
        open: FS.streams.filter((s) => s?.path?.startsWith("/store/")).map((s) => s.path),
        files: FS.readdir("/store").filter((f) => f !== "." && f !== ".."),
      };
    });
    await page.goto(`${origin}/`);
    if (await until(page, () => window.__order.failed.length > 0, "the app is told a store write failed")) {
      const s = await state(page);
      const f = await fsState();
      check(s.failed.length === 1 && /injected: \/store\/.* half written/.test(s.failed[0]),
        `Mail.storeFailed says the write failed ("${s.failed[0]}")`);
      check(s.arrived === 0, "nothing arrives when a write fails");
      check(f.open.length === 0, `a failed write leaves no /store stream open (${f.open.join(", ") || "none"})`);
      check(f.files.length === 0, `a failed write leaves /store empty (${f.files.join(", ") || "empty"})`);
      await page.waitForTimeout(1500);
      if (out) await page.screenshot({ path: path.join(out, "4-write-error.png") });
      await page.evaluate(() => (window.__failWrite = 0));
      await page.mouse.click(460, 460); // Retry, placed as in part 2
      if (await until(page, () => window.__order.arrived > 0, "the store arrives after Retry from a failed write")) {
        const t = await state(page);
        const g = await fsState();
        check(t.failed.length === 1 && t.arrived === 1, "Retry after a failed write: Mail.storeArrived once, no second failure");
        check(g.open.length === 0, `Retry leaves no /store stream open (${g.open.join(", ") || "none"})`);
        await page.waitForTimeout(1500);
        if (out) await page.screenshot({ path: path.join(out, "5-after-write-retry.png") });
      }
    }
    await page.close();
  }
} finally {
  await browser.close();
  server.kill();
}
console.log(fails.length ? `order-check: ${fails.length} failed` : "order-check: all passed");
process.exit(fails.length ? 1 : 0);
