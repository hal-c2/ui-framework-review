import QtQuick
import QtQuick.Controls
import inbox_qtbridge

Rectangle {
    id: bar
    color: Theme.chrome
    signal focusList()
    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.line }

    TextField {
        id: search
        x: 16; y: 12; width: 400; height: 32
        font.pixelSize: 13
        placeholderText: qsTr("Search issues")
        selectByMouse: true
        Accessible.name: qsTr("Search issues")
        // Every key narrows the list at once: a case-insensitive scan of 10 000
        // precomputed strings in C++ is cheaper than a debounce would be worth.
        onTextEdited: Inbox.search = text
        Keys.onEscapePressed: { text = ""; Inbox.search = "" }
        Keys.onDownPressed: { const r = Inbox.step(1); bar.focusList() }
        Connections { target: Inbox; function onSearchChanged() { if (search.text !== Inbox.search) search.text = Inbox.search } }
    }

    ComboBox {
        id: sort
        x: 452; y: 12; width: 120; height: 32
        font.pixelSize: 13
        model: [qsTr("Updated"), qsTr("Created"), qsTr("Priority"), qsTr("Title")]
        currentIndex: Inbox.sortKey
        onActivated: i => Inbox.sortKey = i
        Accessible.name: qsTr("Sort")
    }

    Button {
        id: newIssue
        x: 598; y: 12; width: 140; height: 32
        text: "+  " + qsTr("New issue")
        font.pixelSize: 13; font.weight: Font.DemiBold
        onClicked: Inbox.newIssue()
        Accessible.name: qsTr("New issue")
        background: Rectangle { radius: Theme.radius; color: newIssue.down ? Qt.darker(Theme.accent, 1.2) : Theme.accent
            border.width: newIssue.visualFocus ? 2 : 0; border.color: Theme.text }
        contentItem: Text { text: newIssue.text; font: newIssue.font; color: Theme.accentFg
            horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
    }

    ToolButton {
        id: theme
        x: parent.width - 54; y: 12; width: 32; height: 32
        text: "◐"
        font.pixelSize: 18
        onClicked: Inbox.themeMode = Inbox.dark ? 0 : 1
        Accessible.name: qsTr("Theme")
    }
}
