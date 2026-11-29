// Threads, folder lists and ranked search, as SPEC §3 defines them (corpus/search.py
// is the reference). Search scans the word lists built at start-up on every key.
import type { Folder, Summary } from "./mail.ts";
import { isCjk, spans } from "./text.ts";

export interface Msg extends Summary {
  folder: Folder;
  seen: boolean;
  flagged: boolean;
}

export interface Conversation {
  id: string;
  thread: Msg[];
  here: Msg[];
  newest: Msg;
  score?: number;
}

const cmp = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

export function threads(msgs: Iterable<Msg>): Map<string, Msg[]> {
  const byRoot = new Map<string, Msg[]>();
  for (const m of msgs) {
    const t = byRoot.get(m.root);
    if (t) t.push(m);
    else byRoot.set(m.root, [m]);
  }
  return byRoot;
}

/** The folder's conversations, newest first, ties by conversation id. */
export function conversations(byRoot: Map<string, Msg[]>, folder: Folder): Conversation[] {
  const rows: Conversation[] = [];
  for (const [id, thread] of byRoot) {
    const here = thread.filter((m) => m.folder === folder);
    if (!here.length) continue;
    let newest = here[0];
    for (const m of here) {
      if (m.date > newest.date || (m.date === newest.date && m.mid > newest.mid)) newest = m;
    }
    rows.push({ id, thread, here, newest });
  }
  rows.sort((a, b) => b.newest.date - a.newest.date || cmp(a.id, b.id));
  return rows;
}

function matches(q: string, w: string, last: boolean): boolean {
  if (isCjk(q)) return w.includes(q);
  return last ? w.startsWith(q) : w === q;
}

function score(m: Msg, q: string[]): number | undefined {
  let total = 0;
  for (let i = 0; i < q.length; i++) {
    const last = i === q.length - 1;
    const hit = (ws: string[]) => ws.some((w) => matches(q[i], w, last));
    const best = hit(m.subjectWords) ? 4 : hit(m.senderWords) ? 2 : hit(m.bodyWords) ? 1 : 0;
    if (!best) return undefined;
    total += best;
  }
  return total;
}

/** The rows whose messages in the folder match every query word, best first, ties newest first. */
export function search(rows: Conversation[], q: string[]): Conversation[] {
  if (!q.length) return rows;
  const hits: Conversation[] = [];
  for (const r of rows) {
    let best: number | undefined;
    for (const m of r.here) {
      const s = score(m, q);
      if (s !== undefined && (best === undefined || s > best)) best = s;
    }
    if (best !== undefined) hits.push({ ...r, score: best });
  }
  // Array.prototype.sort is stable, so equal scores keep the newest-first order
  return hits.sort((a, b) => b.score! - a.score!);
}

/** [start, end) ranges of `text` (UTF-16) to highlight: the whole word, or the typed prefix. */
export function marks(text: string, q: string[]): Array<[number, number]> {
  const out: Array<[number, number]> = [];
  for (const [start, end, w] of spans(text)) {
    const i = q.findIndex((qw, k) => matches(qw, w, k === q.length - 1));
    if (i < 0) continue;
    if (isCjk(q[i])) {
      const k = w.indexOf(q[i]);
      out.push([start + k, start + k + q[i].length]);
    } else {
      out.push(i === q.length - 1 ? [start, start + q[i].length] : [start, end]);
    }
  }
  return out;
}
