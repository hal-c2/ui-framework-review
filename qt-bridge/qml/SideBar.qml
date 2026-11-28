pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import inbox_qtbridge

Rectangle {
    id: side
    color: Theme.chrome
    property alias settingsButton: settingsBtn
    signal openSettings()

    component NavRow: ItemDelegate {
        id: nav
        property bool active: false
        property int rowHeight: 40
        x: 8; width: 204; height: rowHeight
        padding: 0
        font.pixelSize: 13
        background: Rectangle {
            radius: Theme.radius
            color: nav.active ? Theme.selection : nav.hovered ? Theme.hover : "transparent"
            border.width: nav.visualFocus ? 2 : 0; border.color: Theme.accent
        }
        contentItem: Text {
            leftPadding: 12
            text: nav.text
            font.family: nav.font.family; font.pixelSize: nav.font.pixelSize
            color: Theme.text
            verticalAlignment: Text.AlignVCenter
            font.weight: nav.active ? Font.DemiBold : Font.Normal
        }
        Accessible.name: text
        Accessible.checked: active
    }

    Text {
        x: 16; y: 0; height: 56
        text: qsTr("Inbox")
        font.pixelSize: 18; font.weight: Font.Bold
        color: Theme.text
        verticalAlignment: Text.AlignVCenter
    }
    Rectangle { y: 56; width: parent.width; height: 1; color: Theme.line }

    Column {
        y: 72
        width: parent.width
        NavRow { text: qsTr("Inbox"); active: Inbox.view === 0; onClicked: Inbox.showView(0, "") }
        NavRow { text: qsTr("Assigned to me"); active: Inbox.view === 1; onClicked: Inbox.showView(1, "") }
        NavRow { text: qsTr("Starred"); active: Inbox.view === 2; onClicked: Inbox.showView(2, "") }
        NavRow { text: qsTr("Closed"); active: Inbox.view === 3; onClicked: Inbox.showView(3, "") }
    }

    Text {
        x: 20; y: 244
        text: qsTr("Labels")
        font.pixelSize: 12; font.weight: Font.DemiBold
        color: Theme.muted
    }
    Column {
        y: 266
        width: parent.width
        Repeater {
            model: Inbox.tags
            NavRow {
                required property string modelData
                rowHeight: 26
                text: modelData
                font.pixelSize: 12
                active: Inbox.view === 4 && Inbox.tag === modelData
                onClicked: Inbox.showView(4, modelData)
            }
        }
    }

    NavRow {
        id: settingsBtn
        y: 744
        text: "⚙  " + qsTr("Settings")
        Accessible.name: qsTr("Settings")
        onClicked: side.openSettings()
    }
}
