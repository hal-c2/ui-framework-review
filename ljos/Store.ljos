import Ljos.Ui
import Ljos.Core
import Ljos.Design
import "source"
import "logic/mail.lts" as Mail
import "logic/view.lts" as View
import "logic/compose.lts" as Compose
import "logic/check.ts" as Check
import "logic/saved.lts" as Saved

// What the mail store holds and what the window is showing, and the
// changes the views ask for. The messages live in one `Mail.Box`, changed
// in place; `rev` goes up with each change, and every binding that reads
// the box passes `rev` along, so it runs again then and only then.
Item {
    id: store

    property Mail.Box box: Mail.box()
    property int rev: 0
    property bool ready: false
    property int loaded: 0
    // How many there are, and the count the list shows while they load:
    // moved on at most every 100 ms, so the window says the store is
    // loading without drawing once a message.
    property int total: 0
    property int progress: 0
    property double progressAt: 0

    property string folder: "Inbox"
    property string query: ""
    // The conversation the list has selected, and the one the pane shows.
    property string selectedId: ""
    property string openId: ""
    // The open conversation's messages, oldest first, as the pane draws them.
    property list<View.Shown> thread: []
    // The earlier messages a click has expanded, by file.
    property list<string> expanded: []
    property bool plain: false
    // Remote images loaded for the open message: url → data: URL.
    property View.Images images: View.noImages()
    property int imagesLoading: 0
    property bool composing: false
    property Compose.Draft draft: Compose.empty
    property int drafted: 0
    // The image card the preview shows, if one is open.
    property View.Card preview: View.noCard
    property bool previewing: false
    // `r` in the list on a conversation not yet open: reply once it is.
    property bool replyWhenOpen: false
    property string note: ""

    property View.Look look: "system"
    property bool reduced: Motion.reduced
    readonly property bool dark: match (store.look) {
        when "light": false;
        when "dark": true;
        when "system": App.hints.colorScheme === ColorScheme.Dark;
    }
    // The search highlight: light yellow, dark amber.
    readonly property string highlight: store.dark ? "#6b4f00" : "#fff0a0"
    readonly property string lang: App.language

    // Where the store is (`--store DIR`), where drafts and saved
    // attachments would go: Ljós has no environment API (gap G1), so the
    // harness passes MAIL_STORE and the others after `--`.
    readonly property string storeDir: store.arg("--store")
    readonly property string draftsDir: store.arg("--drafts")
    readonly property string saveDir: store.arg("--save")
    // Where Load images asks: the web entries serve the store's remote
    // images beside the page (`store/remote/…`), natively they come from
    // serve-remote as the mail names them.
    readonly property string remoteBase: source.remoteBase

    readonly property list<Mail.Key> rows: store.ready && store.rev >= 0 ? Mail.search(store.box, Mail.folderOf(store.folder), store.query) : []
    readonly property int selectedIndex: store.indexOf(store.selectedId, store.rows)
    readonly property View.Shown shown: store.thread.length > 0 ? (store.thread[store.thread.length - 1] ?? View.none) : View.none
    readonly property bool searching: Mail.words(store.query).length > 0
    readonly property bool hasOpen: store.openId !== "" && store.thread.length > 0
    readonly property Mail.Row openRow: store.rowOf(store.openId, store.rev)

    signal opened()

    onDarkChanged: Colors.dark = store.dark
    Component.onCompleted: {
        Colors.dark = store.dark
        source.store = store.storeDir
        source.start()
    }

    function arg(name: string): string {
        const a = App.arguments
        const i = a.indexOf(name)
        return i >= 0 && i + 1 < a.length ? (a[i + 1] ?? "") : ""
    }

    function has(name: string): boolean {
        return App.arguments.indexOf(name) >= 0
    }

    Source {
        id: source
        onMessage: (folder: string, file: string, raw: string, flags: list<string>) => {
            Mail.add(store.box, Mail.folderOf(folder), file, raw, flags, false)
            store.loaded += 1
            const now = Date.now()
            if (now - store.progressAt >= 100) {
                store.progressAt = now
                store.progress = store.loaded
            }
        }
        onCounted: (total: number) => {
            store.total = total
        }
        onFinished: {
            store.ready = true
            store.rev += 1
            if (store.has("--search-check")) {
                store.check(0)
            }
        }
        onFailed: (why: string) => store.warn(why)
    }

    // Every case of corpus/search-cases.json, one a turn: a large store's
    // case can take longer than one turn of script may (gap G8).
    function check(i: number): void {
        if (i >= Check.count) {
            App.quit()
            return
        }
        Check.run(store.box, i)
        later(() => store.check(i + 1))
    }

    function indexOf(id: string, rows: list<Mail.Key>): number {
        if (id === "") {
            return -1
        }
        for (let i = 0; i < rows.length; i += 1) {
            if ((rows[i]?.id ?? "") === id) {
                return i
            }
        }
        return -1
    }

    // A row's fields; `rev` is passed so a binding that shows them runs
    // again when the box changes.
    function rowOf(id: string, rev: number): Mail.Row {
        return Mail.row(store.box, Mail.folderOf(store.folder), id)
    }

    function count(folder: string, rev: number): number {
        return store.ready ? Mail.unread(store.box, Mail.folderOf(folder)) : 0
    }

    function setFolder(name: string): void {
        if (name === store.folder) {
            return
        }
        store.folder = name
        store.selectedId = ""
        store.close()
    }

    // What the store did, for the log: the last thing said is `note`.
    function say(note: string): void {
        store.note = note
        console.log(note)
    }

    function warn(note: string): void {
        store.note = note
        console.warn(note)
    }

    function close(): void {
        store.openId = ""
        store.thread = []
        store.composing = false
        store.previewing = false
    }

    function selectAt(i: number): void {
        const n = store.rows.length
        if (n === 0) {
            return
        }
        const k = Math.max(0, Math.min(n - 1, i))
        store.selectedId = store.rows[k]?.id ?? ""
    }

    // Shows a conversation: its messages read again from the store (only
    // what the list needs is kept in memory), marked read, the newest
    // expanded. Each message is read and parsed in a turn of its own.
    function open(id: string): void {
        if (id === "") {
            return
        }
        store.selectedId = id
        store.openId = id
        store.composing = false
        store.previewing = false
        store.plain = false
        store.expanded = []
        store.images = View.noImages()
        Mail.markRead(store.box, Mail.folderOf(store.folder), id, true)
        store.rev += 1
        const indices = Mail.thread(store.box, id)
        const got = View.shownByIndex()
        const done = (): void => {
            if (store.openId !== id || got.size < indices.length) {
                return
            }
            const out: View.Shown[] = []
            for (let k = 0; k < indices.length; k += 1) {
                out.push(got.get(k) ?? View.none)
            }
            store.thread = out
            store.opened()
            if (store.replyWhenOpen) {
                store.replyWhenOpen = false
                store.reply()
            }
        }
        for (let k = 0; k < indices.length; k += 1) {
            const m = Mail.at(store.box, indices[k] ?? 0)
            if (m.raw !== "") {
                got.set(k, View.show(m.file, m.raw))
                done()
            } else {
                source.read(m.file).then((r: Saved.Reread): void => {
                    if (r is { kind: "lost", let why }) {
                        store.warn(`could not read the message (${why})`)
                    }
                    const raw = match (r) {
                        when { kind: "read", let raw }: raw;
                        when { kind: "lost" }: "";
                    }
                    got.set(k, View.show(m.file, raw))
                    done()
                })
            }
        }
    }

    function toggleExpanded(file: string): void {
        const i = store.expanded.indexOf(file)
        store.expanded = i >= 0 ? store.expanded.filter((f: string): boolean => f !== file) : store.expanded.concat([file])
    }

    function toggleRead(id: string): void {
        const r = store.rowOf(id, store.rev)
        Mail.markRead(store.box, Mail.folderOf(store.folder), id, r.unread)
        store.rev += 1
    }

    function markUnread(id: string): void {
        Mail.markRead(store.box, Mail.folderOf(store.folder), id, false)
        store.rev += 1
    }

    function toggleStar(id: string): void {
        Mail.star(store.box, Mail.folderOf(store.folder), id)
        store.rev += 1
    }

    // Moves the conversation's Inbox messages to Archive (in this run's
    // memory, as SPEC §1 keeps every edit but drafts and saves); the list's
    // row leaves with its animation and the next row is opened.
    function archive(id: string): void {
        if (id === "" || store.folder !== "Inbox") {
            return
        }
        const at = store.indexOf(id, store.rows)
        Mail.archive(store.box, id)
        store.rev += 1
        const next = store.rows[Math.min(at, store.rows.length - 1)]?.id ?? ""
        if (next !== "" && at >= 0) {
            store.open(next)
        } else {
            store.selectedId = ""
            store.close()
        }
    }

    // `r` in the list: a reply to the conversation, opened first if the
    // pane shows another.
    function replyTo(id: string): void {
        if (store.openId === id && store.hasOpen) {
            store.reply()
        } else {
            store.replyWhenOpen = true
            store.open(id)
        }
    }

    function reply(): void {
        if (!store.hasOpen) {
            return
        }
        const s = store.shown
        const date = View.quoteDate(s.date, store.lang)
        const name = s.name !== "" ? s.name : s.addr
        store.draft = Compose.reply(s, t`On ${date}, ${name} wrote:`)
        store.previewing = false
        store.composing = true
    }

    // Save draft: the RFC 5322 text joins Drafts, whose count goes up, and
    // is written to MAIL_DRAFTS_DIR. Where it cannot be (the web writes no
    // file, G19), it stays in this run's memory and the note says so.
    function saveDraft(d: Compose.Draft): void {
        store.drafted += 1
        const raw = Compose.message(d, store.drafted)
        Mail.add(store.box, "Drafts", `Drafts/${Compose.fileName(store.drafted)}`, raw, ["seen"], true)
        store.rev += 1
        store.composing = false
        if (store.draftsDir === "") {
            store.say("draft not written (no drafts directory): kept in memory")
            return
        }
        // A new file: the name is the same in every run (Mail.NOW), and a
        // save must not replace an earlier run's draft.
        source.createText(store.draftsDir, Compose.fileName(store.drafted), raw).then((s: Saved.Saved): void => {
            if (s is { kind: "kept", let why }) {
                store.warn(`draft not written (${why}): kept in memory`)
            }
        })
    }

    // Save: the decoded bytes, as a new file in MAIL_SAVE_DIR named after
    // the part (its last path part only: the sender chose the name), and
    // then `then` with the URL written. A message that cannot be read
    // again writes nothing.
    function saveAttachment(c: View.Card, then: (url: string) => void): void {
        const shown = store.shown
        const save = async (): Promise<void> => {
            const m = Mail.byFile(store.box, shown.file)
            const r = m.raw !== "" ? Saved.reread(m.raw) : await source.read(shown.file)
            if (r is { kind: "lost", let why }) {
                store.warn(`${c.name} not saved (${why})`)
                return
            }
            const raw = match (r) {
                when { kind: "read", let raw }: raw;
                when { kind: "lost" }: "";
            }
            const bytes = View.attachmentBytes(raw, c.part)
            const dir = store.saveDir !== "" ? store.saveDir : store.draftsDir
            const w = await source.createBytes(dir, Saved.fileName(c.name), bytes)
            store.say(match (w) {
                when { kind: "saved" }: `saved ${c.name}`;
                when { kind: "kept", let why }: `${c.name} not saved (${why})`;
            })
            if (w is { kind: "saved", let url }) {
                then(url)
            }
        }
        save()
    }

    // Open: the system's handler for the part, once it is saved as a file
    // (never used in the bench).
    function openAttachment(c: View.Card): void {
        store.saveAttachment(c, (url: string) => App.openUrlExternally(url))
    }

    function discard(): void {
        store.composing = false
    }

    // Load images: each blocked image of the open message, fetched and made
    // a data: URL, since the rich text reads no network address (gap G6).
    // The document is laid out again once, when the last one is in.
    function loadImages(): void {
        const s = store.shown
        const file = s.file
        const wanted = s.remote.filter((r: View.Remote): boolean => !store.images.map.has(r.url))
        if (wanted.length === 0) {
            return
        }
        store.imagesLoading = wanted.length
        const got = View.textByKey()
        const finish = (): void => {
            store.imagesLoading -= 1
            if (store.imagesLoading > 0 || store.shown.file !== file) {
                return
            }
            let images = store.images
            for (const r of wanted) {
                const data = got.get(r.url) ?? ""
                if (data !== "") {
                    images = View.withImage(images, r.url, data)
                }
            }
            store.images = images
        }
        for (const r of wanted) {
            const url = store.remoteBase !== "" ? store.remoteBase + r.url.slice(r.url.lastIndexOf("/") + 1) : r.url
            const run = async (): Promise<void> => {
                try {
                    const reply = await fetch(url)
                    if (reply.ok) {
                        const given = reply.headers.get("content-type")
                        const type = given !== null ? given : "image/png"
                        const bytes = new Uint8Array(await reply.arrayBuffer())
                        got.set(r.url, View.dataUrl(type, bytes))
                    }
                } catch (error) {
                    console.warn(`image ${url}: failed`)
                }
                finish()
            }
            run()
        }
    }
}
