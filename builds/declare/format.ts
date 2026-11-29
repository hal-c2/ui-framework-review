// Dates, sizes and avatars as SPEC §2–§4 print them. Dates are UTC; "now" is the corpus's NOW.
export const NOW = Date.parse("2026-11-27T12:00:00Z");
export const ME = { name: "Ada Okafor", address: "ada@example.com" };

const locale = (lang: string) => (lang === "ja" ? "ja-JP" : "en-US");
const utc = (d: number) => new Date(d).toISOString();

/** `14:05` today, `Nov 26` (`11月26日`) this year, `2025-03-01` before. */
export function rowDate(d: number, lang: string): string {
  const iso = utc(d);
  const now = utc(NOW);
  if (iso.slice(0, 10) === now.slice(0, 10)) return iso.slice(11, 16);
  if (iso.slice(0, 4) === now.slice(0, 4)) {
    return new Intl.DateTimeFormat(locale(lang), { month: lang === "ja" ? "numeric" : "short", day: "numeric", timeZone: "UTC" }).format(d);
  }
  return iso.slice(0, 10);
}

export function longDate(d: number, lang: string): string {
  return new Intl.DateTimeFormat(locale(lang), { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" }).format(d);
}

export function number(n: number, lang: string): string {
  return new Intl.NumberFormat(locale(lang)).format(n);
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
  return `${new Intl.NumberFormat(locale(lang), { maximumFractionDigits: digits }).format(v)} ${units[u]}`;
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
