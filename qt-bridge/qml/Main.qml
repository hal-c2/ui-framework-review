import QtQuick
import QtQuick.Controls
import inbox_qtbridge

ApplicationWindow {
    id: win
    width: 1280
    height: 800
    visible: true
    title: qsTr("Inbox")
    color: Theme.bg

    // The Rust side cannot watch QStyleHints without C++, so the system's scheme is pushed in.
    Binding { target: Inbox; property: "systemDark"; value: Application.styleHints.colorScheme === Qt.ColorScheme.Dark }
    // Qt Bridge binds no translator: the engine loads i18n/qml_<lang>.qm next to Main.qml whenever Qt.uiLanguage changes.
    Component.onCompleted: Qt.uiLanguage = Inbox.language
    Connections { target: Inbox; function onLanguageChanged() { Qt.uiLanguage = Inbox.language } }

    palette {
        window: Theme.bg
        windowText: Theme.text
        base: Theme.field
        text: Theme.text
        button: Theme.field
        buttonText: Theme.text
        highlight: Theme.accent
        highlightedText: Theme.accentFg
        placeholderText: Theme.muted
        mid: Theme.border
        midlight: Theme.line
        light: Theme.hover
        dark: Theme.border
        shadow: Theme.border
        brightText: Theme.accentFg
        toolTipBase: Theme.field
        toolTipText: Theme.text
    }

    // Declared in tab order: search, sort, new, theme, sidebar, list, detail.
    TopBar {
        id: top
        x: 220; width: parent.width - 220; height: 56
        onFocusList: list.focusList()
    }
    SideBar { id: side; width: 220; height: parent.height }
    ListPane { id: list; x: 220; y: 56; width: 480; height: parent.height - 56 }
    DetailPane { id: detail; x: 700; y: 56; width: parent.width - 700; height: parent.height - 56 }

    Rectangle { x: 220; y: 56; width: 1; height: parent.height - 56; color: Theme.line }
    Rectangle { x: 700; y: 56; width: 1; height: parent.height - 56; color: Theme.line }

    SettingsDialog { id: settings; onClosed: side.settingsButton.forceActiveFocus() }
    Connections { target: side; function onOpenSettings() { settings.open() } }
}
