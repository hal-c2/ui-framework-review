// Reading one folder's mbox into summaries; the worker and the search check share it.
import { type Folder, parse, type Summary, summarise } from "./mail.ts";
import { splitMbox, unescapeMessage } from "./mbox.ts";

export type Flags = Record<string, string[]>;

/** Message k of a folder's mbox is the folder's file k + 1 (files are numbered in date order). */
export const fileName = (folder: Folder, k: number) => `${folder}/${String(k + 1).padStart(5, "0")}.eml`;

export function messageBytes(buf: Uint8Array, range: [number, number]): Uint8Array {
  return unescapeMessage(buf.subarray(range[0], range[1]));
}

export async function readFolder(folder: Folder, buf: Uint8Array) {
  const ranges = splitMbox(buf);
  const summaries: Summary[] = [];
  for (let k = 0; k < ranges.length; k++) {
    summaries.push(summarise(folder, fileName(folder, k), await parse(messageBytes(buf, ranges[k]))));
  }
  return { ranges, summaries };
}
