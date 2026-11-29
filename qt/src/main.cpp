#include "images.h"
#include "mail.h"

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQuickStyle>

int main(int argc, char **argv) {
    QGuiApplication app(argc, argv);
    app.setApplicationName(QStringLiteral("inbox"));
    QQuickStyle::setStyle(QStringLiteral("Basic"));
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
    engine.loadFromModule("Inbox", "Main");
    return app.exec();
}
