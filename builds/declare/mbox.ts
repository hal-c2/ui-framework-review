// A small mboxrd reader (SPEC §1: web entries fetch one `<Folder>.mbox` per folder).
// Each message starts after a `From ` line; a body line that would read `From `
// (after any `>`s) was written with one more `>`, which is taken off here.

const LF = 10;
const GT = 62;
const FROM = [70, 114, 111, 109, 32]; // "From "

function startsFrom(buf: Uint8Array, i: number): boolean {
  for (let k = 0; k < 5; k++) if (buf[i + k] !== FROM[k]) return false;
  return true;
}

/** Where each message's bytes start and end in the mbox (the `From ` line left out). */
export function splitMbox(buf: Uint8Array): Array<[number, number]> {
  const starts: number[] = [];
  if (startsFrom(buf, 0)) starts.push(0);
  for (let i = buf.indexOf(LF); i >= 0 && i + 1 < buf.length; i = buf.indexOf(LF, i + 1)) {
    if (startsFrom(buf, i + 1)) starts.push(i + 1);
  }
  const out: Array<[number, number]> = [];
  for (let k = 0; k < starts.length; k++) {
    const begin = buf.indexOf(LF, starts[k]) + 1;
    // the next separator, less the blank line every message ends with
    let end = k + 1 < starts.length ? starts[k + 1] : buf.length;
    if (end > begin && buf[end - 1] === LF) end--;
    out.push([begin, end]);
  }
  return out;
}

/** One message's bytes with the mboxrd `>From ` quoting undone. */
export function unescapeMessage(bytes: Uint8Array): Uint8Array {
  let needs = false;
  for (let i = 0; i < bytes.length; i = bytes.indexOf(LF, i) + 1 || bytes.length) {
    if (bytes[i] === GT && quotedFrom(bytes, i)) {
      needs = true;
      break;
    }
  }
  if (!needs) return bytes;
  const out = new Uint8Array(bytes.length);
  let n = 0;
  for (let i = 0; i < bytes.length; ) {
    let end = bytes.indexOf(LF, i);
    end = end < 0 ? bytes.length : end + 1;
    const from = bytes[i] === GT && quotedFrom(bytes, i) ? i + 1 : i;
    out.set(bytes.subarray(from, end), n);
    n += end - from;
    i = end;
  }
  return out.subarray(0, n);
}

function quotedFrom(bytes: Uint8Array, i: number): boolean {
  let j = i;
  while (bytes[j] === GT) j++;
  return startsFrom(bytes, j);
}
