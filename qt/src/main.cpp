#include "images.h"
#include "mail.h"

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQuickStyle>
#include <QQuickWindow>

#ifdef Q_OS_WASM
#include "wasm.h" // qt-wasm/src: the page's store, fonts and downloads
#endif

int main(int argc, char **argv) {
    QGuiApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("inbox"));
    QQuickStyle::setStyle(QStringLiteral("Basic"));
#ifdef Q_OS_WASM
    wasm::setUp();
#endif
    // SPEC §1: the store is named by MAIL_STORE, never by an argument.
    const QString dir = qEnvironmentVariable("MAIL_STORE");
    if (dir.isEmpty()) {
        qCritical("MAIL_STORE is not set");
        return 1;
    }
    QQmlApplicationEngine engine;
    QString error;
    if (!Mail::start(&engine, dir, &error)) {
        qCritical("%s", qPrintable(error));
        return 1;
    }
    engine.addImageProvider(QStringLiteral("mail"), new mail::Images(&Mail::store()));
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &app, [] { QCoreApplication::exit(1); },
                     Qt::QueuedConnection);
#if QT_CONFIG(thread)
    // Window first, rows after: Mail takes the store once the window has swapped its first frame.
    // frameSwapped may come from the render thread; Mail lives on this one, so the call is queued.
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreated, &app, [&engine](QObject *root) {
        auto *mail = engine.singletonInstance<Mail *>("Inbox", "Mail");
        if (!mail) return;
        if (auto *window = qobject_cast<QQuickWindow *>(root))
            QObject::connect(window, &QQuickWindow::frameSwapped, mail, &Mail::shown, Qt::SingleShotConnection);
        else
            mail->shown();
    });
#endif
#ifdef Q_OS_WASM
    wasm::signalFirstFrame(engine);
#endif
    engine.loadFromModule("Inbox", "Main");
    return app.exec();
}
