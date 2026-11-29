import QtQuick
import QtQuick.Controls.Basic
import Inbox

// The reply composer in place of the message view (SPEC §5): fields checked as you type,
// Save draft disabled while a rule fails.
FocusScope {
    id: composer
    property bool shown: false
    signal done

    readonly property int subjectMax: 200
    readonly property int bodyMax: 100000
    readonly property var toCheck: Mail.toError(to.text)
    readonly property string toMessage: toCheck.kind === 1 ? qsTr("Add a recipient")
        : toCheck.kind === 2 ? qsTr("Not an email address: %1").arg(toCheck.entry) : ""
    readonly property string subjectMessage: characters(subject.text, subjectMax) > subjectMax
        ? qsTr("At most %L1 characters").arg(subjectMax) : ""
    readonly property string bodyMessage: characters(body.text, bodyMax) > bodyMax
        ? qsTr("At most %L1 characters").arg(bodyMax) : ""
    readonly property bool valid: !toMessage && !subjectMessage && !bodyMessage

    // Characters are code points; UTF-16 length is an upper bound, so most text skips the count.
    function characters(s, max) {
        return s.length <= max ? s.length : Array.from(s).length
    }
    function fill() {
        const f = Mail.replyFields()
        to.text = f.to
        cc.text = ""
        subject.text = f.subject
        body.text = "\n" + qsTr("On %1, %2 wrote:").arg(f.date).arg(f.name) + "\n" + f.quoted
        body.cursorPosition = 0
        bodyScroll.contentItem.contentY = 0 // the ScrollView's Flickable
        to.forceActiveFocus()
    }
    function save() {
        if (valid && Mail.saveDraft(to.text, cc.text, subject.text, body.text)) done()
    }

    onShownChanged: if (shown) fill()
    visible: opacity > 0
    enabled: shown
    opacity: shown ? 1 : 0
    // Slides 24 px up as it fades in; reduced motion keeps only the fade (SPEC §7).
    property real slide: shown || Theme.reduceMotion ? 0 : 24
    Behavior on slide { NumberAnimation { duration: 180; easing.type: Easing.OutCubic } }
    transform: Translate { y: composer.slide }
    Behavior on opacity { NumberAnimation { duration: 180 } }
    Keys.onEscapePressed: done()

    Rectangle { anchors.fill: parent; color: Theme.bg }

    component Field: TextField {
        id: field
        property string label
        property string error
        x: 20
        width: parent.width - 40
        height: 36
        leftPadding: 76
        font.pixelSize: 14
        color: Theme.text
        selectByMouse: true
        Accessible.name: label
        Accessible.description: error
        background: Rectangle {
            color: Theme.field
            radius: Theme.radius
            border.width: field.activeFocus || field.error ? 2 : 1
            border.color: field.error ? Theme.error : field.activeFocus ? Theme.accent : Theme.border
            Text {
                x: 12
                anchors.verticalCenter: parent.verticalCenter
                text: field.label
                color: Theme.muted
                font.pixelSize: 13
            }
        }
    }
    component ErrorLine: Text {
        x: 20
        width: parent.width - 40
        height: 16
        visible: text !== ""
        color: Theme.error
        font.pixelSize: 12
        elide: Text.ElideRight
        textFormat: Text.PlainText
    }

    Field { // window y 64–96
        id: cc
        y: 8
        height: 32
        label: qsTr("Cc")
    }
    Field { // window y 112–148, centre (990, 130)
        id: to
        y: 56
        label: qsTr("To")
        error: composer.toMessage
    }
    ErrorLine { y: 96; text: composer.toMessage } // window y 152–168
    Field { // window y 176–212, centre (990, 194)
        id: subject
        y: 120
        label: qsTr("Subject")
        error: composer.subjectMessage
    }
    ErrorLine { y: 157; text: composer.subjectMessage }
    ScrollView { // window y 228–736, centre (990, 482)
        id: bodyScroll
        x: 20
        y: 172
        width: parent.width - 40
        height: parent.height - 236
        TextArea {
            id: body
            font.pixelSize: 14
            color: Theme.text
            wrapMode: TextEdit.Wrap
            selectByMouse: true
            placeholderText: qsTr("Message")
            Accessible.name: qsTr("Message")
            Accessible.description: composer.bodyMessage
            background: Rectangle {
                color: Theme.field
                radius: Theme.radius
                border.width: body.activeFocus || composer.bodyMessage ? 2 : 1
                border.color: composer.bodyMessage ? Theme.error : body.activeFocus ? Theme.accent : Theme.border
            }
        }
    }
    ErrorLine { y: parent.height - 40; width: Math.min(316, parent.width - 264); text: composer.bodyMessage }
    Button { // centre (1090, 768)
        id: discard
        anchors.right: parent.right
        anchors.rightMargin: 146
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 16
        width: 88
        height: 32
        text: qsTr("Discard")
        onClicked: composer.done()
    }
    Button { // centre (1196, 768)
        id: saveButton
        anchors.right: parent.right
        anchors.rightMargin: 32
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 16
        width: 104
        height: 32
        text: qsTr("Save draft")
        enabled: composer.valid
        highlighted: true
        onClicked: composer.save()
    }
}
