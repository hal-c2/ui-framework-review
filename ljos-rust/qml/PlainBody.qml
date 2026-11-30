import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import Ljos.Layout
import Inbox

// A message as plain text (SPEC §4): paragraphs wrapped at the pane's
// width, 14 px, 1.45 line height; quoted ones muted with a bar per level;
// links clickable. A paragraph that starts right to left is laid out so:
// Text takes its direction from its first strong letter.
Column {
    id: body
    property string text: ""
    spacing: 10

    Paragraphs {
        id: paras
        text: body.text
    }

    Repeater {
        model: paras
        delegate: Item {
            id: para
            required property int level
            required property string text
            width: body.width
            height: words.height

            Repeater {
                model: para.level
                delegate: Rectangle {
                    required property int index
                    x: index * 12
                    y: 0
                    width: 3
                    height: para.height
                    radius: 1
                    fill: Theme.border
                }
            }

            Text {
                id: words
                x: para.level * 12 + (para.level > 0 ? 6 : 0)
                width: para.width - words.x
                text: para.text
                format: Text.StyledText
                wrap: Text.Wrap
                color: para.level > 0 ? Theme.textMuted : Theme.text
                linkColor: Theme.link
                font.size: 14
                lineHeight: 1.45
                lineHeightMode: Text.ProportionalHeight
                onLinkActivated: (link: string) => App.openUrlExternally(link)
            }
        }
    }
}
