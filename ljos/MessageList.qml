import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import "logic/mail.lts" as Mail
import "logic/view.lts" as View

// The list: a header with the count and the order, then one 72 px row per
// conversation. It is Ljós's ListView: only the rows in sight (and a few
// beyond) exist, and it is keyed by conversation, so a search or an
// archive keeps each row that stays and animates only those that go.
Rectangle {
    id: pane
    required property Store store
    fill: Theme.canvas

    function focusList(): void {
        view.forceActiveFocus()
    }

    function focusFirst(): void {
        pane.store.selectAt(0)
        view.forceActiveFocus()
    }

    Text {
        x: 16
        y: 0
        width: pane.width - 180
        height: 32
        verticalAlignment: Text.AlignVCenter
        text: {
            const n = pane.store.rows.length
            return plural(n, { one: "# conversation", other: "# conversations" })
        }
        Accessible.role: Accessible.StaticText
        Accessible.name: text
        color: Theme.textMuted
        font.size: 12
        font.weight: Font.DemiBold
        elide: Text.ElideRight
    }

    Text {
        x: pane.width - 166
        y: 0
        width: 150
        height: 32
        align: Text.AlignRight
        verticalAlignment: Text.AlignVCenter
        text: pane.store.searching ? t`Best match` : t`Newest first`
        color: Theme.textMuted
        font.size: 12
        elide: Text.ElideRight
    }

    ListView {
        id: view
        objectName: "conversations"
        x: 0
        y: 32
        width: pane.width
        height: pane.height - 32
        clip: true
        focus: true
        activeFocusOnTab: true
        model: pane.store.rows
        key: "id"
        currentIndex: pane.store.selectedIndex
        keyNavigationEnabled: false
        boundsBehavior: Flickable.StopAtBounds
        Accessible.role: Accessible.List
        Accessible.name: t`Conversations`

        onCurrentIndexChanged: {
            if (view.currentIndex >= 0) {
                view.positionViewAtIndex(view.currentIndex, ListView.Contain)
            }
        }

        Keys.onPressed: (event: KeyEvent) => {
            const s = pane.store
            const i = s.selectedIndex
            const n = s.rows.length
            if (event.key === Key.Down) {
                s.selectAt(i + 1)
            } else if (event.key === Key.Up) {
                s.selectAt(i < 0 ? 0 : i - 1)
            } else if (event.key === Key.PageDown) {
                s.selectAt(i + 10)
            } else if (event.key === Key.PageUp) {
                s.selectAt(i < 0 ? 0 : i - 10)
            } else if (event.key === Key.Home) {
                s.selectAt(0)
            } else if (event.key === Key.End) {
                s.selectAt(n - 1)
            } else if (event.key === Key.Return || event.key === Key.Enter) {
                s.open(s.selectedId)
            } else if (event.text === "u" && s.selectedId !== "") {
                s.toggleRead(s.selectedId)
            } else if (event.text === "s" && s.selectedId !== "") {
                s.toggleStar(s.selectedId)
            } else if (event.text === "e" && s.selectedId !== "") {
                s.archive(s.selectedId)
            } else if (event.text === "r" && s.selectedId !== "") {
                if (s.openId === s.selectedId && s.hasOpen) {
                    s.reply()
                } else {
                    s.replyWhenOpen = true
                    s.open(s.selectedId)
                }
            } else {
                return
            }
            event.accepted = true
        }

        delegate: MessageRow {
            width: ListView.view.width
            store: pane.store
            onPicked: {
                pane.store.open(modelData.id)
                view.forceActiveFocus()
            }
        }

        // Archive (SPEC §7): the row fades and folds to nothing in 200 ms and
        // the rows below slide up. With reduced motion the fade keeps its
        // length and the gap then closes at once: movement goes, not time.
        exit: Transition {
            ParallelAnimation {
                NumberAnimation { property: "opacity"; to: 0; duration: 200; easing.type: Easing.OutCubic }
                NumberAnimation { property: "height"; to: pane.store.reduced ? 72 : 0; duration: 200; easing.type: Easing.OutCubic }
            }
        }
        displaced: Transition {
            SequentialAnimation {
                PauseAnimation { duration: pane.store.reduced ? 200 : 0 }
                NumberAnimation { property: "y"; duration: pane.store.reduced ? 0 : 200; easing.type: Easing.OutCubic }
            }
        }

        ScrollBar.vertical: ScrollBar {}
    }

    Text {
        anchors.centerIn: view
        visible: !pane.store.ready && pane.store.note === ""
        text: {
            const done = View.count(pane.store.progress)
            const total = View.count(pane.store.total)
            return t`Loading mail… ${done} of ${total}`
        }
        Accessible.role: Accessible.StaticText
        Accessible.name: text
        color: Theme.textMuted
        font.size: 14
    }

    Text {
        anchors.centerIn: view
        visible: pane.store.ready && pane.store.rows.length === 0
        text: t`No conversations match`
        Accessible.role: Accessible.StaticText
        Accessible.name: text
        color: Theme.textMuted
        font.size: 14
    }
}
