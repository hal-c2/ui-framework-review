import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import Ljos.Design
import Inbox

// A mail reader over a directory of .eml files (SPEC.md): folders, a
// virtualised list of conversations searched as you type, the message as
// its author's HTML or as plain text, attachments, a reply composer that
// checks what is typed, settings, two themes and two languages. It fills
// whatever it is put in: the top bar spans it, the sidebar and the list
// keep their widths and the message pane takes the rest. At 1280 × 800,
// the size it asks for and the size every measured run is made at, each
// control is where SPEC §2 places it, so one script clicks the same
// control in every toolkit it is written in.
Rectangle {
    id: root
    // A window gives the root its size; a page puts it in an item the
    // page's size, its parent. With neither it is 1280 × 800.
    width: root.parent !== null ? root.parent.width : 1280
    height: root.parent !== null ? root.parent.height : 800
    fill: Theme.canvas
    clip: true

    // The store is native (Rust); the window hands it what only the
    // window knows: the system's colour scheme, the language, reduced
    // motion. It says back whether the look is dark.
    Store {
        id: store
        objectName: "store"
        systemDark: App.hints.colorScheme === ColorScheme.Dark
        lang: App.language
        reduced: Motion.reduced
        onDarkChanged: Colors.dark = store.dark
        Component.onCompleted: Colors.dark = store.dark
    }

    // DECISION: below 924 × 480 the panes stop shrinking and what does not
    // fit is cut at the right and the bottom: 220 for the folders, 360 for
    // the list, 344 for the message pane with its toolbar drawn as icons.
    // From 1280 wide the list keeps 480; below it the list gives up its
    // width first, down to 360, and then the message pane does.
    Item {
        id: frame
        width: Math.max(root.width, 924)
        height: Math.max(root.height, 480)

        TopBar {
            id: top
            anchors.left: frame.left
            anchors.right: frame.right
            anchors.top: frame.top
            height: 56
            store: store
            onDown: list.focusFirst()
        }

        Sidebar {
            id: side
            anchors.left: frame.left
            anchors.top: top.bottom
            anchors.bottom: frame.bottom
            width: 220
            store: store
            onOpenSettings: settings.open()
        }

        MessageList {
            id: list
            anchors.left: side.right
            anchors.top: top.bottom
            anchors.bottom: frame.bottom
            width: Math.max(360, Math.min(480, frame.width - 800))
            store: store
        }

        Reader {
            id: reader
            anchors.left: list.right
            anchors.right: frame.right
            anchors.top: top.bottom
            anchors.bottom: frame.bottom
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
            anchors.fill: reader
            store: store
            shown: store.composing
        }

        Rectangle {
            anchors.left: side.right
            anchors.top: frame.top
            anchors.bottom: frame.bottom
            width: 1
            fill: Theme.border
        }

        Rectangle {
            anchors.left: list.right
            anchors.top: top.bottom
            anchors.bottom: frame.bottom
            width: 1
            fill: Theme.border
        }

        Rectangle {
            anchors.left: frame.left
            anchors.right: frame.right
            anchors.top: top.bottom
            height: 1
            fill: Theme.border
        }
    }

    Preview {
        anchors.fill: root
        store: store
    }

    // In the middle of the window, at 1280 × 800 SPEC §2's x 400–880,
    // y 220–580.
    SettingsDialog {
        id: settings
        x: Math.round((root.width - settings.width) / 2)
        y: Math.round((root.height - settings.height) / 2)
        store: store
        onClosed: side.focusSettings()
    }
}
