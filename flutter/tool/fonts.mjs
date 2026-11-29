// node tool/fonts.mjs <chars.txt> <out dir>: the web builds' fonts, the Noto files cut to the
// characters in chars.txt (tool/corpus_chars.py) plus whole Latin, Arabic and kana blocks.
// The colour emoji font is cut by tool/emoji.mjs instead. SUBSET_FONT names the subset-font package (harfbuzz's hb-subset); NOTO the system font root.
import { createRequire } from "node:module";
import fs from "node:fs";
const require = createRequire(import.meta.url);
const subsetFont = require(process.env.SUBSET_FONT || "subset-font");
const noto = process.env.NOTO || "/usr/share/fonts";
const [charsFile, out] = process.argv.slice(2);
const corpus = [...fs.readFileSync(charsFile, "utf8")];
const range = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => String.fromCodePoint(a + i));
const latin = [...range(0x20, 0x24f), ...range(0x2000, 0x206f), ...range(0x20a0, 0x20bf), "™", "…", "�"];
const pick = (test) => corpus.filter((c) => test(c.codePointAt(0)));
const isCjk = (u) => (u >= 0x2e80 && u <= 0x9fff) || (u >= 0xf900 && u <= 0xfaff) || (u >= 0xff00 && u <= 0xffef);
const isArabic = (u) => (u >= 0x0600 && u <= 0x06ff) || (u >= 0xfb50 && u <= 0xfeff);
const isEmoji = (u) => u >= 0x1f000 || (u >= 0x2600 && u <= 0x27bf) || u === 0x200d || u === 0xfe0f;

// A TTC's first face (Noto Sans CJK JP) as a standalone OTF.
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

const jobs = [
  ["NotoSans-Regular.ttf", `${noto}/noto/NotoSans-Regular.ttf`, [...latin, ...pick((u) => u < 0x2e80 && !isArabic(u) && !isEmoji(u))]],
  ["NotoSans-Bold.ttf", `${noto}/noto/NotoSans-Bold.ttf`, [...latin, ...pick((u) => u < 0x2e80 && !isArabic(u) && !isEmoji(u))]],
  ["NotoSansCJKJP-Regular.otf", `${noto}/noto-cjk/NotoSansCJK-Regular.ttc`, [...range(0x3000, 0x30ff), ...pick(isCjk)]],
  ["NotoSansCJKJP-Bold.otf", `${noto}/noto-cjk/NotoSansCJK-Bold.ttc`, [...range(0x3000, 0x30ff), ...pick(isCjk)]],
  ["NotoSansArabic-Regular.ttf", `${noto}/noto/NotoSansArabic-Regular.ttf`, [...range(0x0600, 0x06ff), " ", "‌", "‍"]],
  ["NotoSansArabic-Bold.ttf", `${noto}/noto/NotoSansArabic-Bold.ttf`, [...range(0x0600, 0x06ff), " ", "‌", "‍"]],
];
fs.mkdirSync(out, { recursive: true });
for (const [name, from, chars] of jobs) {
  let data = fs.readFileSync(from);
  if (from.endsWith(".ttc")) data = face0(data);
  const sub = await subsetFont(data, [...new Set(chars)].join(""), { targetFormat: "truetype" });
  fs.writeFileSync(`${out}/${name}`, sub);
  console.log(`${name}: ${new Set(chars).size} characters, ${sub.length} bytes`);
}
