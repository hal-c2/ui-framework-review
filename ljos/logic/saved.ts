// What a write of a draft or an attachment came to, and what a reread of
// a message did. Each entry's source/ gives them: natively a file was
// written (where, and its URL) or why not; the web writes no file (G19).
export type Saved = { kind: "saved"; path: string; url: string } | { kind: "kept"; why: string }

export function saved(path: string, url: string): Saved {
    return { kind: "saved", path: path, url: url }
}

export function kept(why: string): Saved {
    return { kind: "kept", why: why }
}

// A message's text, or why it could not be read: an empty text is a
// message, not a failure.
export type Reread = { kind: "read"; raw: string } | { kind: "lost"; why: string }

// A name from a message (an attachment's filename), as one file in the
// directory it is saved to: the sender chooses it, so control characters
// are dropped (a URL parser drops tab and newline, so ".\t." would name
// ".."), only its last path part is kept, and a name that is no file
// (empty, "." or "..") becomes "attachment".
export function fileName(name: string): string {
    const clean = name.replace(/[\u0000-\u001f\u007f]/g, "")
    const last = clean.slice(Math.max(clean.lastIndexOf("/"), clean.lastIndexOf("\\")) + 1)
    return last === "" || last === "." || last === ".." ? "attachment" : last
}
