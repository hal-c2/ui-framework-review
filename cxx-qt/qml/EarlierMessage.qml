import QtQuick
import Inbox

// An earlier message of the thread: one 36 px line that expands in place (SPEC §4, §7).
Item {
    id: earlier
    required property var modelData
    property bool expanded: false
    clip: true
    height: expanded ? 36 + bodyLoader.height + 8 : 36
    Behavior on height {
        enabled: !Theme.reduceMotion
        NumberAnimation { duration: 180; easing.type: Easing.OutCubic }
    }
    Accessible.role: Accessible.Button
    Accessible.name: modelData.sender + ", " + modelData.date

    Rectangle {
        width: parent.width
        height: 36
        radius: 4
        color: tap.pressed || hover.hovered ? Theme.hover : Theme.chrome
        Text {
            x: 10
            width: parent.width - 20
            anchors.verticalCenter: parent.verticalCenter
            text: earlier.modelData.sender + " · " + earlier.modelData.date + " · " + earlier.modelData.snippet
            color: Theme.muted
            font.pixelSize: 13
            elide: Text.ElideRight
            textFormat: Text.PlainText
        }
        HoverHandler { id: hover }
        TapHandler {
            id: tap
            onTapped: earlier.expanded = !earlier.expanded
        }
    }
    Loader {
        id: bodyLoader
        y: 44
        x: 10
        width: parent.width - 20
        active: earlier.expanded
        opacity: earlier.expanded ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 180 } }
        sourceComponent: PlainText {
            blocks: Mail.plainBlocks(earlier.modelData.index)
        }
    }
}
