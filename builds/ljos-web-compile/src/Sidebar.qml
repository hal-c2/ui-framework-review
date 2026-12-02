import Ljos.Ui
import Ljos.Core
import Ljos.Controls
import "logic/mail.lts" as Mail

// The folders, each with its unread count (Drafts: its total), and the
// Settings button at the foot.
Rectangle {
    id: side
    required property Store store
    signal openSettings()
    fill: Theme.surface

    function focusSettings(): void {
        settingsButton.forceActiveFocus()
    }

    Repeater {
        model: Mail.folders
        delegate: FolderRow {
            required property Mail.Folder modelData
            required property int index
            x: 8
            y: 16 + 40 * index
            width: side.width - 16
            height: 40
            iconName: modelData.toLowerCase()
            label: side.folderName(modelData)
            count: side.store.count(modelData, side.store.rev)
            active: side.store.folder === modelData
            onPicked: side.store.setFolder(modelData)
        }
    }

    function folderName(name: Mail.Folder): string {
        return match (name) {
            when "Inbox": t`Inbox`;
            when "Sent": t`Sent`;
            when "Archive": t`Archive`;
            when "Drafts": t`Drafts`;
        }
    }

    // Drawn as a folder row is, so its icon and words line up with theirs.
    FolderRow {
        id: settingsButton
        objectName: "settings"
        x: 8
        y: side.height - 56
        width: side.width - 16
        height: 40
        iconName: "settings"
        label: t`Settings`
        onPicked: side.openSettings()
    }
}
