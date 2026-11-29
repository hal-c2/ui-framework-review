import Ljos.Ui
import Ljos.Core
import Ljos.Controls

// A toolbar button: a 16 px glyph, then its words if it has any.
Button {
    id: button
    property string glyph: ""
    property bool glyphFilled: false
    property color glyphColor: Theme.text

    subtle: true
    height: 32
    leftPadding: button.text !== "" ? 30 : 8
    rightPadding: button.text !== "" ? 10 : 8

    Glyph {
        x: button.text !== "" ? 10 : (button.width - 16) / 2
        anchors.verticalCenter: parent.verticalCenter
        name: button.glyph
        filled: button.glyphFilled
        color: button.enabled ? button.glyphColor : Theme.textMuted
    }
}
