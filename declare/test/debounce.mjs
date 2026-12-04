// The search field's debounce (SPEC §3: the list follows once typing pauses, at most 150 ms),
// run on Declare's own hand-driven clock, the way upstream's test/after-delay.test.mjs drives
// afterDelay. The part between "debounce: begin" and "debounce: end" in app/mail.declare is
// compiled into a bare App, so this checks the app's own text, not a copy of it.
//   node test/debounce.mjs        (after build.sh has fetched upstream/)
import assert from "node:assert";
import fs from "node:fs";
import path from "node:path";

const here = path.dirname(new URL(import.meta.url).pathname);
const up = path.join(here, "../upstream");
const { compile, settleHeadless } = await import(path.join(up, "compiler/dist/compile-node.js"));
const { settle } = await import(path.join(up, "runtime/dist/reactive.js"));
const { setTimeHost } = await import(path.join(up, "runtime/dist/wallclock.js"));

const src = fs.readFileSync(path.join(here, "../app/mail.declare"), "utf8");
const part = src.match(/\/\/ debounce: begin[^\n]*\n([\s\S]*?)\n\s*\/\/ debounce: end/);
assert.ok(part, "app/mail.declare has its debounce: begin/end markers");
const program = `App [ width = 100, height = 100,
    query: string = "",
    searched: string = "",
${part[1]}
    ]`;

// Timers and frames queue; advance(ms) runs what falls due (as upstream's fakeHost).
const host = () => {
  const h = {
    t: 1_000_000, timers: [], frames: [],
    now: () => h.t,
    setTimeout: (fn, ms) => { const id = { fn, at: h.t + ms }; h.timers.push(id); return id; },
    clearTimeout: (id) => { h.timers = h.timers.filter((x) => x !== id); h.frames = h.frames.filter((x) => x !== id); },
    frame: (fn) => { const id = { fn }; h.frames.push(id); return id; },
    cancelFrame: (id) => { h.frames = h.frames.filter((x) => x !== id); },
    showFrame: () => { const fs = h.frames; h.frames = []; for (const f of fs) f.fn(); },
    advance: (ms) => {
      const end = h.t + ms;
      for (;;) {
        h.timers.sort((a, b) => a.at - b.at);
        const next = h.timers[0];
        if (next === undefined || next.at > end) break;
        h.timers.shift();
        h.t = Math.max(h.t, next.at);
        next.fn();
      }
      h.t = end;
    },
  };
  return h;
};

let pass = 0, fail = 0;
const test = async (name, fn) => {
  const h = host();
  setTimeHost(h);
  try {
    const r = await compile(program);
    assert.deepEqual((r.errors ?? []).map((e) => e.message), [], "the debounce part compiles");
    const app = await settleHeadless(r.program);
    // One step of wall time: the frame is shown, then the clock moves on.
    const step = (ms) => { h.showFrame(); h.advance(ms); settle(); };
    await fn(app, step);
    pass++; console.log("  ok —", name);
  } catch (e) {
    fail++; console.log("  FAIL —", name, "\n     ", e.message);
  } finally {
    setTimeHost(null);
  }
};

await test("one edit is searched 150 ms after it, not before", async (app, step) => {
  app.searchTyped("a"); step(149);
  assert.equal(app.searched, "");
  step(1);
  assert.equal(app.searched, "a");
});

await test("type, add, backspace: searched 150 ms after the last edit, not after the first", async (app, step) => {
  app.searchTyped("a"); step(40);
  app.searchTyped("ab"); step(40);
  app.searchTyped("a"); step(70);   // 150 ms after the first edit, 70 ms after the last
  assert.equal(app.searched, "", "the first edit's wait was dropped");
  step(79);
  assert.equal(app.searched, "", "149 ms after the last edit");
  step(1);
  assert.equal(app.searched, "a", "150 ms after the last edit");
});

await test("Escape clears at once and drops the pending wait", async (app, step) => {
  app.searchTyped("ab"); step(50);
  app.searchCleared(); settle();
  assert.equal(app.query, ""); assert.equal(app.searched, "");
  step(500);
  assert.equal(app.searched, "", "the dropped wait never writes");
});

await test("ArrowDown inside the pause searches the typed query now, and the wait never writes again", async (app, step) => {
  app.searchTyped("ab"); step(40);
  app.searchNow(); settle();
  assert.equal(app.searched, "ab", "searched at once");
  app.searched = "x"; settle();     // a later write would show here
  step(500);
  assert.equal(app.searched, "x", "the dropped wait never writes");
});

console.log(`debounce: ${pass} passed, ${fail} failed`);
process.exit(fail ? 1 : 0);
