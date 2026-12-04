// node web/make-fonts.mjs [--italic-mono] <subset-font package dir> <out dir> <text files…>
//
// A canvas has no system fonts, so egui-web fetches subsets of the faces the native build reads
// from /usr/share/fonts. The corpus generator holds every non-ASCII character a store can contain
// (checked against the large store), so subsetting to it, the locales and the sources covers every
// message. Run from egui/:
//
//   node web/make-fonts.mjs $S/compare/web-fonts/tool/node_modules/subset-font web/fonts \
//     ../corpus/generate.py locales/app.yml src/*.rs
//
// --italic-mono also makes Noto Sans Italic and Noto Sans Mono, for a renderer that draws italic
// and code spans in their own faces (iced-web, FAIRNESS B28; its fonts are made into
// ../iced/web/fonts with the same text files).
import { createRequire } from "node:module";
import fs from "node:fs";
import path from "node:path";

const argv = process.argv.slice(2);
const italicMono = argv[0] === "--italic-mono";
const [tool, outDir, ...files] = italicMono ? argv.slice(1) : argv;
const subsetFont = createRequire(import.meta.url)(path.resolve(tool));
const chars = new Set();
for (const f of files) for (const c of fs.readFileSync(f, "utf8")) chars.add(c);
// Whole ranges, so a string typed into the composer rarely misses: ASCII, Latin-1, Latin
// Extended-A, general punctuation, arrows; kana, CJK punctuation and full-width forms.
for (const [a, b] of [[0x20, 0x7e], [0xa0, 0x17f], [0x2000, 0x206f], [0x2190, 0x21ff], [0x3000, 0x30ff], [0xff00, 0xffef]])
  for (let c = a; c <= b; c++) chars.add(String.fromCodePoint(c));
const text = [...chars].join("");

/** Face 0 of a TTC as a standalone OpenType file. */
function face0(ttc) {
  const off = ttc.readUInt32BE(12);
  const n = ttc.readUInt16BE(off + 4);
  const tables = [];
  for (let i = 0; i < n; i++) {
    const r = off + 12 + i * 16;
    tables.push({ tag: ttc.toString("ascii", r, r + 4), sum: ttc.readUInt32BE(r + 4), at: ttc.readUInt32BE(r + 8), len: ttc.readUInt32BE(r + 12) });
  }
  let pos = 12 + n * 16;
  const parts = tables.map((t) => { const p = { ...t, to: pos }; pos += (t.len + 3) & ~3; return p; });
  const otf = Buffer.alloc(pos);
  ttc.copy(otf, 0, off, off + 12);
  parts.forEach((t, i) => {
    const r = 12 + i * 16;
    otf.write(t.tag, r, "ascii"); otf.writeUInt32BE(t.sum, r + 4); otf.writeUInt32BE(t.to, r + 8); otf.writeUInt32BE(t.len, r + 12);
    ttc.copy(otf, t.to, t.at, t.at + t.len);
  });
  return otf;
}

const noto = "/usr/share/fonts/noto";
const faces = [
  [fs.readFileSync(`${noto}/NotoSans-Regular.ttf`), "NotoSans-mail.ttf"],
  [fs.readFileSync(`${noto}/NotoSans-Bold.ttf`), "NotoSans-Bold-mail.ttf"],
  [fs.readFileSync(`${noto}/NotoSans-SemiBold.ttf`), "NotoSans-SemiBold-mail.ttf"],
  [fs.readFileSync(`${noto}/NotoSansArabic-Regular.ttf`), "NotoSansArabic-mail.ttf"],
  [face0(fs.readFileSync("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc")), "NotoSansJP-mail.ttf"],
];
if (italicMono) {
  faces.push([fs.readFileSync(`${noto}/NotoSans-Italic.ttf`), "NotoSans-Italic-mail.ttf"]);
  faces.push([fs.readFileSync(`${noto}/NotoSansMono-Regular.ttf`), "NotoSansMono-mail.ttf"]);
}
fs.mkdirSync(outDir, { recursive: true });
for (const [font, name] of faces) {
  const sub = await subsetFont(font, text, { targetFormat: "truetype" });
  fs.writeFileSync(path.join(outDir, name), sub);
  console.log(`${name}: ${sub.length} bytes`);
}
