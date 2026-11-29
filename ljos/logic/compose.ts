// The composer (SPEC §5): a reply's first fields, the checks Save makes,
// and the draft it writes as an RFC 5322 message.

import * as Mail from "./mail.ts"
import * as View from "./view.ts"

export interface Draft {
    readonly to: string
    readonly cc: string
    readonly subject: string
    readonly body: string
    readonly inReplyTo: string
    readonly references: string
}

export const empty: Draft = { to: "", cc: "", subject: "", body: "", inReplyTo: "", references: "" }

// Which field is wrong and why, as a key the window translates: "" when
// the draft can be saved.
export interface Problems {
    readonly to: string
    readonly cc: string
    readonly subject: string
    readonly body: string
}

export const MAX_SUBJECT = 200
export const MAX_BODY = 100000

// A reply to `s`: to its sender, `Re: ` once, and its text quoted under
// `intro` ("On {date}, {name} wrote:", which the window translates).
export function reply(s: View.Shown, intro: string): Draft {
    const subject = /^\s*re\s*:/i.test(s.subject) ? s.subject : `Re: ${s.subject}`
    const quoted = s.text.split("\n").map((l: string): string => (l.startsWith(">") ? `>${l}` : `> ${l}`))
    const to = s.name !== "" ? `${s.name} <${s.addr}>` : s.addr
    return {
        to,
        cc: "",
        subject,
        body: `\n\n${intro}\n${quoted.join("\n")}`,
        inReplyTo: s.mid,
        references: s.references,
    }
}

const ADDRESS = /^[^\s@<>,"]+@[^\s@<>,"]+\.[^\s@<>,".]+$/

// Whether one comma-separated entry is `name <local@domain>` or
// `local@domain`, with a dot in the domain.
export function validAddress(entry: string): boolean {
    const e = entry.trim()
    const m = /^(.*)<([^<>]*)>$/.exec(e)
    return m !== null ? ADDRESS.test((m[2] ?? "").trim()) : ADDRESS.test(e)
}

export function problems(d: Draft): Problems {
    let to = ""
    if (d.to.trim() === "") {
        to = "required"
    } else if (!allValid(d.to)) {
        to = "address"
    }
    return {
        to,
        cc: d.cc.trim() !== "" && !allValid(d.cc) ? "address" : "",
        subject: d.subject.length > MAX_SUBJECT ? "long" : "",
        body: d.body.length > MAX_BODY ? "long" : "",
    }
}

export function ok(p: Problems): boolean {
    return p.to === "" && p.cc === "" && p.subject === "" && p.body === ""
}

// --- The draft file ------------------------------------------------------

const HEX = "0123456789ABCDEF"

// The UTF-8 bytes of `s`, one character code 0–255 each.
function utf8(s: string): number[] {
    const out: number[] = []
    for (let i = 0; i < s.length; i += 1) {
        let c = s.charCodeAt(i)
        if (c >= 0xd800 && c < 0xdc00 && i + 1 < s.length) {
            const lo = s.charCodeAt(i + 1)
            if (lo >= 0xdc00 && lo < 0xe000) {
                c = 0x10000 + ((c - 0xd800) << 10) + (lo - 0xdc00)
                i += 1
            }
        }
        if (c < 0x80) {
            out.push(c)
        } else if (c < 0x800) {
            out.push(0xc0 | (c >> 6), 0x80 | (c & 63))
        } else if (c < 0x10000) {
            out.push(0xe0 | (c >> 12), 0x80 | ((c >> 6) & 63), 0x80 | (c & 63))
        } else {
            out.push(0xf0 | (c >> 18), 0x80 | ((c >> 12) & 63), 0x80 | ((c >> 6) & 63), 0x80 | (c & 63))
        }
    }
    return out
}

function hex(b: number): string {
    return `=${HEX.charAt(b >> 4)}${HEX.charAt(b & 15)}`
}

// Quoted-printable (RFC 2045 §6.7), lines soft-broken before 76.
export function quotedPrintable(text: string): string {
    const lines: string[] = []
    for (const line of text.split("\n")) {
        const bytes = utf8(line)
        let out = ""
        for (let i = 0; i < bytes.length; i += 1) {
            const b = bytes[i] ?? 0
            const last = i === bytes.length - 1
            const enc = (b === 61 || b > 126 || (b < 32 && b !== 9) || (last && (b === 32 || b === 9))) ? hex(b) : String.fromCharCode(b)
            if (out.length + enc.length > 75) {
                lines.push(`${out}=`)
                out = ""
            }
            out += enc
        }
        lines.push(out)
    }
    return lines.join("\r\n")
}

// A header value with anything not ASCII as RFC 2047 `=?UTF-8?Q?…?=`.
export function encodedWord(s: string): string {
    if (/^[\x20-\x7e]*$/.test(s)) {
        return s
    }
    let out = ""
    for (const b of utf8(s)) {
        out += b === 32 ? "_" : (b > 126 || b < 33 || b === 61 || b === 63 || b === 95) ? hex(b) : String.fromCharCode(b)
    }
    return `=?UTF-8?Q?${out}?=`
}

// The To line: each display name encoded, each address as written.
function recipients(to: string): string {
    return to.split(",").map((e: string): string => {
        const m = /^(.*)<([^<>]*)>$/.exec(e.trim())
        if (m === null) {
            return e.trim()
        }
        const name = (m[1] ?? "").trim()
        return name !== "" ? `${encodedWord(name)} <${(m[2] ?? "").trim()}>` : `<${(m[2] ?? "").trim()}>`
    }).join(", ")
}

function rfcDate(ms: number): string {
    const d = Mail.civil(ms)
    const days = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"]
    const months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
    const weekday = ((Math.floor(ms / 86400000) % 7) + 7) % 7
    return `${days[weekday] ?? ""}, ${d.day} ${months[d.month - 1] ?? ""} ${d.year} ${Mail.pad(d.hour)}:${Mail.pad(d.minute)}:00 +0000`
}

// The draft as a message file. `n` makes its Message-ID unique.
function allValid(list: string): boolean {
    return list.split(",").every((e: string): boolean => validAddress(e))
}

// The first comma-separated entry that is not an address, trimmed, for
// the error line.
export function firstBad(list: string): string {
    for (const e of list.split(",")) {
        if (!validAddress(e)) {
            return e.trim()
        }
    }
    return ""
}

export function message(d: Draft, n: number): string {
    const head: string[] = [
        `From: ${Mail.ME.name} <${Mail.ME.addr}>`,
        `To: ${recipients(d.to)}`,
        ...(d.cc.trim() !== "" ? [`Cc: ${recipients(d.cc)}`] : []),
        `Subject: ${encodedWord(d.subject)}`,
        `Date: ${rfcDate(Mail.NOW)}`,
        `Message-ID: <draft-${Mail.NOW}-${n}@mail.example.com>`,
    ]
    if (d.inReplyTo !== "") {
        head.push(`In-Reply-To: ${d.inReplyTo}`)
        head.push(`References: ${d.references !== "" ? d.references : d.inReplyTo}`)
    }
    head.push("MIME-Version: 1.0", "Content-Type: text/plain; charset=UTF-8", "Content-Transfer-Encoding: quoted-printable")
    return `${head.join("\r\n")}\r\n\r\n${quotedPrintable(d.body)}\r\n`
}

// A file name for draft `n`.
export function fileName(n: number): string {
    return `draft-${Mail.NOW}-${n}.eml`
}
