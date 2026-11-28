#include "avatarprovider.h"
#include "controller.h"
#include <QDir>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQuickStyle>
#include <QQuickWindow>

// Where the fixture is: INBOX_DATA, the first argument, next to the binary, or one up.
static QString findData(const QStringList &args) {
    QStringList tries;
    if (qEnvironmentVariableIsSet("INBOX_DATA")) tries << qEnvironmentVariable("INBOX_DATA");
    if (args.size() > 1) tries << args[1];
    tries << QCoreApplication::applicationDirPath() + "/data" << QCoreApplication::applicationDirPath() + "/../data";
    for (const QString &t : tries)
        if (QFile::exists(t + "/issues.json")) return QDir(t).canonicalPath();
    return {};
}

int main(int argc, char **argv) {
    QGuiApplication app(argc, argv);
    app.setApplicationName("inbox");
    QQuickStyle::setStyle("Basic");
    const QString dir = findData(app.arguments());
    if (dir.isEmpty()) { qCritical("issues.json not found: pass the data directory or set INBOX_DATA"); return 1; }
    IssueModel model;
    if (!model.load(dir + "/issues.json")) { qCritical("could not read issues.json"); return 1; }

    QQmlApplicationEngine engine;
    engine.addImageProvider("avatar", new AvatarProvider(dir));
    new InboxController(&model, &engine);
    // English has its own catalogue too, for the plural forms.
    InboxController::s_instance->setLanguage("en");
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &app, [] { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.loadFromModule("Inbox", "Main");
    return app.exec();
}
