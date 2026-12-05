// ArrowDown from the search field, through the real key handlers in a browser (SPEC §3/§4): the
// typed query's first result is selected (aria-selected on that row, and only on it), the list
// has the focus, and Return there opens that result (the pane's sender and heading match the
// selected row's label, since results can share a subject). Each query's first result differs
// from the list before it, and one of them presses ArrowDown inside the 150 ms pause, one after.
//   node test/arrowdown.mjs [dist] [store] [port]    (default ../builds/declare, ../corpus/small)
// Chromium comes from harness/web's Playwright, as harness/web/session.mjs uses it. It reads the
// rows from the accessibility tree, so it runs on the DOM build: declare-canvas exposes no rows
// there (its session's a11y_rows is 0), and shares this source.
import path from "node:path";
import { spawn } from "node:child_process";

const here = path.dirname(new URL(import.meta.url).pathname);
const root = path.join(here, "../..");
const [dist = path.join(root, "builds/declare"), store = path.join(root, "corpus/small"), port = "8870"] =
  process.argv.slice(2);
const { chromium } = await import(path.join(root, "harness/web/node_modules/playwright/index.mjs"));
const server = spawn("node", [path.join(root, "harness/web/server.mjs"), dist, port, "--store", store], {
  stdio: "ignore",
});
await new Promise((r) => setTimeout(r, 1500));

const W = 1280, H = 800;
const field = { x: 0.3406 * W, y: 0.035 * H }; // the search field, as harness/web/session.mjs finds it
const rows = (page) =>
  page.evaluate(() =>
    [...document.querySelectorAll('[role="option"]')].map((o) => ({
      text: o.getAttribute("aria-label") ?? o.textContent ?? "",
      selected: o.getAttribute("aria-selected") === "true",
    })),
  );
let browser = null;
let failed = 0;
try {
  browser = await chromium.launch();
  const page = await (await browser.newContext({ viewport: { width: W, height: H }, locale: "en-US" })).newPage();
  await page.goto(`http://127.0.0.1:${port}/`);
  await page.getByRole("option").first().waitFor({ timeout: 60000 });
  await page.waitForTimeout(1000);
  for (const [q, pause] of [["invoice", 0], ["budget review", 0], ["site survey", 400]]) {
    const before = (await rows(page))[0]?.text;
    await page.mouse.click(field.x, field.y);
    await page.keyboard.press("Control+A");
    await page.keyboard.type(q);
    if (pause) await page.waitForTimeout(pause);
    await page.keyboard.press("ArrowDown");
    await page.waitForTimeout(600);
    const after = await rows(page);
    const focus = await page.evaluate(() => document.activeElement?.getAttribute("role"));
    await page.keyboard.press("Enter");
    await page.waitForTimeout(1500);
    const snap = await page.locator("body").ariaSnapshot();
    const shown = snap.slice(snap.indexOf('- button "Reply"'));
    const pane = shown.toLowerCase();
    // What opened, as the reading pane names it: its heading (the subject) and the sender before
    // their address. A row's label starts "<sender>, <subject>", so the row that was selected is
    // the one that opened only if both match; several results can share a subject (`invoice`).
    const heading = shown.match(/- heading "(.*)" \[level=2\]/)?.[1];
    const sender = shown.match(/- text: "(.*?) </)?.[1];
    const checks = {
      "the first result differs from the list before": after[0] != null && after[0].text !== before,
      "the first result is selected, and only it": after[0]?.selected === true && after.filter((r) => r.selected).length === 1,
      "the list has the focus": focus === "listbox",
      "Return opens a result of the query": !pane.includes("select a conversation") && q.split(" ").every((w) => pane.includes(w)),
      "Return opens the selected row's message": heading != null && sender != null && after[0]?.text.startsWith(`${sender}, ${heading}`) === true,
    };
    for (const [name, ok] of Object.entries(checks)) {
      console.log(`${ok ? "ok  " : "FAIL"} ${q} (ArrowDown ${pause ? `${pause} ms after` : "inside the pause"}): ${name}`);
      if (!ok) failed++;
    }
    await page.keyboard.press("Escape");
    await page.mouse.click(field.x, field.y);
    await page.keyboard.press("Escape");
    await page.waitForTimeout(500);
  }
} finally {
  // The server stops even when Chromium did not start or did not close.
  try { await browser?.close(); } finally { server.kill(); }
}
console.log(failed ? `arrowdown: ${failed} failed` : "arrowdown: all passed");
process.exit(failed ? 1 : 0);
