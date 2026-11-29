// Base64 to bytes (a string of char codes 0–255) and back. Ljós's engine
// has atob and btoa at run time; the checker's table leaves them out (G5),
// so they are declared here. The web entries swap in a TS version
// (ljos-web/source/base64.ts): ljos-web takes no `declare function` (G20).
declare function atob(s: string): string
declare function btoa(s: string): string

export function decode(s: string): string {
    return atob(s.replace(/[^A-Za-z0-9+/]/g, ""))
}

export function encode(b: string): string {
    return btoa(b)
}
