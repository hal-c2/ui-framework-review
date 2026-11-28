pragma ComponentBehavior: Bound
import QtQuick
import inbox_qtbridge

// A bar chart drawn with Rectangles and Text in Repeaters: twelve bars do not
// need a charting module, and Qt Charts would pull in QtWidgets' event loop.
Item {
    id: root
    readonly property var chartData: Inbox.chart(Inbox.revision)
    readonly property var stats: Inbox.stats(Inbox.revision)
    readonly property real plotTop: 70
    readonly property real plotBottom: 330
    readonly property real max: chartData.max

    Text {
        x: 20; y: 8
        text: qsTr("Created per week")
        font.pixelSize: 16; font.weight: Font.DemiBold
        color: Theme.text
    }
    Rectangle { x: 56; y: root.plotTop; width: 504; height: 1; color: Theme.line }
    Text { x: 0; width: 50; y: root.plotTop - 8; horizontalAlignment: Text.AlignRight
        text: Fmt.number(root.max, Inbox.language); font.pixelSize: 11; color: Theme.muted }
    Rectangle { x: 56; y: root.plotBottom; width: 504; height: 1; color: Theme.muted }

    Repeater {
        model: root.chartData.values
        Item {
            id: bar
            required property int index
            required property int modelData
            x: 56 + index * 42; width: 42
            readonly property real h: root.max > 0 ? (root.plotBottom - root.plotTop) * modelData / root.max : 0
            Rectangle { x: 7; y: root.plotBottom - bar.h; width: 28; height: bar.h; radius: 3; color: Theme.accent }
            Text { x: 0; width: 42; horizontalAlignment: Text.AlignHCenter; y: root.plotBottom - bar.h - 18
                text: Fmt.number(bar.modelData, Inbox.language); font.pixelSize: 11; color: Theme.text }
            Text { x: 0; width: 42; horizontalAlignment: Text.AlignHCenter; y: root.plotBottom + 6
                text: Fmt.week(root.chartData.months[bar.index], root.chartData.days[bar.index], Inbox.language)
                font.pixelSize: 11; color: Theme.muted }
        }
    }

    Column {
        x: 20; y: 380; spacing: 8
        Text { font.pixelSize: 13; color: Theme.text
            text: qsTr("Open") + ": " + Fmt.number(root.stats.open, Inbox.language) + " · "
                + qsTr("Closed") + ": " + Fmt.number(root.stats.closed, Inbox.language) }
        Text { font.pixelSize: 13; color: Theme.text
            text: [0, 1, 2, 3].map(p => Fmt.priority(p) + ": " + Fmt.number(root.stats["p" + p], Inbox.language)).join(" · ") }
    }
}
