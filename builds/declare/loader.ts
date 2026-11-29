// Start-up: fetch every folder's mbox and flags.json, then parse the messages in a
// small pool of workers, a slice each. The mbox bytes stay here: opening a
// message parses it again in full (its HTML and attachments). declare/build.sh bundles
// worker.ts into mime-worker.js next to the page.
import type { Flags } from "./folder.ts";
import { FOLDERS, type Folder, type Summary } from "./mail.ts";
import { splitMbox } from "./mbox.ts";
import type { Job } from "./worker.ts";

export interface Loaded {
  folders: Record<Folder, { bytes: Uint8Array; ranges: Array<[number, number]> }>;
  summaries: Summary[];
  flags: Flags;
}

/** A job is at most this many messages or bytes, so the pool's workers finish together. */
const SLICE = 500;
const SLICE_BYTES = 4_000_000;
const MAX_WORKERS = 12;

export async function loadStore(): Promise<Loaded> {
  const [flags, ...buffers] = await Promise.all([
    fetch("store/flags.json").then((r) => r.json() as Promise<Flags>),
    ...FOLDERS.map((f) => fetch(`store/${f}.mbox`).then((r) => r.arrayBuffer())),
  ]);
  performance.mark("store-fetched");
  const folders = {} as Loaded["folders"];
  const jobs: Job[] = [];
  FOLDERS.forEach((folder, i) => {
    const bytes = new Uint8Array(buffers[i]);
    const ranges = splitMbox(bytes);
    folders[folder] = { bytes, ranges };
    for (let first = 0; first < ranges.length; ) {
      let end = first + 1;
      const base = ranges[first][0];
      while (end < ranges.length && end - first < SLICE && ranges[end][1] - base < SLICE_BYTES) end++;
      const part = ranges.slice(first, end);
      jobs.push({
        folder,
        first,
        bytes: bytes.slice(base, part[part.length - 1][1]).buffer,
        ranges: part.map(([s, e]) => [s - base, e - base]),
      });
      first = end;
    }
  });
  performance.mark("store-split");
  const results: Summary[][] = new Array(jobs.length);
  const pool = Math.min(jobs.length, Math.max(2, Math.min(MAX_WORKERS, navigator.hardwareConcurrency || 4)));
  let next = 0;
  await Promise.all(
    Array.from({ length: pool }, async () => {
      const worker = new Worker("mime-worker.js");
      while (next < jobs.length) {
        const k = next++;
        const started = performance.now();
        results[k] = await new Promise<Summary[]>((resolve) => {
          worker.onmessage = (e: MessageEvent<Summary[]>) => resolve(e.data);
          worker.postMessage(jobs[k], [jobs[k].bytes]);
        });
        performance.measure(`parse ${jobs[k].folder} ${jobs[k].first}`, { start: started });
      }
      worker.terminate();
    }),
  );
  performance.mark("store-parsed");
  return { folders, summaries: results.flat(), flags };
}
