pragma Singleton
import QtQuick
import Inbox

// The one theme definition (SPEC §6): every colour in the app comes from here.
QtObject {
    // 0 light, 1 dark, 2 the system's
    property int mode: 2
    readonly property bool dark: mode === 2 ? Application.styleHints.colorScheme === Qt.ColorScheme.Dark : mode === 1
    // Initially the system's setting; the settings dialog's checkbox then decides. Qt 6.11 has
    // neither motionPreference nor Qt.MotionPreference: there it starts off, without an error.
    property bool reduceMotion: {
        const hints = Application.styleHints.accessibility
        return Qt.MotionPreference !== undefined && !!hints
            && hints.motionPreference === Qt.MotionPreference.ReducedMotion
    }

    readonly property color bg: dark ? "#101215" : "#ffffff"
    readonly property color chrome: dark ? "#181b20" : "#f3f4f6"
    readonly property color field: dark ? "#1b1f25" : "#ffffff"
    readonly property color text: dark ? "#e8eaed" : "#1d2229"
    readonly property color muted: dark ? "#a3acb8" : "#566070"
    readonly property color border: dark ? "#4a525d" : "#8a93a0"
    readonly property color line: dark ? "#2b3038" : "#d5d9df"
    readonly property color accent: dark ? "#4aa8e0" : "#0a6ea8"
    readonly property color accentFg: dark ? "#0b1620" : "#ffffff"
    readonly property color accentText: dark ? "#6cb9ea" : "#0a6ea8"
    readonly property color selection: dark ? "#1d3a4d" : "#d3e4ef"
    readonly property color hover: dark ? "#20252c" : "#eceff3"
    readonly property color highlight: dark ? "#7a5a00" : "#fff0a0"
    readonly property color error: dark ? "#ff8a80" : "#b3261e"
    readonly property color scrim: dark ? "#a0000000" : "#60000000"
    readonly property color star: dark ? "#f5b021" : "#a56a00"
    readonly property color sheet: "#ffffff"
    readonly property color sheetText: "#1d2229"
    readonly property color sheetEdge: dark ? "#6b7480" : "#d5d9df"
    readonly property color blockedBar: dark ? "#2a2410" : "#fff8db"
    readonly property int radius: 6
    // Numbers and dates follow the UI language (SPEC §6), not the machine's.
    readonly property var locale: Qt.locale(Mail.language === "ja" ? "ja_JP" : "en_US")

    // The icons' hex colour for image://mail/icon/<name>/<rrggbb>.
    function hex(c) {
        const s = c.toString()
        return s.length === 9 ? s.slice(3) : s.slice(1)
    }
}
