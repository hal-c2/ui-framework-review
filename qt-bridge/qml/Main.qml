import QtQuick
import QtQuick.Controls.Basic
import Inbox

ApplicationWindow {
    id: window
    // Opens at SPEC §2's 1280 × 800, the size of every measured run, and fills
    // whatever size it is given from there (SPEC §2, NOTES.md).
    width: 1280
    height: 800
    minimumWidth: 924
    minimumHeight: 480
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
    // Window first, rows after: the store is read on a thread from main(), and
    // Mail takes it once the window has swapped its first frame. The render
    // thread emits frameSwapped; QML runs the handler on this thread.
    Connections {
        id: firstFrame
        target: window
        function onFrameSwapped() {
            firstFrame.enabled = false
            Mail.start()
        }
    }
    Connections {
        target: Mail
        function onLanguageChanged() { Qt.uiLanguage = Mail.language }
        function onStoreFailed() { Qt.exit(1) }
    }

    function reply() {
        if (Mail.hasOpen) composing = true
    }

    // Tab order (SPEC §3): search, theme, folders, list, toolbar, message, attachments.
    TopBar {
        id: topBar
        anchors.left: sideBar.right
        anchors.right: parent.right
        height: 56
        onDownPressed: {
            list.forceActiveFocus()
            Mail.select(0)
        }
    }
    SideBar {
        id: sideBar
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        width: 220
        onSettingsRequested: settings.open()
    }
    ConversationList {
        id: list
        anchors.left: sideBar.right
        anchors.top: topBar.bottom
        anchors.bottom: parent.bottom
        // 480 from 1280 wide; narrower, the list gives way first, down to 360.
        width: Math.max(360, Math.min(480, window.width - 800))
        onReplyRequested: window.reply()
    }
    MessageView {
        id: messageView
        anchors.left: list.right
        anchors.right: parent.right
        anchors.top: topBar.bottom
        anchors.bottom: parent.bottom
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
        anchors.fill: messageView
        shown: window.composing
        onDone: {
            window.composing = false
            list.forceActiveFocus()
        }
    }

    Rectangle { anchors.left: sideBar.right; anchors.top: parent.top; anchors.bottom: parent.bottom; width: 1; color: Theme.line }
    Rectangle { anchors.left: list.right; anchors.top: topBar.bottom; anchors.bottom: parent.bottom; width: 1; color: Theme.line }
    Rectangle { anchors.left: sideBar.right; anchors.right: parent.right; anchors.top: topBar.bottom; height: 1; color: Theme.line }

    SettingsDialog {
        id: settings
        onClosed: sideBar.focusSettings()
    }
    ImagePreview {
        id: preview
    }
}
