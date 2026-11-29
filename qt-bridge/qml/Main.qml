import QtQuick
import QtQuick.Controls.Basic
import Inbox

ApplicationWindow {
    id: window
    width: 1280
    height: 800
    visible: true
    title: qsTr("Mail")
    color: Theme.bg
    palette.window: Theme.bg
    palette.windowText: Theme.text
    palette.base: Theme.field
    palette.text: Theme.text
    palette.button: Theme.chrome
    palette.buttonText: Theme.text
    palette.highlight: Theme.accent
    palette.highlightedText: Theme.accentFg
    palette.placeholderText: Theme.muted
    palette.mid: Theme.line
    palette.dark: Theme.border

    property bool composing: false

    // Qt Bridge has no translator API: the engine loads i18n/qml_<lang>.qm
    // next to this file when Qt.uiLanguage changes, and retranslates.
    Component.onCompleted: Qt.uiLanguage = Mail.language
    Connections {
        target: Mail
        function onLanguageChanged() { Qt.uiLanguage = Mail.language }
    }

    function reply() {
        if (Mail.hasOpen) composing = true
    }

    // Tab order (SPEC §3): search, theme, folders, list, toolbar, message, attachments.
    TopBar {
        id: topBar
        x: 220
        width: 1060
        height: 56
        onDownPressed: {
            list.forceActiveFocus()
            Mail.select(0)
        }
    }
    SideBar {
        id: sideBar
        width: 220
        height: 800
        onSettingsRequested: settings.open()
    }
    ConversationList {
        id: list
        x: 220
        y: 56
        width: 480
        height: 744
        onReplyRequested: window.reply()
    }
    MessageView {
        id: messageView
        x: 700
        y: 56
        width: 580
        height: 744
        visible: opacity > 0
        opacity: window.composing ? 0 : 1
        enabled: !window.composing
        Behavior on opacity { NumberAnimation { duration: 180 } }
        onReplyRequested: window.reply()
        onEscapePressed: list.forceActiveFocus()
        onPreviewRequested: (url, name) => preview.show(url, name)
    }
    Composer {
        id: composer
        x: 700
        y: 56
        width: 580
        height: 744
        shown: window.composing
        onDone: {
            window.composing = false
            list.forceActiveFocus()
        }
    }

    Rectangle { x: 220; width: 1; height: 800; color: Theme.line }
    Rectangle { x: 700; y: 56; width: 1; height: 744; color: Theme.line }
    Rectangle { x: 220; y: 56; width: 1060; height: 1; color: Theme.line }

    SettingsDialog {
        id: settings
        onClosed: sideBar.focusSettings()
    }
    ImagePreview {
        id: preview
    }
}
