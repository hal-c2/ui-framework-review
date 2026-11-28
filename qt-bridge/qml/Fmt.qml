pragma Singleton
import QtQuick
import inbox_qtbridge

// Numbers, dates and relative times for the current locale. "Now" is the
// fixture's NOW, never the clock, so every run shows the same thing.
QtObject {
    readonly property real now: Date.UTC(2026, 10, 27, 12, 0, 0) / 1000

    // Qt Bridge cannot set the default QLocale, so the language names the locale.
    function loc(lang) { return Qt.locale(lang === "ja" ? "ja_JP" : "en_US") }

    // `lang` is only there so a binding that passes Inbox.language re-evaluates on a switch.
    function number(n, lang) { return Number(n).toLocaleString(loc(lang), "f", 0) }

    function count(n, lang) {
        return n === 1 ? qsTr("1 issue") : qsTr("%1 issues").arg(number(n))
    }

    function date(sec, lang) {
        return loc(lang).toString(new Date(sec * 1000), Locale.ShortFormat)
    }

    function ago(sec, lang) {
        const s = now - sec
        if (s < 3600) return qsTr("just now")
        if (s < 86400) return qsTr("%n hour(s) ago", "", Math.floor(s / 3600))
        return qsTr("%n day(s) ago", "", Math.floor(s / 86400))
    }

    function week(month, day, lang) { return qsTr("%1/%2").arg(month).arg(day) }

    function priority(p) {
        return [qsTr("Urgent"), qsTr("High"), qsTr("Normal"), qsTr("Low")][p]
    }
}
