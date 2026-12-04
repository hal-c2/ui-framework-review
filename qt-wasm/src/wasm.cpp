#include "wasm.h"
#include "mail.h"
#include "sanitize.h"

#include <QDir>
#include <QFont>
#include <QFontDatabase>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQuickWindow>
#include <QUrl>

#include <emscripten/bind.h>
#include <emscripten/val.h>

using emscripten::val;

namespace wasm {

void setUp() {
    // index.html writes store/<Folder>.mbox and store/flags.json here once the window has drawn
    // (signalFirstFrame), then calls storeArrived, or storeFailed if a request failed (below).
    qputenv("MAIL_STORE", "/store");
    qputenv("MAIL_DRAFTS_DIR", "/store/Drafts");

    // A canvas cannot use the browser's fonts. The build's own (fonts.mjs) are Noto subsets of
    // what the store and the catalogue show; Qt falls back along this list for a missing glyph.
    const QDir fonts(QStringLiteral("/fonts"));
    for (const QString &f : fonts.entryList({QStringLiteral("*.ttf")}, QDir::Files))
        QFontDatabase::addApplicationFont(fonts.filePath(f));
    QFont font = QGuiApplication::font();
    font.setFamilies({QStringLiteral("Noto Sans"), QStringLiteral("Noto Sans CJK JP"), QStringLiteral("Noto Sans Arabic"),
                      QStringLiteral("Noto Color Emoji")});
    QGuiApplication::setFont(font);

    // SPEC §1: a page cannot reach serve-remote.py on localhost, so remote images come from
    // store/remote/ next to the page, as a mail service's image proxy would serve them.
    const QUrl page(QString::fromStdString(val::global("location")["href"].as<std::string>()));
    mail::setImageProxy(QStringLiteral("http://localhost:8737/remote/"),
                        page.resolved(QUrl(QStringLiteral("store/remote/"))).toString());
}

// The page's own functions, set on the module before main runs (index.html).
static void callPage(const char *name) {
    const val f = val::module_property(name);
    if (f.typeOf().as<std::string>() == "function") f();
}

void signalFirstFrame(QQmlApplicationEngine &engine) {
    // main has run once the loader's promise settles, but the first frame is still queued then:
    // fetching the store at that point would compete with it. frameSwapped follows the frame's
    // draw calls.
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreated, &engine, [](QObject *root) {
        if (auto *window = qobject_cast<QQuickWindow *>(root))
            QObject::connect(window, &QQuickWindow::frameSwapped, window, [] { callPage("firstFrame"); },
                             Qt::SingleShotConnection);
    });
}

void fetchStore() { callPage("fetchStore"); }

static val objectUrl(const QString &mime, const QByteArray &bytes) {
    // A copy: the view into the heap is gone once the QByteArray is.
    const val view(emscripten::typed_memory_view(bytes.size(), reinterpret_cast<const unsigned char *>(bytes.constData())));
    val parts = val::array();
    parts.call<void>("push", val::global("Uint8Array").new_(view));
    val options = val::object();
    options.set("type", mime.toStdString());
    return val::global("URL").call<val>("createObjectURL", val::global("Blob").new_(parts, options));
}

static void revokeLater(const val &url) {
    val::global("setTimeout")(val::global("URL")["revokeObjectURL"].call<val>("bind", val::global("URL"), url), 60000);
}

void download(const QString &name, const QString &mime, const QByteArray &bytes) {
    const val url = objectUrl(mime, bytes);
    val a = val::global("document").call<val>("createElement", std::string("a"));
    a.set("href", url);
    a.set("download", (name.isEmpty() ? QStringLiteral("attachment") : name).toStdString());
    a.call<void>("click");
    revokeLater(url);
}

void open(const QString &mime, const QByteArray &bytes) {
    const val url = objectUrl(mime, bytes);
    val::global("window").call<val>("open", url, std::string("_blank"), std::string("noopener"));
    revokeLater(url);
}

} // namespace wasm

// index.html, once it has written the store's files: Mail reads them and the rows arrive; or once a
// request for them failed: the list says why and offers Retry.
EMSCRIPTEN_BINDINGS(inbox) {
    emscripten::function("storeArrived", &Mail::storeArrived);
    emscripten::function("storeFailed", &Mail::storeFailed);
}
