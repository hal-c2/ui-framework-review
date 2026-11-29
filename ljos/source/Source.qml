import Ljos.Ui
import Ljos.Core
import Qt.labs.folderlistmodel
import "read.js" as Read
import "../logic/flags.ts" as Flags

// Where the mail comes from, natively: the store directory's four folders
// of .eml files and its flags.json. FolderListModel lists a folder; each
// file is read by read.js. A few reads are in flight at once, and each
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

    property Flags.Table flags: Flags.empty()
    property list<string> queue: []
    property int next: 0
    property int busy: 0
    property bool flagsRead: false
    property bool begun: false

    readonly property string base: "file://" + source.store + "/"

    function start(): void {
        for (const m of [inbox, sent, archive, drafts]) {
            m.folder = source.base + m.name
        }
        Read.read(source.base + "flags.json", (status: number, text: string) => {
            if (status !== 200 && status !== 0) {
                source.failed(`flags.json: ${status}`)
                return
            }
            source.flags = Flags.parse(text)
            source.flagsRead = true
            source.begin()
        })
    }

    // Once flags.json and every folder's listing are in.
    function begin(): void {
        const folders = [inbox, sent, archive, drafts]
        if (source.begun || !source.flagsRead || !folders.every((m: Folder): boolean => m.status === FolderListModel.Ready && m.folder.toString() === source.base + m.name)) {
            return
        }
        source.begun = true
        const out: string[] = []
        for (const m of folders) {
            for (let i = 0; i < m.count; i += 1) {
                out.push(`${m.name}/${m.get(i, "fileName")}`)
            }
        }
        source.queue = out
        source.counted(out.length)
        source.pump()
    }

    function pump(): void {
        while (source.busy < 8 && source.next < source.queue.length) {
            const file = source.queue[source.next] ?? ""
            source.next += 1
            source.busy += 1
            Read.read(source.base + file, (status: number, text: string) => {
                source.busy -= 1
                const folder = file.slice(0, file.indexOf("/"))
                source.message(folder, file, text, Flags.of(source.flags, file))
                source.pump()
            })
        }
        if (source.busy === 0 && source.next >= source.queue.length) {
            source.finished()
        }
    }

    // A message's text again, when it is opened.
    function read(file: string, done: (raw: string) => void): void {
        Read.read(source.base + file, (status: number, text: string) => done(text))
    }

    // Writes a file under a directory (a draft, a saved attachment), with
    // the status the write got: 0 or 200 if it was written.
    function write(path: string, text: string, done: (status: number) => void): void {
        Read.write("file://" + path, text, done)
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
