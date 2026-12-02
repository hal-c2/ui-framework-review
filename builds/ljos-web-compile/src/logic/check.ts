// `--search-check`: every case of corpus/search.py's CASES, printed one
// JSON line each for check-search.py to compare with search-cases.json.
// Marks are given in characters, as Python counts them.
import * as Mail from "./mail.lts"

const CASES: readonly (readonly string[])[] = [
    ["Inbox", ""], ["Inbox", "q"], ["Inbox", "quarterly"], ["Inbox", "quarterly r"], ["Inbox", "quarterly report"],
    ["Inbox", "Quarterly REPORT"], ["Inbox", "report quarterly"], ["Inbox", "site"], ["Inbox", "site survey"],
    ["Inbox", "invoice"], ["Inbox", "budget review"], ["Inbox", "ada"], ["Inbox", "nia example"],
    ["Inbox", "fundur"], ["Inbox", "ÞÓRÐUR"], ["Inbox", "reikningur"], ["Inbox", "請求"], ["Inbox", "請求書"],
    ["Inbox", "打ち合わせ"], ["Inbox", "الفاتورة"], ["Inbox", "🎉"], ["Inbox", "zzz"], ["Inbox", "-- .."],
    ["Sent", ""], ["Sent", "thanks"], ["Archive", ""], ["Archive", "weekly digest"], ["Drafts", ""],
]

function chars(text: string, marks: readonly number[][]): readonly number[][] {
    return marks.map((m: number[]): number[] => [Mail.chars(text.slice(0, m[0] ?? 0)).length, Mail.chars(text.slice(0, m[1] ?? 0)).length])
}

function iso(ms: number): string {
    const d = Mail.civil(ms)
    return `${d.year}-${Mail.pad(d.month)}-${Mail.pad(d.day)}T${Mail.pad(d.hour)}:${Mail.pad(d.minute)}:${Mail.pad(Math.floor(ms / 1000) % 60)}Z`
}

export const count = CASES.length

// Case `i`: one a turn, as the UI searches once a key, so a slow one shows
// in the log as the turn budget's warning rather than stopping the rest.
export function run(b: Mail.Box, i: number): void {
    const c = CASES[i]
    if (c !== undefined) {
        const folder = Mail.folderOf(c[0] ?? "")
        const query = c[1] ?? ""
        const keys = Mail.search(b, folder, query)
        const searching = Mail.words(query).length > 0
        const top = keys.slice(0, 10).map((k: Mail.Key) => {
            const r = Mail.row(b, folder, k.id)
            return {
                conversation: r.id, file: r.file, sender: r.sender, subject: r.subject, date: iso(r.date), count: r.count,
                unread: r.unread, starred: r.starred, attachment: r.attachment, snippet: r.snippet,
                score: searching ? k.score : -1,
                subject_marks: chars(r.subject, Mail.marks(r.subject, query)),
                sender_marks: chars(r.sender, Mail.marks(r.sender, query)),
            }
        })
        console.log("SEARCHCASE " + JSON.stringify({ folder, query, count: keys.length, top }))
    }
}
