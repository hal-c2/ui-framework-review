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

    // Text has no positionToRectangle (neither Qt 6.11 nor 6.12); TextInput has. A hidden
    // read-only one with the same text, font and size lays the line out as the Text does,
    // right-to-left runs included, and says where each mark starts and ends. It exists only
    // while the line has marks. Its horizontal alignment stays unset, so it follows the text's
    // direction as the Text's does; set, even to the Text's effective AlignRight, it put the
    // marks of right-aligned Arabic lines at the left edge on 6.12.
    Loader {
        id: probe
        active: line.marks.length > 0
        visible: false
        sourceComponent: TextInput {
            width: line.width
            height: line.height
            text: line.text
            font: line.font
            verticalAlignment: line.verticalAlignment
            readOnly: true
            autoScroll: false
            activeFocusOnPress: false
            // positionToRectangle is a method, so a binding that calls it would not hear of a
            // new text, font or width; reading them here makes the marks follow them.
            function at(i: int): rect {
                return text.length >= 0 && width >= 0 && contentWidth >= 0 ? positionToRectangle(i) : Qt.rect(0, 0, 0, 0)
            }
        }
    }

    Repeater {
        // Flat [start, end, …] pairs: a Rust model role is a list of numbers.
        model: probe.item ? line.marks.length / 2 : 0
        Rectangle {
            required property int index
            readonly property rect from: probe.item ? probe.item.at(line.marks[2 * index]) : Qt.rect(0, 0, 0, 0)
            readonly property rect to: probe.item ? probe.item.at(line.marks[2 * index + 1]) : Qt.rect(0, 0, 0, 0)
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
