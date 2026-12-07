import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import Inbox

// The reply composer (SPEC §5), in the message pane's place: Cc, To,
// Subject and the message, checked as they are typed, each error under its
// field, and Save draft disabled while any check fails.
//
// DECISION: the layout places To at y 112–148 and nothing for Cc, so Cc
// sits above To (window y 66–102), in the band the toolbar has while a
// message is shown.
Item {
    id: composer
    required property Store store
    property bool shown: false

    // What is wrong with what is typed, per field ("" when nothing): the
    // store's rules (SPEC §5), checked in Rust as it is typed.
    readonly property string toProblem: `${Compose.toProblem(to.text)}`
    readonly property string ccProblem: `${Compose.ccProblem(cc.text)}`
    readonly property string subjectProblem: `${Compose.subjectProblem(subject.text)}`
    readonly property string bodyProblem: `${Compose.bodyProblem(body.text)}`
    readonly property bool ok: composer.toProblem === "" && composer.ccProblem === "" && composer.subjectProblem === "" && composer.bodyProblem === ""

    // Opening slides 24 px up and fades in, 180 ms; with reduced motion it
    // only fades, in the same time (SPEC §7).
    opacity: composer.shown ? 1 : 0
    visible: composer.opacity > 0
    property real slide: composer.shown || composer.store.reduced ? 0 : 24

    Behavior on opacity {
        NumberAnimation { duration: 180; easing.type: Easing.OutCubic }
    }
    Behavior on slide {
        enabled: !composer.store.reduced
        NumberAnimation { duration: 180; easing.type: Easing.OutCubic }
    }

    onShownChanged: {
        if (composer.shown) {
            to.text = composer.store.draftTo
            cc.text = composer.store.draftCc
            subject.text = composer.store.draftSubject
            body.text = composer.store.draftBody
            body.cursorPosition = 0
            body.forceActiveFocus()
        }
    }

    function message(field: string, list: string): string {
        return match (field) {
            when "required": t`Add a recipient`;
            when "address": composer.notAddress(`${Compose.firstBad(list)}`);
            default: "";
        }
    }

    function notAddress(entry: string): string {
        return t`Not an email address: ${entry}`
    }

    Keys.onPressed: (event: KeyEvent) => {
        if (event is { key: Key.Escape }) {
            composer.store.discard()
            event.accepted = true
        }
    }

    Rectangle {
        x: 0
        y: composer.slide
        width: composer.width
        height: composer.height
        fill: Theme.canvas
        Accessible.role: Accessible.Form
        Accessible.name: subject.text

        Field {
            id: cc
            objectName: "cc"
            x: 20
            y: 10
            width: composer.width - 40
            label: t`Cc`
            error: composer.message(composer.ccProblem, cc.text)
        }

        Field {
            id: to
            objectName: "to"
            x: 20
            y: 56
            width: composer.width - 40
            label: t`To`
            error: composer.message(composer.toProblem, to.text)
        }

        Field {
            id: subject
            objectName: "subject"
            x: 20
            y: 120
            width: composer.width - 40
            label: t`Subject`
            error: composer.subjectProblem !== "" ? t`At most 200 characters` : ""
        }

        ScrollView {
            x: 20
            y: 172
            width: composer.width - 40
            height: composer.height - 236

            TextArea {
                id: body
                objectName: "body"
                wrapMode: TextEdit.Wrap
                placeholderText: t`Message`
                font.size: 14
                Accessible.name: t`Message`
                Accessible.description: bodyError.text
            }
        }

        Text {
            id: bodyError
            x: 22
            y: composer.height - 58
            width: Math.min(300, composer.width - 266)
            visible: composer.bodyProblem !== ""
            text: plural(Compose.maxBody, { other: "At most # characters" })
            color: Theme.errorForeground
            font.size: 12
            elide: Text.ElideRight
        }

        Button {
            objectName: "discard"
            x: composer.width - 234
            y: composer.height - 48
            width: 88
            height: 32
            text: t`Discard`
            onClicked: composer.store.discard()
        }

        Button {
            objectName: "saveDraft"
            x: composer.width - 140
            y: composer.height - 48
            width: 112
            height: 32
            primary: true
            text: t`Save draft`
            enabled: composer.ok
            onClicked: composer.store.saveDraft(to.text, cc.text, subject.text, body.text)
        }
    }
}
