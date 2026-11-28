pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import Inbox

Flickable {
    id: flick
    clip: true
    contentWidth: width
    contentHeight: col.y + col.height + 24
    boundsBehavior: Flickable.StopAtBounds
    ScrollBar.vertical: ScrollBar {}

    readonly property var rec: Inbox.issue(Inbox.openId, Inbox.revision)
    readonly property bool closed: rec.closed === true

    // Selecting another record fades the content in over 120 ms.
    Connections { target: Inbox; function onOpenIdChanged() { fade.restart(); flick.contentY = 0 } }
    NumberAnimation { id: fade; target: content; property: "opacity"; from: 0; to: 1; duration: 120 }

    Item {
        id: content
        width: flick.width
        height: col.y + col.height

        Text {
            id: title
            x: 20; y: 4; width: 400
            text: flick.rec.title ?? ""
            wrapMode: Text.Wrap
            font.pixelSize: 20; font.weight: Font.DemiBold
            color: Theme.text
            Accessible.role: Accessible.Heading
        }
        Button {
            id: closeBtn
            x: 436; y: 4; width: 120; height: 32
            text: flick.closed ? qsTr("Reopen") : qsTr("Close issue")
            font.pixelSize: 13
            onClicked: Inbox.toggleClosed(Inbox.openId)
        }

        Column {
            id: col
            x: 20; y: Math.max(title.height, 40) + 16
            width: flick.width - 40
            spacing: 12

            Row {
                spacing: 12
                Image {
                    width: 48; height: 48
                    source: "image://avatar/" + (flick.rec.avatar ?? "00") + "/48"
                    sourceSize: Qt.size(48, 48)
                }
                Column {
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 2
                    Text { text: flick.rec.author ?? ""; font.pixelSize: 14; font.weight: Font.DemiBold; color: Theme.text }
                    Text {
                        text: flick.rec.created ? Fmt.date(flick.rec.created, Inbox.language) + " · " + Fmt.ago(flick.rec.created, Inbox.language) : ""
                        font.pixelSize: 12; color: Theme.muted
                    }
                }
            }
            Row {
                spacing: 8
                height: 22
                Rectangle {
                    height: 22; width: pill.implicitWidth + 20; radius: 11
                    color: flick.closed ? Theme.muted : Theme.accent
                    Text { id: pill; anchors.centerIn: parent; font.pixelSize: 12; font.weight: Font.Bold
                        color: Theme.accentFg; text: flick.closed ? qsTr("Closed") : qsTr("Open") }
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: flick.rec.assignee || qsTr("Nobody")
                    font.pixelSize: 12; color: Theme.muted
                }
                Repeater {
                    model: flick.rec.tags ?? []
                    Chip { required property string modelData; anchors.verticalCenter: parent.verticalCenter; text: modelData }
                }
            }
            Repeater {
                model: flick.rec.body ?? []
                TextEdit {
                    required property string modelData
                    width: Math.min(680, col.width)
                    text: "<div style='line-height:140%'>" + modelData.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;") + "</div>"
                    textFormat: TextEdit.RichText
                    readOnly: true
                    selectByMouse: true
                    wrapMode: TextEdit.Wrap
                    font.pixelSize: 14
                    color: Theme.text
                    selectionColor: Theme.accent
                    selectedTextColor: Theme.accentFg
                }
            }
        }
    }
}
