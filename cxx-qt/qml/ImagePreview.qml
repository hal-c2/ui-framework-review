import QtQuick
import QtQuick.Controls.Basic
import Inbox

// An image attachment fit in 80 % of the window; Escape or a click closes it (SPEC §4, §7).
Popup {
    id: preview
    property url source
    property string name
    // Whoever had focus before the preview opened gets it back when it closes.
    property Item returnFocus: null
    function show(url, title) {
        source = url
        name = title
        returnFocus = content.Window.activeFocusItem
        open()
    }
    parent: Overlay.overlay
    width: parent ? parent.width : 1280
    height: parent ? parent.height : 800
    modal: true
    dim: true
    padding: 0
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    // CloseOnEscape acts only while the popup has active focus, which it does not take unasked.
    focus: true
    onOpened: forceActiveFocus()
    onClosed: {
        if (returnFocus) returnFocus.forceActiveFocus()
        returnFocus = null
    }
    Overlay.modal: Rectangle { color: Theme.scrim }
    background: Item {}

    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 150 }
        NumberAnimation { property: "scale"; from: Theme.reduceMotion ? 1 : 0.96; to: 1; duration: 150; easing.type: Easing.OutCubic }
    }
    exit: Transition {
        NumberAnimation { property: "opacity"; to: 0; duration: 150 }
        NumberAnimation { property: "scale"; to: Theme.reduceMotion ? 1 : 0.96; duration: 150 }
    }

    // Role and name on the content: Qt refuses Accessible on a Popup, which is not an Item.
    contentItem: Item {
        id: content
        Accessible.role: Accessible.Dialog
        Accessible.name: preview.name
        Image {
            anchors.centerIn: parent
            width: parent.width * 0.8
            height: parent.height * 0.8
            source: preview.source
            sourceSize: Qt.size(width, height)
            fillMode: Image.PreserveAspectFit
            asynchronous: true
        }
        TapHandler { onTapped: preview.close() }
    }
}
