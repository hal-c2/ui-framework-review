pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import inbox_qtbridge

FocusScope {
    id: pane
    function focusList() { view.forceActiveFocus() }

    Text {
        x: 16; width: parent.width - 32; height: 32
        text: Fmt.count(Inbox.count, Inbox.language)
        font.pixelSize: 12; font.weight: Font.DemiBold
        color: Theme.muted
        verticalAlignment: Text.AlignVCenter
        Text {
            anchors.right: parent.right; height: parent.height
            text: [qsTr("Updated"), qsTr("Created"), qsTr("Priority"), qsTr("Title")][Inbox.sortKey]
            font: parent.font; color: parent.color
            verticalAlignment: Text.AlignVCenter
        }
    }

    ListView {
        id: view
        y: 32; width: parent.width; height: parent.height - 32
        focus: true
        activeFocusOnTab: true
        clip: true
        model: Inbox
        cacheBuffer: 128
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar {}
        Accessible.role: Accessible.List
        Accessible.name: qsTr("Issues")

        delegate: IssueRow {}

        // Animated only for a close or a new issue (Inbox.animateRows): a search
        // that drops 9 000 rows must not play 9 000 transitions.
        add: Transition {
            enabled: Inbox.animateRows
            NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 200; easing.type: Easing.OutQuad }
        }
        addDisplaced: Transition {
            enabled: Inbox.animateRows && !Inbox.reduceMotion
            NumberAnimation { properties: "y"; duration: 200; easing.type: Easing.OutQuad }
        }
        remove: Transition {
            enabled: Inbox.animateRows && !Inbox.reduceMotion
            NumberAnimation { property: "opacity"; to: 0; duration: 200; easing.type: Easing.OutQuad }
        }
        removeDisplaced: Transition {
            enabled: Inbox.animateRows && !Inbox.reduceMotion
            NumberAnimation { properties: "y"; duration: 200; easing.type: Easing.OutQuad }
        }

        Keys.onPressed: event => {
            let row = -2
            switch (event.key) {
            case Qt.Key_Down: row = Inbox.step(1); break
            case Qt.Key_Up: row = Inbox.step(-1); break
            case Qt.Key_PageDown: row = Inbox.step(10); break
            case Qt.Key_PageUp: row = Inbox.step(-10); break
            case Qt.Key_Home: row = Inbox.stepTo(false); break
            case Qt.Key_End: row = Inbox.stepTo(true); break
            case Qt.Key_Return: case Qt.Key_Enter: Inbox.openCurrent(); event.accepted = true; return
            default: return
            }
            if (row >= 0) positionViewAtIndex(row, ListView.Contain)
            event.accepted = true
        }

        Connections {
            target: Inbox
            function onScrollToTop() { view.positionViewAtBeginning() }
        }
    }

    Text {
        anchors.centerIn: view
        visible: Inbox.count === 0
        text: qsTr("No issues match")
        font.pixelSize: 14
        color: Theme.muted
    }
}
