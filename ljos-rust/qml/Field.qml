import Ljos.Ui
import Ljos.Core
import Ljos.Controls

// One line of the composer: its label inside the field at the left, and
// the field's error under it in the error colour.
Item {
    id: line
    property string label: ""
    property string error: ""
    property alias text: input.text
    property alias input: input

    height: 36

    TextField {
        id: input
        x: 0
        y: 0
        width: line.width
        height: 36
        leftPadding: 76
        Accessible.name: line.label
        Accessible.description: line.error
    }

    Text {
        x: 12
        y: 0
        width: 60
        height: 36
        verticalAlignment: Text.AlignVCenter
        text: line.label
        color: Theme.textMuted
        font.size: 13
        elide: Text.ElideRight
        Accessible.ignored: true
    }

    Text {
        x: 2
        y: 38
        width: line.width - 4
        visible: line.error !== ""
        text: line.error
        color: Theme.errorForeground
        font.size: 12
        elide: Text.ElideRight
        maximumLineCount: 1
        Accessible.role: Accessible.AlertMessage
        Accessible.name: line.error
    }
}
