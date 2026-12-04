// A conversation as the list's row record, kept per conversation while what the row shows is
// unchanged (see rowOf). Its own module so test/rows.mjs can run it without the page.
import { crc32, initials, number, rowDate } from "./format.ts";
import { tr } from "./i18n.ts";
import { type Conversation, marks } from "./search.ts";
import { direction, stripPrefix } from "./text.ts";

export interface Row {
  id: string;
  sender: string;
  senderHtml: string;
  count: string;
  date: string;
  subject: string;
  subjectHtml: string;
  marked: boolean;
  snippet: string;
  unread: boolean;
  starred: boolean;
  attach: boolean;
  colour: number;
  initials: string;
  subjectRtl: boolean;
  snippetRtl: boolean;
  label: string;
}

export function escapeText(text: string): string {
  return text.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
}

/** The text with each matched range as a `<Mark>` view (see Mark in mail.declare). */
function marked(text: string, q: string[]): { html: string; any: boolean } {
  const ranges = q.length ? marks(text, q) : [];
  if (!ranges.length) return { html: escapeText(text), any: false };
  let html = "";
  let at = 0;
  for (const [s, e] of ranges) {
    html += escapeText(text.slice(at, s));
    html += `<Mark t='${escapeText(text.slice(s, e))}'/>`;
    at = e;
  }
  return { html: html + escapeText(text.slice(at)), any: true };
}

/** hsl(h, 45 %, 42 %) as 0xRRGGBB, the form Declare's colours take. */
function hslNumber(h: number, s = 0.45, l = 0.42): number {
  const a = s * Math.min(l, 1 - l);
  const f = (n: number) => {
    const k = (n + h / 30) % 12;
    return Math.round(255 * (l - a * Math.max(-1, Math.min(k - 3, 9 - k, 1))));
  };
  return (f(0) << 16) | (f(8) << 8) | f(4);
}

// Each conversation keeps its row record while what the row shows is unchanged, so the
// Table's identity match (the `id` convention, then ===; guide/16-collections.md "Record
// identity") finds the same object and nothing under that row wakes. A flag or a language
// makes new records only for the rows it changes; a new search, only for the rows whose
// sender or subject marks it changes (the search terms are in no other field).
const rowCache = new Map<string, { key: string; terms: string; row: Row }>();

export function rowOf(c: Conversation, q: string[], lang: string): Row {
  const m = c.newest;
  const unread = c.here.some((x) => !x.seen);
  const starred = c.here.some((x) => x.flagged);
  const attach = c.thread.some((x) => x.attachments.length > 0);
  const key = `${lang}\u0000${m.file}\u0000${c.thread.length}\u0000${+unread}${+starred}${+attach}`;
  const terms = q.join("\u0000");
  const kept = rowCache.get(c.id);
  if (kept?.key === key && kept.terms === terms) return kept.row;
  const sender = m.from.name || m.from.address;
  const subject = stripPrefix(m.subject);
  const s1 = marked(sender, q);
  const s2 = marked(subject, q);
  if (kept?.key === key && kept.row.senderHtml === s1.html && kept.row.subjectHtml === s2.html) {
    kept.terms = terms;
    return kept.row;
  }
  const states = [unread ? tr(lang, "unread") : "", starred ? tr(lang, "starred") : "", attach ? tr(lang, "attachmentMark") : ""];
  const row: Row = {
    id: c.id,
    sender,
    senderHtml: s1.html,
    count: c.thread.length > 1 ? `(${number(c.thread.length, lang)})` : "",
    date: rowDate(m.date, lang),
    subject,
    subjectHtml: s2.html,
    marked: s1.any || s2.any,
    snippet: m.snippet,
    unread,
    starred,
    attach,
    colour: hslNumber(crc32(m.from.address.toLowerCase()) % 360),
    initials: initials(m.from.name, m.from.address),
    subjectRtl: direction(subject) === "rtl",
    snippetRtl: direction(m.snippet) === "rtl",
    label: [sender, subject, ...states.filter(Boolean)].join(", "),
  };
  rowCache.set(c.id, { key, terms, row });
  return row;
}
