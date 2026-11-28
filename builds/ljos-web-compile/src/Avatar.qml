import Ljos.Ui
import Ljos.Controls

// A person's picture, round, from the fixture's avatars. A clip cuts to the
// bounding box whatever the radius, so the circle is a mask.
Item {
    id: avatar
    property int size: 32
    // As the record gives it: relative to the data file.
    property string source: ""

    width: avatar.size
    height: avatar.size

    // The fixture's pictures, each named as its own url. Written for the
    // web (compare/ljos-web/NOTES.md): the name built at run time this
    // file first had ("data/" + source) is one a web bundle cannot see,
    // so ljos-web left every picture out of the site it built; a url
    // written out is an asset of the bundle.
    readonly property url f00: "data/avatars/00.png"
    readonly property url f01: "data/avatars/01.png"
    readonly property url f02: "data/avatars/02.png"
    readonly property url f03: "data/avatars/03.png"
    readonly property url f04: "data/avatars/04.png"
    readonly property url f05: "data/avatars/05.png"
    readonly property url f06: "data/avatars/06.png"
    readonly property url f07: "data/avatars/07.png"
    readonly property url f08: "data/avatars/08.png"
    readonly property url f09: "data/avatars/09.png"
    readonly property url f10: "data/avatars/10.png"
    readonly property url f11: "data/avatars/11.png"
    readonly property url f12: "data/avatars/12.png"
    readonly property url f13: "data/avatars/13.png"
    readonly property url f14: "data/avatars/14.png"
    readonly property url f15: "data/avatars/15.png"
    readonly property url f16: "data/avatars/16.png"
    readonly property url f17: "data/avatars/17.png"
    readonly property url f18: "data/avatars/18.png"
    readonly property url f19: "data/avatars/19.png"
    readonly property url f20: "data/avatars/20.png"
    readonly property url f21: "data/avatars/21.png"
    readonly property url f22: "data/avatars/22.png"
    readonly property url f23: "data/avatars/23.png"
    readonly property list<url> files: [f00, f01, f02, f03, f04, f05, f06, f07, f08, f09, f10, f11, f12, f13, f14, f15, f16, f17, f18, f19, f20, f21, f22, f23]
    // source is "avatars/NN.png"; NN picks the picture.
    readonly property url chosen: avatar.source === "" ? "" : avatar.files[Number(avatar.source.slice(8, 10))] ?? ""

    Rectangle {
        anchors.fill: parent
        radius: avatar.size / 2
        fill: Theme.surfaceRaised
    }

    Image {
        id: picture
        anchors.fill: parent
        visible: false
        source: avatar.chosen
        sourceSize.width: avatar.size
        sourceSize.height: avatar.size
        asynchronous: true
        Accessible.ignored: true
    }

    Rectangle {
        id: circle
        anchors.fill: parent
        visible: false
        layer.enabled: true
        radius: avatar.size / 2
        // Only its coverage is read: the colour never shows.
        fill: Theme.text
    }

    MultiEffect {
        anchors.fill: parent
        source: picture
        maskEnabled: true
        maskSource: circle
        Accessible.ignored: true
    }
}
