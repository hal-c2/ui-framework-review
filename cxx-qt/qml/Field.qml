import QtQuick
import QtQuick.Controls
import Inbox

// A labelled single-line field with its message under it, tied to it for assistive tech.
Item {
    id: root
    property string label
    property alias text: input.text
    property string error
    property int limit: 0
    property alias input: input
    Text {
        text: root.label
        font.pixelSize: 12; font.weight: Font.DemiBold
        color: Theme.muted
        y: 0
    }
    Text {
        visible: root.limit > 0 && input.length > root.limit - 20
        anchors.right: parent.right
        text: input.length + "/" + root.limit
        font.pixelSize: 11
        color: input.length > root.limit ? Theme.error : Theme.muted
    }
    TextField {
        id: input
        y: 26; width: parent.width; height: 40
        font.pixelSize: 13
        selectByMouse: true
        Accessible.name: root.label
        Accessible.description: root.error
    }
    Text {
        y: 70; width: parent.width
        text: root.error
        font.pixelSize: 12
        color: Theme.error
        visible: text !== ""
        Accessible.role: Accessible.StaticText
        Accessible.name: text
    }
}
