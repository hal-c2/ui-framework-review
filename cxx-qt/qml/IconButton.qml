import QtQuick
import Inbox
import QtQuick.Controls.Basic

// A toolbar button: an icon, and the label when there is room for one.
Button {
    id: control
    property string iconName
    property bool showLabel: true
    property bool checkedLook: false
    height: 32
    leftPadding: 10
    rightPadding: 10
    focusPolicy: Qt.StrongFocus
    Accessible.name: text
    // A text-only button (HTML, Plain) centres its label on the highlight.
    contentItem: Item {
        implicitWidth: row.implicitWidth
        implicitHeight: row.implicitHeight
        Row {
            id: row
            x: control.iconName === "" ? (parent.width - width) / 2 : 0
            anchors.verticalCenter: parent.verticalCenter
            spacing: 6
            Icon {
                visible: control.iconName !== ""
                name: control.iconName
                color: control.enabled ? Theme.text : Theme.muted
                anchors.verticalCenter: parent.verticalCenter
            }
            Text {
                visible: control.showLabel
                text: control.text
                color: control.enabled ? Theme.text : Theme.muted
                font.pixelSize: 13
                anchors.verticalCenter: parent.verticalCenter
            }
        }
    }
    background: Rectangle {
        radius: Theme.radius
        color: control.down || control.checkedLook ? Theme.selection : control.hovered ? Theme.hover : "transparent"
        border.color: control.visualFocus ? Theme.accent : "transparent"
        border.width: 2
    }
}
