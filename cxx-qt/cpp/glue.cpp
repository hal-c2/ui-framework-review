#include "glue.h"

#include <QtCore/QCoreApplication>
#include <QtCore/QDateTime>
#include <QtCore/QLocale>
#include <QtCore/QTimeZone>
#include <QtCore/QTranslator>
#include <QtCore/QUrl>
#include <QtGui/QDesktopServices>
#include <QtGui/QImage>
#include <QtGui/QPainter>
#include <QtQuick/QQuickImageProvider>
#include <QtQuick/QQuickWindow>
#include <QtQuickControls2/QQuickStyle>
#include <QtSvg/QSvgRenderer>

// Defined in Rust (src/bridge.rs, extern "Rust"): the store's bytes for an
// image id, and an icon's SVG text.
rust::Vec<std::uint8_t> inbox_image_bytes(rust::Str kind, std::size_t message, rust::Str key) noexcept;
rust::String inbox_icon_svg(rust::Str name) noexcept;
// The window has swapped its first frame: the store's rows may come in (src/bridge.rs).
void inbox_first_frame() noexcept;

namespace {

QQmlApplicationEngine *s_engine = nullptr;
QTranslator *s_translator = nullptr;

QImage fit(QImage image, const QSize &requested) {
    if (image.isNull() || !requested.isValid() || requested.isEmpty()) return image;
    return image.scaled(requested, Qt::KeepAspectRatio, Qt::SmoothTransformation);
}

// image://mail/att/<msg>/<k>, cid/<msg>/<hex cid>, blank/<w>x<h>, icon/<name>/<rrggbb>.
class Images : public QQuickImageProvider {
public:
    Images() : QQuickImageProvider(QQuickImageProvider::Image) {}

    QImage requestImage(const QString &id, QSize *size, const QSize &requested) override {
        const QStringList p = id.split(u'/');
        QImage image;
        if (p.size() == 3 && (p[0] == QLatin1String("att") || p[0] == QLatin1String("cid"))) {
            const QByteArray kind = p[0].toUtf8(), key = p[2].toUtf8();
            const rust::Vec<std::uint8_t> bytes =
                inbox_image_bytes(rust::Str(kind.constData(), std::size_t(kind.size())), p[1].toULongLong(),
                                  rust::Str(key.constData(), std::size_t(key.size())));
            image = fit(QImage::fromData(QByteArrayView(bytes.data(), qsizetype(bytes.size()))), requested);
        } else if (p.size() == 2 && p[0] == QLatin1String("blank")) {
            // A blocked remote image: an empty box of the size the mail declared.
            const QStringList wh = p[1].split(u'x');
            const QSize box(qBound(1, wh.value(0).toInt(), 4096), qBound(1, wh.value(1).toInt(), 4096));
            image = QImage(box, QImage::Format_ARGB32_Premultiplied);
            image.fill(QColor(0xee, 0xee, 0xee));
            QPainter painter(&image);
            painter.setPen(QColor(0xc8, 0xc8, 0xc8));
            painter.drawRect(0, 0, box.width() - 1, box.height() - 1);
        } else if (p.size() == 3 && p[0] == QLatin1String("icon")) {
            const QByteArray name = p[1].toUtf8();
            const rust::String text = inbox_icon_svg(rust::Str(name.constData(), std::size_t(name.size())));
            if (!text.empty()) {
                // The icons draw in currentColor; the theme decides it.
                QByteArray svg(text.data(), qsizetype(text.size()));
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
};

QLocale localeFor(bool japanese) {
    return japanese ? QLocale(QLocale::Japanese, QLocale::Japan) : QLocale(QLocale::English, QLocale::UnitedStates);
}

} // namespace

void inbox_glue_init(QQmlApplicationEngine &engine) {
    s_engine = &engine;
    QQuickStyle::setStyle(QStringLiteral("Basic"));
    engine.addImageProvider(QStringLiteral("mail"), new Images);
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, QCoreApplication::instance(),
                     [] { QCoreApplication::exit(1); }, Qt::QueuedConnection);
}

void inbox_load_main(QQmlApplicationEngine &engine) {
    // Window first, rows after. frameSwapped may come from the render thread; the window lives
    // on this one, so the call is queued here.
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreated, &engine, [](QObject *root) {
        if (auto *window = qobject_cast<QQuickWindow *>(root))
            QObject::connect(window, &QQuickWindow::frameSwapped, window, [] { inbox_first_frame(); },
                             Qt::SingleShotConnection);
        else
            inbox_first_frame();
    });
    engine.loadFromModule("Inbox", "Main");
}

void inbox_set_language(rust::Str language, rust::Slice<const std::uint8_t> qm) {
    const bool ja = std::string_view(language.data(), language.size()) == "ja";
    const QLocale locale = localeFor(ja);
    QLocale::setDefault(locale);
    if (!s_translator) s_translator = new QTranslator(QCoreApplication::instance());
    QCoreApplication::removeTranslator(s_translator);
    // English has its own catalogue too, for the plural forms.
    if (s_translator->load(qm.data(), int(qm.size()))) QCoreApplication::installTranslator(s_translator);
    if (s_engine) {
        s_engine->setUiLanguage(locale.bcp47Name());
        s_engine->retranslate();
    }
}

QString inbox_date_text(std::int64_t secs, std::int64_t now, bool japanese) {
    const QDateTime t = QDateTime::fromSecsSinceEpoch(secs, QTimeZone::UTC);
    const QDateTime n = QDateTime::fromSecsSinceEpoch(now, QTimeZone::UTC);
    if (t.date() == n.date()) return t.toString(QStringLiteral("HH:mm"));
    if (t.date().year() == n.date().year())
        return japanese ? QStringLiteral("%1月%2日").arg(t.date().month()).arg(t.date().day())
                        : QLocale(QLocale::English).toString(t, QStringLiteral("MMM d"));
    return t.toString(QStringLiteral("yyyy-MM-dd"));
}

QString inbox_header_date(std::int64_t secs, bool japanese) {
    const QDateTime dt = QDateTime::fromSecsSinceEpoch(secs, QTimeZone::UTC);
    return localeFor(japanese).toString(dt, japanese ? QStringLiteral("yyyy年M月d日 H:mm")
                                                     : QStringLiteral("MMM d, yyyy, HH:mm"));
}

QString inbox_format_size(std::int64_t bytes, bool japanese) {
    return localeFor(japanese).formattedDataSize(bytes, 1, QLocale::DataSizeSIFormat);
}

void inbox_open_url(const QString &url) { QDesktopServices::openUrl(QUrl(url)); }

void inbox_open_file(const QString &path) { QDesktopServices::openUrl(QUrl::fromLocalFile(path)); }
