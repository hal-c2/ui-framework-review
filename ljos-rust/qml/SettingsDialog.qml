import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import Inbox

// Settings (SPEC §6): a modal dialog, 480 × 360 in the middle of the
// window (Main.qml places it), with Language, Theme and Reduce motion. Ljós's Dialog dims the
// window and keeps input from it, Escape closes it, and focus goes into it.
// Its own style fades it in and drops it at once; SPEC §7 has it scale
// 0.96 → 1 and fade both ways in 150 ms, so it is given both transitions.
Dialog {
    id: dialog
    required property Store store

    width: 480
    height: 360
    modal: true
    focus: true
    padding: 0
    topPadding: 0
    closePolicy: Popup.CloseOnEscape
    Accessible.role: Accessible.Dialog
    Accessible.name: t`Settings`

    enter: Transition {
        ParallelAnimation {
            NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 150; easing.type: Easing.OutCubic }
            NumberAnimation { property: "scale"; from: dialog.store.reduced ? 1 : 0.96; to: 1; duration: dialog.store.reduced ? 0 : 150; easing.type: Easing.OutCubic }
        }
    }
    exit: Transition {
        ParallelAnimation {
            NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 150; easing.type: Easing.InCubic }
            NumberAnimation { property: "scale"; from: 1; to: dialog.store.reduced ? 1 : 0.96; duration: dialog.store.reduced ? 0 : 150; easing.type: Easing.InCubic }
        }
    }

    onOpened: english.checked ? english.forceActiveFocus() : japanese.forceActiveFocus()

    Item {
        width: 480
        height: 360

        Text {
            x: 20
            y: 16
            text: t`Settings`
            color: Theme.text
            font.size: 17
            font.weight: Font.DemiBold
            Accessible.role: Accessible.Heading
            Accessible.name: text
        }

        Text {
            x: 20
            y: 60
            text: t`Language`
            color: Theme.textMuted
            font.size: 12
            font.weight: Font.DemiBold
        }

        ButtonGroup {
            id: languages
        }

        RadioButton {
            id: english
            objectName: "english"
            x: 20
            y: 84
            width: 80
            height: 24
            text: "English"
            ButtonGroup.group: languages
            checked: !dialog.store.lang.startsWith("ja")
            onClicked: App.language = "en"
        }

        RadioButton {
            id: japanese
            objectName: "japanese"
            x: 120
            y: 84
            width: 80
            height: 24
            text: "日本語"
            ButtonGroup.group: languages
            checked: dialog.store.lang.startsWith("ja")
            onClicked: App.language = "ja"
        }

        Text {
            x: 20
            y: 132
            text: t`Theme`
            color: Theme.textMuted
            font.size: 12
            font.weight: Font.DemiBold
        }

        ButtonGroup {
            id: looks
        }

        RadioButton {
            objectName: "light"
            x: 20
            y: 152
            height: 24
            text: t`Light`
            ButtonGroup.group: looks
            checked: dialog.store.look === "light"
            onClicked: dialog.store.look = "light"
        }

        RadioButton {
            objectName: "dark"
            x: 120
            y: 152
            height: 24
            text: t`Dark`
            ButtonGroup.group: looks
            checked: dialog.store.look === "dark"
            onClicked: dialog.store.look = "dark"
        }

        RadioButton {
            objectName: "system"
            x: 220
            y: 152
            height: 24
            text: t`System`
            ButtonGroup.group: looks
            checked: dialog.store.look === "system"
            onClicked: dialog.store.look = "system"
        }

        CheckBox {
            objectName: "reduceMotion"
            x: 20
            y: 228
            height: 24
            text: t`Reduce motion`
            checked: dialog.store.reduced
            onClicked: dialog.store.reduced = checked
        }

        Button {
            objectName: "close"
            x: 370
            y: 312
            width: 100
            height: 32
            text: t`Close`
            onClicked: dialog.close()
        }
    }
}
