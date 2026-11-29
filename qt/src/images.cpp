#include "images.h"
#include "store.h"

#include <QFile>
#include <QHash>
#include <QMutex>
#include <QPainter>
#include <QSvgRenderer>

namespace mail {

// The provider may be asked from Qt Quick's image thread.
static QMutex remoteLock;
static QHash<int, QImage> remoteImages;

void setRemoteImage(int n, const QImage &image) {
    const QMutexLocker lock(&remoteLock);
    remoteImages.insert(n, image);
}

Images::Images(const Store *store) : QQuickImageProvider(QQuickImageProvider::Image), m_store(store) {}

static QImage fit(QImage image, const QSize &requested) {
    if (image.isNull() || !requested.isValid() || requested.isEmpty()) return image;
    return image.scaled(requested, Qt::KeepAspectRatio, Qt::SmoothTransformation);
}

QImage Images::requestImage(const QString &id, QSize *size, const QSize &requested) {
    const QStringList p = id.split(u'/');
    QImage image;
    if (p.size() == 3 && p[0] == QLatin1String("part")) {
        image = fit(QImage::fromData(m_store->partBytes(p[1].toInt(), p[2].toInt())), requested);
    } else if (p.size() == 2 && p[0] == QLatin1String("blank")) {
        const QStringList wh = p[1].split(u'x');
        const QSize box(qBound(1, wh.value(0).toInt(), 4096), qBound(1, wh.value(1).toInt(), 4096));
        image = QImage(box, QImage::Format_ARGB32_Premultiplied);
        image.fill(QColor(0xee, 0xee, 0xee));
        QPainter painter(&image);
        painter.setPen(QColor(0xc8, 0xc8, 0xc8));
        painter.drawRect(0, 0, box.width() - 1, box.height() - 1);
    } else if (p.size() == 2 && p[0] == QLatin1String("remote")) {
        const QMutexLocker lock(&remoteLock);
        image = fit(remoteImages.value(p[1].toInt()), requested);
    } else if (p.size() == 3 && p[0] == QLatin1String("icon")) {
        QFile f(QStringLiteral(":/icons/%1.svg").arg(p[1]));
        if (f.open(QIODevice::ReadOnly)) {
            // The icons draw in currentColor; the theme decides it.
            QByteArray svg = f.readAll();
            svg.replace("currentColor", "#" + p[2].toLatin1());
            QSvgRenderer renderer(svg);
            const QSize s = requested.isValid() && !requested.isEmpty() ? requested : QSize(16, 16);
            image = QImage(s, QImage::Format_ARGB32_Premultiplied);
            image.fill(Qt::transparent);
            QPainter painter(&image);
            renderer.render(&painter);
        }
    }
    if (size) *size = image.size();
    return image;
}

} // namespace mail
