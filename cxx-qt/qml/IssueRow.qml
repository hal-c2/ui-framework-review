import QtQuick
import Inbox

Item {
    id: row
    required property int index
    required property int issueId
    required property string key
    required property string title
    required property string author
    required property string avatar
    required property int priority
    required property var tags
    required property bool starred
    required property int comments
    required property var updated

    readonly property bool selected: Inbox.currentId === issueId
    width: ListView.view.width
    height: 64

    // With reduced motion a removed row fades, then the gap closes at once.
    ListView.onRemove: if (Inbox.animateRows && Inbox.reduceMotion) fadeOut.start()
    SequentialAnimation {
        id: fadeOut
        PropertyAction { target: row; property: "ListView.delayRemove"; value: true }
        NumberAnimation { target: row; property: "opacity"; to: 0; duration: 200 }
        PropertyAction { target: row; property: "ListView.delayRemove"; value: false }
    }
    ListView.onReused: opacity = 1

    Accessible.role: Accessible.ListItem
    Accessible.name: title
    Accessible.description: key + " · " + author
    Accessible.selected: selected

    Rectangle { anchors.fill: parent; color: row.selected ? Theme.selection : mouse.containsMouse ? Theme.hover : "transparent" }
    Rectangle { width: 3; y: 10; height: 44; color: Theme.priorityColors[row.priority] }

    Image {
        x: 16; y: 16; width: 32; height: 32
        source: "image://avatar/" + row.avatar + "/32"
        sourceSize: Qt.size(32, 32)
        asynchronous: true
        cache: true
    }
    Text {
        x: 60; y: 10; width: parent.width - 60 - 64
        text: row.title
        elide: Text.ElideRight
        font.pixelSize: 14
        color: Theme.text
    }
    Row {
        x: 60; y: 34; spacing: 6
        width: parent.width - 60 - 64; clip: true
        Text {
            anchors.verticalCenter: parent.verticalCenter
            text: row.key + " · " + row.author + " · " + Fmt.ago(row.updated, Inbox.language)
            font.pixelSize: 12; color: Theme.muted
        }
        Repeater {
            model: row.tags.slice(0, 3)
            Chip { required property string modelData; text: modelData }
        }
    }
    Text {
        visible: row.starred
        x: parent.width - 44; y: 10
        text: "★"; font.pixelSize: 14
        color: Theme.star
    }
    Text {
        x: parent.width - 60; y: 34; width: 44
        horizontalAlignment: Text.AlignRight
        text: Fmt.number(row.comments, Inbox.language)
        font.pixelSize: 12; color: Theme.muted
    }

    MouseArea {
        id: mouse
        anchors.fill: parent
        hoverEnabled: true
        onClicked: { Inbox.select(row.issueId, true); row.ListView.view.forceActiveFocus() }
    }
}
