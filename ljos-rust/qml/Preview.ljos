import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import Inbox

// An image attachment over the window (SPEC §4, §7): the scrim fades in,
// the image, fit in 80 % of the window, scales 0.96 → 1 and fades, 150 ms;
// with reduced motion it only fades. Escape or a click closes it.
Item {
    id: preview
    required property Store store
    readonly property bool shown: preview.store.previewing

    opacity: preview.shown ? 1 : 0
    visible: preview.opacity > 0
    focus: preview.shown
    Accessible.role: Accessible.Dialog
    Accessible.name: preview.store.previewName

    Behavior on opacity {
        NumberAnimation { duration: 150; easing.type: Easing.OutCubic }
    }

    onShownChanged: {
        if (preview.shown) {
            preview.forceActiveFocus()
        }
    }

    Keys.onPressed: (event: KeyEvent) => {
        if (event is { key: Key.Escape }) {
            preview.store.previewing = false
            event.accepted = true
        }
    }

    Rectangle {
        anchors.fill: parent
        fill: Theme.surfaceOverlay
        opacity: 0.85
    }

    Image {
        id: picture
        anchors.centerIn: parent
        width: preview.width * 0.8
        height: preview.height * 0.8
        source: preview.store.previewUrl
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        scale: preview.shown || preview.store.reduced ? 1 : 0.96
        Accessible.role: Accessible.Graphic
        Accessible.name: preview.store.previewName

        Behavior on scale {
            enabled: !preview.store.reduced
            NumberAnimation { duration: 150; easing.type: Easing.OutCubic }
        }
    }

    Tap {
        onTapped: preview.store.previewing = false
    }
}
