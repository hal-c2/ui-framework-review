import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import Inbox

// An earlier message of the open conversation: one 36 px line (sender ·
// date · snippet) that a click expands in place to its plain text, the
// height growing to fit in 180 ms; with reduced motion it appears with the
// same fade and no growth (SPEC §7).
Rectangle {
    id: row
    required property int index
    required property string file
    required property string name
    required property string addr
    required property real date
    required property string snippet
    required property string text
    required property bool expanded
    required property Store store
    readonly property bool open: row.expanded
    readonly property string who: row.name !== "" ? row.name : row.addr

    height: row.open ? 36 + body.height + 12 : 36
    clip: true
    fill: "transparent"

    Behavior on height {
        enabled: !row.store.reduced
        NumberAnimation { duration: 180; easing.type: Easing.OutCubic }
    }

    Rectangle {
        x: 0
        y: 0
        width: row.width
        height: 36
        radius: Theme.radius
        fill: hover.hovered ? Theme.surface : "transparent"
        activeFocusOnTab: true
        border.width: line.activeFocus ? 2 : 0
        border.color: Theme.focus
        Accessible.role: Accessible.Button
        Accessible.name: `${row.who}, ${View.rowDate(row.date, row.store.lang)}`
        Accessible.expanded: row.open
        id: line
        Keys.onPressed: (event: KeyEvent) => {
            if (event.key === Key.Return || event.key === Key.Enter || event.key === Key.Space) {
                row.store.toggleExpanded(row.index)
                event.accepted = true
            }
        }

        Text {
            id: sender
            x: 8
            width: 150
            height: 36
            verticalAlignment: Text.AlignVCenter
            text: row.who
            color: Theme.text
            font.size: 13
            font.weight: Font.DemiBold
            elide: Text.ElideRight
        }

        Text {
            id: date
            x: sender.x + sender.width + 8
            height: 36
            verticalAlignment: Text.AlignVCenter
            text: `${View.rowDate(row.date, row.store.lang)}`
            color: Theme.textMuted
            font.size: 12
        }

        Text {
            x: date.x + date.width + 12
            width: line.width - (date.x + date.width + 12) - 8
            height: 36
            verticalAlignment: Text.AlignVCenter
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
            onTapped: row.store.toggleExpanded(row.index)
        }
    }

    PlainBody {
        id: body
        x: 8
        y: 40
        width: row.width - 16
        text: row.open ? row.text : ""
        opacity: row.open ? 1 : 0

        Behavior on opacity {
            NumberAnimation { duration: 180; easing.type: Easing.OutCubic }
        }
    }

    Rectangle {
        x: 0
        y: row.height - 1
        width: row.width
        height: 1
        fill: Theme.border
    }
}
