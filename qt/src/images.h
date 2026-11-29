#pragma once
#include <QQuickImageProvider>

namespace mail {
class Store;

// image://mail/… for QML and for the HTML the sanitiser writes:
//   part/<message>/<leaf>   an image part, decoded (attachment previews and cid: images)
//   blank/<w>x<h>           the empty box a blocked remote image leaves
//   icon/<name>/<rrggbb>    a corpus/icons SVG drawn in a theme colour
//   remote/<n>              a remote image the app fetched itself (Mail::loadImages)
class Images : public QQuickImageProvider {
public:
    explicit Images(const Store *store);
    QImage requestImage(const QString &id, QSize *size, const QSize &requested) override;

private:
    const Store *m_store;
};

// Keeps a fetched remote image for remote/<n>, for the rest of the run.
void setRemoteImage(int n, const QImage &image);

} // namespace mail
