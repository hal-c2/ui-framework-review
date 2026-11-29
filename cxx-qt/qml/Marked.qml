import QtQuick
import Inbox

// One line of plain text, elided only when it does not fit, with the search's matched
// spans drawn on the theme's highlight colour behind it (SPEC §3 "Highlighting").
Text {
    id: line
    property var marks: []
    color: Theme.text
    elide: Text.ElideRight
    textFormat: Text.PlainText
    verticalAlignment: Text.AlignVCenter

    Repeater {
        model: line.marks
        Rectangle {
            required property var modelData
            readonly property rect from: line.positionToRectangle(modelData[0])
            readonly property rect to: line.positionToRectangle(modelData[1])
            x: Math.min(from.x, to.x)
            y: from.y
            z: -1
            width: Math.abs(to.x - from.x)
            height: from.height
            radius: 2
            color: Theme.highlight
        }
    }
}
