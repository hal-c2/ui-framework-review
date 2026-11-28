pragma Singleton
import QtQuick
import inbox_qtbridge

// The one theme definition. Every colour in the app comes from here; the
// window's palette is filled from it too, so Qt Quick Controls follow.
QtObject {
    readonly property bool dark: Inbox.dark
    readonly property color bg: dark ? "#101215" : "#f7f8fa"
    readonly property color chrome: dark ? "#181b20" : "#eef0f3"
    readonly property color field: dark ? "#1b1f25" : "#ffffff"
    readonly property color text: dark ? "#e8eaed" : "#1d2229"
    readonly property color muted: dark ? "#a3acb8" : "#566070"
    readonly property color border: dark ? "#4a525d" : "#8a93a0"
    readonly property color line: dark ? "#2b3038" : "#d5d9df"
    readonly property color accent: "#0a6ea8"
    readonly property color accentFg: "#ffffff"
    readonly property color accentText: dark ? "#6cb9ea" : "#0a6ea8"
    readonly property color selection: dark ? "#1d3a4d" : "#d3e4ef"
    readonly property color hover: dark ? "#232830" : "#e4e8ed"
    readonly property color chip: dark ? "#2a2f37" : "#e3e6ea"
    readonly property color error: dark ? "#ff8a80" : "#b3261e"
    readonly property color scrim: dark ? "#a0000000" : "#60000000"
    readonly property color star: dark ? "#f5b021" : "#a56a00"
    readonly property var priorityColors: dark ? ["#ff6b60", "#f09a3e", "#4aa8e0", "#8e96a1"]
                                                : ["#d93025", "#c25e00", "#0a6ea8", "#6b7480"]
    readonly property int radius: 6
}
