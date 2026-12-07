import Ljos.Ui
import "logic/mail.lts" as Mail

// The sender's initials in white on a colour of their address (SPEC §2).
Rectangle {
    id: avatar
    property string name: ""
    property string addr: ""

    width: 32
    height: 32
    radius: 16
    fill: Mail.avatarColor(avatar.addr)
    Accessible.ignored: true

    Text {
        anchors.fill: parent
        align: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        text: Mail.initials(avatar.name, avatar.addr)
        color: "#ffffff"
        font.size: 12
        font.weight: Font.DemiBold
    }
}
