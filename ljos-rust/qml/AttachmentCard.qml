import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import Inbox

// One attachment, 160 × 72 (SPEC §4): a 48 px preview decoded from the
// part for an image, a file-type icon otherwise, then the name (elided in
// the middle only if it must be), the type and the size. An image opens
// the preview; any other part offers Open and Save.
Rectangle {
    id: card
    required property int index
    required property string name
    required property string mime
    required property real size
    required property bool image
    required property string url
    required property string icon
    required property int part
    required property Store store

    width: 160
    height: 72
    radius: Theme.radiusMedium
    fill: hover.hovered && card.image ? Theme.surfaceOverlay : Theme.surfaceRaised
    border.width: card.activeFocus ? 2 : 1
    border.color: card.activeFocus ? Theme.focus : Theme.border
    activeFocusOnTab: card.image
    Accessible.role: card.image ? Accessible.Button : Accessible.Grouping
    Accessible.name: card.name
    Accessible.description: `${View.typeText(card.mime)}, ${View.sizeText(card.size)}`
    Keys.onPressed: (event: KeyEvent) => {
        if (card.image && (event.key === Key.Return || event.key === Key.Enter || event.key === Key.Space)) {
            card.preview()
            event.accepted = true
        }
    }

    function preview(): void {
        card.store.previewName = card.name
        card.store.previewUrl = card.url
        card.store.previewing = true
    }

    Rectangle {
        x: 12
        y: 12
        width: 48
        height: 48
        radius: Theme.radius
        fill: Theme.surface
        clip: true

        Image {
            anchors.fill: parent
            visible: card.image
            source: card.url
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            Accessible.ignored: true
        }

        Glyph {
            anchors.centerIn: parent
            visible: !card.image
            name: card.icon === "file" ? "file" : `file-${card.icon}`
            color: Theme.textMuted
        }
    }

    Text {
        x: 68
        y: 9
        width: 84
        text: card.name
        color: Theme.text
        font.size: 12
        font.weight: Font.DemiBold
        elide: Text.ElideMiddle
        maximumLineCount: 1
    }

    Text {
        x: 68
        y: 27
        width: 84
        text: `${View.typeText(card.mime)} · ${View.sizeText(card.size)}`
        color: Theme.textMuted
        font.size: 11
        elide: Text.ElideRight
        maximumLineCount: 1
    }

    TextButton {
        id: openButton
        x: 68
        y: 47
        visible: !card.image
        text: t`Open`
        onClicked: {
            const url = `${card.store.saveAttachment(card.part)}`
            if (url !== "") {
                App.openUrlExternally(url)
            }
        }
    }

    TextButton {
        x: openButton.x + openButton.width + 12
        y: 47
        visible: !card.image
        text: t`Save`
        onClicked: card.store.saveAttachment(card.part)
    }

    Hover {
        id: hover
    }

    Tap {
        enabled: card.image
        onTapped: card.preview()
    }
}
