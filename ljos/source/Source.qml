import Ljos.Ui
import Ljos.Core
import Qt.labs.folderlistmodel
import "files.ts" as Files
import "../logic/flags.ts" as Flags
import "../logic/saved.ts" as Saved

// Where the mail comes from, natively: the store directory's four folders
// of .eml files and its flags.json. FolderListModel lists a folder; the
// files are read with fetch (files.ts), which the run lets read the store
// (run.sh's --allow-read). A few reads are in flight at once, and each
// file is handed on as it arrives, so no turn of script holds more than
// one message.
Item {
    id: source
    // The store directory, a path.
    property string store: ""
    // Where Load images fetches: natively the address the mail names.
    readonly property string remoteBase: ""
    // One message read: its folder, its file ("Inbox/00042.eml"), its text
    // and its flags.
    signal message(folder: string, file: string, raw: string, flags: list<string>)
    // How many messages there are, once the listing is in.
    signal counted(total: number)
    signal finished()
    signal failed(why: string)

    property bool begun: false

    readonly property string base: "file://" + source.store + "/"

    function start(): void {
        for (const m of [inbox, sent, archive, drafts]) {
            m.folder = source.base + m.name
        }
    }

    // Once every folder's listing is in.
    function begin(): void {
        const folders = [inbox, sent, archive, drafts]
        if (source.begun || !folders.every((m: Folder): boolean => m.status === FolderListModel.Ready && m.folder.toString() === source.base + m.name)) {
            return
        }
        source.begun = true
        const out: string[] = []
        for (const m of folders) {
            for (let i = 0; i < m.count; i += 1) {
                out.push(`${m.name}/${m.get(i, "fileName")}`)
            }
        }
        load.start(out)
    }

    // The store's load: flags.json, then every message. It is aborted if
    // the source goes. A message that cannot be read is said and left out
    // rather than shown empty. A reply's promise job only keeps the text:
    // the jobs one frame runs share one deadline (gap G24), so the parse
    // is handed on in turns of its own, up to 30 ms each, as the web's is.
    Task {
        id: load
        autoRun: false
        run: async (files: string[], signal: AbortSignal): Promise<number> => {
            const flags = await Files.read(Files.url(`${source.store}/flags.json`), signal)
            if (flags.kind === "failed") {
                throw new Error(Files.describe(flags.failure))
            }
            const table = Flags.parse(flags.text)
            source.counted(files.length)
            const got: string[] = []
            const texts: string[] = []
            let handed = 0
            let allRead = false
            let waiting = false
            const handOn = (): void => {
                const began = Date.now()
                while (handed < got.length && Date.now() - began < 30) {
                    const file = got[handed] ?? ""
                    const raw = texts[handed] ?? ""
                    texts[handed] = ""
                    handed += 1
                    source.message(file.slice(0, file.indexOf("/")), file, raw, Flags.of(table, file))
                }
                waiting = handed < got.length
                if (waiting) {
                    later(handOn)
                } else if (allRead) {
                    source.finished()
                }
            }
            const urlOf = (i: number): string => Files.url(`${source.store}/${files[i] ?? ""}`)
            await Files.each(files.length, urlOf, 8, signal, (i: number, answer: Files.Read): void => {
                if (answer.kind === "failed") {
                    console.warn(Files.describe(answer.failure))
                    return
                }
                got.push(files[i] ?? "")
                texts.push(answer.text)
                if (!waiting) {
                    waiting = true
                    later(handOn)
                }
            })
            allRead = true
            if (!waiting) {
                source.finished()
            }
            return got.length
        }
        onFailed: (error: unknown) => source.failed(Files.reason(error))
    }

    // A message's text again, when it is opened.
    function read(file: string, done: (r: Saved.Reread) => void): void {
        Files.read(Files.url(`${source.store}/${file}`)).then((answer: Files.Read): void => {
            done(answer.kind === "read" ? { kind: "read", raw: answer.text } : { kind: "lost", why: Files.describe(answer.failure) })
        })
    }

    // A draft, as UTF-8, as a new file `name` in `dir`, a directory the run
    // lets the app write (--allow-write); `name` gets -2, -3 … if taken.
    function createText(dir: string, name: string, text: string, done: (s: Saved.Saved) => void): void {
        Files.create(dir, name, text).then((c: Files.Created): void => done(source.saved(c)))
    }

    // A decoded attachment (char codes 0–255), as its bytes, the same way.
    function createBytes(dir: string, name: string, bytes: string, done: (s: Saved.Saved) => void): void {
        Files.create(dir, name, Files.bytes(bytes)).then((c: Files.Created): void => done(source.saved(c)))
    }

    function saved(c: Files.Created): Saved.Saved {
        return c.kind === "created" ? Saved.saved(c.path, c.url) : Saved.kept(Files.describe(c.failure))
    }

    component Folder: FolderListModel {
        required property string name
        // Set by start(): a FolderListModel given "" lists the app's own
        // directory and says Ready, and a binding from the store path did
        // not move it on (NOTES.md, gap G11).
        nameFilters: ["*.eml"]
        showDirs: false
        sortField: FolderListModel.Name
    }

    Folder {
        id: inbox
        name: "Inbox"
        onStatusChanged: source.begin()
    }
    Folder {
        id: sent
        name: "Sent"
        onStatusChanged: source.begin()
    }
    Folder {
        id: archive
        name: "Archive"
        onStatusChanged: source.begin()
    }
    Folder {
        id: drafts
        name: "Drafts"
        onStatusChanged: source.begin()
    }
}
