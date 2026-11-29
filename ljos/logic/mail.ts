// The mail store's rules (SPEC §1, §3, §4, §5): what a message and a
// conversation are, the folders' lists and their order, search and its
// marks, the body text and the snippet, and what the composer refuses.
// `corpus/search.py` is the reference; the names follow it.
//
// The store lives here, in one `Box` the QML holds; edits change it in
// place and the QML bumps a revision, so a view that rests runs no code.

import * as Mime from "./mime.ts"

export type Folder = "Inbox" | "Sent" | "Archive" | "Drafts"
export const folders: readonly Folder[] = ["Inbox", "Sent", "Archive", "Drafts"]

export function folderOf(name: string): Folder {
    return name === "Sent" ? "Sent" : name === "Archive" ? "Archive" : name === "Drafts" ? "Drafts" : "Inbox"
}

// The corpus's "now" (SPEC §1), never the clock: 2026-11-27T12:00:00Z.
export const NOW = 1795780800000
export const ME: Mime.Address = { name: "Ada Okafor", addr: "ada@example.com" }

export interface Attachment {
    readonly name: string
    readonly type: string
    readonly size: number
}

export interface Msg {
    // "Inbox/00042.eml": the file it was read from, and its key in flags.json.
    readonly file: string
    folder: Folder
    readonly mid: string
    // The conversation: the first of References, else In-Reply-To, else its own id.
    readonly root: string
    readonly subject: string
    readonly name: string
    readonly addr: string
    readonly date: number
    seen: boolean
    flagged: boolean
    readonly snippet: string
    readonly attachments: number
    // A draft written in this run keeps its text here; the rest are read again.
    readonly raw: string
}

export interface Conv {
    readonly id: string
    // Indices into Box.msgs: the folder's messages of it, and the newest of them.
    readonly here: readonly number[]
    readonly newest: number
}

// A row of the list: the conversation and, while searching, its score.
export interface Key {
    readonly id: string
    readonly score: number
}

// What a row draws.
export interface Row {
    readonly id: string
    // The newest message's file.
    readonly file: string
    readonly sender: string
    readonly addr: string
    readonly subject: string
    readonly date: number
    readonly count: number
    readonly unread: boolean
    readonly starred: boolean
    readonly attachment: boolean
    readonly snippet: string
}

export interface Box {
    readonly msgs: Msg[]
    // Conversation id → every message of it, in any folder.
    readonly threads: Map<string, number[]>
    // The inverted index: word → id, and per id the postings, each
    // `message * 8 + weight` with the best field weight the word has there.
    readonly vocab: Map<string, number>
    readonly spelled: string[]
    readonly postings: number[][]
    // Word ids by their first one and two characters, for the prefix the
    // last query word is; the words with Han or kana in them, for a
    // Japanese query, which matches inside a word.
    readonly first: Map<string, number[]>
    readonly two: Map<string, number[]>
    readonly cjk: number[]
    // Each folder's conversations in order, made when first asked for and
    // dropped when a message moves.
    readonly lists: Map<string, Conv[]>
    readonly byId: Map<string, Map<string, Conv>>
    drafts: number
}

export function box(): Box {
    return {
        msgs: [],
        threads: new Map<string, number[]>(),
        vocab: new Map<string, number>(),
        spelled: [],
        postings: [],
        first: new Map<string, number[]>(),
        two: new Map<string, number[]>(),
        cjk: [],
        lists: new Map<string, Conv[]>(),
        byId: new Map<string, Map<string, Conv>>(),
        drafts: 0,
    }
}

const WORD = /[\p{L}\p{N}]+/gu
// Han, Hiragana, Katakana (with the prolonged sound mark) and their halfwidth forms.
const CJK = /^[぀-ヿ㐀-䶿一-鿿豈-﫿ｦ-ﾟ]+$/
const HAS_CJK = /[぀-ヿ㐀-䶿一-鿿豈-﫿ｦ-ﾟ]/
const PREFIX = /^\s*((re|fwd?|aw|sv|vs)\s*:\s*)+/i

export function words(text: string): string[] {
    const out: string[] = []
    WORD.lastIndex = 0
    let m = WORD.exec(text)
    while (m !== null) {
        out.push(m[0].toLowerCase())
        m = WORD.exec(text)
    }
    return out
}

// A string's characters (code points), as Python counts them.
export function chars(s: string): string[] {
    const out: string[] = []
    let i = 0
    while (i < s.length) {
        const c = s.charCodeAt(i)
        const n = c >= 0xd800 && c < 0xdc00 && i + 1 < s.length ? 2 : 1
        out.push(s.slice(i, i + n))
        i += n
    }
    return out
}

export function stripPrefix(subject: string): string {
    return subject.replace(PREFIX, "")
}

// --- Body text (SPEC §4) -------------------------------------------------

// Ljós's script subset has no Set: an array's `includes` is the set.
const SKIP: readonly string[] = ["head", "style", "script", "template", "noscript", "title"]
const BLOCK: readonly string[] = ["p", "div", "br", "tr", "li", "h1", "h2", "h3", "h4", "h5", "h6", "table", "blockquote", "hr", "td", "th"]
const ENTITIES = new Map<string, string>([
    ["amp", "&"], ["lt", "<"], ["gt", ">"], ["quot", "\""], ["apos", "'"], ["nbsp", " "],
    ["copy", "©"], ["reg", "®"], ["middot", "·"], ["mdash", "—"], ["ndash", "–"], ["hellip", "…"],
    ["rsquo", "’"], ["lsquo", "‘"], ["rdquo", "”"], ["ldquo", "“"], ["euro", "€"], ["zwnj", "‌"],
])

// One code point as a string: the subset has String.fromCharCode only.
export function fromCodePoint(cp: number): string {
    if (cp < 0x10000) {
        return String.fromCharCode(cp)
    }
    const v = cp - 0x10000
    return String.fromCharCode(0xd800 + (v >> 10), 0xdc00 + (v & 0x3ff))
}

const ENTITY = /&(#x[0-9a-fA-F]+|#[0-9]+|[A-Za-z]+);?/g

// The subset's `replace` takes a string, not a function: the matches are
// walked with `exec` and the pieces joined.
export function unescapeHtml(s: string): string {
    if (s.indexOf("&") < 0) {
        return s
    }
    const out: string[] = []
    let at = 0
    ENTITY.lastIndex = 0
    let m = ENTITY.exec(s)
    while (m !== null) {
        out.push(s.slice(at, m.index))
        const e = m[1] ?? ""
        if (e.startsWith("#x") || e.startsWith("#X")) {
            out.push(fromCodePoint(Number.parseInt(e.slice(2), 16)))
        } else if (e.startsWith("#")) {
            out.push(fromCodePoint(Number.parseInt(e.slice(1), 10)))
        } else {
            out.push(ENTITIES.get(e) ?? m[0])
        }
        at = ENTITY.lastIndex
        m = ENTITY.exec(s)
    }
    out.push(s.slice(at))
    return out.join("")
}

// One token of HTML: text, or a tag with its name in lower case.
export interface Tag {
    readonly name: string
    readonly closing: boolean
    readonly selfClosing: boolean
    // The tag's text after its name, attributes and all.
    readonly rest: string
}

const TAG = /<(\/?)([A-Za-z][A-Za-z0-9-]*)((?:[^>"']|"[^"]*"|'[^']*')*)>|<!--[\s\S]*?-->|<![^>]*>|<\?[^>]*>/g

// Walks the HTML, handing each piece of text and each tag on; the text of
// `script` and `style` is raw up to their end tag, as a browser reads it.
export function scan(html: string, onText: (t: string) => void, onTag: (t: Tag) => void): void {
    TAG.lastIndex = 0
    let at = 0
    let m = TAG.exec(html)
    while (m !== null) {
        if (m.index > at) {
            onText(html.slice(at, m.index))
        }
        at = TAG.lastIndex
        const name = (m[2] ?? "").toLowerCase()
        if (name !== "") {
            const rest = m[3] ?? ""
            const tag: Tag = { name, closing: m[1] === "/", selfClosing: rest.endsWith("/"), rest }
            onTag(tag)
            if (!tag.closing && (name === "script" || name === "style")) {
                const end = html.toLowerCase().indexOf("</" + name, at)
                const stop = end < 0 ? html.length : end
                onText(html.slice(at, stop))
                at = stop
                TAG.lastIndex = stop
            }
        }
        m = TAG.exec(html)
    }
    if (at < html.length) {
        onText(html.slice(at))
    }
}

const LINES = /\r\n|[\n\r\v\f\x1c-\x1e\x85\u2028\u2029]/

export function htmlText(html: string): string {
    const out: string[] = []
    let skip = 0
    scan(html, (t: string): void => {
        if (skip === 0) {
            out.push(unescapeHtml(t))
        }
    }, (tag: Tag): void => {
        const mark = BLOCK.includes(tag.name) ? "\n" : " "
        if (!tag.closing && SKIP.includes(tag.name)) {
            skip += 1
        }
        if (tag.closing && SKIP.includes(tag.name) && skip > 0) {
            skip -= 1
        }
        out.push(mark)
        // `<br/>` is a start tag and an end tag.
        if (tag.selfClosing && !tag.closing) {
            out.push(mark)
        }
    })
    const lines: string[] = []
    for (const l of out.join("").split(LINES)) {
        const c = l.split(/\s+/).filter((w: string): boolean => w !== "").join(" ")
        if (c !== "") {
            lines.push(c)
        }
    }
    return lines.join("\n")
}

export interface Body {
    // The search, the snippet and Plain read this.
    readonly text: string
    // The first HTML part that is not an attachment, if there is one.
    readonly html?: Mime.Part
    readonly attachments: readonly Mime.Part[]
}

export function body(m: Mime.Message): Body {
    let plain: Mime.Part | undefined = undefined
    let html: Mime.Part | undefined = undefined
    const attachments: Mime.Part[] = []
    for (const p of Mime.walk(m.root, [])) {
        if (p.parts.length > 0 || p.type.startsWith("multipart/")) {
            continue
        }
        if (Mime.isAttachment(p)) {
            attachments.push(p)
            continue
        }
        if (p.type === "text/plain" && plain === undefined) {
            plain = p
        } else if (p.type === "text/html" && html === undefined) {
            html = p
        }
    }
    const text = plain !== undefined ? Mime.text(m, plain).replace(/\r\n/g, "\n") : html !== undefined ? htmlText(Mime.text(m, html)) : ""
    return html === undefined ? { text, attachments } : { text, html, attachments }
}

// The first 140 characters of the text without its quoted lines and its
// `On … wrote:` line, whitespace collapsed. Characters, not UTF-16 units:
// an emoji is one.
export function snippet(text: string): string {
    const keep: string[] = []
    for (const l of text.split(LINES)) {
        if (l.trimStart().startsWith(">") || /^On .* wrote:$/.test(l.trim())) {
            continue
        }
        keep.push(l)
    }
    const flat = keep.join(" ").split(/\s+/).filter((w: string): boolean => w !== "").join(" ")
    return chars(flat.slice(0, 280)).slice(0, 140).join("")
}

// --- Loading -------------------------------------------------------------

// The best weight each word of a message has, and the words in the order
// first seen: the subset cannot walk a Map.
interface Local {
    readonly weight: Map<string, number>
    readonly order: string[]
}

function note(local: Local, text: string, weight: number): void {
    for (const w of words(text)) {
        const had = local.weight.get(w)
        if (had === undefined) {
            local.order.push(w)
        }
        if ((had ?? 0) < weight) {
            local.weight.set(w, weight)
        }
    }
}

function bucket(map: Map<string, number[]>, key: string, id: number): void {
    const b = map.get(key)
    if (b === undefined) {
        map.set(key, [id])
    } else {
        b.push(id)
    }
}

function wordId(b: Box, w: string): number {
    const known = b.vocab.get(w)
    if (known !== undefined) {
        return known
    }
    const id = b.spelled.length
    b.vocab.set(w, id)
    b.spelled.push(w)
    b.postings.push([])
    const cps = chars(w)
    bucket(b.first, cps[0] ?? "", id)
    if (cps.length >= 2) {
        bucket(b.two, (cps[0] ?? "") + (cps[1] ?? ""), id)
    }
    if (HAS_CJK.test(w)) {
        b.cjk.push(id)
    }
    return id
}

// Reads one message into the store and the index. `flags` is its entry in
// flags.json; `keep` keeps the text (a draft made in this run, or a web
// build's message, which has no file to read again).
export function add(b: Box, folder: Folder, file: string, raw: string, flags: readonly string[], keep: boolean): void {
    const m = Mime.parse(raw)
    const mid = (m.headers.get("message-id") ?? "").trim()
    const refs = (m.headers.get("references") ?? "").split(/\s+/).filter((r: string): boolean => r !== "")
    const irt = (m.headers.get("in-reply-to") ?? "").trim()
    const root = refs[0] ?? (irt !== "" ? irt : mid)
    const from = Mime.address(Mime.header(m, "from"))
    const subject = Mime.header(m, "subject")
    const content = body(m)
    const msg: Msg = {
        file,
        folder,
        mid,
        root,
        subject,
        name: from.name,
        addr: from.addr,
        date: Mime.date(m.headers.get("date") ?? ""),
        seen: flags.indexOf("seen") >= 0,
        flagged: flags.indexOf("flagged") >= 0,
        snippet: snippet(content.text),
        attachments: content.attachments.length,
        raw: keep ? raw : "",
    }
    const index = b.msgs.length
    b.msgs.push(msg)
    const thread = b.threads.get(root)
    if (thread === undefined) {
        b.threads.set(root, [index])
    } else {
        thread.push(index)
    }
    const order: string[] = []
    const local: Local = { weight: new Map<string, number>(), order }
    note(local, subject, 4)
    note(local, `${from.name} ${from.addr}`, 2)
    note(local, content.text, 1)
    for (const w of order) {
        const list = b.postings[wordId(b, w)]
        if (list !== undefined) {
            list.push(index * 8 + (local.weight.get(w) ?? 1))
        }
    }
    if (folder === "Drafts") {
        b.drafts += 1
    }
    b.lists.clear()
    b.byId.clear()
}

// --- Lists and search (SPEC §3) -------------------------------------------

const NO_LIST: number[] = []
const NO_MSG: Msg = { file: "", folder: "Inbox", mid: "", root: "", subject: "", name: "", addr: "", date: 0, seen: true, flagged: false, snippet: "", attachments: 0, raw: "" }

// The message at an index: an index past the end has to be answered in the
// subset, and never is here.
export function at(b: Box, i: number): Msg {
    return b.msgs[i] ?? NO_MSG
}

// The message held for a file ("Inbox/00042.eml"), or none.
export function byFile(b: Box, file: string): Msg {
    for (const m of b.msgs) {
        if (m.file === file) {
            return m
        }
    }
    return NO_MSG
}

function newer(b: Box, x: number, y: number): boolean {
    const a = at(b, x)
    const c = at(b, y)
    return a.date !== c.date ? a.date > c.date : a.mid > c.mid
}

export function conversations(b: Box, folder: Folder): Conv[] {
    const cached = b.lists.get(folder)
    if (cached !== undefined) {
        return cached
    }
    const here = new Map<string, number[]>()
    const ids: string[] = []
    for (let i = 0; i < b.msgs.length; i += 1) {
        const m = at(b, i)
        if (m.folder === folder) {
            const list = here.get(m.root)
            if (list === undefined) {
                here.set(m.root, [i])
                ids.push(m.root)
            } else {
                list.push(i)
            }
        }
    }
    const out: Conv[] = []
    for (const id of ids) {
        const list = here.get(id) ?? NO_LIST
        let newest = list[0] ?? 0
        for (const i of list) {
            if (newer(b, i, newest)) {
                newest = i
            }
        }
        out.push({ id, here: list, newest })
    }
    out.sort((x: Conv, y: Conv): number => {
        const d = at(b, y.newest).date - at(b, x.newest).date
        return d !== 0 ? d : x.id < y.id ? -1 : x.id > y.id ? 1 : 0
    })
    const byId = new Map<string, Conv>()
    for (const c of out) {
        byId.set(c.id, c)
    }
    b.lists.set(folder, out)
    b.byId.set(folder, byId)
    return out
}

function isCjk(q: string): boolean {
    return CJK.test(q)
}

export function matches(q: string, w: string, last: boolean): boolean {
    if (isCjk(q)) {
        return w.includes(q)
    }
    return last ? w.startsWith(q) : w === q
}

// The word ids a query word matches.
const NONE: readonly number[] = []

function spelled(b: Box, id: number): string {
    return b.spelled[id] ?? ""
}

function candidates(b: Box, q: string, last: boolean): readonly number[] {
    if (isCjk(q)) {
        return b.cjk.filter((id: number): boolean => spelled(b, id).includes(q))
    }
    if (!last) {
        const id = b.vocab.get(q)
        return id === undefined ? NONE : [id]
    }
    const cps = chars(q)
    if (cps.length === 1) {
        return b.first.get(q) ?? NONE
    }
    const pool = b.two.get((cps[0] ?? "") + (cps[1] ?? "")) ?? NONE
    return pool.filter((id: number): boolean => spelled(b, id).startsWith(q))
}

// n zeros. The subset has Uint8Array but not Int32Array, and a number[]
// has `fill` where the Uint8Array has not.
function zeros(n: number): number[] {
    const out: number[] = []
    for (let i = 0; i < n; i += 1) {
        out.push(0)
    }
    return out
}

// Each message's score for the query, 0 where some word misses (SPEC §3).
function scores(b: Box, q: readonly string[]): number[] {
    const n = b.msgs.length
    const total = zeros(n)
    const best = zeros(n)
    for (let i = 0; i < q.length; i += 1) {
        best.fill(0)
        for (const id of candidates(b, q[i] ?? "", i === q.length - 1)) {
            for (const p of b.postings[id] ?? NONE) {
                const m = Math.floor(p / 8)
                const w = p % 8
                if ((best[m] ?? 0) < w) {
                    best[m] = w
                }
            }
        }
        for (let m = 0; m < n; m += 1) {
            const t = total[m] ?? 0
            const s = best[m] ?? 0
            total[m] = i === 0 || t > 0 ? (s > 0 ? t + s : 0) : 0
        }
    }
    return total
}

// The rows a folder shows for a query: all of its conversations newest
// first, or those that match, best first, ties newest first.
export function search(b: Box, folder: Folder, query: string): readonly Key[] {
    const list = conversations(b, folder)
    const q = words(query)
    if (q.length === 0) {
        return list.map((c: Conv): Key => ({ id: c.id, score: 0 }))
    }
    const total = scores(b, q)
    const hits: Key[] = []
    for (const c of list) {
        let s = 0
        for (const i of c.here) {
            const t = total[i] ?? 0
            if (t > s) {
                s = t
            }
        }
        if (s > 0) {
            hits.push({ id: c.id, score: s })
        }
    }
    // Array.prototype.sort is stable: equal scores keep the newest-first order.
    hits.sort((x: Key, y: Key): number => y.score - x.score)
    return hits
}

export function conv(b: Box, folder: Folder, id: string): Conv | undefined {
    conversations(b, folder)
    return b.byId.get(folder)?.get(id)
}

const EMPTY_ROW: Row = { id: "", file: "", sender: "", addr: "", subject: "", date: 0, count: 0, unread: false, starred: false, attachment: false, snippet: "" }

export function row(b: Box, folder: Folder, id: string): Row {
    const c = conv(b, folder, id)
    if (c === undefined) {
        return EMPTY_ROW
    }
    const m = at(b, c.newest)
    const thread = b.threads.get(c.id) ?? NONE
    return {
        id,
        file: m.file,
        sender: m.name !== "" ? m.name : m.addr,
        addr: m.addr,
        subject: stripPrefix(m.subject),
        date: m.date,
        count: thread.length,
        unread: c.here.some((i: number): boolean => !at(b, i).seen),
        starred: c.here.some((i: number): boolean => at(b, i).flagged),
        attachment: thread.some((i: number): boolean => at(b, i).attachments > 0),
        snippet: m.snippet,
    }
}

// [start, end) ranges of `text` to highlight, in UTF-16 units: the whole
// word, or the typed prefix of the last query word, or a Japanese word
// where it sits inside a longer run.
export function marks(text: string, query: string): number[][] {
    const q = words(query)
    const out: number[][] = []
    if (q.length === 0) {
        return out
    }
    WORD.lastIndex = 0
    let m = WORD.exec(text)
    while (m !== null) {
        const start = m.index
        const end = start + m[0].length
        const w = m[0].toLowerCase()
        for (let i = 0; i < q.length; i += 1) {
            const last = i === q.length - 1
            const word = q[i] ?? ""
            if (matches(word, w, last)) {
                if (isCjk(word)) {
                    const k = w.indexOf(word)
                    out.push([start + k, start + k + word.length])
                } else {
                    out.push(last ? [start, start + word.length] : [start, end])
                }
                break
            }
        }
        m = WORD.exec(text)
    }
    return out
}

// Unread messages in a folder; a draft folder counts all of them.
export function unread(b: Box, folder: Folder): number {
    let n = 0
    for (const m of b.msgs) {
        if (m.folder === folder && (folder === "Drafts" || !m.seen)) {
            n += 1
        }
    }
    return n
}

// --- Edits ---------------------------------------------------------------

export function thread(b: Box, id: string): number[] {
    const list: number[] = []
    for (const i of b.threads.get(id) ?? NONE) {
        list.push(i)
    }
    list.sort((x: number, y: number): number => (newer(b, x, y) ? 1 : newer(b, y, x) ? -1 : 0))
    return list
}

export function markRead(b: Box, folder: Folder, id: string, seen: boolean): void {
    const c = conv(b, folder, id)
    if (c === undefined) {
        return
    }
    if (seen) {
        for (const i of c.here) {
            at(b, i).seen = true
        }
    } else {
        // Mark unread: the newest message, as mail programs do.
        at(b, c.newest).seen = false
    }
}

export function star(b: Box, folder: Folder, id: string): void {
    const c = conv(b, folder, id)
    if (c === undefined) {
        return
    }
    const on = !c.here.some((i: number): boolean => at(b, i).flagged)
    for (const i of c.here) {
        at(b, i).flagged = on
    }
}

// Archive moves the conversation's Inbox messages to Archive.
export function archive(b: Box, id: string): void {
    for (const i of b.threads.get(id) ?? NONE) {
        const m = at(b, i)
        if (m.folder === "Inbox") {
            m.folder = "Archive"
        }
    }
    b.lists.clear()
    b.byId.clear()
}

// --- Dates, avatars ------------------------------------------------------

export interface Day {
    readonly year: number
    readonly month: number
    readonly day: number
    readonly hour: number
    readonly minute: number
}

export function civil(ms: number): Day {
    const days = Math.floor(ms / 86400000)
    const z = days + 719468
    const era = Math.floor(z / 146097)
    const doe = z - era * 146097
    const yoe = Math.floor((doe - Math.floor(doe / 1460) + Math.floor(doe / 36524) - Math.floor(doe / 146096)) / 365)
    const doy = doe - (365 * yoe + Math.floor(yoe / 4) - Math.floor(yoe / 100))
    const mp = Math.floor((5 * doy + 2) / 153)
    const d = doy - Math.floor((153 * mp + 2) / 5) + 1
    const m = mp < 10 ? mp + 3 : mp - 9
    const secs = Math.floor((ms - days * 86400000) / 1000)
    return { year: yoe + era * 400 + (m <= 2 ? 1 : 0), month: m, day: d, hour: Math.floor(secs / 3600), minute: Math.floor(secs / 60) % 60 }
}

// "today", "year" or "older": which of the row's three date forms.
export function dateForm(ms: number): string {
    const a = civil(ms)
    const n = civil(NOW)
    if (a.year === n.year && a.month === n.month && a.day === n.day) {
        return "today"
    }
    return a.year === n.year ? "year" : "older"
}

export function pad(n: number): string {
    return n < 10 ? `0${n}` : `${n}`
}

let crcTable: number[] = []

export function crc32(s: string): number {
    if (crcTable.length === 0) {
        for (let n = 0; n < 256; n += 1) {
            let c = n
            for (let k = 0; k < 8; k += 1) {
                c = (c & 1) !== 0 ? 0xedb88320 ^ (c >>> 1) : c >>> 1
            }
            crcTable.push(c >>> 0)
        }
    }
    let crc = 0xffffffff
    // The address's UTF-8 bytes; the corpus's addresses are ASCII.
    for (let i = 0; i < s.length; i += 1) {
        crc = (crcTable[(crc ^ s.charCodeAt(i)) & 0xff] ?? 0) ^ (crc >>> 8)
    }
    return (crc ^ 0xffffffff) >>> 0
}

function hex(v: number): string {
    const h = Math.round(v * 255).toString(16)
    return h.length < 2 ? `0${h}` : h
}

// hsl(crc32(lowercased address) mod 360, 45 %, 42 %) as #rrggbb.
export function avatarColor(addr: string): string {
    const h = crc32(addr.toLowerCase()) % 360
    const s = 0.45
    const l = 0.42
    const c = (1 - Math.abs(2 * l - 1)) * s
    const x = c * (1 - Math.abs(((h / 60) % 2) - 1))
    const m = l - c / 2
    const [r, g, bl] = h < 60 ? [c, x, 0] : h < 120 ? [x, c, 0] : h < 180 ? [0, c, x] : h < 240 ? [0, x, c] : h < 300 ? [x, 0, c] : [c, 0, x]
    return `#${hex(r + m)}${hex(g + m)}${hex(bl + m)}`
}

// The first letters of the first two words of the name, else of the address.
export function initials(name: string, addr: string): string {
    const parts = (name !== "" ? name : addr).split(/[\s@._-]+/).filter((w: string): boolean => w !== "")
    return parts.slice(0, 2).map((w: string): string => chars(w)[0] ?? "").join("").toUpperCase()
}
