import QtQuick
import QtQuick.Controls
import inbox_qtbridge

// A modal dialog at the pinned 480 x 360. Controls sit at fixed positions so
// the scripted session's clicks land on the same ones in every toolkit.
Dialog {
    id: dlg
    modal: true
    anchors.centerIn: Overlay.overlay
    width: 480; height: 360
    padding: 0
    title: qsTr("Settings")
    closePolicy: Popup.CloseOnEscape
    focus: true
    // The pinned layout has no title bar of its own: the heading is in the content.
    header: Item { implicitHeight: 0 }

    // The dialog scales 0.96 -> 1 and fades in 150 ms; reduced motion drops the scale.
    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 150 }
        NumberAnimation { property: "scale"; from: Inbox.reduceMotion ? 1 : 0.96; to: 1; duration: 150 }
    }
    exit: Transition {
        NumberAnimation { property: "opacity"; to: 0; duration: 150 }
        NumberAnimation { property: "scale"; to: Inbox.reduceMotion ? 1 : 0.96; duration: 150 }
    }
    Overlay.modal: Rectangle { color: Theme.scrim; Behavior on opacity { NumberAnimation { duration: 150 } } }

    background: Rectangle { radius: 10; color: Theme.chrome; border.color: Theme.line }

    contentItem: Item {
        Text { x: 24; y: 22; text: qsTr("Settings"); font.pixelSize: 17; font.weight: Font.DemiBold; color: Theme.text
            Accessible.role: Accessible.Heading }

        Text { x: 24; y: 60; text: qsTr("Language"); font.pixelSize: 12; font.weight: Font.DemiBold; color: Theme.muted }
        ButtonGroup { id: langGroup }
        RadioButton { x: 24; y: 80; width: 104; height: 32; text: "English"; ButtonGroup.group: langGroup
            checked: Inbox.language === "en"; onClicked: Inbox.language = "en" }
        RadioButton { x: 134; y: 80; width: 100; height: 32; text: "日本語"; ButtonGroup.group: langGroup
            checked: Inbox.language === "ja"; onClicked: Inbox.language = "ja" }

        Text { x: 24; y: 132; text: qsTr("Theme"); font.pixelSize: 12; font.weight: Font.DemiBold; color: Theme.muted }
        ButtonGroup { id: themeGroup }
        RadioButton { x: 24; y: 152; width: 100; height: 32; text: qsTr("Light"); ButtonGroup.group: themeGroup
            checked: Inbox.themeMode === 0; onClicked: Inbox.themeMode = 0 }
        RadioButton { x: 134; y: 152; width: 100; height: 32; text: qsTr("Dark"); ButtonGroup.group: themeGroup
            checked: Inbox.themeMode === 1; onClicked: Inbox.themeMode = 1 }
        RadioButton { x: 244; y: 152; width: 110; height: 32; text: qsTr("System"); ButtonGroup.group: themeGroup
            checked: Inbox.themeMode === 2; onClicked: Inbox.themeMode = 2 }

        CheckBox { x: 24; y: 224; width: 200; height: 32; text: qsTr("Reduce motion")
            checked: Inbox.reduceMotion; onToggled: Inbox.reduceMotion = checked }

        Button { x: 370; y: 312; width: 100; height: 32; text: qsTr("Close"); onClicked: dlg.close() }
    }
}
