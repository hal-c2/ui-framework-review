import QtQuick
import QtQuick.Controls.Basic
import Inbox

// The right pane (window x 700–1280, y 56–800): toolbar, header, body, attachments.
FocusScope {
    id: view
    signal replyRequested
    signal escapePressed
    signal previewRequested(url url, string name)

    readonly property var message: Mail.message
    readonly property bool hasHtml: message.hasHtml === true
    property bool plain: false
    readonly property bool showHtml: hasHtml && !plain
    readonly property var attachments: message.attachments || []
    readonly property int barHeight: showHtml && Mail.blocked > 0 ? 36 : 0

    Keys.onEscapePressed: view.escapePressed()
    Connections {
        target: Mail
        function onOpenChanged() {
            view.plain = false
            body.contentY = 0
            fadeIn.restart()
        }
    }

    // Toolbar, y 56–100
    Row {
        id: toolbar
        x: 12
        y: 6
        spacing: 8
        enabled: Mail.hasOpen
        IconButton { // centre (752, 78)
            width: 80
            iconName: "reply"
            text: qsTr("Reply")
            onClicked: view.replyRequested()
        }
        IconButton { // centre (840, 78)
            width: 80
            iconName: "archive"
            text: qsTr("Archive")
            enabled: Mail.canArchive
            onClicked: Mail.archive()
        }
    }
    IconButton { // centre (912, 78)
        x: 196
        y: 6
        width: 32
        leftPadding: 8
        rightPadding: 8
        showLabel: false
        enabled: Mail.hasOpen
        iconName: Mail.openStarred ? "star-filled" : "star"
        text: Mail.openStarred ? qsTr("Unstar") : qsTr("Star")
        onClicked: Mail.toggleStar()
    }
    IconButton { // centre (984, 78)
        x: 268
        y: 6
        width: 32
        leftPadding: 8
        rightPadding: 8
        showLabel: false
        enabled: Mail.hasOpen
        iconName: "mail"
        text: qsTr("Mark unread")
        onClicked: Mail.toggleRead()
    }
    Row { // HTML (1164, 78) | Plain (1228, 78)
        x: 432
        y: 6
        enabled: Mail.hasOpen && view.hasHtml
        IconButton {
            width: 64
            text: qsTr("HTML")
            checkedLook: view.showHtml
            onClicked: view.plain = false
            Accessible.checkable: true
            Accessible.checked: view.showHtml
        }
        IconButton {
            width: 64
            text: qsTr("Plain")
            checkedLook: Mail.hasOpen && !view.showHtml
            onClicked: view.plain = true
            Accessible.checkable: true
            Accessible.checked: !view.showHtml
        }
    }

    Text {
        x: 0
        y: 44
        width: parent.width
        height: 700
        visible: !Mail.hasOpen
        text: qsTr("Select a conversation")
        color: Theme.muted
        font.pixelSize: 14
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
    }

    Item {
        id: content
        y: 44
        width: parent.width
        height: parent.height - 44
        visible: Mail.hasOpen
        NumberAnimation on opacity { id: fadeIn; from: 0; to: 1; duration: 120 }

        MessageHeader {
            x: 20 // 720–1260, y 100–196
            width: 540
            height: 96
            message: view.message
        }

        Rectangle { // y 196–232
            y: 96
            width: parent.width
            height: 36
            visible: view.barHeight > 0
            color: Theme.blockedBar
            Text {
                x: 20
                anchors.verticalCenter: parent.verticalCenter
                text: qsTr("Remote images are blocked")
                color: Theme.text
                font.pixelSize: 13
            }
            IconButton { // centre (1200, 214)
                x: 444
                y: 4
                width: 112
                height: 28
                iconName: "file-image"
                text: qsTr("Load images")
                onClicked: Mail.loadImages()
            }
        }

        Flickable {
            id: body
            y: 96 + view.barHeight
            width: parent.width
            height: parent.height - y - (view.attachments.length ? 96 : 0)
            clip: true
            contentWidth: width
            contentHeight: column.height + 24
            boundsBehavior: Flickable.StopAtBounds
            activeFocusOnTab: true
            Accessible.role: Accessible.Document
            Accessible.name: view.message.subject || ""
            ScrollBar.vertical: ScrollBar {}
            Keys.onUpPressed: flick(0, 800)
            Keys.onDownPressed: flick(0, -800)

            Column {
                id: column
                x: 20
                y: 8
                width: 540
                spacing: 8
                Repeater {
                    model: Mail.earlier
                    EarlierMessage {
                        width: column.width
                    }
                }
                Loader {
                    width: column.width
                    sourceComponent: view.showHtml ? htmlBody : plainBody
                }
            }
        }

        AttachmentStrip {
            y: parent.height - 96 // 704–800
            width: parent.width
            height: 96
            visible: view.attachments.length > 0
            model: view.attachments
            onPreviewRequested: (url, name) => view.previewRequested(url, name)
        }
    }

    Component {
        id: htmlBody
        // The author's styling on a white sheet, with a visible edge in dark (SPEC §6).
        Rectangle {
            id: page
            // The Text the Repeater made last; null between one HTML and the next.
            property Item body: null
            color: Theme.sheet
            border.color: Theme.sheetEdge
            radius: 4
            height: (page.body ? page.body.height : 0) + 24
            // A fresh Text for each HTML: Qt 6.12's Text crashes, or keeps blank boxes, when
            // its rich text changes while the old text's images are still loading.
            Repeater {
                model: [Mail.html]
                Text {
                    id: html
                    required property string modelData
                    x: 12
                    y: 12
                    width: page.width - 24
                    textFormat: Text.RichText
                    wrapMode: Text.Wrap
                    text: modelData
                    color: Theme.sheetText
                    font.pixelSize: 14
                    onLinkActivated: link => Mail.openLink(link)
                    Accessible.role: Accessible.StaticText
                    Accessible.name: text.replace(/<[^>]*>/g, " ")
                    Component.onCompleted: page.body = html
                    HoverHandler {
                        cursorShape: html.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor
                    }
                }
            }
        }
    }
    Component {
        id: plainBody
        PlainText {
            blocks: Mail.plainBlocks(view.message.index)
        }
    }
}
