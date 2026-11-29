import Ljos.Ui
import Ljos.Core
import Ljos.Controls

// A mail reader over a directory of .eml files (SPEC.md): folders, a
// virtualised list of conversations searched as you type, the message as
// its author's HTML or as plain text, attachments, a reply composer that
// checks what is typed, settings, two themes and two languages. The
// layout is pinned in logical pixels (SPEC §2), so one script clicks the
// same control in every toolkit it is written in.
Rectangle {
    id: root
    width: 1280
    height: 800
    fill: Theme.canvas

    Store {
        id: store
        objectName: "store"
    }

    TopBar {
        id: top
        x: 0
        y: 0
        width: root.width
        height: 56
        store: store
        onDown: list.focusFirst()
    }

    Sidebar {
        id: side
        x: 0
        y: 56
        width: 220
        height: root.height - 56
        store: store
        onOpenSettings: settings.open()
    }

    MessageList {
        id: list
        x: 220
        y: 56
        width: 480
        height: root.height - 56
        store: store
    }

    Reader {
        id: reader
        x: 700
        y: 56
        width: root.width - 700
        height: root.height - 56
        store: store
        // Composing cross-fades the pane with the composer, 180 ms.
        opacity: store.composing ? 0 : 1
        visible: reader.opacity > 0
        onBack: list.focusList()

        Behavior on opacity {
            NumberAnimation { duration: 180; easing.type: Easing.OutCubic }
        }
    }

    Composer {
        id: composer
        x: 700
        y: 56
        width: root.width - 700
        height: root.height - 56
        store: store
        shown: store.composing
    }

    Rectangle {
        x: 220
        y: 0
        width: 1
        height: root.height
        fill: Theme.border
    }

    Rectangle {
        x: 700
        y: 56
        width: 1
        height: root.height - 56
        fill: Theme.border
    }

    Rectangle {
        x: 0
        y: 56
        width: root.width
        height: 1
        fill: Theme.border
    }

    Preview {
        x: 0
        y: 0
        width: root.width
        height: root.height
        store: store
    }

    SettingsDialog {
        id: settings
        store: store
        onClosed: side.focusSettings()
    }
}
