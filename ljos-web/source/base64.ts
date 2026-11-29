// Base64 to bytes (as a string of char codes 0–255) and back. The page
// has `atob` and `btoa`, but ljos-web's checker knows neither and, unlike
// ljos's, takes no `declare function` for them (gap G20), so they are
// written out here.
const ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
const VALUE: number[] = []
for (let i = 0; i < 256; i += 1) {
    VALUE.push(ALPHABET.indexOf(String.fromCharCode(i)))
}

export function decode(s: string): string {
    const parts: string[] = []
    let chunk: number[] = []
    let bits = 0
    let have = 0
    for (let i = 0; i < s.length; i += 1) {
        const v = VALUE[s.charCodeAt(i) & 255] ?? -1
        if (v < 0) {
            continue
        }
        bits = ((bits << 6) | v) & 0xffffff
        have += 6
        if (have >= 8) {
            have -= 8
            chunk.push((bits >> have) & 255)
            if (chunk.length === 8192) {
                parts.push(String.fromCharCode(...chunk))
                chunk = []
            }
        }
    }
    parts.push(String.fromCharCode(...chunk))
    return parts.join("")
}

export function encode(b: string): string {
    const out: string[] = []
    let i = 0
    for (; i + 2 < b.length; i += 3) {
        const n = (b.charCodeAt(i) << 16) | (b.charCodeAt(i + 1) << 8) | b.charCodeAt(i + 2)
        out.push(ALPHABET[(n >> 18) & 63] ?? "", ALPHABET[(n >> 12) & 63] ?? "", ALPHABET[(n >> 6) & 63] ?? "", ALPHABET[n & 63] ?? "")
    }
    if (i < b.length) {
        const n = (b.charCodeAt(i) << 16) | (i + 1 < b.length ? b.charCodeAt(i + 1) << 8 : 0)
        out.push(ALPHABET[(n >> 18) & 63] ?? "", ALPHABET[(n >> 12) & 63] ?? "", i + 1 < b.length ? ALPHABET[(n >> 6) & 63] ?? "" : "=", "=")
    }
    return out.join("")
}
