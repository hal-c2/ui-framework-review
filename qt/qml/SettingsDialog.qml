import QtQuick
import QtQuick.Controls.Basic
import Inbox

// The modal settings dialog, 480 × 360 in the middle of the window: at 1280 × 800,
// x 400–880, y 220–580 (SPEC §2, §6).
Dialog {
    id: dialog
    parent: Overlay.overlay
    anchors.centerIn: Overlay.overlay
    width: 480
    height: 360
    modal: true
    dim: true
    padding: 0
    closePolicy: Popup.CloseOnEscape
    title: qsTr("Settings")
    Overlay.modal: Rectangle {
        color: Theme.scrim
        Behavior on opacity { NumberAnimation { duration: 150 } }
    }
    onOpened: english.checked ? english.forceActiveFocus() : japanese.forceActiveFocus()

    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 150 }
        NumberAnimation { property: "scale"; from: Theme.reduceMotion ? 1 : 0.96; to: 1; duration: 150; easing.type: Easing.OutCubic }
    }
    exit: Transition {
        NumberAnimation { property: "opacity"; to: 0; duration: 150 }
        NumberAnimation { property: "scale"; to: Theme.reduceMotion ? 1 : 0.96; duration: 150 }
    }

    header: Item {}
    footer: Item {}
    background: Rectangle {
        color: Theme.bg
        radius: 10
        border.color: Theme.line
    }

    component Heading: Text {
        x: 16
        color: Theme.muted
        font.pixelSize: 13
        font.weight: Font.DemiBold
    }
    component Choice: RadioButton {
        width: 96
        height: 32
        leftPadding: 4
        rightPadding: 4
        font.pixelSize: 14
        palette.windowText: Theme.text
        Accessible.name: text
    }

    // Role and name on the content: Qt refuses Accessible on a Dialog, which is not an Item.
    contentItem: Item {
        Accessible.role: Accessible.Dialog
        Accessible.name: dialog.title
        Text {
            x: 16
            y: 16
            text: dialog.title
            color: Theme.text
            font.pixelSize: 18
            font.weight: Font.DemiBold
        }

        Heading { y: 56; text: qsTr("Language") }
        ButtonGroup { id: languages }
        Choice { // window centre (460, 316)
            id: english
            x: 12
            y: 80
            text: "English"
            ButtonGroup.group: languages
            checked: Mail.language === "en"
            onToggled: if (checked) Mail.language = "en"
        }
        Choice { // window centre (560, 316)
            id: japanese
            x: 112
            y: 80
            text: "日本語"
            ButtonGroup.group: languages
            checked: Mail.language === "ja"
            onToggled: if (checked) Mail.language = "ja"
        }

        Heading { y: 128; text: qsTr("Theme") }
        ButtonGroup { id: themes }
        Repeater {
            model: [qsTr("Light"), qsTr("Dark"), qsTr("System")]
            Choice {
                required property int index
                required property string modelData
                x: 12 + 124 * index
                y: 152
                width: 120
                text: modelData
                ButtonGroup.group: themes
                checked: Theme.mode === index
                onToggled: if (checked) Theme.mode = index
            }
        }

        CheckBox { // window centre (470, 460)
            x: 16
            y: 224
            height: 32
            text: qsTr("Reduce motion")
            font.pixelSize: 14
            palette.windowText: Theme.text
            checked: Theme.reduceMotion
            onToggled: Theme.reduceMotion = checked
            Accessible.name: text
        }

        Button { // window centre (820, 548)
            x: 376
            y: 312
            width: 88
            height: 32
            text: qsTr("Close")
            onClicked: dialog.close()
        }
    }
}
