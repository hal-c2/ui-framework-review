// The mail model behind mail.declare. Declare's constraints cannot see into a script, so
// every function here is a function of the arguments it is called with: the program passes
// `rev` (bumped after every change to the messages) or `openRev` (bumped when the open
// message has been parsed), and Declare re-derives whatever reads them.
import { badAddress, draftMessage, hasAddress } from "./draft.ts";
import { fileName, messageBytes } from "./folder.ts";
import { crc32, initials, longDate, number, rowDate, size } from "./format.ts";
import { tr } from "./i18n.ts";
import { type Loaded, loadStore } from "./loader.ts";
import { type Folder, isAttachment, type Parsed, parse, summarise } from "./mail.ts";
import { type Conversation, conversations, marks, type Msg, search, threads } from "./search.ts";
import { frameDocument } from "./sanitise.ts";
import { direction, stripPrefix, words } from "./text.ts";

// ── the store ─────────────────────────────────────────────────────────────

let store: Loaded | undefined;
let msgs: Msg[] = [];
const drafts = new Map<string, Uint8Array>();
let storeRev = 0;
let byRootAt = -1;
let byRootMap = new Map<string, Msg[]>();

/** Marks a change to the messages; the program bumps its own `rev` after every call that does. */
function touch() {
  storeRev++;
}

function byRoot(): Map<string, Msg[]> {
  if (byRootAt !== storeRev) {
    byRootMap = threads(msgs);
    byRootAt = storeRev;
  }
  return byRootMap;
}

/** Fetches and parses the store; resolves when the list can be drawn. */
function startLoad(): Promise<number> {
  return loadStore().then((loaded) => {
    store = loaded;
    msgs = loaded.summaries.map((s) => {
      const f = loaded.flags[s.file] ?? [];
      return { ...s, folder: s.home, seen: f.includes("seen"), flagged: f.includes("flagged") };
    });
    touch();
    performance.mark("store-loaded");
    return msgs.length;
  });
}

function raw(m: Msg): Uint8Array {
  const draft = drafts.get(m.file);
  if (draft) return draft;
  const f = store!.folders[m.home];
  return messageBytes(f.bytes, f.ranges[Number(m.file.slice(-9, -4)) - 1]);
}

const asFolder = (f: string) => f as Folder;

// ── the list ──────────────────────────────────────────────────────────────

interface Row {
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

let rowsAt = "";
let rowsCache: Conversation[] = [];

function conversationRows(r: number, folder: string, query: string): Conversation[] {
  const key = `${r}\u0000${folder}\u0000${query}`;
  if (key !== rowsAt) {
    rowsCache = search(conversations(byRoot(), asFolder(folder)), words(query));
    rowsAt = key;
  }
  return rowsCache;
}

function escapeText(text: string): string {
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
// identity") finds the same object and nothing under that row wakes. A new search, a flag
// or a language makes new records only for the rows it changes.
const rowCache = new Map<string, { key: string; row: Row }>();

function rowOf(c: Conversation, q: string[], lang: string): Row {
  const m = c.newest;
  const unread = c.here.some((x) => !x.seen);
  const starred = c.here.some((x) => x.flagged);
  const attach = c.thread.some((x) => x.attachments.length > 0);
  const key = `${lang}\u0000${q.join("\u0000")}\u0000${m.file}\u0000${c.thread.length}\u0000${+unread}${+starred}${+attach}`;
  const kept = rowCache.get(c.id);
  if (kept?.key === key) return kept.row;
  const sender = m.from.name || m.from.address;
  const subject = stripPrefix(m.subject);
  const s1 = marked(sender, q);
  const s2 = marked(subject, q);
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
  rowCache.set(c.id, { key, row });
  return row;
}

/** The open folder's conversations, searched and ranked, as the list's dataset. */
function rowsFor(r: number, folder: string, query: string, lang: string): { rows: Row[]; total: number } {
  if (!store) return { rows: [], total: 0 };
  const list = conversationRows(r, folder, query);
  const q = words(query);
  return { rows: list.map((c) => rowOf(c, q, lang)), total: list.length };
}

function countText(lang: string, n: number): string {
  return tr(lang, n === 1 && lang === "en" ? "count.one" : "count.other", { n: number(n, lang) });
}

/** The folder's number: unread messages, or every message in Drafts; "" for none. */
function folderCount(r: number, folder: string, lang: string): string {
  let n = 0;
  for (const m of msgs) if (m.folder === folder && (folder === "Drafts" || !m.seen)) n++;
  return n ? number(n, lang) : "";
}

/** The id after `id` in the list (else the one before), for the selection to move to. */
function neighbour(r: number, folder: string, query: string, id: string): string {
  const list = conversationRows(r, folder, query);
  const i = list.findIndex((c) => c.id === id);
  if (i < 0) return "";
  return (list[i + 1] ?? list[i - 1])?.id ?? "";
}

function hasConversation(r: number, id: string): boolean {
  return byRoot().has(id);
}

function inFolder(id: string, folder: string): Msg[] {
  return byRoot().get(id)?.filter((m) => m.folder === folder) ?? [];
}

function flipRead(id: string, folder: string) {
  const here = inFolder(id, folder);
  if (!here.length) return;
  if (here.some((m) => !m.seen)) for (const m of here) m.seen = true;
  else here.reduce((a, b) => (b.date > a.date ? b : a)).seen = false;
  touch();
}

function flipStar(id: string, folder: string) {
  const all = byRoot().get(id) ?? [];
  const starred = inFolder(id, folder).some((m) => m.flagged);
  if (starred) for (const m of all) m.flagged = false;
  else for (const m of inFolder(id, folder)) m.flagged = true;
  touch();
}

function isStarred(r: number, id: string, folder: string): boolean {
  return inFolder(id, folder).some((m) => m.flagged);
}

function isUnread(r: number, id: string, folder: string): boolean {
  return inFolder(id, folder).some((m) => !m.seen);
}

/** Moves the conversation's Inbox messages to Archive. */
function archiveConversation(id: string) {
  for (const m of byRoot().get(id) ?? []) if (m.folder === "Inbox") m.folder = "Archive";
  touch();
}

// ── the open conversation ─────────────────────────────────────────────────

interface Part {
  name: string;
  type: string;
  size: number;
  url: string;
}

interface Open {
  id: string;
  thread: Msg[];
  msg: Msg;
  parsed: Parsed;
  attachments: Part[];
  cid: Map<string, string>;
  urls: string[];
}

let current: Open | undefined;
let opening = 0;
const earlierText = new Map<string, string>();

/** Marks the conversation read and parses the message it opens on; resolves when it is shown. */
function openConversation(id: string): Promise<void> {
  const token = ++opening;
  const all = byRoot().get(id) ?? [];
  for (const m of all) m.seen = true;
  touch();
  const thread = [...all].sort((a, b) => a.date - b.date);
  // The message a conversation opens on: its newest, unless that is one of my drafts.
  const msg = thread.filter((m) => m.folder !== "Drafts").at(-1) ?? thread.at(-1);
  if (!msg) return Promise.resolve();
  return parse(raw(msg)).then((parsed) => {
    if (token !== opening) return;
    if (current) for (const u of current.urls) URL.revokeObjectURL(u);
    earlierText.clear();
    const urls: string[] = [];
    const url = (bytes: ArrayBuffer, type: string) => {
      const u = URL.createObjectURL(new Blob([bytes], { type }));
      urls.push(u);
      return u;
    };
    const cid = new Map<string, string>();
    const attachments: Part[] = [];
    for (const a of parsed.email.attachments) {
      const bytes = a.content as ArrayBuffer;
      if (a.contentId) cid.set(a.contentId.replace(/^<|>$/g, ""), url(bytes, a.mimeType));
      if (isAttachment(a)) {
        attachments.push({ name: a.filename ?? "", type: a.mimeType, size: bytes.byteLength, url: url(bytes, a.mimeType) });
      }
    }
    current = { id, thread, msg, parsed, attachments, cid, urls };
    performance.mark("message-shown");
  });
}

function closeConversation() {
  opening++;
  if (current) for (const u of current.urls) URL.revokeObjectURL(u);
  current = undefined;
}

function hasHtml(openRev: number): boolean {
  return !!current?.parsed.hasHtml;
}

let frameAt = "";
let frameCache = { doc: "", blocked: 0 };

function frame(openRev: number, load: boolean) {
  const key = `${openRev}:${load}`;
  if (key !== frameAt) {
    frameAt = key;
    frameCache = current?.parsed.hasHtml ? frameDocument(current.parsed.email.html ?? "", current.cid, load) : { doc: "", blocked: 0 };
  }
  return frameCache;
}

/** The sanitised `srcdoc` for the mail frame; "" for a plain message. */
function frameFor(openRev: number, load: boolean): string {
  return frame(openRev, load).doc;
}

function blockedFor(openRev: number, load: boolean): number {
  return frame(openRev, load).blocked;
}

const measure = (() => {
  let ctx: CanvasRenderingContext2D | null = null;
  return (text: string, px: number, weight = "400") => {
    ctx ??= document.createElement("canvas").getContext("2d");
    if (!ctx) return text.length * px * 0.55;
    ctx.font = `${weight} ${px}px ${getComputedStyle(document.body).fontFamily || "sans-serif"}`;
    return ctx.measureText(text).width;
  };
})();

/** Names that fit in one line of `width`, and "+ n more" for the rest. */
function names(list: Array<{ name: string; address: string }>, width: number, lang: string): string {
  const all = list.map((a) => a.name || a.address);
  for (let k = all.length; k > 0; k--) {
    const shown = all.slice(0, k).join(", ");
    const rest = all.length - k;
    const text = rest ? `${shown} ${tr(lang, "more", { n: number(rest, lang) })}` : shown;
    if (k === 1 || measure(text, 13) <= width) return text;
  }
  return "";
}

interface Header {
  subject: string;
  subjectRtl: boolean;
  from: string;
  date: string;
  to: string;
  cc: string;
}

function headerFor(openRev: number, lang: string): Header {
  if (!current) return { subject: "", subjectRtl: false, from: "", date: "", to: "", cc: "" };
  const e = current.parsed.email;
  const f = e.from ?? { name: current.msg.from.name, address: current.msg.from.address };
  const flat = (list: typeof e.to) =>
    (list ?? []).flatMap((a) => (a.group ? a.group : [a])).map((a) => ({ name: a.name ?? "", address: a.address ?? "" }));
  const to = flat(e.to);
  const cc = flat(e.cc);
  const subject = e.subject ?? current.msg.subject;
  return {
    subject,
    subjectRtl: direction(subject) === "rtl",
    from: f.name ? `${f.name} <${f.address}>` : (f.address ?? ""),
    date: longDate(current.msg.date, lang),
    to: to.length ? `${tr(lang, "header.to")}: ${names(to, 540 - 60, lang)}` : "",
    cc: cc.length ? `${tr(lang, "header.cc")}: ${names(cc, 540 - 60, lang)}` : "",
  };
}

interface Earlier {
  id: string;
  i: number;
  file: string;
  line: string;
  text: string;
  rtl: boolean;
}

/** The thread's other messages, oldest first, as one-line rows above the open one. */
function earlierFor(openRev: number, expRev: number, lang: string): { rows: Earlier[] } {
  if (!current) return { rows: [] };
  const rows = current.thread
    .filter((m) => m !== current!.msg)
    .map((m, i) => {
      const text = earlierText.get(m.file) ?? "";
      return {
        id: m.file,
        i,
        file: m.file,
        line: `${m.from.name || m.from.address} · ${rowDate(m.date, lang)} · ${m.snippet}`,
        text,
        rtl: direction(text || m.snippet) === "rtl",
      };
    });
  return { rows };
}

/** Parses an earlier message for its body text; resolves when `earlierFor` has it. */
function expandEarlier(file: string): Promise<void> {
  const m = current?.thread.find((x) => x.file === file);
  if (!m || earlierText.has(file)) return Promise.resolve();
  return parse(raw(m)).then(({ text }) => {
    earlierText.set(file, text.replace(/\n+$/, ""));
  });
}

interface Para {
  id: string;
  html: string;
  level: number;
  rtl: boolean;
}

const URLS = /\bhttps?:\/\/[^\s<>"')\]]+/g;

function linked(line: string): string {
  let out = "";
  let at = 0;
  for (const m of line.matchAll(URLS)) {
    out += escapeText(line.slice(at, m.index));
    out += `<a href="${escapeText(m[0])}">${escapeText(m[0])}</a>`;
    at = m.index! + m[0].length;
  }
  return out + escapeText(line.slice(at));
}

/**
 * The body text as paragraphs: runs of lines with the same quote depth and direction,
 * each line's URLs as links, so a quote bar can stand beside each run.
 */
function plainFor(openRev: number): { paras: Para[] } {
  if (!current) return { paras: [] };
  const paras: Para[] = [];
  for (const raw of current.parsed.text.replace(/\n+$/, "").split("\n")) {
    const q = /^(\s*>)+/.exec(raw);
    const level = q ? (q[0].match(/>/g) ?? []).length : 0;
    const line = q ? raw.slice(q[0].length).replace(/^ /, "") : raw;
    const rtl = direction(line) === "rtl";
    const last = paras.at(-1);
    if (last && last.level === level && (line.trim() === "" || last.rtl === rtl)) last.html += `<br>${linked(line)}`;
    else paras.push({ id: String(paras.length), html: linked(line), level, rtl });
  }
  return { paras };
}

interface Card {
  id: string;
  i: number;
  name: string;
  meta: string;
  image: string;
  icon: string;
  label: string;
}

/** Middle-elides a file name to `width` at 13 px, keeping its extension in view. */
function middle(name: string, width: number): string {
  if (measure(name, 13, "500") <= width) return name;
  const chars = Array.from(name);
  let keep = chars.length - 1;
  while (keep > 2) {
    const head = chars.slice(0, Math.ceil(keep / 2)).join("");
    const tail = chars.slice(chars.length - Math.floor(keep / 2)).join("");
    const text = `${head}…${tail}`;
    if (measure(text, 13, "500") <= width) return text;
    keep--;
  }
  return name;
}

function iconFor(type: string): string {
  if (type.startsWith("image/")) return "file-image";
  if (type === "application/pdf") return "file-pdf";
  if (type === "text/calendar") return "file-calendar";
  if (type === "text/csv") return "file-table";
  if (type.startsWith("text/")) return "file-text";
  if (type.includes("zip")) return "file-zip";
  return "file";
}

function cardsFor(openRev: number, lang: string): { cards: Card[]; count: number } {
  const parts = current?.attachments ?? [];
  const cards = parts.map((p, i) => {
    const kind = p.type.split("/")[1]?.toUpperCase() ?? p.type;
    const meta = `${kind} · ${size(p.size, lang)}`;
    return {
      id: `${openRev}:${i}`,
      i,
      name: middle(p.name, 160 - 12 - 48 - 10 - 10),
      meta,
      image: p.type.startsWith("image/") ? p.url : "",
      icon: iconFor(p.type),
      label: `${p.name}, ${meta}`,
    };
  });
  return { cards, count: cards.length };
}

function previewUrl(openRev: number, i: number): string {
  return current?.attachments[i]?.url ?? "";
}

/** Open: the system handler, a new tab on the web. */
function openPart(i: number) {
  const p = current?.attachments[i];
  if (p) window.open(p.url, "_blank", "noopener");
}

/** Save: a download of the decoded bytes. */
function savePart(i: number) {
  const p = current?.attachments[i];
  if (!p) return;
  const a = document.createElement("a");
  a.href = p.url;
  a.download = p.name || "attachment";
  document.body.append(a);
  a.click();
  a.remove();
}

// ── the composer ──────────────────────────────────────────────────────────

let replyTo: Msg | undefined;

interface Reply {
  to: string;
  subject: string;
  body: string;
}

/** The reply's fields for the open conversation's message; resolves once its text is quoted. */
function startReply(lang: string): Promise<Reply> {
  const m = current?.msg;
  replyTo = m;
  if (!m) return Promise.resolve({ to: "", subject: "", body: "" });
  const name = m.from.name || m.from.address;
  return parse(raw(m)).then(({ text }) => {
    const head = tr(lang, "compose.wrote", { date: longDate(m.date, lang), name });
    const lines = text.replace(/\n+$/, "").split("\n").map((l) => (l ? `> ${l}` : ">"));
    return {
      to: m.from.name ? `${m.from.name} <${m.from.address}>` : m.from.address,
      subject: `Re: ${stripPrefix(m.subject)}`,
      body: `\n${head}\n${lines.join("\n")}\n`,
    };
  });
}

function toError(lang: string, to: string): string {
  const bad = badAddress(to);
  return !hasAddress(to) ? tr(lang, "err.to.required") : bad ? tr(lang, "err.to.invalid", { entry: bad }) : "";
}

function ccError(lang: string, cc: string): string {
  const bad = badAddress(cc);
  return bad ? tr(lang, "err.to.invalid", { entry: bad }) : "";
}

function subjectError(lang: string, subject: string): string {
  return Array.from(subject).length > 200 ? tr(lang, "err.subject.long") : "";
}

function bodyError(lang: string, body: string): string {
  return body.length > 100_000 ? tr(lang, "err.body.long") : "";
}

/** Writes the draft into Drafts; resolves when the folder holds it. */
function saveDraft(to: string, cc: string, subject: string, body: string): Promise<void> {
  const m = replyTo;
  if (!m) return Promise.resolve();
  const seq = msgs.filter((x) => x.home === "Drafts").length;
  const bytes = new TextEncoder().encode(draftMessage({ to, cc, subject, body, inReplyTo: m.mid, references: m.references, seq }));
  const file = fileName("Drafts", seq);
  drafts.set(file, bytes);
  return parse(bytes).then((parsed) => {
    const s = summarise("Drafts", file, parsed);
    msgs.push({ ...s, folder: "Drafts", seen: true, flagged: false });
    touch();
  });
}

// ── the host ──────────────────────────────────────────────────────────────

function prefersReduced(): boolean {
  return matchMedia("(prefers-reduced-motion: reduce)").matches;
}

function setDocument(lang: string, title: string) {
  document.documentElement.lang = lang;
  document.title = title;
}
