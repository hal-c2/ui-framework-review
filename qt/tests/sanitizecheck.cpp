// Prints what the sanitiser makes of an HTML file (SPEC §4):
//   sanitizecheck <file.html> [remote|blocked] [fit width]
#include "sanitize.h"

#include <QFile>
#include <QGuiApplication>

#include <cstdio>

int main(int argc, char **argv) {
    QGuiApplication app(argc, argv);
    if (argc < 2) return 2;
    QFile f(QString::fromLocal8Bit(argv[1]));
    if (!f.open(QIODevice::ReadOnly)) return 2;
    const bool remote = argc > 2 && qstrcmp(argv[2], "remote") == 0;
    const qreal fit = argc > 3 ? QByteArray(argv[3]).toDouble() : 0;
    const mail::Sanitized s = mail::sanitize(QString::fromUtf8(f.readAll()), remote, [](const QString &cid) {
        return QStringLiteral("image://mail/part/0/%1").arg(cid);
    }, fit);
    std::printf("%s\nblocked: %d\n", qPrintable(s.html), s.blocked);
    return 0;
}
