// What the message pane shows of one message (SPEC §4): its header, its
// body as sanitised HTML or as plain paragraphs, its remote images and its
// attachment cards; and the dates and sizes the window writes.
//
// The HTML is shown by Ljós's own rich text (`Text.RichText`), its stock
// way. Nothing in a rich text document runs and it fetches no address but
// a file, a `data:` URL or a resource (ljos_quick/src/text/rich.rs), so the
// sanitiser below is the second wall, not the only one: the usual
// JavaScript sanitisers (DOMPurify, sanitize-html) need a DOM or an npm
// parser, which Ljós's engine has neither of (NOTES.md, gap G4), so this is
// an allowlist over the same tokens the body text is read from.

import * as Mime from "./mime.ts"
import * as Mail from "./mail.ts"
import * as Base64 from "../source/base64.ts"

export interface Card {
    readonly name: string
    readonly type: string
    readonly size: number
    readonly image: boolean
    // An image's data: URL, else "".
    readonly url: string
    // Which of the file icons: "image", "pdf", "calendar", "table", "text", "zip" or "file".
    readonly icon: string
    // Where the part is in the message, for Save.
    readonly part: number
}

// A remote image: its address and the size the mail gives it.
export interface Remote {
    readonly url: string
    readonly width: number
    readonly height: number
    readonly alt: string
}

// One paragraph of the plain view: how deep it is quoted, and its text as
// styled text with its links.
export interface Para {
    readonly level: number
    readonly text: string
}

export interface Shown {
    readonly file: string
    readonly mid: string
    readonly references: string
    readonly subject: string
    readonly name: string
    readonly addr: string
    readonly to: string
    readonly toMore: number
    readonly cc: string
    readonly ccMore: number
    readonly date: number
    readonly snippet: string
    readonly text: string
    readonly hasHtml: boolean
    // The sanitised HTML cut at each remote image: pieces[i], remote[i],
    // pieces[i + 1] …
    readonly pieces: readonly string[]
    readonly remote: readonly Remote[]
    readonly paras: readonly Para[]
    readonly cards: readonly Card[]
}

export const none: Shown = {
    file: "", mid: "", references: "", subject: "", name: "", addr: "", to: "", toMore: 0, cc: "", ccMore: 0,
    date: 0, snippet: "", text: "", hasHtml: false, pieces: [], remote: [], paras: [], cards: [],
}

export const noCard: Card = { name: "", type: "", size: 0, image: false, url: "", icon: "file", part: -1 }

// The remote images loaded for the open message, by address.
export interface Images {
    readonly map: Map<string, string>
    readonly count: number
}

export function noImages(): Images {
    return { map: new Map<string, string>(), count: 0 }
}

export function withImage(images: Images, url: string, data: string): Images {
    images.map.set(url, data)
    return { map: images.map, count: images.count + 1 }
}

// --- Sanitising ----------------------------------------------------------

// Dropped with everything inside them.
const DROP: readonly string[] = [
    "script", "iframe", "frame", "frameset", "object", "embed", "applet", "noscript", "template", "title",
    "button", "textarea", "select", "svg", "math", "audio", "video", "canvas",
]
// Dropped, their content kept: forms lose their tag and their inputs.
const VOID_DROP: readonly string[] = ["input", "link", "meta", "base", "param", "source", "track", "keygen"]
const KEEP: readonly string[] = [
    "html", "head", "body", "style", "a", "b", "strong", "i", "em", "u", "s", "strike", "del", "ins", "small", "big",
    "sub", "sup", "span", "div", "p", "br", "hr", "h1", "h2", "h3", "h4", "h5", "h6", "ul", "ol", "li", "dl", "dt",
    "dd", "blockquote", "pre", "code", "tt", "kbd", "table", "thead", "tbody", "tfoot", "tr", "td", "th", "caption",
    "colgroup", "col", "img", "font", "center", "abbr", "cite", "q", "mark",
]
const ATTRS: readonly string[] = [
    "style", "class", "align", "valign", "width", "height", "bgcolor", "color", "face", "size", "border",
    "cellpadding", "cellspacing", "colspan", "rowspan", "dir", "lang", "title", "alt", "type", "start",
]
const ATTR = /([^\s=/"'<>]+)(?:\s*=\s*("[^"]*"|'[^']*'|[^\s"'>]+))?/g
const UNSAFE_CSS = /url\s*\(|expression\s*\(|javascript:|@import|behavior\s*:|-moz-binding/i

function unquote(v: string): string {
    return (v.startsWith("\"") && v.endsWith("\"")) || (v.startsWith("'") && v.endsWith("'")) ? v.slice(1, -1) : v
}

function attr(name: string, value: string): string {
    return ` ${name}="${value.replace(/"/g, "&quot;").replace(/</g, "&lt;")}"`
}

function safeHref(raw: string): boolean {
    const href = Mail.unescapeHtml(raw).replace(/[\x00-\x20]/g, "").toLowerCase()
    return href.startsWith("http:") || href.startsWith("https:") || href.startsWith("mailto:")
}

// A style sheet without what could fetch or run: imports, url() and the
// old script-in-CSS forms.
function safeSheet(css: string): string {
    return css.replace(/@import[^;]*;?/gi, "").replace(/url\s*\([^)]*\)/gi, "none").replace(/expression\s*\(/gi, "(").replace(/javascript:/gi, "")
}

interface Cleaned {
    readonly pieces: string[]
    readonly remote: Remote[]
}

// The HTML with only what the allowlists keep. A cid: image becomes the
// data: URL of its part (`cids`); a remote one is cut out and listed, to
// be drawn as an empty box until it is loaded.
export function clean(html: string, cids: Map<string, string>): Cleaned {
    const pieces: string[] = []
    const remote: Remote[] = []
    let out: string[] = []
    let drop = 0
    let sheet = false
    Mail.scan(html, (t: string): void => {
        if (drop === 0) {
            out.push(sheet ? safeSheet(t) : t)
        }
    }, (tag: Mail.Tag): void => {
        const name = tag.name
        if (DROP.includes(name)) {
            if (!tag.closing && !tag.selfClosing) {
                drop += 1
            } else if (tag.closing && drop > 0) {
                drop -= 1
            }
            return
        }
        if (drop > 0 || !KEEP.includes(name)) {
            return
        }
        if (name === "style") {
            sheet = !tag.closing
        }
        if (tag.closing) {
            out.push(`</${name}>`)
            return
        }
        const kept: string[] = []
        let src = ""
        let width = 0
        let height = 0
        let alt = ""
        ATTR.lastIndex = 0
        let m = ATTR.exec(tag.rest)
        while (m !== null) {
            const key = (m[1] ?? "").toLowerCase()
            const value = unquote(m[2] ?? "")
            if (key === "href" && name === "a") {
                if (safeHref(value)) {
                    kept.push(attr("href", value))
                }
            } else if (key === "src" && name === "img") {
                src = Mail.unescapeHtml(value).trim()
            } else if (key === "style") {
                if (!UNSAFE_CSS.test(Mail.unescapeHtml(value))) {
                    kept.push(attr(key, value))
                }
            } else if (ATTRS.includes(key)) {
                if (name === "img" && key === "width") {
                    width = Number.parseInt(value, 10)
                } else if (name === "img" && key === "height") {
                    height = Number.parseInt(value, 10)
                } else if (name === "img" && key === "alt") {
                    alt = Mail.unescapeHtml(value)
                }
                kept.push(attr(key, value))
            }
            m = ATTR.exec(tag.rest)
        }
        if (name === "img") {
            const lower = src.toLowerCase()
            if (lower.startsWith("cid:")) {
                const data = cids.get(src.slice(4)) ?? ""
                if (data !== "") {
                    out.push(`<img src="${data}"${kept.join("")}>`)
                }
            } else if (lower.startsWith("http:") || lower.startsWith("https:")) {
                pieces.push(out.join(""))
                out = []
                remote.push({
                    url: src,
                    width: Number.isFinite(width) && width > 0 ? width : 100,
                    height: Number.isFinite(height) && height > 0 ? height : 100,
                    alt,
                })
            } else if (lower.startsWith("data:image/")) {
                out.push(`<img src="${src}"${kept.join("")}>`)
            }
            return
        }
        out.push(`<${name}${kept.join("")}>`)
    })
    pieces.push(out.join(""))
    return { pieces, remote }
}

// A blocked image: an empty box of its declared size, edged so it shows.
function box(w: number, h: number): string {
    const svg = `<svg xmlns='http://www.w3.org/2000/svg' width='${w}' height='${h}'><rect x='0.5' y='0.5' width='${w - 1}' height='${h - 1}' fill='%23f1f3f5' stroke='%23b8bec6'/></svg>`
    return "data:image/svg+xml," + svg.replace(/</g, "%3C").replace(/>/g, "%3E").replace(/ /g, "%20")
}

// The document the rich text shows: the pieces, each remote image either
// loaded or its box.
export function html(s: Shown, images: Images): string {
    const out: string[] = []
    for (let i = 0; i < s.pieces.length; i += 1) {
        out.push(s.pieces[i] ?? "")
        const r = s.remote[i]
        if (r !== undefined) {
            const src = images.map.get(r.url) ?? box(r.width, r.height)
            out.push(`<img src="${src}" width="${r.width}" height="${r.height}" alt="${r.alt.replace(/"/g, "&quot;")}">`)
        }
    }
    return out.join("")
}

// Whether any of the message's remote images is still blocked.
export function blocked(s: Shown, images: Images): boolean {
    return s.remote.some((r: Remote): boolean => !images.map.has(r.url))
}

// Bytes as a data: URL: what a fetched image becomes so the rich text,
// which reads no network address, can draw it.
export function dataUrl(type: string, bytes: Uint8Array): string {
    const parts: string[] = []
    let chunk: number[] = []
    for (let i = 0; i < bytes.length; i += 1) {
        chunk.push(bytes[i] ?? 0)
        if (chunk.length === 8192) {
            parts.push(String.fromCharCode(...chunk))
            chunk = []
        }
    }
    parts.push(String.fromCharCode(...chunk))
    return `data:${type};base64,${Base64.encode(parts.join(""))}`
}

// --- Plain text ----------------------------------------------------------

const LINK = /\b(https?:\/\/[^\s<>"]+[^\s<>".,;:!?)\]'])/g

function escape(s: string): string {
    return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
}

function linkify(line: string): string {
    const out: string[] = []
    let at = 0
    LINK.lastIndex = 0
    let m = LINK.exec(line)
    while (m !== null) {
        out.push(escape(line.slice(at, m.index)))
        const url = m[1] ?? ""
        out.push(`<a href="${escape(url)}">${escape(url)}</a>`)
        at = LINK.lastIndex
        m = LINK.exec(line)
    }
    out.push(escape(line.slice(at)))
    return out.join("")
}

// The body text as paragraphs: a run of lines at one quote depth, broken
// at empty lines, each line's `>` marks taken off and its links made links.
export function paragraphs(text: string): Para[] {
    const out: Para[] = []
    let lines: string[] = []
    let level = 0
    const flush = (): void => {
        if (lines.length > 0) {
            out.push({ level, text: lines.join("<br>") })
            lines = []
        }
    }
    for (const raw of text.split("\n")) {
        const q = /^((?:\s*>)*)\s?(.*)$/.exec(raw)
        const marks = q !== null ? (q[1] ?? "") : ""
        const body = q !== null ? (q[2] ?? "") : raw
        const depth = marks.split(">").length - 1
        if (depth !== level) {
            flush()
            level = depth
        }
        if (body.trim() === "") {
            flush()
            continue
        }
        lines.push(linkify(body))
    }
    flush()
    return out
}

// --- The message ---------------------------------------------------------

function names(v: string): readonly string[] {
    return Mime.addresses(v).map((a: Mime.Address): string => (a.name !== "" ? a.name : a.addr))
}

// As many names as fit one header line (about 64 characters), and how many
// are left for "+ n more".
function fit(all: readonly string[]): string[] {
    const kept: string[] = []
    let used = 0
    for (const n of all) {
        if (kept.length > 0 && used + n.length + 2 > 64) {
            break
        }
        kept.push(n)
        used += n.length + 2
    }
    return kept
}

function iconOf(type: string, name: string): string {
    const lower = name.toLowerCase()
    if (type.startsWith("image/")) {
        return "image"
    }
    if (type === "application/pdf" || lower.endsWith(".pdf")) {
        return "pdf"
    }
    if (type === "text/calendar" || lower.endsWith(".ics")) {
        return "calendar"
    }
    if (type === "text/csv" || lower.endsWith(".csv")) {
        return "table"
    }
    if (type.startsWith("text/")) {
        return "text"
    }
    if (type === "application/zip" || lower.endsWith(".zip")) {
        return "zip"
    }
    return "file"
}

const SHOWN_IMAGES: readonly string[] = ["image/png", "image/jpeg", "image/gif", "image/webp", "image/bmp"]

export function show(file: string, raw: string): Shown {
    const m = Mime.parse(raw)
    const content = Mail.body(m)
    const parts = Mime.walk(m.root, [])
    const cids = new Map<string, string>()
    for (const p of parts) {
        if (p.cid !== "" && p.type.startsWith("image/") && p.encoding === "base64") {
            cids.set(p.cid, `data:${p.type};base64,${Mime.base64(m, p)}`)
        }
    }
    const noPieces: string[] = []
    const noRemote: Remote[] = []
    const cleaned = content.html !== undefined ? clean(Mime.text(m, content.html), cids) : { pieces: noPieces, remote: noRemote }
    const cards: Card[] = []
    for (const p of content.attachments) {
        const image = SHOWN_IMAGES.includes(p.type) && p.encoding === "base64"
        cards.push({
            name: p.filename !== "" ? p.filename : "attachment",
            type: p.type,
            size: Mime.size(m, p),
            image,
            url: image ? `data:${p.type};base64,${Mime.base64(m, p)}` : "",
            icon: iconOf(p.type, p.filename),
            part: parts.indexOf(p),
        })
    }
    const from = Mime.address(Mime.header(m, "from"))
    const to = names(Mime.header(m, "to"))
    const cc = names(Mime.header(m, "cc"))
    const toShown = fit(to)
    const ccShown = fit(cc)
    const mid = (m.headers.get("message-id") ?? "").trim()
    const refs = (m.headers.get("references") ?? "").trim()
    return {
        file,
        mid,
        references: refs !== "" ? `${refs} ${mid}` : mid,
        subject: Mime.header(m, "subject"),
        name: from.name,
        addr: from.addr,
        to: toShown.join(", "),
        toMore: to.length - toShown.length,
        cc: ccShown.join(", "),
        ccMore: cc.length - ccShown.length,
        date: Mime.date(m.headers.get("date") ?? ""),
        snippet: Mail.snippet(content.text),
        text: content.text,
        hasHtml: content.html !== undefined,
        pieces: cleaned.pieces,
        remote: cleaned.remote,
        paras: paragraphs(content.text),
        cards,
    }
}

// The decoded bytes of an attachment, for Save.
export function attachmentBytes(raw: string, part: number): string {
    const m = Mime.parse(raw)
    const p = Mime.walk(m.root, [])[part]
    return p !== undefined ? Mime.bytes(m, p) : ""
}

// --- Dates and sizes -----------------------------------------------------

const MONTHS: readonly string[] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
const DAYS: readonly string[] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"]
const DAYS_JA: readonly string[] = ["木", "金", "土", "日", "月", "火", "水"]

function isJa(lang: string): boolean {
    return lang.startsWith("ja")
}

// The list row's date (SPEC §2): `14:05` today, `Nov 26` this year,
// `2025-03-01` before; in Japanese `11月26日`. UTC, as the corpus's NOW.
export function rowDate(ms: number, lang: string): string {
    const d = Mail.civil(ms)
    const form = Mail.dateForm(ms)
    if (form === "today") {
        return `${Mail.pad(d.hour)}:${Mail.pad(d.minute)}`
    }
    if (form === "year") {
        return isJa(lang) ? `${d.month}月${d.day}日` : `${MONTHS[d.month - 1] ?? ""} ${d.day}`
    }
    return `${d.year}-${Mail.pad(d.month)}-${Mail.pad(d.day)}`
}

// The header's date and time.
export function longDate(ms: number, lang: string): string {
    const d = Mail.civil(ms)
    const weekday = ((Math.floor(ms / 86400000) % 7) + 7) % 7
    const time = `${Mail.pad(d.hour)}:${Mail.pad(d.minute)}`
    if (isJa(lang)) {
        return `${d.year}年${d.month}月${d.day}日(${DAYS_JA[weekday] ?? ""}) ${time}`
    }
    return `${DAYS[weekday] ?? ""}, ${MONTHS[d.month - 1] ?? ""} ${d.day}, ${d.year}, ${time}`
}

// The date the composer's quote line names.
export function quoteDate(ms: number, lang: string): string {
    const d = Mail.civil(ms)
    const time = `${Mail.pad(d.hour)}:${Mail.pad(d.minute)}`
    return isJa(lang) ? `${d.year}年${d.month}月${d.day}日 ${time}` : `${MONTHS[d.month - 1] ?? ""} ${d.day}, ${d.year} at ${time}`
}

function grouped(n: number): string {
    const s = `${Math.round(n)}`
    const out: string[] = []
    for (let i = 0; i < s.length; i += 1) {
        if (i > 0 && (s.length - i) % 3 === 0) {
            out.push(",")
        }
        out.push(s.charAt(i))
    }
    return out.join("")
}

// `1.2 MB`: English and Japanese write sizes alike.
export function sizeText(n: number): string {
    if (n < 1024) {
        return `${n} B`
    }
    if (n < 1024 * 1024) {
        const k = n / 1024
        return k < 10 ? `${Math.round(k * 10) / 10} KB` : `${grouped(k)} KB`
    }
    const mb = n / (1024 * 1024)
    return mb < 10 ? `${Math.round(mb * 10) / 10} MB` : `${grouped(mb)} MB`
}

export function count(n: number): string {
    return grouped(n)
}

// The type as a card writes it: `JPEG image`, `PDF`, or the subtype.
export function typeText(c: Card): string {
    const sub = c.type.slice(c.type.indexOf("/") + 1).toUpperCase()
    return sub === "PLAIN" ? "TXT" : sub === "CALENDAR" ? "ICS" : sub.startsWith("VND.") ? "FILE" : sub
}

// A list line with its search matches on the highlight colour, as rich
// text: styled text, which elides, has no run background (gap G13).
export function marked(text: string, ranges: readonly number[][], background: string): string {
    const out: string[] = []
    let at = 0
    for (const r of ranges) {
        const start = r[0] ?? 0
        const end = r[1] ?? 0
        if (start < at) {
            continue
        }
        out.push(escape(text.slice(at, start)))
        out.push(`<span style="background-color:${background}">${escape(text.slice(start, end))}</span>`)
        at = end
    }
    out.push(escape(text.slice(at)))
    return `<span style="white-space:pre">${out.join("")}</span>`
}

// The paper HTML mail is shown on, in both themes: its author styled it
// for white paper, so it keeps that (SPEC §6). The window's own colours
// all come from the theme; these are the mail's.
export const sheet = { paper: "#ffffff", ink: "#1f2328", link: "#0b57d0" }

// `text` with the words of `query` marked, as rich text, or "" when none
// is there.
export function highlight(text: string, query: string, background: string): string {
    const ranges = Mail.marks(text, query)
    return ranges.length > 0 ? marked(text, ranges, background) : ""
}

// Empty maps for Store.qml's functions: ljos-web's qmlc cannot parse type
// arguments on `new` inside a QML function (gap G21), so they are made here.
export function shownByIndex(): Map<number, Shown> {
    return new Map<number, Shown>()
}

export function textByKey(): Map<string, string> {
    return new Map<string, string>()
}
