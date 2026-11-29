// node tool/emoji.mjs <chars.txt> <NotoColorEmoji.ttf> <out.ttf>: the colour emoji font cut down to the
// bitmaps chars.txt needs. Noto Color Emoji is a CBDT font (PNG strikes), and hb-subset as harfbuzzjs
// builds it drops CBDT, so this keeps every other table as it is (glyph ids do not change) and
// rewrites CBLC/CBDT with only the needed glyphs' images. Others draw nothing; the corpus has none.
// HARFBUZZJS names the harfbuzzjs package, used to find the glyphs (ZWJ sequences included).
import fs from "node:fs";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
const require = createRequire(import.meta.url);
const hb = await import(pathToFileURL(require.resolve(process.env.HARFBUZZJS || "harfbuzzjs")).href);
const [charsFile, from, out] = process.argv.slice(2);
const font = fs.readFileSync(from);
const isEmoji = (u) => u >= 0x1f000 || (u >= 0x2600 && u <= 0x27bf);
const text = [...fs.readFileSync(charsFile, "utf8")].filter((c) => isEmoji(c.codePointAt(0)));

const hbFont = new hb.Font(new hb.Face(new hb.Blob(new Uint8Array(font))));
const glyphs = new Set();
for (const c of text) {
  const buffer = new hb.Buffer();
  buffer.addText(c);
  buffer.guessSegmentProperties();
  hb.shape(hbFont, buffer);
  for (const g of buffer.getGlyphInfos()) if (g.codepoint) glyphs.add(g.codepoint);
}

const n = font.readUInt16BE(4);
const tables = new Map();
for (let i = 0; i < n; i++) {
  const r = 12 + i * 16;
  tables.set(font.toString("ascii", r, r + 4), font.subarray(font.readUInt32BE(r + 8), font.readUInt32BE(r + 8) + font.readUInt32BE(r + 12)));
}
const cblc = tables.get("CBLC"), cbdt = tables.get("CBDT");
if (cblc.readUInt32BE(4) !== 1) throw new Error("one strike expected");
const size = cblc.subarray(8, 56);
const arrayAt = size.readUInt32BE(0), subtables = size.readUInt32BE(8);
// Each needed glyph's image bytes and image format, from whichever index subtable holds it.
const images = new Map();
for (let k = 0; k < subtables; k++) {
  const e = arrayAt + k * 8;
  const first = cblc.readUInt16BE(e), last = cblc.readUInt16BE(e + 2);
  const sub = arrayAt + cblc.readUInt32BE(e + 4);
  const indexFormat = cblc.readUInt16BE(sub), imageFormat = cblc.readUInt16BE(sub + 2), base = cblc.readUInt32BE(sub + 4);
  const put = (g, a, b) => glyphs.has(g) && images.set(g, { imageFormat, data: cbdt.subarray(base + a, base + b) });
  if (indexFormat === 1 || indexFormat === 3) {
    const w = indexFormat === 1 ? 4 : 2, read = (i) => (w === 4 ? cblc.readUInt32BE(sub + 8 + i * 4) : cblc.readUInt16BE(sub + 8 + i * 2));
    for (let g = first; g <= last; g++) put(g, read(g - first), read(g - first + 1));
  } else if (indexFormat === 4) {
    const count = cblc.readUInt32BE(sub + 8);
    for (let i = 0; i < count; i++) {
      const p = sub + 12 + i * 4;
      put(cblc.readUInt16BE(p), cblc.readUInt16BE(p + 2), cblc.readUInt16BE(p + 6));
    }
  } else {
    throw new Error(`index format ${indexFormat} not handled`);
  }
}

// CBDT: the version, then the images; CBLC: the strike, one format-1 subtable per glyph.
const kept = [...images.keys()].sort((a, b) => a - b);
const data = [Buffer.from([0, 3, 0, 0])];
let at = 4;
const subs = [];
for (const g of kept) {
  const { imageFormat, data: img } = images.get(g);
  subs.push({ g, imageFormat, at, len: img.length });
  data.push(img);
  at += img.length;
}
const newCbdt = Buffer.concat(data);
const arrayLen = kept.length * 8, subLen = 8 + 8;
const newCblc = Buffer.alloc(8 + 48 + arrayLen + kept.length * subLen);
newCblc.writeUInt32BE(0x00030000, 0);
newCblc.writeUInt32BE(1, 4);
size.copy(newCblc, 8);
newCblc.writeUInt32BE(56, 8);
newCblc.writeUInt32BE(arrayLen + kept.length * subLen, 12);
newCblc.writeUInt32BE(kept.length, 16);
newCblc.writeUInt16BE(kept[0] ?? 0, 8 + 40);
newCblc.writeUInt16BE(kept.at(-1) ?? 0, 8 + 42);
subs.forEach((s, i) => {
  const e = 56 + i * 8, sub = arrayLen + i * subLen;
  newCblc.writeUInt16BE(s.g, e);
  newCblc.writeUInt16BE(s.g, e + 2);
  newCblc.writeUInt32BE(sub, e + 4);
  const p = 56 + sub;
  newCblc.writeUInt16BE(1, p);
  newCblc.writeUInt16BE(s.imageFormat, p + 2);
  newCblc.writeUInt32BE(s.at, p + 4);
  newCblc.writeUInt32BE(0, p + 8);
  newCblc.writeUInt32BE(s.len, p + 12);
});
tables.set("CBLC", newCblc);
tables.set("CBDT", newCbdt);

// The font again, tables in tag order, each padded to 4 bytes with its checksum.
const tags = [...tables.keys()].sort();
const sum = (b) => { let s = 0; const p = Buffer.concat([b, Buffer.alloc((4 - (b.length % 4)) % 4)]); for (let i = 0; i < p.length; i += 4) s = (s + p.readUInt32BE(i)) >>> 0; return s; };
const head = Buffer.alloc(12 + tags.length * 16);
font.copy(head, 0, 0, 12);
head.writeUInt16BE(tags.length, 4);
let pos = head.length;
const bodies = [];
tags.forEach((t, i) => {
  let b = tables.get(t);
  if (t === "head") { b = Buffer.from(b); b.writeUInt32BE(0, 8); }
  const r = 12 + i * 16;
  head.write(t, r, "ascii");
  head.writeUInt32BE(sum(b), r + 4);
  head.writeUInt32BE(pos, r + 8);
  head.writeUInt32BE(b.length, r + 12);
  const padded = Buffer.concat([b, Buffer.alloc((4 - (b.length % 4)) % 4)]);
  bodies.push(padded);
  pos += padded.length;
});
const result = Buffer.concat([head, ...bodies]);
const headAt = head.readUInt32BE(12 + tags.indexOf("head") * 16 + 8);
result.writeUInt32BE((0xb1b0afba - sum(result)) >>> 0, headAt + 8);
fs.writeFileSync(out, result);
console.log(`${out}: ${text.length} characters, ${kept.length} of ${glyphs.size} glyphs, ${result.length} bytes`);
