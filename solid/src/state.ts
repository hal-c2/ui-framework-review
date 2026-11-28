// App state: signals for the things that change, memos for what derives from
// them. The 10 000 records live in one signal holding a plain array (a deep
// store would wrap every record in a proxy for nothing: records are replaced
// whole on save, never mutated field by field).
import { createMemo, createRoot, createSignal, flush } from "solid-js";
import type { Issue, SortKey, Tab, ThemeMode } from "./types";
import { lang, setLang } from "./i18n";

export const NOW = Date.parse("2026-11-27T12:00:00Z");
export const ME = "Ada Okafor";
const DAY = 86_400_000;

export type FilterKey = "inbox" | "assigned" | "starred" | "closed" | `tag:${string}`;

export const state = createRoot(() => {
  const [all, setAll] = createSignal<Issue[]>([]);
  const [filter, setFilter] = createSignal<FilterKey>("inbox");
  const [query, setQuery] = createSignal("");
  const [sort, setSort] = createSignal<SortKey>("updated");
  const [selectedId, setSelectedId] = createSignal<number | null>(null);
  const [tab, setTab] = createSignal<Tab>("conversation");
  const [themeMode, setThemeMode] = createSignal<ThemeMode>("light");
  const systemDark = matchMedia("(prefers-color-scheme: dark)");
  const [sysDark, setSysDark] = createSignal(systemDark.matches);
  systemDark.addEventListener("change", () => setSysDark(systemDark.matches));
  const reduceMq = matchMedia("(prefers-reduced-motion: reduce)");
  const [reduce, setReduce] = createSignal(reduceMq.matches);
  // the row being animated out / in, and whether rows may slide
  const [retiring, setRetiring] = createSignal<number | null>(null);
  const [inserted, setInserted] = createSignal<number | null>(null);
  const [sliding, setSliding] = createSignal(false);

  const theme = createMemo(() => (themeMode() === "system" ? (sysDark() ? "dark" : "light") : themeMode()));
  const collator = createMemo(() => new Intl.Collator(lang() === "ja" ? "ja" : "en"));

  // One sorted copy of everything; filtering keeps its order.
  const sorted = createMemo(() => {
    const rows = all().slice();
    switch (sort()) {
      case "updated": rows.sort((a, b) => b.uMs - a.uMs || a.id - b.id); break;
      case "created": rows.sort((a, b) => b.cMs - a.cMs || a.id - b.id); break;
      case "priority": rows.sort((a, b) => a.priority - b.priority || b.uMs - a.uMs || a.id - b.id); break;
      case "title": { const c = collator(); rows.sort((a, b) => c.compare(a.title, b.title) || a.id - b.id); break; }
    }
    return rows;
  });

  const matchesFilter = (i: Issue, f: FilterKey) => {
    switch (f) {
      case "inbox": return i.status === "open";
      case "assigned": return i.status === "open" && i.assignee === ME;
      case "starred": return i.starred;
      case "closed": return i.status === "closed";
      default: return i.status === "open" && i.tags.includes(f.slice(4));
    }
  };

  const visible = createMemo(() => {
    const f = filter(), keep = retiring();
    const words = query().toLowerCase().split(/\s+/).filter(Boolean);
    return sorted().filter(
      (i) => i.id === keep || (matchesFilter(i, f) && words.every((w) => i.hay.includes(w))),
    );
  });

  const selIndex = createMemo(() => {
    const id = selectedId();
    return id == null ? -1 : visible().findIndex((i) => i.id === id);
  });
  const selected = createMemo(() => {
    const id = selectedId();
    return id == null ? undefined : all()[id - 1];
  });
  const tags = createMemo(() => [...new Set(all().flatMap((i) => i.tags))].sort());
  const people = createMemo(() => [...new Set(all().flatMap((i) => [i.author, i.assignee]))].filter(Boolean).sort());

  const withUpdate = (id: number, patch: Partial<Issue>) => {
    setAll((a) => {
      const next = a.slice();
      const old = next[id - 1];
      const r = { ...old, ...patch };
      r.hay = `${r.title} ${r.author} ${r.tags.join(" ")}`.toLowerCase();
      r.uMs = Date.parse(r.updated);
      next[id - 1] = r;
      return next;
    });
  };

  const animate = (set: (v: number | null) => void, id: number) => {
    set(id);
    setSliding(true);
    setTimeout(() => { set(null); setSliding(false); }, 220);
  };

  return {
    all, filter, setFilter, query, setQuery, sort, setSort, selectedId, setSelectedId, tab, setTab,
    themeMode, setThemeMode, theme, reduce, setReduce, retiring, inserted, sliding, visible, selIndex,
    selected, tags, people, lang, setLang,

    load(rows: Issue[]) {
      for (const r of rows) {
        r.hay = `${r.title} ${r.author} ${r.tags.join(" ")}`.toLowerCase();
        r.cMs = Date.parse(r.created);
        r.uMs = Date.parse(r.updated);
      }
      setAll(rows);
    },
    select(id: number) { setSelectedId(id); },
    save(id: number, patch: Pick<Issue, "title" | "tags" | "priority" | "assignee" | "body">) {
      withUpdate(id, { ...patch, updated: new Date(NOW).toISOString().replace(".000", "") });
      setTab("conversation");
    },
    // Close or reopen. A row that leaves the current view is animated out
    // while the selection moves to its neighbour.
    toggleStatus(id: number) {
      const issue = all()[id - 1];
      const status = issue.status === "open" ? "closed" : "open";
      const f = filter();
      const next = { ...issue, status } as Issue;
      const leaves = !matchesFilter(next, f);
      const list = visible();
      const at = list.findIndex((i) => i.id === id);
      if (leaves && at >= 0) {
        const neighbour = list[at + 1] ?? list[at - 1];
        setSelectedId(neighbour ? neighbour.id : id);
        animate(setRetiring, id);
      }
      withUpdate(id, { status });
    },
    newIssue() {
      const id = all().length + 1;
      const stamp = new Date(NOW).toISOString().replace(".000", "");
      const rec: Issue = {
        id, key: `INB-${id}`, title: "Untitled issue", author: ME, assignee: "", avatar: "avatars/00.png",
        status: "open", priority: 2, tags: [], starred: false, comments: 0, created: stamp, updated: stamp, body: "",
        hay: "", cMs: NOW, uMs: NOW,
      };
      rec.hay = `${rec.title} ${rec.author}`.toLowerCase();
      // a new record must be visible: clear what would hide it
      setAll((a) => [...a, rec]);
      setQuery("");
      if (!matchesFilter(rec, filter())) setFilter("inbox");
      setSelectedId(id);
      setTab("edit");
      animate(setInserted, id);
    },
    flush,
  };
});

export const relative = (ms: number, t: (k: any, a?: any) => string) => {
  const d = NOW - ms;
  if (d >= DAY) { const n = Math.floor(d / DAY); return n === 1 ? t("ago.day") : t("ago.days", { n }); }
  if (d >= 3_600_000) { const n = Math.floor(d / 3_600_000); return n === 1 ? t("ago.hour") : t("ago.hours", { n }); }
  return t("ago.now");
};
export { setLang, lang };
