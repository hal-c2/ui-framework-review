import Ljos.Ui
import Ljos.Core
import "mbox.ts" as Mbox
import "../logic/flags.ts" as Flags
import "../logic/saved.lts" as Saved

// Where the mail comes from on the web: `store/` beside the page (SPEC
// §1), one mbox per folder and flags.json, fetched with the page's own
// fetch. A page cannot list a directory, so each mbox is split back into
// the messages the native store keeps as files, named as they are there.
// Each is handed on in turns of a few milliseconds, so the page paints
// and answers while the store loads.
Item {
    id: source
    // Ignored on the web: the store is always `store/` beside the page.
    property string store: ""
    // Where Load images asks: the store's images beside the page, as a
    // mail service's image proxy serves them (SPEC §1).
    readonly property string remoteBase: "store/remote/"
    signal message(folder: string, file: string, raw: string, flags: list<string>)
    // How many messages there are, once the listing is in.
    signal counted(total: number)
    signal finished()
    signal failed(why: string)

    // Every message's text by file, for `read` when one is opened: the
    // page has the mbox in memory anyway, and nothing else to read from.
    property Mbox.Texts texts: Mbox.texts()

    function start(): void {
        const run = async (): Promise<void> => {
            try {
                const answers = await Promise.all(["flags.json", "Inbox.mbox", "Sent.mbox", "Archive.mbox", "Drafts.mbox"].map((name: string) => fetch(`store/${name}`)))
                const texts: string[] = []
                for (const a of answers) {
                    if (!a.ok) {
                        source.failed(`store: ${a.status}`)
                        return
                    }
                    texts.push(await a.text())
                }
                const flags = Flags.parse(texts[0] ?? "")
                const files: string[] = []
                const raws: string[] = []
                const folders = ["Inbox", "Sent", "Archive", "Drafts"]
                for (let f = 0; f < folders.length; f += 1) {
                    const folder = folders[f] ?? ""
                    const messages = Mbox.split(texts[f + 1] ?? "")
                    for (let i = 0; i < messages.length; i += 1) {
                        files.push(Mbox.fileName(folder, i))
                        raws.push(messages[i] ?? "")
                    }
                }
                source.counted(files.length)
                source.pump(files, raws, flags, 0)
            } catch (error) {
                source.failed(`store: ${error}`)
            }
        }
        run()
    }

    // Hands on messages until 30 ms have gone, then waits for the next turn.
    function pump(files: list<string>, raws: list<string>, flags: Flags.Table, from: number): void {
        const began = Date.now()
        let i = from
        while (i < files.length && Date.now() - began < 30) {
            const file = files[i] ?? ""
            const raw = raws[i] ?? ""
            source.texts.map.set(file, raw)
            source.message(file.slice(0, file.indexOf("/")), file, raw, Flags.of(flags, file))
            i += 1
        }
        if (i < files.length) {
            later(() => source.pump(files, raws, flags, i))
        } else {
            source.finished()
        }
    }

    function read(file: string, done: (r: Saved.Reread) => void): void {
        const raw = source.texts.map.get(file)
        done(raw !== undefined ? { kind: "read", raw: raw } : { kind: "lost", why: `${file}: not in the store` })
    }

    // A page writes no file: a draft stays in the page's Drafts (SPEC §1),
    // and ljos-web has no way to hand the viewer a file to save (gap G19).
    function createText(dir: string, name: string, text: string, done: (s: Saved.Saved) => void): void {
        done(Saved.kept("a page writes no file"))
    }

    function createBytes(dir: string, name: string, bytes: string, done: (s: Saved.Saved) => void): void {
        done(Saved.kept("a page writes no file"))
    }
}
