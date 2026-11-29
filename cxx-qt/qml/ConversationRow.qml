import QtQuick
import Inbox

// One conversation, drawn as SPEC §2 "The list row" pins it: x relative to the list at 220.
Item {
    id: row
    required property int index
    required property string sender
    required property string subject
    required property string date
    required property int count
    required property bool unread
    required property bool starred
    required property bool attachment
    required property string snippet
    required property string initials
    required property int hue
    required property var subjectMarks
    required property var senderMarks
    property bool selected
    property bool focused
    signal clicked

    height: 72
    Accessible.role: Accessible.ListItem
    Accessible.name: (unread ? qsTr("Unread") + ", " : "") + sender + ", " + subject
    Accessible.selected: selected

    Rectangle {
        anchors.fill: parent
        color: row.selected ? Theme.selection : hover.hovered ? Theme.hover : "transparent"
        border.color: row.selected && row.focused ? Theme.accent : "transparent"
        border.width: 1
    }
    Rectangle { // the only unread mark (SPEC §2)
        width: 3
        height: parent.height
        visible: row.unread
        color: Theme.accent
    }
    Rectangle {
        x: 16 // 236–268
        y: 20
        width: 32
        height: 32
        radius: 16
        color: Qt.hsla(row.hue / 360, 0.45, 0.42, 1)
        Text {
            anchors.centerIn: parent
            text: row.initials
            color: "#ffffff"
            font.pixelSize: 12
            font.weight: Font.DemiBold
        }
    }

    // Line 1: sender, (count), date
    Text {
        id: dateText
        anchors.right: parent.right
        anchors.rightMargin: 16 // ends at 684
        y: 8
        text: row.date
        color: Theme.muted
        font.pixelSize: 12
        height: 18
        verticalAlignment: Text.AlignVCenter
    }
    Marked {
        id: senderText
        x: 60 // 280
        y: 8
        height: 18
        width: Math.min(implicitWidth, dateText.x - 8 - countText.width - x)
        text: row.sender
        marks: row.senderMarks
        font.pixelSize: 14
        font.weight: row.unread ? Font.Bold : Font.Normal
    }
    Text {
        id: countText
        x: senderText.x + senderText.width + (visible ? 4 : 0)
        y: 8
        height: 18
        verticalAlignment: Text.AlignVCenter
        visible: row.count > 1
        width: visible ? implicitWidth : 0
        text: "(" + row.count.toLocaleString(Theme.locale, "f", 0) + ")"
        color: Theme.muted
        font.pixelSize: 13
    }

    // Line 2: subject, paperclip, star
    Row {
        id: badges
        anchors.right: parent.right
        anchors.rightMargin: 16
        y: 30
        height: 20
        spacing: 4
        Icon {
            visible: row.attachment
            name: "paperclip"
            color: Theme.muted
            anchors.verticalCenter: parent.verticalCenter
        }
        Icon {
            visible: row.starred
            name: "star-filled"
            color: Theme.star
            anchors.verticalCenter: parent.verticalCenter
        }
    }
    Marked {
        x: 60
        y: 30
        height: 20
        width: (badges.width > 0 ? badges.x - 8 : parent.width - 16) - x
        text: row.subject
        marks: row.subjectMarks
        font.pixelSize: 14
    }

    // Line 3: snippet
    Text {
        x: 60
        y: 50
        height: 16
        width: parent.width - 16 - x
        text: row.snippet
        color: Theme.muted
        font.pixelSize: 12
        elide: Text.ElideRight
        verticalAlignment: Text.AlignVCenter
        textFormat: Text.PlainText
    }

    HoverHandler { id: hover }
    TapHandler { onTapped: row.clicked() }
}
