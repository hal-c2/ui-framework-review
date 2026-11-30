// The store's files, read and written with `fetch` on file: URLs (Ljós's
// DIALECT §4.19). The run lets the app reach them: `--allow-read` the
// store, `--allow-read` and `--allow-write` the drafts and save
// directories (run.sh). Each answer is a value, not a status to test by
// hand: a file that is not there, another status, or a request the
// platform would not make (a directory outside the grants, say), so a
// caller can say which.

// Why a read or a write did not happen.
export type Failure =
    | { kind: "missing"; url: string }
    | { kind: "status"; url: string; status: number }
    | { kind: "refused"; url: string; message: string }
    | { kind: "aborted"; url: string }

export type Read = { kind: "read"; text: string } | { kind: "failed"; failure: Failure }

// `created` is a new file (201); otherwise one was replaced (204).
export type Written = { kind: "written"; created: boolean } | { kind: "failed"; failure: Failure }

// A file: URL for an absolute path. Ljós resolves no relative file: URL
// (DIALECT §4.19), so every URL is built from a path the run was given.
// Only `%`, `?` and `#` would change what the URL names; the URL parser
// percent-encodes the rest of a path itself.
export function url(path: string): string {
    return "file://" + path.replace(/%/g, "%25").replace(/\?/g, "%3F").replace(/#/g, "%23")
}

// What a rejection says: an Error's message (fetch rejects with a
// TypeError that names the cause), or the reason itself.
export function reason(error: unknown): string {
    if (typeof error === "object" && error !== null && "message" in error && typeof error.message === "string") {
        return error.message
    }
    return typeof error === "string" ? error : "unknown error"
}

export function describe(f: Failure): string {
    switch (f.kind) {
        case "missing":
            return `${f.url}: not found`
        case "status":
            return `${f.url}: ${f.status}`
        case "refused":
            return `${f.url}: ${f.message}`
        case "aborted":
            return `${f.url}: aborted`
    }
}

function answered(url: string, status: number): Failure {
    return status === 404 ? { kind: "missing", url: url } : { kind: "status", url: url, status: status }
}

function thrown(url: string, error: unknown, signal: AbortSignal | undefined): Failure {
    if (signal !== undefined && signal.aborted) {
        return { kind: "aborted", url: url }
    }
    return { kind: "refused", url: url, message: reason(error) }
}

// A file's text. The store's files are ASCII (RFC 5322 with encoded
// parts), so UTF-8 text is the file's bytes.
export async function read(url: string, signal?: AbortSignal): Promise<Read> {
    try {
        const reply = await (signal !== undefined ? fetch(url, { signal: signal }) : fetch(url))
        if (!reply.ok) {
            return { kind: "failed", failure: answered(url, reply.status) }
        }
        return { kind: "read", text: await reply.text() }
    } catch (error) {
        return { kind: "failed", failure: thrown(url, error, signal) }
    }
}

// Writes the whole file: a string as UTF-8, a Uint8Array as it is.
export async function write(url: string, body: string | Uint8Array): Promise<Written> {
    try {
        const reply = await fetch(url, { method: "PUT", body: body })
        if (!reply.ok) {
            return { kind: "failed", failure: answered(url, reply.status) }
        }
        return { kind: "written", created: reply.status === 201 }
    } catch (error) {
        return { kind: "failed", failure: thrown(url, error, undefined) }
    }
}

export type Created = { kind: "created"; path: string; url: string } | { kind: "failed"; failure: Failure }

// Writes `body` as a new file in the directory `dir`: `name`, or, when
// that is taken, `name` with -2, -3 … before its extension, so a save
// never replaces a file (a draft of an earlier run, an attachment saved
// before). The name is found with HEAD and then written with PUT: a file:
// PUT has no create-only form (G25), so another process writing the same
// directory between the two could still be replaced. This app's own
// saves go through `createInTurn`, one at a time.
export async function create(dir: string, name: string, body: string | Uint8Array): Promise<Created> {
    const dot = name.lastIndexOf(".")
    const stem = dot > 0 ? name.slice(0, dot) : name
    const ext = dot > 0 ? name.slice(dot) : ""
    for (let n = 1; n <= 1000; n += 1) {
        const path = `${dir}/${n === 1 ? name : `${stem}-${n}${ext}`}`
        const at = url(path)
        let status = 0
        try {
            status = (await fetch(at, { method: "HEAD" })).status
        } catch (error) {
            return { kind: "failed", failure: thrown(at, error, undefined) }
        }
        if (status === 404) {
            const w = await write(at, body)
            return w.kind === "written" ? { kind: "created", path: path, url: at } : w
        }
        if (status < 200 || status > 299) {
            return { kind: "failed", failure: answered(at, status) }
        }
    }
    return { kind: "failed", failure: { kind: "refused", url: url(`${dir}/${name}`), message: "every name up to -1000 is taken" } }
}

// Creates waiting for their turn, and whether one is running: two saves
// in quick succession must not both find the same name free.
const queued: (() => Promise<void>)[] = []
let creating = false

async function drain(): Promise<void> {
    if (creating) {
        return
    }
    creating = true
    try {
        while (queued.length > 0) {
            const job = queued.shift()
            if (job !== undefined) {
                await job()
            }
        }
    } finally {
        creating = false
    }
}

// `create`, after every create this app asked for before it; `done` gets
// its answer.
export function createInTurn(dir: string, name: string, body: string | Uint8Array, done: (c: Created) => void): void {
    queued.push(async (): Promise<void> => done(await create(dir, name, body)))
    drain()
}

// A string of char codes 0–255 (what MIME decoding gives) as its bytes.
export function bytes(b: string): Uint8Array {
    const out = new Uint8Array(b.length)
    for (let i = 0; i < b.length; i += 1) {
        out[i] = b.charCodeAt(i)
    }
    return out
}

// Reads files 0 to count - 1 (`urlOf` gives each one's URL, made only
// when it is read), at most `limit` at a time, and hands each answer to
// `take` as it arrives, so no turn of script holds more than one file.
// Stops starting reads once `signal` is aborted.
export async function each(count: number, urlOf: (index: number) => string, limit: number, signal: AbortSignal, take: (index: number, answer: Read) => void): Promise<void> {
    let next = 0
    const reader = async (): Promise<void> => {
        while (next < count && !signal.aborted) {
            const i = next
            next += 1
            take(i, await read(urlOf(i), signal))
        }
    }
    const readers: Promise<void>[] = []
    for (let r = 0; r < limit; r += 1) {
        readers.push(reader())
    }
    for (const r of readers) {
        await r
    }
}
