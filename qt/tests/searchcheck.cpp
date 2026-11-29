// Runs this entry's own store and search over every case of corpus/search-cases.json
// and compares each row with the reference's (SPEC §3).
//   searchcheck <search-cases.json> small|large <store>
#include "store.h"

#include <QCoreApplication>
#include <QDateTime>
#include <QElapsedTimer>
#include <QFile>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QTimeZone>

#include <cstdio>

using namespace mail;

static qsizetype codePoints(const QString &s, qsizetype end) {
    qsizetype n = 0;
    for (qsizetype i = 0; i < end; ++i)
        if (!s.at(i).isLowSurrogate()) ++n;
    return n;
}

static QJsonArray marksJson(const QString &text, const QStringList &q) {
    QJsonArray out;
    for (const Span &s : marks(text, q)) out.append(QJsonArray{codePoints(text, s.start), codePoints(text, s.end)});
    return out;
}

static QJsonObject rowJson(const Store &store, const Row &r, const QStringList &q) {
    const Message &m = store.at(r.newest);
    const QString sender = m.from.display();
    const QString subject = stripPrefix(m.subject);
    QJsonObject o{
        {"conversation", QString::fromUtf8(r.conversation)},
        {"file", m.file},
        {"sender", sender},
        {"subject", subject},
        {"date", QDateTime::fromSecsSinceEpoch(m.date, QTimeZone::UTC).toString(Qt::ISODate)},
        {"count", store.thread(r.conversation).size()},
        {"unread", store.unread(r)},
        {"starred", store.starred(r)},
        {"attachment", store.attachment(r)},
        {"snippet", m.snippet},
    };
    if (r.score >= 0) o["score"] = r.score;
    if (!q.isEmpty()) {
        o["subject_marks"] = marksJson(subject, q);
        o["sender_marks"] = marksJson(sender, q);
    }
    return o;
}

int main(int argc, char **argv) {
    QCoreApplication app(argc, argv);
    if (argc != 4) {
        std::fprintf(stderr, "usage: searchcheck <search-cases.json> small|large <store>\n");
        return 2;
    }
    QFile f(QString::fromLocal8Bit(argv[1]));
    if (!f.open(QIODevice::ReadOnly)) return 2;
    const QJsonObject set = QJsonDocument::fromJson(f.readAll()).object().value(QLatin1String(argv[2])).toObject();

    QElapsedTimer t;
    t.start();
    Store store;
    QString error;
    if (!store.open(QString::fromLocal8Bit(argv[3]), &error)) {
        std::fprintf(stderr, "%s\n", qPrintable(error));
        return 2;
    }
    std::printf("loaded %lld messages in %lld ms\n", qlonglong(store.size()), qlonglong(t.elapsed()));

    int failed = 0;
    const QJsonObject summary = set.value("summary").toObject();
    for (int f = 0; f < FolderCount; ++f) {
        const QJsonObject want = summary.value(folderName(f)).toObject();
        const QJsonObject got{{"messages", store.count(f)}, {"unread", store.unread(f)},
                              {"conversations", store.rows(f, {}).size()}};
        if (got != want) {
            ++failed;
            std::printf("summary %s: got %s want %s\n", qPrintable(folderName(f)),
                        QJsonDocument(got).toJson(QJsonDocument::Compact).constData(),
                        QJsonDocument(want).toJson(QJsonDocument::Compact).constData());
        }
    }
    const QJsonArray cases = set.value("cases").toArray();
    int passed = 0;
    for (const QJsonValue &v : cases) {
        const QJsonObject c = v.toObject();
        const int folder = QStringList{"Inbox", "Sent", "Archive", "Drafts"}.indexOf(c.value("folder").toString());
        const QString query = c.value("query").toString();
        QElapsedTimer qt;
        qt.start();
        QStringList q;
        const QList<Row> rows = store.rows(folder, query, &q);
        const qint64 us = qt.nsecsElapsed() / 1000;
        QStringList problems;
        if (rows.size() != c.value("count").toInt())
            problems << QStringLiteral("count %1, want %2").arg(rows.size()).arg(c.value("count").toInt());
        const QJsonArray top = c.value("top").toArray();
        for (qsizetype k = 0; k < top.size(); ++k) {
            if (k >= rows.size()) {
                problems << QStringLiteral("row %1 missing").arg(k);
                break;
            }
            const QJsonObject want = top[k].toObject(), got = rowJson(store, rows[k], q);
            for (auto it = want.begin(); it != want.end(); ++it)
                if (got.value(it.key()) != it.value())
                    problems << QStringLiteral("row %1 %2: got %3 want %4")
                                    .arg(k)
                                    .arg(it.key(),
                                         QString::fromUtf8(QJsonDocument(QJsonArray{got.value(it.key())}).toJson(QJsonDocument::Compact)),
                                         QString::fromUtf8(QJsonDocument(QJsonArray{it.value()}).toJson(QJsonDocument::Compact)));
            for (auto it = got.begin(); it != got.end(); ++it)
                if (!want.contains(it.key())) problems << QStringLiteral("row %1 has %2").arg(k).arg(it.key());
        }
        const bool ok = problems.isEmpty();
        passed += ok;
        std::printf("%s %-8s %-22s %6lld rows %8lld us\n", ok ? "ok  " : "FAIL", qPrintable(folderName(folder)),
                    qPrintable(QStringLiteral("\"%1\"").arg(query)), qlonglong(rows.size()), qlonglong(us));
        for (const QString &p : problems.mid(0, 6)) std::printf("       %s\n", qPrintable(p));
    }
    std::printf("%s: %d/%lld cases agree, summary %s\n", argv[2], passed, qlonglong(cases.size()), failed ? "differs" : "agrees");
    return passed == cases.size() && !failed ? 0 : 1;
}
