import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import Inbox

// The bar across the top: the app's name, the search and the theme.
Rectangle {
    id: bar
    // Down in the search moves on to the list's first row.
    signal down()
    required property Store store
    fill: Theme.surface

    Text {
        x: 16
        y: 0
        width: 188
        height: 56
        verticalAlignment: Text.AlignVCenter
        text: t`Mail`
        color: Theme.text
        font.size: 17
        font.weight: Font.DemiBold
        elide: Text.ElideRight
    }

    TextField {
        id: search
        objectName: "search"
        x: 236
        y: 12
        width: 400
        height: 32
        leftPadding: 32
        placeholderText: t`Search mail`
        Accessible.name: t`Search mail`
        onTextChanged: bar.store.query = search.text
        Keys.onPressed: (event: KeyEvent) => {
            let handled = true
            match (event) {
                when { key: Key.Escape }: search.text = "";
                when { key: Key.Down }: bar.down();
                default: handled = false;
            }
            if (handled) {
                event.accepted = true
            }
        }
    }

    Glyph {
        x: 246
        y: 20
        name: "search"
    }

    ToolButton {
        objectName: "theme"
        x: bar.width - 54
        y: 12
        width: 32
        height: 32
        Accessible.name: bar.store.dark ? t`Light` : t`Dark`
        onClicked: bar.store.look = bar.store.dark ? "light" : "dark"

        Glyph {
            anchors.centerIn: parent
            name: bar.store.dark ? "sun" : "moon"
            color: Theme.text
        }
    }
}
