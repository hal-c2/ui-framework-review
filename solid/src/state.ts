// App state. The messages are plain records in one array; a revision signal says
// when any of them moved folder or changed a flag, and memos derive the threads,
// the open folder's rows and the search from it.
import { createMemo, createRoot, createSignal, flush } from "solid-js";
import { badAddress, draftMessage, hasAddress } from "./draft.ts";
import { fileName, messageBytes } from "./folder.ts";
import { longDate } from "./format.ts";
import { lang, t } from "./i18n.ts";
import type { Loaded } from "./loader.ts";
import { type Folder, FOLDERS, parse, summarise } from "./mail.ts";
import { type Conversation, conversations, type Msg, search, threads } from "./search.ts";
import { stripPrefix, words } from "./text.ts";

export type ThemeMode = "light" | "dark" | "system";

export interface Compose {
  to: string;
  cc: string;
  subject: string;
  body: string;
  replyTo: Msg;
}

export const app = createRoot(() => {
  let store: Loaded | undefined;
  let msgs: Msg[] = [];
  const drafts = new Map<string, Uint8Array>();
  const [ready, setReady] = createSignal(false);
  const [rev, setRev] = createSignal(0);
  const touch = () => setRev((r) => r + 1);

  const [folder, setFolder] = createSignal<Folder>("Inbox");
  const [query, setQuery] = createSignal("");
  const [selectedId, setSelectedId] = createSignal<string | null>(null);
  const [openId, setOpenId] = createSignal<string | null>(null);
  const [leaving, setLeaving] = createSignal<string | null>(null);
  const [compose, setCompose] = createSignal<Compose | null>(null);

  const [themeMode, setThemeMode] = createSignal<ThemeMode>("system");
  const darkQuery = matchMedia("(prefers-color-scheme: dark)");
  const [systemDark, setSystemDark] = createSignal(darkQuery.matches);
  darkQuery.addEventListener("change", () => setSystemDark(darkQuery.matches));
  const reduceQuery = matchMedia("(prefers-reduced-motion: reduce)");
  const [reduce, setReduce] = createSignal(reduceQuery.matches);
  const theme = createMemo(() => (themeMode() === "system" ? (systemDark() ? "dark" : "light") : themeMode()));

  const byRoot = createMemo(() => (rev(), threads(msgs)));
  const queryWords = createMemo(() => words(query()));
  const folderRows = createMemo(() => conversations(byRoot(), folder()));
  const rows = createMemo<Conversation[]>(() => search(folderRows(), queryWords()));
  const selectedIndex = createMemo(() => rows().findIndex((r) => r.id === selectedId()));
  /** the open conversation, oldest first, every folder's messages */
  const thread = createMemo(() => {
    const id = openId();
    const t = id ? byRoot().get(id) : undefined;
    return t ? [...t].sort((a, b) => a.date - b.date) : [];
  });
  /** The message a conversation opens on: its newest, unless that is one of my drafts. */
  const shown = createMemo(() => {
    const list = thread();
    return list.filter((m) => m.folder !== "Drafts").at(-1) ?? list.at(-1);
  });
  const counts = createMemo(() => {
    rev();
    const out = { Inbox: 0, Sent: 0, Archive: 0, Drafts: 0 } as Record<Folder, number>;
    for (const m of msgs) if (m.folder === "Drafts" || !m.seen) out[m.folder]++;
    return out;
  });

  async function load(loaded: Loaded) {
    store = loaded;
    msgs = loaded.summaries.map((s) => {
      const f = loaded.flags[s.file] ?? [];
      return { ...s, folder: s.home, seen: f.includes("seen"), flagged: f.includes("flagged") };
    });
    touch();
    setReady(true);
  }

  function raw(m: Msg): Uint8Array {
    const draft = drafts.get(m.file);
    if (draft) return draft;
    const f = store!.folders[m.home];
    return messageBytes(f.bytes, f.ranges[Number(m.file.slice(-9, -4)) - 1]);
  }

  const inFolder = (id: string) => byRoot().get(id)?.filter((m) => m.folder === folder()) ?? [];

  function open(id: string) {
    setSelectedId(id);
    setOpenId(id);
    setCompose(null);
    for (const m of byRoot().get(id) ?? []) m.seen = true;
    touch();
  }

  function toggleRead(id: string) {
    const here = inFolder(id);
    if (here.some((m) => !m.seen)) for (const m of here) m.seen = true;
    else here.reduce((a, b) => (b.date > a.date ? b : a)).seen = false;
    touch();
  }

  function toggleStar(id: string) {
    const all = byRoot().get(id) ?? [];
    const starred = inFolder(id).some((m) => m.flagged);
    if (starred) for (const m of all) m.flagged = false;
    else for (const m of inFolder(id)) m.flagged = true;
    touch();
  }

  /** Archive starts the row's exit; `archived` finishes it when the animation ends. */
  function archive(id: string) {
    if (folder() !== "Inbox" || leaving()) return;
    setLeaving(id);
    flush();
    // A row scrolled out of the virtual window has nothing to animate.
    if (!document.querySelector(".row.leaving")) archived(id);
  }

  function archived(id: string) {
    const list = rows();
    const i = list.findIndex((r) => r.id === id);
    const next = list[i + 1] ?? list[i - 1];
    for (const m of byRoot().get(id) ?? []) if (m.folder === "Inbox") m.folder = "Archive";
    setLeaving(null);
    touch();
    if (selectedId() === id) setSelectedId(next ? next.id : null);
    if (openId() === id) {
      setOpenId(next ? next.id : null);
      if (next) for (const m of byRoot().get(next.id) ?? []) m.seen = true;
      touch();
    }
  }

  function startReply(m: Msg) {
    const name = m.from.name || m.from.address;
    const subject = `Re: ${stripPrefix(m.subject)}`;
    const quoted = parse(raw(m)).then(({ text }) => text);
    setCompose({ to: m.from.name ? `${m.from.name} <${m.from.address}>` : m.from.address, cc: "", subject, body: "", replyTo: m });
    quoted.then((text) => {
      const c = compose();
      if (!c || c.replyTo !== m) return;
      const head = t("compose.wrote", { date: longDate(m.date, lang()), name });
      const lines = text.replace(/\n+$/, "").split("\n").map((l) => (l ? `> ${l}` : ">"));
      setCompose({ ...c, body: `\n${head}\n${lines.join("\n")}\n` });
    });
  }

  function reply(id: string) {
    if (!byRoot().get(id)?.length) return;
    open(id);
    const m = shown();
    if (m) startReply(m);
  }

  const errors = createMemo(() => {
    const c = compose();
    if (!c) return {};
    const bad = badAddress(c.to);
    const badCc = badAddress(c.cc);
    return {
      to: !hasAddress(c.to) ? t("err.to.required") : bad ? t("err.to.invalid", { entry: bad }) : undefined,
      cc: badCc ? t("err.to.invalid", { entry: badCc }) : undefined,
      subject: Array.from(c.subject).length > 200 ? t("err.subject.long") : undefined,
      body: c.body.length > 100_000 ? t("err.body.long") : undefined,
    };
  });
  const canSave = createMemo(() => !Object.values(errors()).some(Boolean));

  async function saveDraft() {
    const c = compose();
    if (!c || !canSave()) return;
    const seq = msgs.filter((m) => m.home === "Drafts").length;
    const bytes = new TextEncoder().encode(
      draftMessage({ ...c, inReplyTo: c.replyTo.mid, references: c.replyTo.references, seq }),
    );
    const file = fileName("Drafts", seq);
    drafts.set(file, bytes);
    const s = summarise("Drafts", file, await parse(bytes));
    msgs.push({ ...s, folder: "Drafts", seen: true, flagged: false });
    setCompose(null);
    touch();
  }

  return {
    ready, load, raw, folder, query, setQuery, queryWords, rows, selectedId, setSelectedId, selectedIndex,
    openId, thread, shown, counts, open, toggleRead, toggleStar, archive, archived, leaving,
    compose, setCompose, startReply, reply, errors, canSave, saveDraft,
    themeMode, setThemeMode, theme, reduce, setReduce,
    setFolder(f: Folder) {
      setFolder(f);
      setSelectedId(null);
    },
    inFolder,
    folders: FOLDERS,
  };
});
