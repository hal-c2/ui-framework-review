pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import inbox_qtbridge

FocusScope {
    id: pane
    readonly property bool has: Inbox.openId !== 0
    // Tab order of the bar decides which side a panel arrives from.
    property int previousTab: 0

    TabBar {
        id: bar
        width: 480; height: 44
        currentIndex: Inbox.tab
        background: Item {}
        onCurrentIndexChanged: { Inbox.tab = currentIndex }
        Repeater {
            model: [qsTr("Conversation"), qsTr("Edit"), qsTr("Insights")]
            TabButton {
                id: tb
                required property string modelData
                required property int index
                width: 160; height: 28; y: 8
                text: modelData
                font.pixelSize: 13
                background: Rectangle {
                    radius: Theme.radius
                    color: tb.checked ? Theme.selection : "transparent"
                    border.width: tb.visualFocus ? 2 : 0; border.color: Theme.accent
                }
                contentItem: Text { text: tb.text; font.pixelSize: tb.font.pixelSize; color: Theme.text
                    font.weight: tb.checked ? Font.DemiBold : Font.Normal
                    horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
            }
        }
    }

    Text {
        anchors.centerIn: parent
        visible: !pane.has
        text: qsTr("Select an issue")
        font.pixelSize: 14; color: Theme.muted
    }

    Panel {
        y: 44; width: parent.width; height: parent.height - 44
        active: pane.has && Inbox.tab === 0
        fromSide: -1
        Conversation { anchors.fill: parent }
    }
    Panel {
        y: 44; width: parent.width; height: parent.height - 44
        id: editPanel
        active: pane.has && Inbox.tab === 1
        fromSide: Inbox.tab === 1 ? 1 : -1
        EditForm { anchors.fill: parent; active: editPanel.active }
    }
    Panel {
        y: 44; width: parent.width; height: parent.height - 44
        active: Inbox.tab === 2
        fromSide: 1
        Loader { anchors.fill: parent; active: Inbox.tab === 2; sourceComponent: Insights {} }
    }
}
