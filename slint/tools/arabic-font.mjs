// WEB_FONTS=$S/compare/web-fonts node tools/arabic-font.mjs <out dir> <text files…>: Noto Sans Arabic Regular and Bold, cut to the Arabic the inputs hold.
import { createRequire } from "node:module";
import fs from "node:fs";
import path from "node:path";
// subset-font comes from the shared web-fonts tool ($S/compare/web-fonts/tool).
const require = createRequire(new URL(`file://${process.env.WEB_FONTS}/tool/`));
const subsetFont = require("subset-font");
const [outDir, ...files] = process.argv.slice(2);
const chars = new Set(" 0123456789.,:;!?()-");
for (const f of files) for (const c of fs.readFileSync(f, "utf8")) { const n = c.codePointAt(0); if (n >= 0x600 && n <= 0x6ff || n >= 0xfb50) chars.add(c); }
for (const [src, name] of [["NotoSansArabic-Regular.ttf", "NotoSansArabic-mail.ttf"], ["NotoSansArabic-Bold.ttf", "NotoSansArabic-Bold-mail.ttf"]]) {
  const sub = await subsetFont(fs.readFileSync("/usr/share/fonts/noto/" + src), [...chars].join(""), { targetFormat: "truetype" });
  fs.writeFileSync(path.join(outDir, name), sub);
  console.log(`${name}: ${chars.size} characters, ${sub.length} bytes`);
}
