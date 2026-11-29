// A folder's mbox (mboxrd, SPEC §1) split back into the .eml files it was
// written from: each message is the lines after its `From ` separator,
// with one `>` taken off a quoted `From ` line, CRLF line ends, and the
// blank line mboxrd adds after it dropped.
export function split(text: string): string[] {
    const out: string[] = []
    let at = text.startsWith("From ") ? 0 : text.indexOf("\nFrom ") + 1
    while (at > 0 || (at === 0 && text.startsWith("From "))) {
        const body = text.indexOf("\n", at) + 1
        if (body <= 0) {
            break
        }
        const next = text.indexOf("\nFrom ", body - 1)
        const end = next < 0 ? text.length : next + 1
        const lines = text.slice(body, Math.max(body, end - 1))
        out.push(lines.replace(/^>(>*From )/gm, "$1").replace(/\n/g, "\r\n"))
        at = next < 0 ? -1 : next + 1
    }
    return out
}

// A file's name as the native store numbers it: per folder, from 1, in
// the mbox's order (the date order generate.py writes both in).
export function fileName(folder: string, i: number): string {
    return `${folder}/${String(i + 1).padStart(5, "0")}.eml`
}

// The messages' texts by file, kept for when one is opened.
export interface Texts {
    readonly map: Map<string, string>
}

export function texts(): Texts {
    return { map: new Map<string, string>() }
}
