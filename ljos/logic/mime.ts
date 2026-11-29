// MIME as RFC 2045, 2046 and 2047 write it, for the messages of one mail
// store: headers, encoded words, multipart bodies, quoted-printable and
// base64, UTF-8 and ISO-8859-1.
//
// Ljós's JavaScript engine has no TextDecoder, Blob or FileReader and
// refuses bare npm imports, so postal-mime (the usual JavaScript library)
// cannot run in it (NOTES.md, gap G4); this is the nearest thing, written
// for what the corpus holds. A part keeps its place in the message's text
// instead of a copy of its body, so an 8 MB attachment is not copied to
// learn its size.

// The engine has it at run time; the checker's table leaves it out (G5).
declare function atob(s: string): string

export interface Part {
    // "text/plain", lower case.
    readonly type: string
    readonly charset: string
    readonly boundary: string
    // "attachment", "inline" or "".
    readonly disposition: string
    readonly filename: string
    // The Content-ID without its angle brackets.
    readonly cid: string
    // "base64", "quoted-printable" or "" for 7bit and 8bit.
    readonly encoding: string
    // The body as the message holds it: raw.slice(start, end).
    readonly start: number
    readonly end: number
    readonly parts: readonly Part[]
}

export interface Message {
    readonly headers: Map<string, string>
    readonly root: Part
    readonly raw: string
}

export interface Address {
    readonly name: string
    readonly addr: string
}

// Where the head ends and the body starts: the first empty line.
function headEnd(raw: string, from: number, to: number): number {
    const crlf = raw.indexOf("\r\n\r\n", from)
    if (crlf >= 0 && crlf < to) {
        return crlf
    }
    const lf = raw.indexOf("\n\n", from)
    return lf >= 0 && lf < to ? lf : to
}

// Field names in lower case; each value unfolded (the line break goes, the
// space after it stays) and trimmed; the first of a repeated field wins.
function headers(raw: string, from: number, to: number): Map<string, string> {
    const out = new Map<string, string>()
    const lines = raw.slice(from, to).split(/\r?\n/)
    let name = ""
    let value = ""
    const flush = (): void => {
        if (name !== "" && !out.has(name)) {
            out.set(name, value.trim())
        }
    }
    for (const line of lines) {
        if ((line.startsWith(" ") || line.startsWith("\t")) && name !== "") {
            value += line
            continue
        }
        flush()
        const colon = line.indexOf(":")
        name = colon > 0 ? line.slice(0, colon).trim().toLowerCase() : ""
        value = colon > 0 ? line.slice(colon + 1) : ""
    }
    flush()
    return out
}

// `type/sub; key=value; key="quoted value"`: the first item and the keys
// in lower case.
function params(v: string): Map<string, string> {
    const out = new Map<string, string>()
    const re = /;\s*([A-Za-z0-9*_.-]+)\s*=\s*("((?:[^"\\]|\\.)*)"|[^;\s]*)/g
    const semi = v.indexOf(";")
    out.set("", (semi < 0 ? v : v.slice(0, semi)).trim().toLowerCase())
    let m = re.exec(v)
    while (m !== null) {
        const quoted = m[3]
        out.set(m[1].toLowerCase(), quoted !== undefined ? quoted.replace(/\\(.)/g, "$1") : m[2])
        m = re.exec(v)
    }
    return out
}

function param(p: Map<string, string>, key: string): string {
    return p.get(key) ?? ""
}

function entity(raw: string, from: number, to: number, parentType: string): Part {
    const split = headEnd(raw, from, to)
    const head = headers(raw, from, split)
    const sep = raw.startsWith("\r\n\r\n", split) ? 4 : 2
    const start = Math.min(split + sep, to)
    // A part with no Content-Type is text/plain, or message/rfc822 inside a
    // multipart/digest.
    const ct = params(head.get("content-type") ?? (parentType === "multipart/digest" ? "message/rfc822" : "text/plain"))
    const cd = params(head.get("content-disposition") ?? "")
    const type = param(ct, "")
    const boundary = param(ct, "boundary")
    const filename = words(param(cd, "filename") || param(ct, "name"))
    const cid = (head.get("content-id") ?? "").trim().replace(/^</, "").replace(/>$/, "")
    const none: Part[] = []
    const parts = type.startsWith("multipart/") && boundary !== "" ? children(raw, start, to, boundary, type) : none
    return {
        type,
        charset: param(ct, "charset").toLowerCase() || "us-ascii",
        boundary,
        disposition: param(cd, ""),
        filename,
        cid,
        encoding: (head.get("content-transfer-encoding") ?? "").trim().toLowerCase(),
        start,
        end: to,
        parts,
    }
}

// The parts between the delimiter lines; the line break before a
// delimiter belongs to it, not to the part.
function children(raw: string, from: number, to: number, boundary: string, type: string): Part[] {
    const out: Part[] = []
    const delim = "--" + boundary
    let at = raw.indexOf(delim, from)
    while (at >= 0 && at < to && at > from && raw.charAt(at - 1) !== "\n") {
        at = raw.indexOf(delim, at + 1)
    }
    while (at >= 0 && at < to) {
        if (raw.startsWith("--", at + delim.length)) {
            break
        }
        const eol = raw.indexOf("\n", at)
        const start = eol < 0 ? to : eol + 1
        let next = raw.indexOf(delim, start)
        while (next >= 0 && next < to && raw.charAt(next - 1) !== "\n") {
            next = raw.indexOf(delim, next + 1)
        }
        const stop = next < 0 || next > to ? to : next
        let end = stop
        if (end > start && raw.charAt(end - 1) === "\n") {
            end -= 1
            if (end > start && raw.charAt(end - 1) === "\r") {
                end -= 1
            }
        }
        out.push(entity(raw, start, end, type))
        at = next < 0 || next > to ? -1 : next
    }
    return out
}

export function parse(raw: string): Message {
    const split = headEnd(raw, 0, raw.length)
    return { headers: headers(raw, 0, split), root: entity(raw, 0, raw.length, ""), raw }
}

// Every part, depth first, parents before children: the order a mail
// program walks them in.
export function walk(p: Part, out: Part[]): Part[] {
    out.push(p)
    for (const c of p.parts) {
        walk(c, out)
    }
    return out
}

export function isAttachment(p: Part): boolean {
    return p.disposition === "attachment"
}

// Bytes as a string of char codes 0–255, as atob gives them.
function fromQP(s: string): string {
    const flat = s.replace(/=\r?\n/g, "")
    if (flat.indexOf("=") < 0) {
        return flat
    }
    const out: string[] = []
    let at = 0
    let eq = flat.indexOf("=")
    while (eq >= 0) {
        const h = flat.slice(eq + 1, eq + 3)
        out.push(flat.slice(at, eq))
        if (/^[0-9A-Fa-f]{2}$/.test(h)) {
            out.push(String.fromCharCode(Number.parseInt(h, 16)))
            at = eq + 3
        } else {
            out.push("=")
            at = eq + 1
        }
        eq = flat.indexOf("=", at)
    }
    out.push(flat.slice(at))
    return out.join("")
}

function fromBase64(s: string): string {
    return atob(s.replace(/[^A-Za-z0-9+/]/g, ""))
}

// UTF-8 bytes to text; a bad sequence becomes U+FFFD, as a decoder that
// replaces does.
function utf8(b: string): string {
    // Most text is ASCII: then the bytes are the text.
    if (!/[\x80-\xff]/.test(b)) {
        return b
    }
    let out = ""
    let chunk: number[] = []
    let i = 0
    const n = b.length
    while (i < n) {
        const c = b.charCodeAt(i)
        let cp = 0xfffd
        let len = 1
        if (c < 0x80) {
            cp = c
        } else if (c >= 0xc2 && c < 0xe0 && i + 1 < n) {
            cp = ((c & 0x1f) << 6) | (b.charCodeAt(i + 1) & 0x3f)
            len = 2
        } else if (c >= 0xe0 && c < 0xf0 && i + 2 < n) {
            cp = ((c & 0x0f) << 12) | ((b.charCodeAt(i + 1) & 0x3f) << 6) | (b.charCodeAt(i + 2) & 0x3f)
            len = 3
        } else if (c >= 0xf0 && c < 0xf5 && i + 3 < n) {
            cp = ((c & 0x07) << 18) | ((b.charCodeAt(i + 1) & 0x3f) << 12) | ((b.charCodeAt(i + 2) & 0x3f) << 6) | (b.charCodeAt(i + 3) & 0x3f)
            len = 4
        }
        // UTF-16, as String.fromCharCode takes it: the subset has no
        // fromCodePoint.
        if (cp >= 0x10000) {
            chunk.push(0xd800 + ((cp - 0x10000) >> 10), 0xdc00 + ((cp - 0x10000) & 0x3ff))
        } else {
            chunk.push(cp)
        }
        i += len
        if (chunk.length >= 4096) {
            out += String.fromCharCode(...chunk)
            chunk = []
        }
    }
    return out + String.fromCharCode(...chunk)
}

export function decodeBytes(bytes: string, charset: string): string {
    return charset === "utf-8" || charset === "utf8" ? utf8(bytes) : bytes
}

// The part's body as bytes, its transfer encoding undone.
export function bytes(m: Message, p: Part): string {
    const body = m.raw.slice(p.start, p.end)
    return p.encoding === "base64" ? fromBase64(body) : p.encoding === "quoted-printable" ? fromQP(body) : body
}

// The part's body as text: bytes, then its charset.
export function text(m: Message, p: Part): string {
    return decodeBytes(bytes(m, p), p.charset)
}

// The base64 of a base64 part, without line breaks: what a data: URL takes.
export function base64(m: Message, p: Part): string {
    return m.raw.slice(p.start, p.end).replace(/[\r\n\s]/g, "")
}

// The decoded size, counted without decoding: four letters of base64 are
// three bytes, less the padding. The lines are found with indexOf, which
// the engine runs natively, so a large attachment costs a moment, not a turn.
export function size(m: Message, p: Part): number {
    if (p.encoding !== "base64") {
        return bytes(m, p).length
    }
    const raw = m.raw
    let breaks = 0
    let at = raw.indexOf("\n", p.start)
    while (at >= 0 && at < p.end) {
        breaks += 1
        at = raw.indexOf("\n", at + 1)
    }
    let crs = 0
    at = raw.indexOf("\r", p.start)
    while (at >= 0 && at < p.end) {
        crs += 1
        at = raw.indexOf("\r", at + 1)
    }
    let pad = 0
    let tail = p.end - 1
    while (tail > p.start && /\s/.test(raw.charAt(tail))) {
        tail -= 1
    }
    while (tail > p.start && raw.charAt(tail) === "=") {
        pad += 1
        tail -= 1
    }
    const letters = p.end - p.start - breaks - crs
    return Math.floor(letters / 4) * 3 - pad
}

// RFC 2047 encoded words; the space between two of them is dropped.
export function words(v: string): string {
    if (v.indexOf("=?") < 0) {
        return v
    }
    const joined = v.replace(/(\?=)\s+(=\?)/g, "$1$2")
    const word = /=\?([^?]+)\?([bBqQ])\?([^?]*)\?=/g
    const out: string[] = []
    let at = 0
    let m = word.exec(joined)
    while (m !== null) {
        out.push(joined.slice(at, m.index))
        const charset = (m[1] ?? "").toLowerCase().replace(/\*.*$/, "")
        const enc = m[2] ?? "q"
        const data = m[3] ?? ""
        const b = enc === "b" || enc === "B" ? fromBase64(data) : fromQP(data.replace(/_/g, " "))
        out.push(decodeBytes(b, charset))
        at = word.lastIndex
        m = word.exec(joined)
    }
    out.push(joined.slice(at))
    return out.join("")
}

export function header(m: Message, name: string): string {
    return words(m.headers.get(name) ?? "")
}

// One address: `Name <local@domain>`, `"Name" <local@domain>` or a bare
// address.
export function address(v: string): Address {
    const m = /^\s*(.*?)\s*<([^>]*)>\s*$/.exec(v)
    if (m === null) {
        return { name: "", addr: v.trim() }
    }
    let name = m[1].trim()
    if (name.startsWith("\"") && name.endsWith("\"") && name.length >= 2) {
        name = name.slice(1, -1).replace(/\\(.)/g, "$1")
    }
    return { name, addr: m[2].trim() }
}

// A list of addresses, split at the commas outside quotes and angle
// brackets.
export function addresses(v: string): Address[] {
    const out: Address[] = []
    let quoted = false
    let angle = false
    let from = 0
    for (let i = 0; i <= v.length; i += 1) {
        const c = i < v.length ? v.charAt(i) : ","
        if (c === "\"" && (i === 0 || v.charAt(i - 1) !== "\\")) {
            quoted = !quoted
        } else if (c === "<" && !quoted) {
            angle = true
        } else if (c === ">" && !quoted) {
            angle = false
        } else if (c === "," && !quoted && !angle) {
            const one = v.slice(from, i).trim()
            if (one !== "") {
                out.push(address(one))
            }
            from = i + 1
        }
    }
    return out
}

const MONTHS = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"]

// Days since 1970-01-01 in the proleptic Gregorian calendar (Howard
// Hinnant's days_from_civil).
export function daysFrom(y: number, m: number, d: number): number {
    const yy = m <= 2 ? y - 1 : y
    const era = Math.floor(yy / 400)
    const yoe = yy - era * 400
    const doy = Math.floor((153 * (m + (m > 2 ? -3 : 9)) + 2) / 5) + d - 1
    const doe = yoe * 365 + Math.floor(yoe / 4) - Math.floor(yoe / 100) + doy
    return era * 146097 + doe - 719468
}

// `Thu, 26 Nov 2026 09:00:00 +0000` as milliseconds since the epoch, UTC;
// 0 when it is not a date.
export function date(v: string): number {
    const m = /(\d{1,2})\s+([A-Za-z]{3})[a-z]*\s+(\d{4})\s+(\d{1,2}):(\d{2})(?::(\d{2}))?\s*([+-]\d{4}|[A-Z]{1,3})?/.exec(v)
    if (m === null) {
        return 0
    }
    const month = MONTHS.indexOf(m[2].toLowerCase()) + 1
    const zone = m[7] ?? "+0000"
    let offset = 0
    if (zone.startsWith("+") || zone.startsWith("-")) {
        const sign = zone.startsWith("-") ? -1 : 1
        offset = sign * (Number(zone.slice(1, 3)) * 60 + Number(zone.slice(3, 5)))
    }
    const days = daysFrom(Number(m[3]), month, Number(m[1]))
    const secs = Number(m[6] ?? "0")
    return ((days * 24 + Number(m[4])) * 60 + Number(m[5]) - offset) * 60000 + secs * 1000
}
