import QtQuick
import QtQuick.Controls.Basic
import Inbox

FocusScope {
    id: pane
    signal replyRequested

    function move(by) {
        if (view.count === 0) return
        const from = Mail.selected < 0 ? (by > 0 ? -1 : view.count) : Mail.selected
        Mail.select(Math.max(0, Math.min(view.count - 1, from + by)))
    }

    Text {
        x: 16
        height: 32
        verticalAlignment: Text.AlignVCenter
        text: qsTr("%Ln conversation(s)", "", Mail.count)
        color: Theme.muted
        font.pixelSize: 12
    }
    Text {
        anchors.right: parent.right
        anchors.rightMargin: 16
        height: 32
        verticalAlignment: Text.AlignVCenter
        text: Mail.searching ? qsTr("Best match") : qsTr("Newest first")
        color: Theme.muted
        font.pixelSize: 12
    }

    ListView {
        id: view
        y: 32
        width: parent.width
        height: parent.height - 32
        clip: true
        focus: true
        activeFocusOnTab: true
        boundsBehavior: Flickable.StopAtBounds
        // ListView makes only the rows in view, plus this overscan (SPEC §3).
        cacheBuffer: 144
        model: Mail.conversations
        Accessible.role: Accessible.List
        Accessible.name: qsTr("Conversations")
        ScrollBar.vertical: ScrollBar {}

        delegate: ConversationRow {
            width: view.width
            selected: index === Mail.selected
            focused: view.activeFocus
            onClicked: {
                view.forceActiveFocus()
                Mail.open(index)
            }
        }

        remove: Transition {
            NumberAnimation { property: "opacity"; to: 0; duration: 200 }
        }
        // Reduced motion keeps the fade and closes the gap at once afterwards (SPEC §7).
        displaced: Transition {
            SequentialAnimation {
                PauseAnimation { duration: Theme.reduceMotion ? 200 : 0 }
                NumberAnimation { property: "y"; duration: Theme.reduceMotion ? 0 : 200; easing.type: Easing.OutCubic }
            }
        }

        Keys.onPressed: event => {
            switch (event.key) {
            case Qt.Key_Up: pane.move(-1); break
            case Qt.Key_Down: pane.move(1); break
            case Qt.Key_PageUp: pane.move(-10); break
            case Qt.Key_PageDown: pane.move(10); break
            case Qt.Key_Home: if (count) Mail.select(0); break
            case Qt.Key_End: if (count) Mail.select(count - 1); break
            case Qt.Key_Return:
            case Qt.Key_Enter: Mail.open(Mail.selected); break
            case Qt.Key_U: Mail.toggleRead(); break
            case Qt.Key_S: Mail.toggleStar(); break
            case Qt.Key_E: Mail.archive(); break
            case Qt.Key_R: pane.replyRequested(); break
            default: return
            }
            event.accepted = true
        }

        Connections {
            target: Mail
            function onSelectedChanged() {
                if (Mail.selected >= 0) view.positionViewAtIndex(Mail.selected, ListView.Contain)
            }
        }

        Text {
            anchors.centerIn: parent
            visible: view.count === 0 && Mail.searching
            text: qsTr("No conversations match")
            color: Theme.muted
            font.pixelSize: 14
        }
    }

    // Only a page sets storeError: its store comes over the network after the window shows.
    Column {
        anchors.centerIn: view
        width: view.width - 32
        visible: Mail.storeError !== ""
        spacing: 12
        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            text: Mail.storeError
            textFormat: Text.PlainText
            color: Theme.error
            font.pixelSize: 14
            Accessible.role: Accessible.AlertMessage
            Accessible.name: text
        }
        IconButton {
            anchors.horizontalCenter: parent.horizontalCenter
            text: qsTr("Retry")
            onClicked: Mail.retryStore()
        }
    }
}
