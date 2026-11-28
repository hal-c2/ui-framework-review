import QtQuick
import Inbox

Rectangle {
    id: chip
    property alias text: label.text
    implicitWidth: label.implicitWidth + 14
    implicitHeight: 18
    radius: 9
    color: Theme.chip
    Text {
        id: label
        anchors.centerIn: parent
        font.pixelSize: 11
        color: Theme.muted
    }
}
