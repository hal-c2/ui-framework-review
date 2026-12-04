// Start-up: fetch every folder's mbox and flags.json, then parse the messages in a
// small pool of workers, a slice each. Each worker sends back the slice's summaries
// and the bodies opening a message shows (HTML, text, parts), so the main thread
// never parses a stored message, and the mbox bytes are let go once sliced.
import type { Flags } from "./folder.ts";
import { type Body, FOLDERS, type Summary } from "./mail.ts";
import { splitMbox } from "./mbox.ts";
import type { Done, Job } from "./worker.ts";

export interface Loaded {
  summaries: Summary[];
  /** each summary's body, by its `file` */
  bodies: Map<string, Body>;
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
  const jobs: Job[] = [];
  FOLDERS.forEach((folder, i) => {
    const bytes = new Uint8Array(buffers[i]);
    const ranges = splitMbox(bytes);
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
  buffers.length = 0;
  const results: Done[] = new Array(jobs.length);
  const pool = Math.min(jobs.length, Math.max(2, Math.min(MAX_WORKERS, navigator.hardwareConcurrency || 4)));
  let next = 0;
  await Promise.all(
    Array.from({ length: pool }, async () => {
      const worker = new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
      while (next < jobs.length) {
        const k = next++;
        const started = performance.now();
        results[k] = await new Promise<Done>((resolve) => {
          worker.onmessage = (e: MessageEvent<Done>) => resolve(e.data);
          worker.postMessage(jobs[k], [jobs[k].bytes]);
        });
        performance.measure(`parse ${jobs[k].folder} ${jobs[k].first}`, { start: started });
        jobs[k] = undefined!;
      }
      worker.terminate();
    }),
  );
  performance.mark("store-parsed");
  const summaries = results.flatMap((r) => r.summaries);
  const bodies = new Map<string, Body>();
  for (const r of results) r.summaries.forEach((s, i) => bodies.set(s.file, r.bodies[i]));
  return { summaries, bodies, flags };
}
