// ArrowDown from the search field, through the real key handlers in a browser (SPEC §3/§4): the
// typed query's first result is selected (aria-selected on that row, and only on it), the list
// has the focus, and Return there opens that result (the pane's sender and subject are exactly the
// selected row's, since results can share a subject or start with another's). Each query's first
// result differs from the list before it, and one of them presses ArrowDown inside the 150 ms
// pause, one after.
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
// The app's own rules for what a row says, so the comparison below cannot drift from them.
const { stripPrefix } = await import(path.join(here, "../app/text.ts"));
const { tr } = await import(path.join(here, "../app/i18n.ts"));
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
// What opened, as the reading pane names it in an ariaSnapshot: its heading (the subject) and the
// sender before their address. The snapshot is YAML: a node's key is `role "<name as JSON>"`, put in
// single quotes ('' for ') when the key needs quoting, and a text value is a double-quoted string
// (\\ \" \b \f \n \r \t \xHH) when it needs quoting, plain otherwise. Both layers are undone, so a
// subject with quotes or backslashes compares with the row label as the text it is.
const unsingle = (s) => (s.length > 1 && s.startsWith("'") && s.endsWith("'") ? s.slice(1, -1).replace(/''/g, "'") : s);
const undouble = (s) =>
  s.length > 1 && s.startsWith('"') && s.endsWith('"')
    ? s.slice(1, -1).replace(/\\(x[0-9a-fA-F]{2}|.)/g, (_, e) =>
        e.length === 3 ? String.fromCharCode(parseInt(e.slice(1), 16)) : ({ b: "\b", f: "\f", n: "\n", r: "\r", t: "\t" })[e] ?? e)
    : s;
const opened = (snap) => {
  let heading, sender;
  for (const raw of snap.split("\n")) {
    const item = raw.replace(/^\s*- /, "");
    const text = item.match(/^text: (.*)$/);
    if (text) {
      sender ??= undouble(text[1]).match(/^(.*?) </)?.[1];
      continue;
    }
    const key = unsingle(item.replace(/:$/, "")).match(/^heading ("(?:[^"\\]|\\.)*") \[level=2\]$/);
    if (key) heading ??= JSON.parse(key[1]);
  }
  return { heading, sender };
};
// Whether the pane shows the message a row stands for. No conversation id reaches the DOM or the
// accessibility tree (a row exposes only its label, aria-selected and its position), so this
// compares what both show, exactly. A row's label is `[sender, subject, ...states].join(", ")`
// with the subject through stripPrefix and the states in that order (app/rows.ts:73, :80, :98);
// the pane's heading is the subject as sent, `Re:` and all (headerFor, app/app.ts:267), and its
// sender line is `name <address>` (app/app.ts:271). So the heading goes through the same
// stripPrefix, and the label must be one of the eight it can be for that sender and subject.
// Labels are in English: the page runs with locale en-US and the app starts in English.
const STATES = ["unread", "starred", "attachmentMark"].map((k) => tr("en", k));
const sameMessage = (label, { heading, sender }) => {
  if (label == null || heading == null || sender == null) return false;
  const shown = [sender, stripPrefix(heading)];
  for (let set = 0; set < 1 << STATES.length; set++) {
    if (label === [...shown, ...STATES.filter((_, i) => set & (1 << i))].join(", ")) return true;
  }
  return false;
};
// The check this replaced, kept only to show in the self-check below what it got wrong.
const prefixMatch = (label, { heading, sender }) =>
  heading != null && sender != null && label?.startsWith(`${sender}, ${heading}`) === true;
let browser = null;
let failed = 0;
try {
  browser = await chromium.launch();
  const context = await browser.newContext({ viewport: { width: W, height: H }, locale: "en-US" });
  // The decoding above, against Playwright's own snapshot of names that need each kind of escape.
  const probe = await context.newPage();
  const subject = `Re: "April" \\ it's`, from = `"Ann \\ Bo" Lee`;
  await probe.setContent(`<h2></h2><div></div>`);
  await probe.evaluate(([h, t]) => {
    document.querySelector("h2").textContent = h;
    document.querySelector("div").textContent = t;
  }, [subject, `${from} <ann@example.com>`]);
  const decoded = opened(await probe.locator("body").ariaSnapshot());
  const decodes = decoded.heading === subject && decoded.sender === from;
  console.log(`${decodes ? "ok  " : "FAIL"} the snapshot's names decode to their text (${JSON.stringify(decoded)})`);
  if (!decodes) failed++;
  // The row-to-pane comparison, on panes read back the same way: one row whose subject only
  // starts with the pane's (another message), one row whose pane keeps the `Re:` the row drops
  // (the same message), and the same message with all three states on its row.
  for (const [label, paneSubject, paneFrom, same] of [
    ["Ana, Invoice follow-up", "Invoice", "Ana", false],
    ["Ana, Invoice", "Re: Invoice", "Ana", true],
    [`Ana, Invoice, ${STATES.join(", ")}`, "RE: Fwd: Invoice", "Ana", true],
    ["Ana, Invoice", "Invoice", "Ann", false],
  ]) {
    await probe.evaluate(([h, t]) => {
      document.querySelector("h2").textContent = h;
      document.querySelector("div").textContent = t;
    }, [paneSubject, `${paneFrom} <ana@example.com>`]);
    const pane = opened(await probe.locator("body").ariaSnapshot());
    const ok = sameMessage(label, pane) === same;
    const old = prefixMatch(label, pane) === same ? "right" : "wrong";
    console.log(`${ok ? "ok  " : "FAIL"} row "${label}", pane "${paneFrom}" / "${paneSubject}": ${same ? "the same message" : "another message"} (the old prefix check was ${old})`);
    if (!ok) failed++;
  }
  await probe.close();
  const page = await context.newPage();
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
    // The row that was selected is the one that opened only if its sender and subject are the
    // pane's exactly; several results can share a subject, or start with another's (`invoice`).
    const checks = {
      "the first result differs from the list before": after[0] != null && after[0].text !== before,
      "the first result is selected, and only it": after[0]?.selected === true && after.filter((r) => r.selected).length === 1,
      "the list has the focus": focus === "listbox",
      "Return opens a result of the query": !pane.includes("select a conversation") && q.split(" ").every((w) => pane.includes(w)),
      "Return opens the selected row's message": sameMessage(after[0]?.text, opened(shown)),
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
