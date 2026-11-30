import Ljos.Ui
import Ljos.Core
import Ljos.Controls

// A small link-coloured action inside an attachment card (Open, Save).
Text {
    id: button
    signal clicked()

    color: hover.hovered ? Theme.accent : Theme.link
    font.size: 12
    font.weight: Font.DemiBold
    activeFocusOnTab: true
    Accessible.role: Accessible.Button
    Accessible.name: button.text
    Keys.onPressed: (event: KeyEvent) => {
        if (event.key === Key.Return || event.key === Key.Enter || event.key === Key.Space) {
            button.clicked()
            event.accepted = true
        }
    }

    Rectangle {
        x: -2
        y: -1
        width: button.width + 4
        height: button.height + 2
        fill: "transparent"
        radius: 3
        border.width: button.activeFocus ? 2 : 0
        border.color: Theme.focus
    }

    Hover {
        id: hover
    }

    Tap {
        onTapped: button.clicked()
    }
}
