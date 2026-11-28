// inbox-data.ts — the catalogue, the projection and the formatting helpers of the
// inbox, loaded with `script [ "inbox-data.ts" ]`. Plain functions of their
// arguments, outside the constraint system; a constraint that calls one depends
// on what it passes.

export const NOW = Date.parse("2026-11-27T12:00:00Z")
export const NOW_ISO = "2026-11-27T12:00:00Z"
export const ME = "Ada Okafor"
const DAY = 86400000
const WEEK = 7 * DAY

const en: any = {
    "app.title": "Inbox",
    "nav.inbox": "Inbox", "nav.assigned": "Assigned to me", "nav.starred": "Starred", "nav.closed": "Closed", "nav.labels": "Labels",
    "search.placeholder": "Search issues",
    "sort.label": "Sort", "sort.updated": "Updated", "sort.created": "Created", "sort.priority": "Priority", "sort.title": "Title",
    "new": "New issue",
    "empty": "No issues match",
    "select": "Select an issue",
    "tab.conversation": "Conversation", "tab.edit": "Edit", "tab.insights": "Insights",
    "status.open": "Open", "status.closed": "Closed",
    "action.close": "Close issue", "action.reopen": "Reopen",
    "field.title": "Title", "field.tags": "Tags", "field.priority": "Priority", "field.assignee": "Assignee", "field.body": "Description",
    "priority.0": "Urgent", "priority.1": "High", "priority.2": "Normal", "priority.3": "Low",
    "nobody": "Nobody",
    "save": "Save", "cancel": "Cancel",
    "err.title.required": "Title is required", "err.title.long": "At most 120 characters",
    "err.tags": "Tags are lowercase words", "err.tags.many": "At most 6 tags",
    "err.body.long": "At most 10 000 characters",
    "settings": "Settings", "language": "Language", "theme": "Theme", "light": "Light", "dark": "Dark", "system": "System",
    "reduce": "Reduce motion", "close": "Close", "toggleTheme": "Toggle theme",
    "chart.title": "Created per week", "chart.status": "By status", "chart.priority": "By priority",
    "ago.days": "{n} days ago", "ago.day": "1 day ago", "ago.hours": "{n} hours ago", "ago.hour": "1 hour ago", "ago.now": "just now",
    "by": "by", "comments": "comments", "list": "Issues", "english": "English", "japanese": "日本語",
}
const ja: any = {
    "app.title": "受信トレイ",
    "nav.inbox": "受信トレイ", "nav.assigned": "自分の担当", "nav.starred": "スター付き", "nav.closed": "クローズ済み", "nav.labels": "ラベル",
    "search.placeholder": "課題を検索",
    "sort.label": "並べ替え", "sort.updated": "更新日", "sort.created": "作成日", "sort.priority": "優先度", "sort.title": "タイトル",
    "new": "新しい課題",
    "empty": "一致する課題はありません",
    "select": "課題を選択してください",
    "tab.conversation": "会話", "tab.edit": "編集", "tab.insights": "分析",
    "status.open": "オープン", "status.closed": "クローズ",
    "action.close": "課題をクローズ", "action.reopen": "再オープン",
    "field.title": "タイトル", "field.tags": "タグ", "field.priority": "優先度", "field.assignee": "担当者", "field.body": "説明",
    "priority.0": "緊急", "priority.1": "高", "priority.2": "中", "priority.3": "低",
    "nobody": "未割り当て",
    "save": "保存", "cancel": "キャンセル",
    "err.title.required": "タイトルは必須です", "err.title.long": "120 文字以内で入力してください",
    "err.tags": "タグは半角小文字の単語にしてください", "err.tags.many": "タグは 6 個までです",
    "err.body.long": "10,000 文字以内で入力してください",
    "settings": "設定", "language": "言語", "theme": "テーマ", "light": "ライト", "dark": "ダーク", "system": "システム",
    "reduce": "動きを減らす", "close": "閉じる", "toggleTheme": "テーマを切り替える",
    "chart.title": "週ごとの作成数", "chart.status": "ステータス別", "chart.priority": "優先度別",
    "ago.days": "{n} 日前", "ago.day": "1 日前", "ago.hours": "{n} 時間前", "ago.hour": "1 時間前", "ago.now": "たった今",
    "by": "作成者", "comments": "コメント", "list": "課題", "english": "English", "japanese": "日本語",
}
const dict: any = { en, ja }

// one entry per language; `n` fills {n}
export function tr(lang: string, key: string, n?: number): string {
    const s: string = (dict[lang] ?? en)[key] ?? key
    return n === undefined ? s : s.replace("{n}", fmtNum(lang, n))
}

const nfs: any = {}
export function fmtNum(lang: string, n: number): string {
    const l = lang == "ja" ? "ja-JP" : "en-US"
    return (nfs[l] ??= new Intl.NumberFormat(l)).format(n)
}
const dfs: any = {}
export function fmtDate(lang: string, iso: string): string {
    const l = lang == "ja" ? "ja-JP" : "en-US"
    return (dfs[l] ??= new Intl.DateTimeFormat(l, { dateStyle: "medium", timeZone: "UTC" })).format(Date.parse(iso))
}
export function countText(lang: string, n: number): string {
    if (lang == "ja") return fmtNum(lang, n) + " 件"
    return fmtNum(lang, n) + (n == 1 ? " issue" : " issues")
}
export function ago(lang: string, iso: string): string {
    const ms = NOW - Date.parse(iso)
    const h = Math.floor(ms / 3600000)
    if (h < 1) return tr(lang, "ago.now")
    if (h < 24) return h == 1 ? tr(lang, "ago.hour") : tr(lang, "ago.hours", h)
    const d = Math.floor(ms / DAY)
    return d <= 1 ? tr(lang, "ago.day") : tr(lang, "ago.days", d)
}

// ── the projection: filter → search → sort, one function of the view's facts

const collators: any = {}
let sortedFor = ""
let sortedRows: any[] = []

function sortedOf(all: any[], rev: number, sort: string, lang: string): any[] {
    const key = rev + "|" + sort + "|" + lang + "|" + all.length
    if (key == sortedFor) return sortedRows
    const rows = all.slice()
    if (sort == "updated") rows.sort((a, b) => (a.updated < b.updated ? 1 : a.updated > b.updated ? -1 : a.id - b.id))
    else if (sort == "created") rows.sort((a, b) => (a.created < b.created ? 1 : a.created > b.created ? -1 : a.id - b.id))
    else if (sort == "priority") rows.sort((a, b) => a.priority - b.priority || (a.updated < b.updated ? 1 : a.updated > b.updated ? -1 : 0) || a.id - b.id)
    else {
        const c = (collators[lang] ??= new Intl.Collator(lang == "ja" ? "ja" : "en"))
        rows.sort((a, b) => c.compare(a.title, b.title) || a.id - b.id)
    }
    sortedFor = key
    sortedRows = rows
    return rows
}

export function matchesFilter(it: any, f: string): boolean {
    if (f == "inbox") return it.status == "open"
    if (f == "assigned") return it.status == "open" && it.assignee == ME
    if (f == "starred") return !!it.starred
    if (f == "closed") return it.status == "closed"
    return it.status == "open" && (it.tags ?? []).includes(f.slice(4))
}

// `keep` is the id of a row that is leaving with an animation: it stays until
// it has gone
export function project(all: any[], rev: number, filter: string, query: string, sort: string, lang: string, keep: number): any {
    const rows = sortedOf(all, rev, sort, lang)
    const words = query.toLowerCase().split(/\s+/).filter((w) => w != "")
    const out = rows.filter((it) =>
        it.id == keep ||
        (matchesFilter(it, filter) &&
            words.every((w) => it.title.toLowerCase().includes(w) || it.author.toLowerCase().includes(w) || (it.tags ?? []).some((t: string) => t.includes(w)))))
    return { rows: out, total: out.length }
}

export function tagsOf(all: any[]): string[] {
    const s = new Set<string>()
    for (const it of all) for (const t of it.tags ?? []) s.add(t)
    return [...s].sort()
}
export function peopleOf(all: any[]): string[] {
    const s = new Set<string>()
    for (const it of all) { if (it.assignee) s.add(it.assignee); s.add(it.author) }
    return [...s].sort()
}

// ── the chart: issues created per ISO week, the 12 weeks ending with NOW's

const lastMonday = (() => {
    const d = new Date(NOW)
    const dow = (d.getUTCDay() + 6) % 7
    return Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate() - dow)
})()

function niceMax(max: number): number {
    if (max <= 1) return 1
    const p = Math.pow(10, Math.floor(Math.log10(max)))
    for (const m of [1, 2, 5, 10]) if (m * p >= max) return m * p
    return 10 * p
}

export function weekLabel(lang: string, i: number): string {
    const d = new Date(lastMonday - (11 - i) * WEEK)
    return lang == "ja" ? (d.getUTCMonth() + 1) + "月" + d.getUTCDate() + "日" : (d.getUTCMonth() + 1) + "/" + d.getUTCDate()
}

export function stats(rows: any[]): any {
    const first = lastMonday - 11 * WEEK
    const weeks = new Array(12).fill(0)
    let open = 0, closed = 0
    const prio = [0, 0, 0, 0]
    for (const r of rows) {
        const w = Math.floor((Date.parse(r.created) - first) / WEEK)
        if (w >= 0 && w < 12) weeks[w]++
        if (r.status == "open") open++; else closed++
        prio[r.priority]++
    }
    return { weeks, open, closed, prio, top: niceMax(Math.max(...weeks)) }
}

// ── validation of the edit form, one sentence per field ("" = fine)

export function titleError(lang: string, v: string): string {
    if (v.trim() == "") return tr(lang, "err.title.required")
    if (v.length > 120) return tr(lang, "err.title.long")
    return ""
}
export function tagsError(lang: string, v: string): string {
    const w = v.split(/\s+/).filter((x) => x != "")
    if (w.some((x) => !/^[a-z0-9-]+$/.test(x))) return tr(lang, "err.tags")
    if (w.length > 6) return tr(lang, "err.tags.many")
    return ""
}
export function bodyError(lang: string, v: string): string {
    return v.length > 10000 ? tr(lang, "err.body.long") : ""
}
export function splitTags(v: string): string[] {
    return v.split(/\s+/).filter((x) => x != "")
}

export function prefersReduced(): boolean {
    return !!(globalThis as any).matchMedia?.("(prefers-reduced-motion: reduce)")?.matches
}

// the chart's bars in pixels (a 240 px plot) and the text beneath it
export function chartOf(lang: string, rows: any[]): any {
    const s = stats(rows)
    const bars = s.weeks.map((n: number, i: number) => ({ i, n, h: Math.round((n / s.top) * 240), label: weekLabel(lang, i) }))
    const counts =
        tr(lang, "chart.status") + ": " + tr(lang, "status.open") + " " + fmtNum(lang, s.open) + " · " + tr(lang, "status.closed") + " " + fmtNum(lang, s.closed) + "\n" +
        tr(lang, "chart.priority") + ": " + [0, 1, 2, 3].map((p) => tr(lang, "priority." + p) + " " + fmtNum(lang, s.prio[p])).join(" · ")
    return { bars, counts }
}
