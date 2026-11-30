// What a write of a draft or an attachment came to. Each entry's
// source/ gives one: natively a file was written or why not; the web
// writes no file (G19).
export type Saved = { kind: "saved" } | { kind: "kept"; why: string }

export const saved: Saved = { kind: "saved" }

export function kept(why: string): Saved {
    return { kind: "kept", why: why }
}
