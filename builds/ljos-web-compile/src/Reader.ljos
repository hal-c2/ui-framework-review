import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import Ljos.Layout
import "logic/mail.lts" as Mail
import "logic/view.lts" as View

// The message pane (SPEC §4): the toolbar, the header, the remote-images
// bar, the body (its earlier messages as one-line rows, the newest as
// its author's HTML on a white sheet or as plain text) and the strip of
// attachments. Coordinates are the pane's: at 1280 × 800 it is x 700–1280,
// y 56–800. It takes what the window leaves it; the column of text is the
// pane's width less 20 at each side.
Rectangle {
    id: pane
    required property Store store
    signal back()

    readonly property View.Shown shown: pane.store.shown
    readonly property bool open: pane.store.hasOpen
    readonly property bool hasCards: pane.open && pane.shown.cards.length > 0
    readonly property bool blocked: pane.open && pane.shown.hasHtml && !pane.store.plain && View.blocked(pane.shown, pane.store.images)
    readonly property bool html: pane.open && pane.shown.hasHtml && !pane.store.plain
    // The header keeps y 44–140 unless a wrapped subject and a Cc line
    // need more; the body (and the bar) then start below it.
    readonly property int bodyTop: Math.max(140, header.y + header.height + 8)
    readonly property int measure: pane.width - 40
    // DECISION: a pane narrower than 560 draws Reply, Archive and Mark
    // unread as their icons, as Star always is, so HTML | Plain still fits.
    readonly property bool compact: pane.width < 560

    fill: Theme.canvas
    activeFocusOnTab: false
    Keys.onPressed: (event: KeyEvent) => {
        if (event is { key: Key.Escape }) {
            pane.back()
            event.accepted = true
        }
    }

    function earlier(thread: list<View.Shown>): readonly View.Shown[] {
        return thread.slice(0, Math.max(0, thread.length - 1))
    }

    Connections {
        target: pane.store
        function onOpened(): void {
            scroll.contentY = 0
            fade.restart()
        }
    }

    // Opening a conversation: the message fades in, 120 ms, the same with
    // reduced motion (opacity is not movement).
    NumberAnimation {
        id: fade
        target: content
        property: "opacity"
        from: 0
        to: 1
        duration: 120
        easing.type: Easing.OutCubic
    }

    // The toolbar, y 0–44: Reply, Archive, Star, Mark unread, HTML | Plain.
    ToolbarButton {
        objectName: "reply"
        x: 12
        y: 6
        width: pane.compact ? 40 : 72
        glyph: "reply"
        text: pane.compact ? "" : t`Reply`
        Accessible.name: t`Reply`
        enabled: pane.open
        onClicked: pane.store.reply()
    }

    ToolbarButton {
        objectName: "archive"
        x: pane.compact ? 56 : 88
        y: 6
        width: pane.compact ? 40 : 104
        glyph: "archive"
        text: pane.compact ? "" : t`Archive`
        Accessible.name: t`Archive`
        enabled: pane.open && pane.store.folder === "Inbox"
        onClicked: pane.store.archive(pane.store.openId)
    }

    ToolbarButton {
        objectName: "star"
        x: pane.compact ? 100 : 196
        y: 6
        width: 40
        readonly property bool starred: pane.open && pane.store.openRow.starred
        glyph: starred ? "star-filled" : "star"
        glyphFilled: starred
        glyphColor: starred ? Theme.warningForeground : Theme.text
        text: ""
        Accessible.name: starred ? t`Unstar` : t`Star`
        enabled: pane.open
        onClicked: pane.store.toggleStar(pane.store.openId)
    }

    ToolbarButton {
        objectName: "unread"
        x: pane.compact ? 144 : 240
        y: 6
        width: pane.compact ? 40 : 120
        glyph: "mail"
        text: pane.compact ? "" : t`Mark unread`
        Accessible.name: t`Mark unread`
        enabled: pane.open
        onClicked: pane.store.markUnread(pane.store.openId)
    }

    Rectangle {
        x: pane.width - 148
        y: 6
        width: 128
        height: 32
        radius: Theme.radiusMedium
        fill: Theme.surface
        border.width: 1
        border.color: Theme.border
        Accessible.role: Accessible.Grouping

        Button {
            objectName: "viewHtml"
            x: 2
            y: 2
            width: 62
            height: 28
            leftPadding: 2
            rightPadding: 2
            text: t`HTML`
            primary: pane.open && !pane.store.plain
            subtle: !(pane.open && !pane.store.plain)
            checkable: false
            Accessible.checked: !pane.store.plain
            enabled: pane.open && pane.shown.hasHtml
            onClicked: pane.store.plain = false
        }

        Button {
            objectName: "viewPlain"
            x: 64
            y: 2
            width: 62
            height: 28
            leftPadding: 2
            rightPadding: 2
            text: t`Plain`
            primary: pane.open && pane.store.plain
            subtle: !(pane.open && pane.store.plain)
            Accessible.checked: pane.store.plain
            enabled: pane.open && pane.shown.hasHtml
            onClicked: pane.store.plain = true
        }
    }

    Rectangle {
        x: 0
        y: 44
        width: pane.width
        height: 1
        fill: Theme.border
    }

    Text {
        x: 0
        y: 44
        width: pane.width
        height: pane.height - 44
        align: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        visible: !pane.open
        text: t`Select a conversation`
        color: Theme.textMuted
        font.size: 14
        elide: Text.ElideRight
    }

    Item {
        id: content
        x: 0
        y: 0
        width: pane.width
        height: pane.height
        visible: pane.open

        // The header, y 44–140, top-anchored, as wide as the column.
        Column {
            id: header
            x: 20
            y: 52
            width: pane.measure
            spacing: 4

            Text {
                width: pane.measure
                text: pane.shown.subject
                color: Theme.text
                font.size: 20
                font.weight: Font.DemiBold
                wrap: Text.Wrap
                maximumLineCount: 2
                elide: Text.ElideRight
                Accessible.role: Accessible.Heading
                Accessible.name: text
            }

            Item {
                width: pane.measure
                height: 20

                Text {
                    id: when
                    x: pane.measure - when.implicitWidth
                    y: 1
                    text: View.longDate(pane.shown.date, pane.store.lang)
                    color: Theme.textMuted
                    font.size: 12
                }

                Text {
                    x: 0
                    y: 0
                    width: when.x - 12
                    text: pane.shown.name !== "" ? `${pane.shown.name} <${pane.shown.addr}>` : pane.shown.addr
                    color: Theme.text
                    font.size: 14
                    elide: Text.ElideRight
                    maximumLineCount: 1
                }
            }

            Text {
                width: pane.measure
                visible: pane.shown.to !== ""
                text: {
                    const label = t`To`
                    const n = pane.shown.toMore
                    const names = pane.shown.to
                    return n > 0 ? t`${label}: ${names} + ${n} more` : `${label}: ${names}`
                }
                color: Theme.textMuted
                font.size: 12
                elide: Text.ElideRight
                maximumLineCount: 1
            }

            Text {
                width: pane.measure
                visible: pane.shown.cc !== ""
                text: {
                    const label = t`Cc`
                    const n = pane.shown.ccMore
                    const names = pane.shown.cc
                    return n > 0 ? t`${label}: ${names} + ${n} more` : `${label}: ${names}`
                }
                color: Theme.textMuted
                font.size: 12
                elide: Text.ElideRight
                maximumLineCount: 1
            }
        }

        // Remote images are blocked: y 140–176.
        Rectangle {
            x: 0
            y: pane.bodyTop
            width: pane.width
            height: 36
            visible: pane.blocked
            fill: Theme.surface
            Accessible.role: Accessible.Grouping

            Text {
                x: 20
                width: pane.width - 180
                height: 36
                verticalAlignment: Text.AlignVCenter
                text: t`Remote images are blocked`
                color: Theme.text
                font.size: 13
                elide: Text.ElideRight
            }

            Button {
                objectName: "loadImages"
                x: pane.width - 136
                y: 3
                width: 112
                height: 30
                text: t`Load images`
                enabled: pane.store.imagesLoading === 0
                onClicked: pane.store.loadImages()
            }
        }

        Flickable {
            id: scroll
            x: 20
            y: pane.bodyTop + (pane.blocked ? 36 : 0) + 8
            width: pane.width - 28
            height: (pane.hasCards ? pane.height - 96 : pane.height) - scroll.y - 4
            clip: true
            // A newsletter laid out wider than the pane scrolls sideways on
            // its sheet, as mail programs show one, rather than being cut.
            contentWidth: Math.max(pane.measure, sheet.width)
            contentHeight: Math.max(scroll.height, column.height + 16)
            interactive: scroll.contentHeight > scroll.height || scroll.contentWidth > scroll.width
            boundsBehavior: Flickable.StopAtBounds
            ScrollBar.vertical: ScrollBar {}
            ScrollBar.horizontal: ScrollBar {}

            Column {
                id: column
                width: pane.measure
                spacing: 12

                Column {
                    width: pane.measure
                    visible: pane.store.thread.length > 1

                    Repeater {
                        model: pane.earlier(pane.store.thread)
                        delegate: EarlierRow {
                            width: pane.measure
                            store: pane.store
                        }
                    }
                }

                // The author's HTML, on a white sheet with an edge in dark
                // mode as most mail programs show it (SPEC §6).
                Rectangle {
                    id: sheet
                    width: pane.html ? Math.max(pane.measure, rich.contentWidth + 32) : pane.measure
                    clip: true
                    height: pane.html ? rich.height + 32 : 0
                    visible: pane.html
                    fill: View.sheet.paper
                    radius: Theme.radius
                    border.width: pane.store.dark ? 1 : 0
                    border.color: Theme.border

                    Text {
                        id: rich
                        x: 16
                        y: 16
                        width: pane.measure - 32
                        text: pane.html ? View.html(pane.shown, pane.store.images) : ""
                        format: Text.RichText
                        wrap: Text.Wrap
                        color: View.sheet.ink
                        linkColor: View.sheet.link
                        font.size: 14
                        onLinkActivated: (link: string) => App.openUrlExternally(link)
                    }
                }

                PlainBody {
                    width: pane.measure
                    visible: pane.open && !pane.html
                    paras: pane.open && !pane.html ? pane.shown.paras : []
                }
            }
        }

        // The attachment strip, the pane's last 96 px: cards 160 × 72 from x 12, 8 px
        // apart, scrolling sideways when they do not fit.
        Rectangle {
            x: 0
            y: pane.height - 96
            width: pane.width
            height: 96
            visible: pane.hasCards
            fill: Theme.surface
            Accessible.role: Accessible.List
            Accessible.name: t`Attachments`

            Rectangle {
                x: 0
                y: 0
                width: pane.width
                height: 1
                fill: Theme.border
            }

            Flickable {
                id: strip
                x: 0
                y: 0
                width: pane.width
                height: 96
                clip: true
                contentWidth: 12 + 168 * pane.shown.cards.length
                contentHeight: 96
                flickableDirection: Flickable.HorizontalFlick
                interactive: strip.contentWidth > strip.width
                boundsBehavior: Flickable.StopAtBounds
                ScrollBar.horizontal: ScrollBar {}

                Repeater {
                    model: pane.shown.cards
                    delegate: AttachmentCard {
                        x: 12 + 168 * index
                        y: 12
                        store: pane.store
                    }
                }
            }
        }
    }
}
