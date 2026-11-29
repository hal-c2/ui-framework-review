import QtQuick
import QtQuick.Controls.Basic
import Inbox

Rectangle {
    id: side
    signal settingsRequested
    function focusSettings() { settingsButton.forceActiveFocus() }
    color: Theme.chrome

    Row {
        x: 16
        height: 56
        spacing: 8
        Icon {
            name: "mail"
            anchors.verticalCenter: parent.verticalCenter
        }
        Text {
            text: qsTr("Mail")
            color: Theme.text
            font.pixelSize: 16
            font.weight: Font.DemiBold
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    ListView {
        id: folders
        y: 72
        width: 220
        height: 160
        interactive: false
        activeFocusOnTab: true
        currentIndex: Mail.folder
        keyNavigationEnabled: true
        model: [
            { name: qsTr("Inbox"), icon: "inbox" },
            { name: qsTr("Sent"), icon: "sent" },
            { name: qsTr("Archive"), icon: "archive" },
            { name: qsTr("Drafts"), icon: "drafts" }
        ]
        Accessible.role: Accessible.List
        Accessible.name: qsTr("Folders")
        Keys.onUpPressed: Mail.folder = Math.max(0, Mail.folder - 1)
        Keys.onDownPressed: Mail.folder = Math.min(3, Mail.folder + 1)
        delegate: Rectangle {
            id: folderRow
            required property int index
            required property var modelData
            readonly property bool active: index === Mail.folder
            readonly property int badge: Mail.badges[index]
            width: 220
            height: 40
            color: active ? Theme.selection : hover.hovered ? Theme.hover : "transparent"
            border.color: active && folders.activeFocus ? Theme.accent : "transparent"
            border.width: 2
            Accessible.role: Accessible.ListItem
            Accessible.name: modelData.name + (badge > 0 ? ", " + badge : "")
            Accessible.selected: active
            Icon {
                x: 16
                anchors.verticalCenter: parent.verticalCenter
                name: folderRow.modelData.icon
            }
            Text {
                x: 44
                anchors.verticalCenter: parent.verticalCenter
                text: folderRow.modelData.name
                color: Theme.text
                font.pixelSize: 14
                font.weight: folderRow.active ? Font.DemiBold : Font.Normal
            }
            Text {
                anchors.right: parent.right
                anchors.rightMargin: 16
                anchors.verticalCenter: parent.verticalCenter
                visible: folderRow.badge > 0
                text: folderRow.badge.toLocaleString(Theme.locale, "f", 0)
                color: Theme.muted
                font.pixelSize: 13
            }
            HoverHandler { id: hover }
            TapHandler { onTapped: Mail.folder = folderRow.index }
        }
    }

    IconButton {
        id: settingsButton
        x: 16 // window centre (110, 764) at 800 high: the column's foot
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 20
        width: 188
        iconName: "settings"
        text: qsTr("Settings")
        onClicked: side.settingsRequested()
    }
}
