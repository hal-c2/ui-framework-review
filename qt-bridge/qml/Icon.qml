import QtQuick
import Inbox

// A corpus/icons SVG in a theme colour, drawn at 16 px (SPEC §2 "Icons").
Image {
    property string name
    property color color: Theme.text
    width: 16
    height: 16
    sourceSize: Qt.size(width, height)
    // A data: URL from Rust: Qt Bridge has no image provider.
    source: name ? Mail.icon(name, Theme.hex(color)) : ""
    Accessible.ignored: true
}
