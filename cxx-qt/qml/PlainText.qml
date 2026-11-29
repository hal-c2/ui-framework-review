import QtQuick
import Inbox

// The body text as wrapped plain text: 14 px, 1.45 line height, a muted bar per quote
// level, links clickable, each paragraph in its own direction (SPEC §4).
Column {
    id: plain
    property var blocks: []
    Repeater {
        model: plain.blocks
        Item {
            id: block
            required property var modelData
            width: plain.width
            height: line.height
            Repeater {
                model: block.modelData.level
                Rectangle {
                    required property int index
                    x: index * 10
                    width: 2
                    height: block.height
                    color: Theme.line
                }
            }
            Text {
                id: line
                x: block.modelData.level * 10 + (block.modelData.level ? 4 : 0)
                width: parent.width - x
                text: block.modelData.text.length ? block.modelData.text : " "
                textFormat: Text.StyledText
                wrapMode: Text.Wrap
                font.pixelSize: 14
                lineHeightMode: Text.ProportionalHeight
                lineHeight: 1.45
                color: block.modelData.level ? Theme.muted : Theme.text
                linkColor: Theme.accentText
                onLinkActivated: link => Mail.openLink(link)
                Accessible.role: Accessible.StaticText
                Accessible.name: block.modelData.plain
                HoverHandler {
                    cursorShape: line.hoveredLink ? Qt.PointingHandCursor : Qt.ArrowCursor
                }
            }
        }
    }
}
