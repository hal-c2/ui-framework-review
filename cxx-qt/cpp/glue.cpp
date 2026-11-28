#include "glue.h"
#include <QCoreApplication>
#include <QImage>
#include <QLocale>
#include <QPainter>
#include <QPainterPath>
#include <QQuickImageProvider>
#include <QQuickStyle>
#include <QTranslator>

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

static QQmlApplicationEngine *s_engine = nullptr;
static QTranslator *s_translator = nullptr;

void inbox_glue_init(QQmlApplicationEngine &engine, rust::Str dataDir) {
    s_engine = &engine;
    QQuickStyle::setStyle("Basic");
    engine.addImageProvider("avatar", new AvatarProvider(QString::fromUtf8(dataDir.data(), qsizetype(dataDir.size()))));
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, QCoreApplication::instance(), [] { QCoreApplication::exit(1); }, Qt::QueuedConnection);
}

void inbox_load_main(QQmlApplicationEngine &engine) { engine.loadFromModule("Inbox", "Main"); }

void inbox_set_language(rust::Str lang, rust::Slice<const uint8_t> qm) {
    const QString l = QString::fromUtf8(lang.data(), qsizetype(lang.size()));
    if (!s_translator) s_translator = new QTranslator(QCoreApplication::instance());
    QCoreApplication::removeTranslator(s_translator);
    const bool ja = l == QLatin1String("ja");
    QLocale::setDefault(QLocale(ja ? QLocale::Japanese : QLocale::English, ja ? QLocale::Japan : QLocale::UnitedStates));
    // The catalogue lives in the binary (include_bytes!), so it outlives the translator.
    if (s_translator->load(qm.data(), int(qm.size()))) QCoreApplication::installTranslator(s_translator);
    if (s_engine) {
        s_engine->setUiLanguage(l);
        s_engine->retranslate();
    }
}
