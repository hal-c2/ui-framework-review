import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import Ljos.Layout
import "logic/view.lts" as View

// A message as plain text (SPEC §4): paragraphs wrapped at the pane's
// width, 14 px, 1.45 line height; quoted ones muted with a bar per level;
// links clickable. A paragraph that starts right to left is laid out so:
// Text takes its direction from its first strong letter.
Column {
    id: body
    property list<View.Para> paras: []
    spacing: 10

    Repeater {
        model: body.paras
        delegate: Item {
            id: para
            required property View.Para modelData
            width: body.width
            height: words.height

            Repeater {
                model: para.modelData.level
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
                x: para.modelData.level * 12 + (para.modelData.level > 0 ? 6 : 0)
                width: para.width - words.x
                text: para.modelData.text
                format: Text.StyledText
                wrap: Text.Wrap
                color: para.modelData.level > 0 ? Theme.textMuted : Theme.text
                linkColor: Theme.link
                font.size: 14
                lineHeight: 1.45
                lineHeightMode: Text.ProportionalHeight
                onLinkActivated: (link: string) => App.openUrlExternally(link)
            }
        }
    }
}
