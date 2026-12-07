import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import "logic/mail.lts" as Mail
import "logic/view.lts" as View

// One conversation in the list, drawn as SPEC §2 draws it: the unread bar,
// the avatar, then sender (count) and date, subject with paperclip and
// star, and the snippet.
Rectangle {
    id: row
    required property Mail.Key modelData
    required property int index
    required property Store store
    signal picked()

    readonly property Mail.Row data: row.store.rowOf(row.modelData.id, row.store.rev)
    readonly property bool current: ListView.isCurrentItem
    // The subject and the sender with the search's words marked, as rich
    // text, or "" when nothing is marked (plain text then, which elides:
    // rich text does not, gap G13, so only it is clipped: a clip cuts accents).
    readonly property string subjectMarked: row.store.searching ? View.highlight(row.data.subject, row.store.query, row.store.highlight) : ""
    readonly property string senderMarked: row.store.searching ? View.highlight(row.data.sender, row.store.query, row.store.highlight) : ""

    height: 72
    clip: true
    fill: row.current ? Theme.accentSurface : hover.hovered ? Theme.surface : Theme.canvas
    Accessible.role: Accessible.ListItem
    Accessible.name: row.data.unread ? t`Unread: ${row.data.sender}, ${row.data.subject}` : `${row.data.sender}, ${row.data.subject}`
    Accessible.description: {
        const position = row.index + 1
        const total = row.store.rows.length
        return t`${position} of ${total}`
    }
    Accessible.selected: row.current

    Behavior on fill {
        ColorAnimation { duration: 100 }
    }

    Rectangle {
        x: 0
        y: 0
        width: 3
        height: row.height
        visible: row.data.unread
        fill: Theme.accent
    }

    Avatar {
        x: 16
        y: 20
        name: row.data.sender
        addr: row.data.addr
    }

    // Line 1: the sender, the count, the date at the right.
    Text {
        id: date
        x: row.width - 16 - date.implicitWidth
        y: 10
        text: View.rowDate(row.data.date, row.store.lang)
        color: row.data.unread ? Theme.text : Theme.textMuted
        font.size: 12
    }

    Text {
        id: sender
        x: 60
        y: 9
        width: Math.min(sender.implicitWidth, date.x - 8 - 60 - (count.visible ? count.implicitWidth + 6 : 0))
        text: row.senderMarked !== "" ? row.senderMarked : row.data.sender
        format: row.senderMarked !== "" ? Text.RichText : Text.PlainText
        color: Theme.text
        font.size: 14
        font.weight: row.data.unread ? Font.Bold : Font.Normal
        elide: Text.ElideRight
        maximumLineCount: 1
        clip: row.senderMarked !== ""
    }

    Text {
        id: count
        x: sender.x + sender.width + 6
        y: 10
        visible: row.data.count > 1
        text: `(${row.data.count})`
        color: Theme.textMuted
        font.size: 12
    }

    // Line 2: the subject, then the paperclip and the star at the right.
    Text {
        x: 60
        y: 30
        width: row.width - 76 - (row.data.attachment ? 20 : 0) - (row.data.starred ? 20 : 0)
        text: row.subjectMarked !== "" ? row.subjectMarked : row.data.subject
        format: row.subjectMarked !== "" ? Text.RichText : Text.PlainText
        color: Theme.text
        font.size: 14
        elide: Text.ElideRight
        maximumLineCount: 1
        clip: row.subjectMarked !== ""
    }

    Glyph {
        x: row.width - (row.data.starred ? 52 : 32)
        y: 32
        visible: row.data.attachment
        name: "paperclip"
    }

    Glyph {
        x: row.width - 32
        y: 32
        visible: row.data.starred
        name: "star-filled"
        filled: true
        color: Theme.warningForeground
    }

    // Line 3: the snippet.
    Text {
        x: 60
        y: 51
        width: row.width - 76
        text: row.data.snippet
        color: Theme.textMuted
        font.size: 12
        elide: Text.ElideRight
        maximumLineCount: 1
    }

    Hover {
        id: hover
    }

    Tap {
        onTapped: row.picked()
    }
}
