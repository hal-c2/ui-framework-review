// Parses a slice of one folder's mbox off the main thread.
import { fileName } from "./folder.ts";
import { type Body, bodyOf, type Folder, parse, type Summary, summarise } from "./mail.ts";
import { unescapeMessage } from "./mbox.ts";

/** A slice's messages, in order: each one's summary, and the body opening it shows. */
export interface Done {
  summaries: Summary[];
  bodies: Body[];
}

export interface Job {
  folder: Folder;
  /** the folder index of the first message in `bytes` */
  first: number;
  bytes: ArrayBuffer;
  /** each message's [start, end) in `bytes` */
  ranges: Array<[number, number]>;
}

/**
 * postal-mime joins each part's decoded chunks with `new Blob(chunks).arrayBuffer()`.
 * In Chromium every Blob read is a round trip to the browser process, about a
 * millisecond a part, which made start-up 3 s. Here, where nothing else uses Blob,
 * the chunks are joined in memory instead.
 */
class Joined {
  #parts: Uint8Array[];
  constructor(parts: Array<ArrayBuffer | ArrayBufferView>) {
    this.#parts = parts.map((p) =>
      p instanceof ArrayBuffer ? new Uint8Array(p) : new Uint8Array(p.buffer, p.byteOffset, p.byteLength),
    );
  }
  arrayBuffer(): Promise<ArrayBuffer> {
    const out = new Uint8Array(this.#parts.reduce((n, p) => n + p.byteLength, 0));
    let at = 0;
    for (const p of this.#parts) {
      out.set(p, at);
      at += p.byteLength;
    }
    return Promise.resolve(out.buffer);
  }
}
(globalThis as { Blob: unknown }).Blob = Joined;

self.onmessage = async ({ data }: MessageEvent<Job>) => {
  const buf = new Uint8Array(data.bytes);
  const out: Done = { summaries: [], bodies: [] };
  for (let k = 0; k < data.ranges.length; k++) {
    const [s, e] = data.ranges[k];
    const parsed = await parse(unescapeMessage(buf.subarray(s, e)));
    out.summaries.push(summarise(data.folder, fileName(data.folder, data.first + k), parsed));
    out.bodies.push(bodyOf(parsed));
  }
  // The parts' decoded bytes move to the page instead of being copied.
  const bytes = new Set(out.bodies.flatMap((b) => b.parts.map((p) => p.bytes)));
  self.postMessage(out, { transfer: [...bytes] });
};
