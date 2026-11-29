// Dates, sizes and avatars as SPEC §2–§4 print them. Dates are UTC; "now" is the corpus's NOW.
export const NOW = Date.parse("2026-11-27T12:00:00Z");
export const ME = { name: "Ada Okafor", address: "ada@example.com" };

const locale = (lang: string) => (lang === "ja" ? "ja-JP" : "en-US");
const utc = (d: number) => new Date(d).toISOString();

// The list rebuilds every row on each key, so a formatter is made once per language and
// options, not once per row: constructing one costs more than formatting with it.
const formats = new Map<string, Intl.DateTimeFormat | Intl.NumberFormat>();
function dateFormat(lang: string, options: Intl.DateTimeFormatOptions): Intl.DateTimeFormat {
  const key = `d ${lang} ${JSON.stringify(options)}`;
  let f = formats.get(key) as Intl.DateTimeFormat | undefined;
  if (!f) formats.set(key, (f = new Intl.DateTimeFormat(locale(lang), options)));
  return f;
}
function numberFormat(lang: string, digits?: number): Intl.NumberFormat {
  const key = `n ${lang} ${digits}`;
  let f = formats.get(key) as Intl.NumberFormat | undefined;
  if (!f) formats.set(key, (f = new Intl.NumberFormat(locale(lang), digits === undefined ? {} : { maximumFractionDigits: digits })));
  return f;
}

/** `14:05` today, `Nov 26` (`11月26日`) this year, `2025-03-01` before. */
export function rowDate(d: number, lang: string): string {
  const iso = utc(d);
  const now = utc(NOW);
  if (iso.slice(0, 10) === now.slice(0, 10)) return iso.slice(11, 16);
  if (iso.slice(0, 4) === now.slice(0, 4)) {
    return dateFormat(lang, { month: lang === "ja" ? "numeric" : "short", day: "numeric", timeZone: "UTC" }).format(d);
  }
  return iso.slice(0, 10);
}

export function longDate(d: number, lang: string): string {
  return dateFormat(lang, { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" }).format(d);
}

export function number(n: number, lang: string): string {
  return numberFormat(lang).format(n);
}

/** `1.2 MB`, `340 KB`, `12 bytes`, in the locale's digits. */
export function size(bytes: number, lang: string): string {
  const units = ["B", "KB", "MB", "GB"];
  let v = bytes;
  let u = 0;
  while (v >= 1000 && u < units.length - 1) {
    v /= 1000;
    u++;
  }
  const digits = u === 0 || v >= 100 ? 0 : 1;
  return `${numberFormat(lang, digits).format(v)} ${units[u]}`;
}

const CRC = (() => {
  const t = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    t[n] = c >>> 0;
  }
  return t;
})();

export function crc32(text: string): number {
  let c = 0xffffffff;
  for (const b of new TextEncoder().encode(text)) c = CRC[(c ^ b) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

export function avatarColour(address: string): string {
  return `hsl(${crc32(address.toLowerCase()) % 360} 45% 42%)`;
}

/** First letters of the first two words of the name, else of the address. */
export function initials(name: string, address: string): string {
  const ws = name.trim() ? name.trim().split(/\s+/) : address.match(/[\p{L}\p{N}]+/gu) ?? [];
  return ws
    .slice(0, 2)
    .map((w) => Array.from(w)[0] ?? "")
    .join("")
    .toUpperCase();
}
