// WEB_FONTS=$S/compare/web-fonts NOTO_EMOJI=<NotoEmoji-Regular.ttf> node tools/fonts.mjs <work dir> <text files…>
//
// The subsets tools/merge-fonts.py merges into the web build's one face (fonts/README.md), each
// cut to the characters the text files hold: Noto Sans CJK JP Regular and Bold (Latin, kana and
// kanji), Noto Sans Arabic Regular and Bold, and Noto Emoji. A canvas sees no system fonts, so a
// character no face holds draws as a box.
import { createRequire } from "node:module";
import fs from "node:fs";
import path from "node:path";
// subset-font (harfbuzz) comes from the shared web-fonts tool ($S/compare/web-fonts/tool).
const require = createRequire(new URL(`file://${process.env.WEB_FONTS}/tool/`));
const subsetFont = require("subset-font");
const [outDir, ...files] = process.argv.slice(2);

const text = new Set();
for (const f of files) for (const c of fs.readFileSync(f, "utf8")) text.add(c);
const ascii = [];
for (let c = 0x20; c < 0x7f; c++) ascii.push(String.fromCodePoint(c));
const pick = (test) => [...text].filter((c) => test(c.codePointAt(0)));
const range = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => String.fromCodePoint(a + i));

const isArabic = (n) => (n >= 0x600 && n <= 0x6ff) || (n >= 0x750 && n <= 0x77f) || (n >= 0xfb50 && n <= 0xfdff) || (n >= 0xfe70 && n <= 0xfeff);
const isEmoji = (n) => n >= 0x1f000 || (n >= 0x2600 && n <= 0x27bf) || n === 0x200d || n === 0xfe0f;

// Face 0 of a Noto CJK TTC (Noto Sans CJK JP) as a standalone OpenType file.
function ttcFace0(file) {
  const ttc = fs.readFileSync(file);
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

// Everything but Arabic and emoji goes to the CJK face, with whole kana, CJK punctuation and
// full-width forms, so a new string rarely misses.
const cjk = [...ascii, ...pick((n) => n > 0x7e && !isArabic(n) && !isEmoji(n)), ...range(0x3000, 0x30ff), ...range(0xff00, 0xffef)];
const arabic = [..." 0123456789.,:;!?()-", ...pick(isArabic)];
const emoji = pick(isEmoji);

const faces = [
  [ttcFace0("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc"), cjk, "NotoSansJP-mail.ttf"],
  [ttcFace0("/usr/share/fonts/noto-cjk/NotoSansCJK-Bold.ttc"), cjk, "NotoSansJP-Bold-mail.ttf"],
  [fs.readFileSync("/usr/share/fonts/noto/NotoSansArabic-Regular.ttf"), arabic, "NotoSansArabic-mail.ttf"],
  [fs.readFileSync("/usr/share/fonts/noto/NotoSansArabic-Bold.ttf"), arabic, "NotoSansArabic-Bold-mail.ttf"],
  [fs.readFileSync(process.env.NOTO_EMOJI), emoji, "NotoEmoji-mail.ttf"],
];
for (const [font, chars, name] of faces) {
  const sub = await subsetFont(font, [...new Set(chars)].join(""), { targetFormat: "truetype" });
  fs.writeFileSync(path.join(outDir, name), sub);
  console.log(`${name}: ${new Set(chars).size} characters, ${sub.length} bytes`);
}
