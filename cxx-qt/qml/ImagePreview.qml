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
        // A preview reopened during the last one's fade out drops that picture at once.
        fading.stop()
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
    // Closed means closed to input (SPEC §4): a Popup takes every press until its exit transition
    // ends, so a Reply clicked while the preview fades out would be lost. The popup therefore
    // goes at once, focus goes back at once, and the 150 ms fade out (SPEC §7) is played by
    // `fading` below, a picture of it that takes no input.
    onAboutToHide: {
        fadingOut.parent = content.Window.contentItem
        // From where the entrance has got to, so a close during it neither flashes nor grows.
        fadingOut.opacity = preview.opacity
        fadingImage.scale = preview.scale
        fading.restart()
        if (returnFocus) returnFocus.forceActiveFocus()
        returnFocus = null
    }
    Overlay.modal: Rectangle { color: Theme.scrim }
    background: Item {}

    enter: Transition {
        NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 150 }
        NumberAnimation { property: "scale"; from: Theme.reduceMotion ? 1 : 0.96; to: 1; duration: 150; easing.type: Easing.OutCubic }
    }
    exit: Transition {}

    Item {
        id: fadingOut
        // Put above the window's content when the preview closes (onAboutToHide), and not in the
        // overlay, which takes input while it holds anything.
        z: 1000
        anchors.fill: parent
        visible: fading.running
        enabled: false
        Rectangle { anchors.fill: parent; color: Theme.scrim }
        Image {
            id: fadingImage
            anchors.centerIn: parent
            width: parent.width * 0.8
            height: parent.height * 0.8
            source: preview.source
            sourceSize: Qt.size(width, height)
            fillMode: Image.PreserveAspectFit
            asynchronous: true
        }
        ParallelAnimation {
            id: fading
            NumberAnimation { target: fadingOut; property: "opacity"; to: 0; duration: 150 }
            NumberAnimation { target: fadingImage; property: "scale"; to: Theme.reduceMotion ? 1 : 0.96; duration: 150 }
        }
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
