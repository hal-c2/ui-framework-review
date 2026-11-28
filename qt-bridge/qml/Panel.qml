import QtQuick
import inbox_qtbridge

// One tab's panel. Becoming active slides it 24 px from the side of its tab
// and fades it in over 180 ms; leaving fades it out. Reduced motion keeps the
// fade and drops the slide.
Item {
    id: panel
    property bool active: false
    property int fromSide: 1 // +1: from the right, -1: from the left
    default property alias content: holder.data

    visible: opacity > 0
    opacity: active ? 1 : 0
    Behavior on opacity { NumberAnimation { duration: 180 } }

    onActiveChanged: if (active && !Inbox.reduceMotion) slide.restart()
    NumberAnimation { id: slide; target: holder; property: "x"; from: 24 * panel.fromSide; to: 0; duration: 180; easing.type: Easing.OutCubic }
    Item { id: holder; width: parent.width; height: parent.height }
}
