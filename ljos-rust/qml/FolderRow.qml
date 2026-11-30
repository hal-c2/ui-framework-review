import Ljos.Ui
import Ljos.Core
import Ljos.Controls

// One folder: its icon, its name and its count, raised while it is open.
Rectangle {
    id: row
    property string iconName: ""
    property string label: ""
    property int count: 0
    property bool active: false
    signal picked()

    radius: Theme.radiusMedium
    fill: row.active ? Theme.accentSurface : hover.hovered ? Theme.surfaceRaised : "transparent"
    Accessible.role: Accessible.Button
    Accessible.name: row.count > 0 ? `${row.label} ${row.count}` : row.label
    Accessible.checked: row.active
    activeFocusOnTab: true
    border.width: row.activeFocus ? 2 : 0
    border.color: Theme.focus
    Keys.onPressed: (event: KeyEvent) => {
        if (event.key === Key.Return || event.key === Key.Enter || event.key === Key.Space) {
            row.picked()
            event.accepted = true
        }
    }

    Glyph {
        x: 12
        anchors.verticalCenter: parent.verticalCenter
        name: row.iconName
        color: row.active ? Theme.text : Theme.iconMuted
    }

    Text {
        x: 40
        width: row.width - 48 - 48
        height: row.height
        verticalAlignment: Text.AlignVCenter
        text: row.label
        color: Theme.text
        font.size: 13
        font.weight: row.active ? Font.DemiBold : Font.Normal
        elide: Text.ElideRight
    }

    Text {
        x: row.width - 60
        width: 48
        height: row.height
        align: Text.AlignRight
        verticalAlignment: Text.AlignVCenter
        visible: row.count > 0
        // `#` is the count grouped as the locale writes it (Locale.current's
        // toString has no type under TypeScript, gap G17).
        text: plural(row.count, { other: "#" })
        elide: Text.ElideRight
        color: row.active ? Theme.text : Theme.textMuted
        font.size: 12
        font.weight: Font.DemiBold
    }

    Hover {
        id: hover
    }

    Tap {
        onTapped: row.picked()
    }
}
