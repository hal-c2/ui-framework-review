pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import inbox_qtbridge

Item {
    id: form
    property bool active: false
    readonly property var words: tags.text.trim().split(/\s+/).filter(w => w.length > 0)

    readonly property string titleError:
        title.text.trim() === "" ? qsTr("Title is required")
        : title.text.length > 120 ? qsTr("At most 120 characters") : ""
    readonly property string tagsError:
        words.some(w => !/^[a-z0-9-]+$/.test(w)) ? qsTr("Tags are lowercase words")
        : words.length > 6 ? qsTr("At most 6 tags") : ""
    readonly property string bodyError: body.length > 10000 ? qsTr("At most 10 000 characters") : ""
    readonly property bool valid: titleError === "" && tagsError === "" && bodyError === ""

    // The form starts from the open record each time the tab is opened.
    function load() {
        const r = Inbox.issue(Inbox.openId)
        if (!r.title && r.title !== "") return
        title.text = r.title
        tags.text = r.tags.join(" ")
        priority.currentIndex = r.priority
        assignee.currentIndex = Math.max(0, assigneeModel.indexOf(r.assignee))
        body.text = r.bodyText
    }
    onActiveChanged: if (active) load()
    Connections { target: Inbox; function onOpenIdChanged() { if (form.active) form.load() } }

    readonly property var assigneeModel: [""].concat(Inbox.people)

    Field { id: title; label: qsTr("Title"); x: 20; y: 14; width: 540; height: 90
        limit: 120; error: form.titleError; KeyNavigation.tab: tags }
    Field { id: tags; label: qsTr("Tags"); x: 20; y: 104; width: 540; height: 90
        error: form.tagsError; KeyNavigation.tab: body }

    ScrollView {
        x: 20; y: 200; width: 540; height: 320 // window y 300 – 620
        background: Rectangle { color: Theme.field; border.color: body.activeFocus ? Theme.accent : Theme.border; radius: 4 }
        TextArea {
            id: body
            wrapMode: TextEdit.Wrap
            font.pixelSize: 13
            selectByMouse: true
            background: null
            Accessible.name: qsTr("Description")
            Accessible.description: form.bodyError
        }
    }
    Text { x: 20; y: 524; width: 540; text: form.bodyError; color: Theme.error; font.pixelSize: 12
        visible: text !== ""; Accessible.name: text }

    ComboBox {
        id: priority
        x: 20; y: 544; width: 130; height: 32
        model: [qsTr("Urgent"), qsTr("High"), qsTr("Normal"), qsTr("Low")]
        Accessible.name: qsTr("Priority")
    }
    ComboBox {
        id: assignee
        x: 160; y: 544; width: 170; height: 32
        model: form.assigneeModel
        displayText: currentIndex <= 0 ? qsTr("Nobody") : currentText
        delegate: ItemDelegate {
            required property string modelData
            required property int index
            width: assignee.width
            text: index === 0 ? qsTr("Nobody") : modelData
            highlighted: assignee.highlightedIndex === index
        }
        Accessible.name: qsTr("Assignee")
    }
    Button {
        x: 340; y: 544; width: 100; height: 32
        text: qsTr("Cancel")
        onClicked: { form.load(); Inbox.tab = 0 }
    }
    Button {
        id: save
        x: 446; y: 544; width: 100; height: 32
        text: qsTr("Save")
        enabled: form.valid
        onClicked: Inbox.save(Inbox.openId, title.text.trim(), form.words.join(" "), priority.currentIndex,
                              assignee.currentIndex <= 0 ? "" : assignee.currentText, body.text)
        background: Rectangle { radius: Theme.radius; opacity: save.enabled ? 1 : 0.45
            color: save.down ? Qt.darker(Theme.accent, 1.2) : Theme.accent }
        contentItem: Text { text: save.text; font: save.font; color: Theme.accentFg; opacity: save.enabled ? 1 : 0.7
            horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
    }
}
