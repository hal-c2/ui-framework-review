import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import "logic/view.lts" as View

// One attachment, 160 × 72 (SPEC §4): a 48 px preview decoded from the
// part for an image, a file-type icon otherwise, then the name (elided in
// the middle only if it must be), the type and the size. An image opens
// the preview; any other part offers Open and Save.
Rectangle {
    id: card
    required property View.Card modelData
    required property int index
    required property Store store

    width: 160
    height: 72
    radius: Theme.radiusMedium
    fill: hover.hovered && card.modelData.image ? Theme.surfaceOverlay : Theme.surfaceRaised
    border.width: card.activeFocus ? 2 : 1
    border.color: card.activeFocus ? Theme.focus : Theme.border
    activeFocusOnTab: card.modelData.image
    Accessible.role: card.modelData.image ? Accessible.Button : Accessible.Grouping
    Accessible.name: card.modelData.name
    Accessible.description: `${View.typeText(card.modelData)}, ${View.sizeText(card.modelData.size)}`
    Keys.onPressed: (event: KeyEvent) => {
        if (card.modelData.image && (event.key === Key.Return || event.key === Key.Enter || event.key === Key.Space)) {
            card.preview()
            event.accepted = true
        }
    }

    function preview(): void {
        card.store.preview = card.modelData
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
            visible: card.modelData.image
            source: card.modelData.url
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            Accessible.ignored: true
        }

        Glyph {
            anchors.centerIn: parent
            visible: !card.modelData.image
            name: card.modelData.icon === "file" ? "file" : `file-${card.modelData.icon}`
            color: Theme.textMuted
        }
    }

    Text {
        x: 68
        y: 9
        width: 84
        text: card.modelData.name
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
        text: `${View.typeText(card.modelData)} · ${View.sizeText(card.modelData.size)}`
        color: Theme.textMuted
        font.size: 11
        elide: Text.ElideRight
        maximumLineCount: 1
    }

    TextButton {
        id: openButton
        x: 68
        y: 47
        visible: !card.modelData.image
        text: t`Open`
        onClicked: card.store.openAttachment(card.modelData)
    }

    TextButton {
        x: openButton.x + openButton.width + 12
        y: 47
        visible: !card.modelData.image
        text: t`Save`
        onClicked: card.store.saveAttachment(card.modelData, (url: string) => {})
    }

    Hover {
        id: hover
    }

    Tap {
        enabled: card.modelData.image
        onTapped: card.preview()
    }
}
