// The list's row records keep their identity while what the row shows is unchanged, so the
// Table's identity match (guide/16-collections.md "Record identity") wakes nothing under that
// row. Runs the app's own rowOf (app/rows.ts).
//   node test/rows.mjs
import assert from "node:assert";
import path from "node:path";

const here = path.dirname(new URL(import.meta.url).pathname);
const { rowOf } = await import(process.env.ROWS ?? path.join(here, "../app/rows.ts"));

const msg = (over = {}) => ({
  home: "Inbox", folder: "Inbox", file: "Inbox/00001.eml", mid: "<a@x>", root: "<a@x>", references: [],
  subject: "Re: Quarterly numbers", from: { name: "Ana Lima", address: "ana@example.com" },
  date: Date.UTC(2025, 10, 3, 9, 30), snippet: "The release shipped on Friday.",
  attachments: [], subjectWords: [], senderWords: [], bodyWords: ["release", "shipped"],
  seen: true, flagged: false, ...over,
});
let n = 0;
const conversation = (over) => {
  const m = msg(over);
  n += 1;
  return { id: `c${n}`, thread: [m], here: [m], newest: m };
};

const results = [];
const check = (name, fn) => {
  try {
    fn();
    results.push(`ok   ${name}`);
  } catch (e) {
    results.push(`FAIL ${name}: ${e.message}`);
  }
};

check("the same inputs give the same record", () => {
  const c = conversation();
  assert.strictEqual(rowOf(c, ["release"], "en"), rowOf(c, ["release"], "en"));
});
check("a new search whose terms mark neither sender nor subject keeps the record", () => {
  const c = conversation();
  const a = rowOf(c, ["shipped"], "en");
  const b = rowOf(c, ["release"], "en");
  assert.deepStrictEqual(b, a);
  assert.strictEqual(b, a, "same fields, a new object");
});
check("a new search that changes the subject's marks makes a new record", () => {
  const c = conversation();
  const a = rowOf(c, ["release"], "en");
  const b = rowOf(c, ["quarterly"], "en");
  assert.notStrictEqual(b, a);
  assert.ok(b.subjectHtml.includes("<Mark t='Quarterly'/>"), b.subjectHtml);
  assert.ok(b.marked && !a.marked);
});
check("after a reuse, the first terms' marks still make a new record when they change", () => {
  const c = conversation();
  const a = rowOf(c, ["shipped"], "en");
  assert.strictEqual(rowOf(c, ["release"], "en"), a);
  const b = rowOf(c, ["ana"], "en");
  assert.notStrictEqual(b, a);
  assert.ok(b.senderHtml.includes("<Mark t='Ana'/>"), b.senderHtml);
});
check("a language change makes a new record", () => {
  const c = conversation();
  assert.notStrictEqual(rowOf(c, [], "ja"), rowOf(c, [], "en"));
});
check("a flag change makes a new record", () => {
  const c = conversation();
  const a = rowOf(c, [], "en");
  c.here[0].flagged = true;
  const b = rowOf(c, [], "en");
  assert.notStrictEqual(b, a);
  assert.ok(b.starred && !a.starred);
});

for (const r of results) console.log(r);
const failed = results.filter((r) => r.startsWith("FAIL")).length;
console.log(failed ? `rows: ${failed} failed` : `rows: ${results.length} passed`);
process.exit(failed ? 1 : 0);
