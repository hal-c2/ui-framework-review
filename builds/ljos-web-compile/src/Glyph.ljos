import Ljos.Ui
import Ljos.Controls
import "logic/icons.ts" as Icons

// A 16 px icon of corpus/icons/, stroked in `color` by Ljós's own vector
// path (`Shape` and `PathSvg`); `filled` fills it too (the starred star).
Shape {
    id: glyph
    property string name: "file"
    property color color: Theme.iconMuted
    property bool filled: false

    width: 16
    height: 16
    Accessible.ignored: true

    ShapePath {
        strokeColor: glyph.color
        strokeWidth: 1.4
        fillColor: glyph.filled ? glyph.color : "transparent"
        capStyle: ShapePath.RoundCap
        joinStyle: ShapePath.RoundJoin
        PathSvg {
            path: Icons.path(glyph.name)
        }
    }
}
