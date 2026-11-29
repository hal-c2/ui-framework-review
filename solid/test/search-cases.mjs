// Runs the app's own store and search code over corpus/search-cases.json:
//   node test/search-cases.mjs <store> small|large
// and compares each case's count, top-10 conversation order and the subject and
// sender marks (SPEC §3). Other row fields that differ are listed too.
import fs from "node:fs";
import path from "node:path";
import { FOLDERS } from "../src/mail.ts";
import { readFolder } from "../src/folder.ts";
import { conversations, marks, search, threads } from "../src/search.ts";
import { stripPrefix, words } from "../src/text.ts";

const [store, set] = process.argv.slice(2);
const here = path.dirname(new URL(import.meta.url).pathname);
const cases = JSON.parse(fs.readFileSync(path.join(here, "../../corpus/search-cases.json"), "utf8"))[set].cases;
const flags = JSON.parse(fs.readFileSync(path.join(store, "flags.json"), "utf8"));

const t0 = performance.now();
const msgs = [];
for (const folder of FOLDERS) {
  const buf = new Uint8Array(fs.readFileSync(path.join(store, `${folder}.mbox`)));
  for (const s of (await readFolder(folder, buf)).summaries) {
    const f = flags[s.file] ?? [];
    msgs.push({ ...s, folder, seen: f.includes("seen"), flagged: f.includes("flagged") });
  }
}
console.log(`${msgs.length} messages read in ${(performance.now() - t0).toFixed(0)} ms`);
const byRoot = threads(msgs);

// marks are UTF-16 ranges here and code point ranges in the reference
const cp = (text, [a, b]) => [Array.from(text.slice(0, a)).length, Array.from(text.slice(0, b)).length];

let agree = 0;
for (const c of cases) {
  const q = words(c.query);
  const got = search(conversations(byRoot, c.folder), q);
  const diffs = [];
  if (got.length !== c.count) diffs.push(`count ${got.length} != ${c.count}`);
  const ids = got.slice(0, 10).map((r) => r.id);
  const want = c.top.map((r) => r.conversation);
  if (JSON.stringify(ids) !== JSON.stringify(want)) diffs.push(`order ${JSON.stringify(ids)} != ${JSON.stringify(want)}`);
  const extra = [];
  got.slice(0, 10).forEach((r, i) => {
    const ref = c.top[i];
    if (!ref || ref.conversation !== r.id) return;
    const m = r.newest;
    const sender = m.from.name || m.from.address;
    const subject = stripPrefix(m.subject);
    if (q.length) {
      const sm = marks(subject, q).map((x) => cp(subject, x));
      const fm = marks(sender, q).map((x) => cp(sender, x));
      if (JSON.stringify(sm) !== JSON.stringify(ref.subject_marks)) diffs.push(`row ${i} subject marks ${JSON.stringify(sm)} != ${JSON.stringify(ref.subject_marks)}`);
      if (JSON.stringify(fm) !== JSON.stringify(ref.sender_marks)) diffs.push(`row ${i} sender marks ${JSON.stringify(fm)} != ${JSON.stringify(ref.sender_marks)}`);
    }
    const row = {
      file: m.file, sender, subject, date: new Date(m.date).toISOString().replace(".000", ""),
      count: r.thread.length, unread: r.here.some((x) => !x.seen), starred: r.here.some((x) => x.flagged),
      attachment: r.thread.some((x) => x.attachments.length > 0), snippet: m.snippet,
    };
    for (const [k, v] of Object.entries(row)) if (v !== ref[k]) extra.push(`row ${i} ${k} ${JSON.stringify(v)} != ${JSON.stringify(ref[k])}`);
  });
  if (!diffs.length) agree++;
  console.log(`${diffs.length ? "DIFF" : "ok  "} ${c.folder} ${JSON.stringify(c.query)} ${got.length}`);
  for (const d of [...diffs, ...extra]) console.log(`     ${d}`);
}
console.log(`${set} ${agree}/${cases.length}`);
process.exitCode = agree === cases.length ? 0 : 1;
