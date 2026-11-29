import QtQuick
import QtQuick.Controls.Basic
import Inbox

// The attachment cards, 160 × 72 from x 712, 8 px apart; scrolls sideways (SPEC §4).
Rectangle {
    id: strip
    property var model: []
    signal previewRequested(url url, string name)
    color: Theme.chrome

    Rectangle { width: parent.width; height: 1; color: Theme.line }

    ListView {
        id: cards
        x: 12
        y: 12
        width: parent.width - 12
        height: 72
        orientation: ListView.Horizontal
        spacing: 8
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        activeFocusOnTab: true
        model: strip.model
        Accessible.role: Accessible.List
        Accessible.name: qsTr("Attachments")
        ScrollBar.horizontal: ScrollBar { height: 6; y: 66 }
        Keys.onReturnPressed: if (currentItem) currentItem.activate()
        Keys.onSpacePressed: if (currentItem) currentItem.activate()
        delegate: Rectangle {
            id: card
            required property int index
            required property var modelData
            function activate() {
                if (modelData.image) strip.previewRequested(modelData.url, modelData.name)
            }
            width: 160
            height: 72
            radius: Theme.radius
            color: hover.hovered ? Theme.hover : Theme.bg
            border.color: cards.activeFocus && ListView.isCurrentItem ? Theme.accent : Theme.line
            border.width: cards.activeFocus && ListView.isCurrentItem ? 2 : 1
            Accessible.role: Accessible.ListItem
            Accessible.name: modelData.name + ", " + modelData.size

            Rectangle {
                x: 12
                y: 12
                width: 48
                height: 48
                radius: 4
                color: Theme.chrome
                clip: true
                Image {
                    anchors.fill: parent
                    visible: card.modelData.image
                    source: card.modelData.image ? card.modelData.url : ""
                    sourceSize: Qt.size(96, 96)
                    fillMode: Image.PreserveAspectCrop
                    asynchronous: true
                }
                Icon {
                    anchors.centerIn: parent
                    visible: !card.modelData.image
                    width: 24
                    height: 24
                    name: card.modelData.icon
                    color: Theme.muted
                }
            }
            Column {
                x: 68
                y: 10
                width: 84
                spacing: 1
                Text {
                    width: parent.width
                    text: card.modelData.name
                    color: Theme.text
                    font.pixelSize: 12
                    elide: Text.ElideMiddle
                    textFormat: Text.PlainText
                }
                Text {
                    width: parent.width
                    text: card.modelData.size
                    color: Theme.muted
                    font.pixelSize: 11
                    elide: Text.ElideRight
                }
                Text {
                    width: parent.width
                    visible: card.modelData.image
                    text: card.modelData.type
                    color: Theme.muted
                    font.pixelSize: 11
                    elide: Text.ElideRight
                }
                Row {
                    visible: !card.modelData.image
                    spacing: 10
                    Text {
                        text: qsTr("Open")
                        color: Theme.accentText
                        font.pixelSize: 12
                        Accessible.role: Accessible.Button
                        Accessible.name: text
                        TapHandler { onTapped: Mail.openAttachment(card.index) }
                    }
                    Text {
                        id: saveLink
                        property bool saved: false
                        text: qsTr("Save")
                        color: Theme.accentText
                        font.pixelSize: 12
                        font.underline: saved
                        Accessible.role: Accessible.Button
                        Accessible.name: text
                        TapHandler { onTapped: saveLink.saved = Mail.saveAttachment(card.index) !== "" }
                    }
                }
            }
            HoverHandler { id: hover }
            TapHandler {
                enabled: card.modelData.image
                onTapped: card.activate()
            }
        }
    }
}
