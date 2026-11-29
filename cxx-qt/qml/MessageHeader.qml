import QtQuick
import Inbox

// Subject, From with the date at the right, then To and Cc (SPEC §4 "Header").
Item {
    id: header
    property var message
    clip: true

    function people(list) {
        if (!list || list.length === 0) return ""
        const shown = []
        let used = 0
        // One line holds about 70 characters at 13 px; the rest are counted.
        for (let i = 0; i < list.length; ++i) {
            if (shown.length && used + list[i].length > 64) break
            shown.push(list[i])
            used += list[i].length + 2
        }
        const rest = list.length - shown.length
        return shown.join(", ") + (rest > 0 ? " " + qsTr("+ %L1 more").arg(rest) : "")
    }

    Column {
        y: 8
        width: parent.width
        spacing: 2
        Text {
            width: parent.width
            text: header.message.subject || ""
            color: Theme.text
            font.pixelSize: 20
            font.weight: Font.DemiBold
            wrapMode: Text.Wrap
            maximumLineCount: 2
            elide: Text.ElideRight
            textFormat: Text.PlainText
        }
        Item {
            width: parent.width
            height: 20
            Text {
                width: parent.width - date.width - 12
                text: (header.message.fromName ? header.message.fromName + " " : "") + "<" + (header.message.fromAddress || "") + ">"
                color: Theme.text
                font.pixelSize: 13
                elide: Text.ElideRight
                textFormat: Text.PlainText
                anchors.verticalCenter: parent.verticalCenter
            }
            Text {
                id: date
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                text: header.message.date || ""
                color: Theme.muted
                font.pixelSize: 12
            }
        }
        Text {
            width: parent.width
            text: qsTr("To") + ": " + header.people(header.message.to)
            color: Theme.muted
            font.pixelSize: 13
            elide: Text.ElideRight
            textFormat: Text.PlainText
        }
        Text {
            width: parent.width
            visible: (header.message.cc || []).length > 0
            text: qsTr("Cc") + ": " + header.people(header.message.cc)
            color: Theme.muted
            font.pixelSize: 13
            elide: Text.ElideRight
            textFormat: Text.PlainText
        }
    }
}
