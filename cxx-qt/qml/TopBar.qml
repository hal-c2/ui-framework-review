import QtQuick
import QtQuick.Controls.Basic
import Inbox

Rectangle {
    id: bar
    signal downPressed
    color: Theme.bg

    TextField {
        id: search
        x: 16 // window x 236–636, y 12–44
        y: 12
        width: 400
        height: 32
        leftPadding: 34
        font.pixelSize: 14
        color: Theme.text
        placeholderText: qsTr("Search mail")
        placeholderTextColor: Theme.muted
        selectByMouse: true
        Accessible.name: qsTr("Search mail")
        // No debounce: the index answers a key in a few milliseconds (NOTES.md).
        onTextChanged: Mail.query = text
        Keys.onDownPressed: bar.downPressed()
        Keys.onEscapePressed: text = ""
        background: Rectangle {
            radius: Theme.radius
            color: Theme.field
            border.color: search.activeFocus ? Theme.accent : Theme.border
            border.width: search.activeFocus ? 2 : 1
        }
        Icon {
            x: 10
            anchors.verticalCenter: parent.verticalCenter
            name: "search"
            color: Theme.muted
        }
    }

    IconButton {
        id: themeToggle
        anchors.right: parent.right // at 1280 wide, window centre (1242, 28)
        anchors.rightMargin: 22
        y: 12
        width: 32
        leftPadding: 8
        rightPadding: 8
        showLabel: false
        iconName: Theme.dark ? "sun" : "moon"
        text: Theme.dark ? qsTr("Light") : qsTr("Dark")
        onClicked: Theme.mode = Theme.dark ? 0 : 1
    }
}
