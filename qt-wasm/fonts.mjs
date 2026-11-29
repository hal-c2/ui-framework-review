// node qt-wasm/fonts.mjs <out dir> <chars.txt>   (SUBSET_FONT=<dir holding node_modules/subset-font>)
// A page has no system fonts for Qt to find, so the build ships its own: Noto Sans (regular and
// bold), Noto Sans Arabic and Noto Sans CJK JP, each cut down to Latin plus the
// characters the mail store and the Japanese catalogue use (chars.py writes them). Noto Color
// Emoji is emoji.py's: this subsetter drops its colour bitmaps.
import { createRequire } from "node:module";
import fs from "node:fs";
import path from "node:path";
const require = createRequire(path.join(process.env.SUBSET_FONT, "/"));
const subsetFont = require("subset-font");
const [out, charsFile] = process.argv.slice(2);
const used = fs.readFileSync(charsFile, "utf8");
let latin = "";
for (let c = 0x20; c <= 0x24f; c++) if (c < 0x7f || c > 0x9f) latin += String.fromCodePoint(c);
for (let c = 0x2010; c <= 0x206f; c++) latin += String.fromCodePoint(c); // dashes, quotes, ellipsis
latin += "€™№−×÷";
const range = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => String.fromCodePoint(a + i)).join("");
const noto = "/usr/share/fonts/noto/";
// Face 0 of the CJK collection (Noto Sans CJK JP) as a standalone font.
function face0(ttcPath) {
  const ttc = fs.readFileSync(ttcPath);
  const off = ttc.readUInt32BE(12), n = ttc.readUInt16BE(off + 4);
  let pos = 12 + n * 16;
  const t = [];
  for (let i = 0; i < n; i++) {
    const r = off + 12 + i * 16;
    t.push({ tag: ttc.toString("ascii", r, r + 4), sum: ttc.readUInt32BE(r + 4), at: ttc.readUInt32BE(r + 8), len: ttc.readUInt32BE(r + 12), to: pos });
    pos += (ttc.readUInt32BE(r + 12) + 3) & ~3;
  }
  const otf = Buffer.alloc(pos);
  ttc.copy(otf, 0, off, off + 12);
  t.forEach((x, i) => {
    const r = 12 + i * 16;
    otf.write(x.tag, r, "ascii"); otf.writeUInt32BE(x.sum, r + 4); otf.writeUInt32BE(x.to, r + 8); otf.writeUInt32BE(x.len, r + 12);
    ttc.copy(otf, x.to, x.at, x.at + x.len);
  });
  return otf;
}
const jobs = [
  ["NotoSans-Regular.ttf", fs.readFileSync(noto + "NotoSans-Regular.ttf"), latin + used],
  ["NotoSans-Bold.ttf", fs.readFileSync(noto + "NotoSans-Bold.ttf"), latin + used],
  ["NotoSansArabic-Regular.ttf", fs.readFileSync(noto + "NotoSansArabic-Regular.ttf"), used + range(0x600, 0x6ff)],
  // Kana, CJK punctuation and full-width forms whole, so a new string rarely misses.
  ["NotoSansJP-Regular.ttf", face0("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc"), used + range(0x3000, 0x30ff) + range(0xff00, 0xffef)],
];
fs.mkdirSync(out, { recursive: true });
for (const [name, font, text] of jobs) {
  const sub = await subsetFont(font, text, { targetFormat: "truetype" });
  fs.writeFileSync(path.join(out, name), sub);
  console.log(`${name}: ${sub.length} bytes`);
}
