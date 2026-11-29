// flags.json: `{"Inbox/00042.eml": ["seen", "flagged"], …}`. Read with a
// pattern rather than JSON.parse: the checker has no type for what
// JSON.parse gives back to walk an object's keys with (no Object.entries).
export interface Table {
    readonly map: Map<string, string[]>
}

export const none: readonly string[] = []

export function empty(): Table {
    return { map: new Map<string, string[]>() }
}

export function of(t: Table, file: string): readonly string[] {
    return t.map.get(file) ?? none
}

export function parse(text: string): Table {
    const out = new Map<string, string[]>()
    const entry = /"([^"]+)"\s*:\s*\[([^\]]*)\]/g
    let m = entry.exec(text)
    while (m !== null) {
        const list: string[] = []
        const flag = /"([^"]*)"/g
        let f = flag.exec(m[2])
        while (f !== null) {
            list.push(f[1])
            f = flag.exec(m[2])
        }
        out.set(m[1], list)
        m = entry.exec(text)
    }
    return { map: out }
}
