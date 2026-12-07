import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import Inbox

// One conversation in the list, drawn as SPEC §2 draws it: the unread bar,
// the avatar, then sender (count) and date, subject with paperclip and
// star, and the snippet.
Rectangle {
    id: row
    // The model's roles: one conversation's row, made by the store.
    required property string conversation
    required property string sender
    required property string addr
    required property string subject
    required property double date
    required property int count
    required property bool unread
    required property bool starred
    required property bool attachment
    required property string snippet
    // The subject and the sender with the search's words marked, as rich
    // text, or "" when nothing is marked (plain text then, which elides:
    // rich text does not, gap G13, so only it is clipped: a clip cuts accents).
    required property string subjectMarked
    required property string senderMarked
    required property int index
    required property Store store
    signal picked()

    readonly property bool current: ListView.isCurrentItem

    height: 72
    clip: true
    fill: row.current ? Theme.accentSurface : hover.hovered ? Theme.surface : Theme.canvas
    Accessible.role: Accessible.ListItem
    Accessible.name: row.unread ? t`Unread: ${row.sender}, ${row.subject}` : `${row.sender}, ${row.subject}`
    Accessible.description: {
        const position = row.index + 1
        const total = row.store.rowCount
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
        visible: row.unread
        fill: Theme.accent
    }

    Avatar {
        x: 16
        y: 20
        name: row.sender
        addr: row.addr
    }

    // Line 1: the sender, the count, the date at the right.
    Text {
        id: dateText
        x: row.width - 16 - dateText.implicitWidth
        y: 10
        text: `${View.rowDate(row.date, row.store.lang)}`
        color: row.unread ? Theme.text : Theme.textMuted
        font.size: 12
    }

    Text {
        id: senderText
        x: 60
        y: 9
        width: Math.min(senderText.implicitWidth, dateText.x - 8 - 60 - (countText.visible ? countText.implicitWidth + 6 : 0))
        text: row.senderMarked !== "" ? row.senderMarked : row.sender
        format: row.senderMarked !== "" ? Text.RichText : Text.PlainText
        color: Theme.text
        font.size: 14
        font.weight: row.unread ? Font.Bold : Font.Normal
        elide: Text.ElideRight
        maximumLineCount: 1
        clip: row.senderMarked !== ""
    }

    Text {
        id: countText
        x: senderText.x + senderText.width + 6
        y: 10
        visible: row.count > 1
        text: `(${row.count})`
        color: Theme.textMuted
        font.size: 12
    }

    // Line 2: the subject, then the paperclip and the star at the right.
    Text {
        x: 60
        y: 30
        width: row.width - 76 - (row.attachment ? 20 : 0) - (row.starred ? 20 : 0)
        text: row.subjectMarked !== "" ? row.subjectMarked : row.subject
        format: row.subjectMarked !== "" ? Text.RichText : Text.PlainText
        color: Theme.text
        font.size: 14
        elide: Text.ElideRight
        maximumLineCount: 1
        clip: row.subjectMarked !== ""
    }

    Glyph {
        x: row.width - (row.starred ? 52 : 32)
        y: 32
        visible: row.attachment
        name: "paperclip"
    }

    Glyph {
        x: row.width - 32
        y: 32
        visible: row.starred
        name: "star-filled"
        filled: true
        color: Theme.warningForeground
    }

    // Line 3: the snippet.
    Text {
        x: 60
        y: 51
        width: row.width - 76
        text: row.snippet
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
