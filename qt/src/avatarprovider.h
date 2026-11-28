#pragma once
#include <QImage>
#include <QPainter>
#include <QPainterPath>
#include <QQuickImageProvider>

// "image://avatar/<NN>/<size>": the fixture's square PNG, scaled and cut round once.
class AvatarProvider : public QQuickImageProvider {
public:
    explicit AvatarProvider(QString dir) : QQuickImageProvider(QQuickImageProvider::Image), m_dir(std::move(dir)) {}
    QImage requestImage(const QString &id, QSize *size, const QSize &) override {
        const QStringList parts = id.split('/');
        const int px = parts.value(1, "32").toInt();
        QImage src(m_dir + "/avatars/" + parts.value(0) + ".png");
        QImage out(px, px, QImage::Format_ARGB32_Premultiplied);
        out.fill(Qt::transparent);
        QPainter p(&out);
        p.setRenderHint(QPainter::Antialiasing);
        p.setRenderHint(QPainter::SmoothPixmapTransform);
        QPainterPath path;
        path.addEllipse(QRectF(0, 0, px, px));
        p.setClipPath(path);
        p.drawImage(QRectF(0, 0, px, px), src);
        p.end();
        if (size) *size = out.size();
        return out;
    }

private:
    QString m_dir;
};
