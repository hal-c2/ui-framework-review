// Text rules every view shares: words for search (SPEC §3), the body text and
// snippet (SPEC §4), the subject without reply prefixes.

const WORD = /[\p{L}\p{N}]+/gu;
const CJK = /^[぀-ヿ㐀-䶿一-鿿豈-﫿ｦ-ﾟ]+$/;
const PREFIX = /^\s*((re|fwd?|aw|sv|vs)\s*:\s*)+/i;

export const isCjk = (q: string) => CJK.test(q);
export const stripPrefix = (subject: string) => subject.replace(PREFIX, "");

export function words(text: string): string[] {
  return Array.from(text.matchAll(WORD), (m) => m[0].toLowerCase());
}

/** Each word's [start, end) in UTF-16 units, with the word lowercased. */
export function spans(text: string): Array<[number, number, string]> {
  return Array.from(text.matchAll(WORD), (m) => [m.index, m.index + m[0].length, m[0].toLowerCase()]);
}

const SKIP = new Set(["head", "style", "script", "template", "noscript", "title"]);
const BLOCK = new Set(
  "p div br tr li h1 h2 h3 h4 h5 h6 table blockquote hr td th".split(" "),
);
const ENTITIES: Record<string, string> = {
  amp: "&", lt: "<", gt: ">", quot: '"', apos: "'", nbsp: " ", copy: "©", reg: "®",
  hellip: "…", mdash: "—", ndash: "–", middot: "·", lsquo: "‘", rsquo: "’", ldquo: "“", rdquo: "”",
};

function decodeEntities(s: string): string {
  return s.replace(/&(#x[0-9a-f]+|#[0-9]+|[a-z]+);/gi, (all, e: string) => {
    if (e[0] === "#") {
      const code = e[1] === "x" || e[1] === "X" ? parseInt(e.slice(2), 16) : parseInt(e.slice(1), 10);
      return String.fromCodePoint(code);
    }
    return ENTITIES[e.toLowerCase()] ?? all;
  });
}

const TOKEN = /<!--[\s\S]*?-->|<!\w[^>]*>|<\?[^>]*>|<(script|style)\b[^>]*>[\s\S]*?<\/\1\s*>|<(\/?)([a-zA-Z][^\s/>]*)[^>]*>/g;
const LINE_BREAK = /\r\n|[\n\r\v\f\x1c-\x1e\x85\u2028\u2029]/;

/** The words of an HTML part as text: no head, style or script; block tags break lines. */
export function htmlText(html: string): string {
  const out: string[] = [];
  let skip = 0;
  let at = 0;
  for (const m of html.matchAll(TOKEN)) {
    if (!skip) out.push(decodeEntities(html.slice(at, m.index)));
    at = m.index + m[0].length;
    if (m[1]) {
      out.push(" ", " "); // a script or style element, skipped whole
    } else if (m[3]) {
      const tag = m[3].toLowerCase();
      if (SKIP.has(tag)) {
        if (!m[2]) skip++;
        else if (skip) skip--;
      }
      out.push(BLOCK.has(tag) ? "\n" : " ");
    }
  }
  if (!skip) out.push(decodeEntities(html.slice(at)));
  return out
    .join("")
    .split(LINE_BREAK)
    .map((l) => l.split(/\s+/).filter(Boolean).join(" "))
    .filter(Boolean)
    .join("\n");
}

/** The first 140 characters of the text, quotes and the "On … wrote:" line left out. */
export function snippet(text: string): string {
  const keep = text
    .split(LINE_BREAK)
    .filter((l) => !l.trimStart().startsWith(">") && !/^On .* wrote:$/.test(l.trim()));
  const flat = keep.join(" ").split(/\s+/).filter(Boolean).join(" ");
  return Array.from(flat).slice(0, 140).join("");
}

const FIRST_STRONG = /\p{L}/u;
const RTL = /[\p{Script=Arabic}\p{Script=Hebrew}\p{Script=Syriac}\p{Script=Thaana}\p{Script=Nko}\p{Script=Adlam}]/u;

/**
 * The direction of a line from its first strong character, as dir="auto" decides it.
 * The list reuses its row elements, and Chromium keeps a dir="auto" element's old
 * direction when only its text changes, so rows say their direction outright.
 */
export function direction(text: string): "ltr" | "rtl" {
  const m = FIRST_STRONG.exec(text);
  return m && RTL.test(m[0]) ? "rtl" : "ltr";
}
