#include "store.h"

#include <KMime/Message>
#include <KMime/Util>

#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QLocale>
#include <QRecursiveMutex>
#include <QRegularExpression>
#include <QTimeZone>
#include <QtConcurrent/QtConcurrentMap>

#include <algorithm>
#include <array>

namespace mail {

QString folderName(int folder) {
    static const char *names[] = {"Inbox", "Sent", "Archive", "Drafts"};
    return QString::fromLatin1(names[folder]);
}

static QByteArray bracketed(const QByteArray &id) {
    return id.isEmpty() || id.startsWith('<') ? id : '<' + id + '>';
}

QList<KMime::Content *> leaves(KMime::Content *c) {
    if (!c->contentType()->isMultipart()) return {c};
    QList<KMime::Content *> out;
    for (KMime::Content *k : c->contents()) out += leaves(k);
    return out;
}

bool isAttachment(KMime::Content *c) {
    const auto *d = c->contentDisposition(KMime::DontCreate);
    return d && d->disposition() == KMime::Headers::CDattachment;
}

static QString textOf(KMime::Content *c) {
    QString s = c->decodedText();
    s.replace(QLatin1String("\r\n"), QLatin1String("\n"));
    return s;
}

QString bodyText(KMime::Message *m, bool *hasHtml) {
    KMime::Content *plain = nullptr, *html = nullptr;
    for (KMime::Content *c : leaves(m)) {
        if (isAttachment(c)) continue;
        const QByteArray type = c->contentType()->mimeType();
        if (type == "text/plain" && !plain) plain = c;
        else if (type == "text/html" && !html) html = c;
    }
    if (hasHtml) *hasHtml = html != nullptr;
    if (plain) return textOf(plain);
    return html ? htmlText(textOf(html)) : QString();
}

static QList<Addr> addrs(const QList<KMime::Types::Mailbox> &boxes) {
    QList<Addr> out;
    for (const auto &b : boxes) out.append({b.name(), QString::fromUtf8(b.address())});
    return out;
}

// What one worker thread reads from one file.
struct Store::Parsed {
    Message msg;
    QStringList words[3];
};

// KMime and KCodecs keep their charset caches in shared lists without a lock (parsing on several
// threads crashed in KMime::cachedCharset). Header parsing reaches them and Content::parse() parses
// every header, so parsing holds this; reading the parsed message after that touches only its own
// object and runs unlocked, in parallel with the other threads' parsing.
static QRecursiveMutex kmimeLock;

static QByteArray readFile(const QString &path) {
    QFile f(path);
    if (!f.open(QIODevice::ReadOnly)) return {};
    // KMime keeps content with LF line ends, as mail is stored locally; the store's files are CRLF.
    return KMime::CRLFtoLF(f.readAll());
}

static std::shared_ptr<KMime::Message> parse(const QByteArray &lf) {
    if (lf.isEmpty()) return nullptr;
    QMutexLocker lock(&kmimeLock);
    auto m = std::make_shared<KMime::Message>();
    m->setContent(lf);
    m->parse();
    return m;
}

// mboxrd, as corpus/generate.py writes it: a "From " line opens each message, which ends with
// one empty line, and a line of the message that reads ">…>From " has one '>' more.
static QList<std::pair<qint64, qint64>> mboxSpans(const QByteArray &box) {
    QList<std::pair<qint64, qint64>> spans;
    qint64 start = -1;
    auto close = [&](qint64 end) {
        if (start < 0) return;
        if (end > start && box.at(end - 1) == '\n') --end; // the empty line after the message
        spans.append({start, end - start});
    };
    for (qint64 pos = 0; pos < box.size();) {
        qint64 eol = box.indexOf('\n', pos);
        if (eol < 0) eol = box.size();
        if (QByteArrayView(box).sliced(pos).startsWith("From ")) {
            close(pos);
            start = eol + 1;
        }
        pos = eol + 1;
    }
    close(box.size());
    return spans;
}

static QByteArray unescapeMboxrd(QByteArrayView span) {
    if (!span.startsWith('>') && !span.contains("\n>")) return span.toByteArray();
    QByteArray out;
    out.reserve(span.size());
    for (qsizetype pos = 0; pos < span.size();) {
        qsizetype eol = span.indexOf('\n', pos);
        eol = eol < 0 ? span.size() : eol + 1;
        QByteArrayView line = span.sliced(pos, eol - pos);
        qsizetype quotes = 0;
        while (quotes < line.size() && line.at(quotes) == '>') ++quotes;
        if (quotes > 0 && line.sliced(quotes).startsWith("From ")) line = line.sliced(1);
        out.append(line);
        pos = eol;
    }
    return out;
}

static QStringList uniqueWords(const QString &text) {
    QStringList w = words(text);
    std::sort(w.begin(), w.end());
    w.erase(std::unique(w.begin(), w.end()), w.end());
    return w;
}

// Where one message is read from, and its name in flags.json.
struct Source {
    int folder;
    QString file, path;
    int box = -1;
    qint64 offset = 0, length = 0;
};

static Store::Parsed readMessage(const Source &src, const QByteArray &lf) {
    Store::Parsed p;
    Message &msg = p.msg;
    msg.folder = src.folder;
    msg.file = src.file;
    msg.path = src.path;
    msg.box = src.box;
    msg.offset = src.offset;
    msg.length = src.length;
    auto m = parse(lf);
    if (!m) return p;
    const KMime::Message *cm = m.get();
    if (auto *h = cm->messageID()) msg.mid = bracketed(h->identifier());
    if (auto *h = cm->references())
        for (const QByteArray &id : h->identifiers()) msg.references.append(bracketed(id));
    QByteArray inReplyTo;
    if (auto *h = cm->inReplyTo(); h && !h->identifiers().isEmpty()) inReplyTo = bracketed(h->identifiers().first());
    msg.root = !msg.references.isEmpty() ? msg.references.first() : !inReplyTo.isEmpty() ? inReplyTo : msg.mid;
    if (auto *h = cm->subject()) msg.subject = h->asUnicodeString();
    if (auto *h = cm->from(); h && !h->mailboxes().isEmpty()) msg.from = addrs(h->mailboxes()).first();
    if (auto *h = cm->to()) msg.to = addrs(h->mailboxes());
    if (auto *h = cm->cc()) msg.cc = addrs(h->mailboxes());
    if (auto *h = cm->date()) msg.date = h->dateTime().toSecsSinceEpoch();
    const QString text = bodyText(m.get(), &msg.hasHtml);
    for (KMime::Content *c : leaves(m.get()))
        if (isAttachment(c)) msg.hasAttachments = true;
    m.reset();
    msg.snippet = snippet(text);
    p.words[0] = uniqueWords(msg.subject);
    p.words[1] = uniqueWords(msg.from.name + u' ' + msg.from.address);
    p.words[2] = uniqueWords(text);
    return p;
}

Store::Store() = default;
Store::~Store() = default;

int Store::intern(const QString &w) {
    auto it = m_ids.constFind(w);
    if (it != m_ids.cend()) return *it;
    const int id = int(m_dict.size());
    m_dict.append(w);
    m_ids.insert(w, id);
    return id;
}

void Store::add(Parsed &&p) {
    for (int f = 0; f < 3; ++f) {
        auto &ids = p.msg.words[f];
        ids.reserve(p.words[f].size());
        for (const QString &w : std::as_const(p.words[f])) ids.push_back(intern(w));
        std::sort(ids.begin(), ids.end());
    }
    m_threads[p.msg.root].append(int(m_msgs.size()));
    m_msgs.push_back(std::move(p.msg));
    m_base.clear();
}

bool Store::open(const QString &dir, QString *error) {
    QFile flagsFile(dir + QLatin1String("/flags.json"));
    QJsonObject flags;
    if (flagsFile.open(QIODevice::ReadOnly)) flags = QJsonDocument::fromJson(flagsFile.readAll()).object();
    QList<Source> sources;
    for (int f = 0; f < FolderCount; ++f) {
        QDir d(dir + u'/' + folderName(f));
        for (const QString &name : d.entryList({QStringLiteral("*.eml")}, QDir::Files, QDir::Name))
            sources.append({f, folderName(f) + u'/' + name, d.filePath(name)});
    }
    // A web build is given the folders as mbox files only (SPEC §1).
    if (sources.isEmpty() && readMboxes(dir)) {
        for (int f = 0; f < FolderCount; ++f) {
            int n = 0;
            for (const auto &[offset, length] : mboxSpans(m_mbox[f]))
                sources.append({f, QStringLiteral("%1/%2.eml").arg(folderName(f)).arg(++n, 5, 10, QLatin1Char('0')), {},
                                f, offset, length});
        }
    }
    if (sources.isEmpty()) {
        *error = QStringLiteral("no .eml or .mbox files under %1").arg(dir);
        return false;
    }
    auto read = [this](const Source &src) {
        return readMessage(src, src.box < 0 ? readFile(src.path)
                                            : unescapeMboxrd(QByteArrayView(m_mbox[src.box]).sliced(src.offset, src.length)));
    };
#if QT_CONFIG(thread)
    // Parsing is most of start-up; every core takes a share.
    QList<Parsed> parsed = QtConcurrent::blockingMapped(sources, read);
#else
    // A single-threaded build (WebAssembly without threads) has one core to give.
    QList<Parsed> parsed;
    parsed.reserve(sources.size());
    for (const Source &src : sources) parsed.append(read(src));
#endif
    m_msgs.reserve(parsed.size());
    for (Parsed &p : parsed) {
        const QJsonArray fl = flags.value(p.msg.file).toArray();
        p.msg.seen = fl.contains(QStringLiteral("seen"));
        p.msg.flagged = fl.contains(QStringLiteral("flagged"));
        add(std::move(p));
    }
    return true;
}

void Store::adopt(Store &&other) {
    m_msgs = std::move(other.m_msgs);
    for (int f = 0; f < FolderCount; ++f) m_mbox[f] = std::move(other.m_mbox[f]);
    m_threads = std::move(other.m_threads);
    m_ids = std::move(other.m_ids);
    m_dict = std::move(other.m_dict);
    m_base.clear();
    QMutexLocker lock(&m_cacheLock);
    m_cache.clear();
}

bool Store::readMboxes(const QString &dir) {
    bool any = false;
    for (int f = 0; f < FolderCount; ++f) {
        QFile file(QStringLiteral("%1/%2.mbox").arg(dir, folderName(f)));
        if (!file.open(QIODevice::ReadOnly)) continue;
        m_mbox[f] = file.readAll();
        any = true;
#ifdef Q_OS_WASM
        // The page wrote it into the in-memory file system; one copy is enough.
        file.remove();
#endif
    }
    return any;
}

QByteArray Store::raw(int i) const {
    const Message &m = m_msgs[i];
    return m.box < 0 ? readFile(m.path) : unescapeMboxrd(QByteArrayView(m_mbox[m.box]).sliced(m.offset, m.length));
}

static bool newer(const Message &a, const Message &b) {
    return a.date != b.date ? a.date > b.date : a.mid > b.mid;
}

QList<Row> Store::rows(int folder, const QString &query, QStringList *queryWords) const {
    auto base = m_base.constFind(folder);
    if (base == m_base.cend()) {
        QList<Row> rows;
        for (auto it = m_threads.cbegin(); it != m_threads.cend(); ++it) {
            Row r;
            r.conversation = it.key();
            for (int i : it.value()) {
                if (m_msgs[i].folder != folder) continue;
                r.here.append(i);
                if (r.newest < 0 || newer(m_msgs[i], m_msgs[r.newest])) r.newest = i;
            }
            if (!r.here.isEmpty()) rows.append(std::move(r));
        }
        std::sort(rows.begin(), rows.end(), [this](const Row &a, const Row &b) {
            const qint64 da = m_msgs[a.newest].date, db = m_msgs[b.newest].date;
            return da != db ? da > db : a.conversation < b.conversation;
        });
        base = m_base.insert(folder, rows);
    }
    const QStringList q = words(query);
    if (queryWords) *queryWords = q;
    if (q.isEmpty()) return *base;

    // Which dictionary words each query word matches, worked out once per query.
    std::vector<std::vector<char>> hit(q.size(), std::vector<char>(m_dict.size(), 0));
    for (qsizetype k = 0; k < q.size(); ++k) {
        const bool last = k == q.size() - 1;
        if (!isCjk(q[k]) && !last) {
            if (auto it = m_ids.constFind(q[k]); it != m_ids.cend()) hit[k][*it] = 1;
            continue;
        }
        for (qsizetype id = 0; id < m_dict.size(); ++id) hit[k][id] = matches(q[k], m_dict[id], last);
    }
    static constexpr int weight[3] = {4, 2, 1};
    auto score = [&](const Message &m) {
        int total = 0;
        for (qsizetype k = 0; k < q.size(); ++k) {
            int best = 0;
            for (int f = 0; f < 3 && !best; ++f)
                if (std::any_of(m.words[f].begin(), m.words[f].end(), [&](int id) { return hit[k][id]; }))
                    best = weight[f];
            if (!best) return -1;
            total += best;
        }
        return total;
    };
    QList<Row> hits;
    for (const Row &r : *base) {
        int best = -1;
        for (int i : r.here) best = std::max(best, score(m_msgs[i]));
        if (best < 0) continue;
        Row h = r;
        h.score = best;
        hits.append(std::move(h));
    }
    std::stable_sort(hits.begin(), hits.end(), [](const Row &a, const Row &b) { return a.score > b.score; });
    return hits;
}

const QList<int> &Store::thread(const QByteArray &root) const {
    static const QList<int> none;
    auto it = m_threads.constFind(root);
    return it == m_threads.cend() ? none : *it;
}

QList<int> Store::threadOldestFirst(const QByteArray &root) const {
    QList<int> t = thread(root);
    std::sort(t.begin(), t.end(), [this](int a, int b) { return newer(m_msgs[b], m_msgs[a]); });
    return t;
}

int Store::unread(int folder) const {
    return int(std::count_if(m_msgs.begin(), m_msgs.end(), [folder](const Message &m) { return m.folder == folder && !m.seen; }));
}

int Store::count(int folder) const {
    return int(std::count_if(m_msgs.begin(), m_msgs.end(), [folder](const Message &m) { return m.folder == folder; }));
}

bool Store::unread(const Row &row) const {
    return std::any_of(row.here.begin(), row.here.end(), [this](int i) { return !m_msgs[i].seen; });
}

bool Store::starred(const Row &row) const {
    return std::any_of(row.here.begin(), row.here.end(), [this](int i) { return m_msgs[i].flagged; });
}

bool Store::attachment(const Row &row) const {
    const QList<int> &t = thread(row.conversation);
    return std::any_of(t.begin(), t.end(), [this](int i) { return m_msgs[i].hasAttachments; });
}

std::shared_ptr<KMime::Message> Store::parsed(int i) const {
    QMutexLocker lock(&m_cacheLock);
    for (qsizetype k = 0; k < m_cache.size(); ++k) {
        if (m_cache[k].first != i) continue;
        m_cache.move(k, 0);
        return m_cache.first().second;
    }
    auto m = parse(raw(i));
    if (!m) return nullptr;
    m_cache.prepend({i, m});
    if (m_cache.size() > 8) m_cache.removeLast();
    return m;
}

Body Store::body(int i) const {
    QMutexLocker lock(&kmimeLock);
    Body b;
    auto m = parsed(i);
    if (!m) return b;
    b.text = bodyText(m.get());
    const QList<KMime::Content *> parts = leaves(m.get());
    bool seenPlain = false;
    for (int k = 0; k < parts.size(); ++k) {
        KMime::Content *c = parts[k];
        const QString type = QString::fromLatin1(c->contentType()->mimeType());
        if (isAttachment(c)) {
            QString name = c->contentDisposition()->filename();
            if (name.isEmpty()) name = c->contentType()->name();
            b.attachments.append({name, type, {}, c->decodedBody().size(), k});
            continue;
        }
        if (type == QLatin1String("text/html") && b.html.isNull()) b.html = textOf(c);
        if (type == QLatin1String("text/plain") && !seenPlain) {
            seenPlain = true;
            b.flowed = c->contentType()->parameter("format").compare(QLatin1String("flowed"), Qt::CaseInsensitive) == 0;
        }
        if (auto *id = c->contentID(KMime::DontCreate))
            b.inlineParts.append({{}, type, QString::fromUtf8(id->identifier()), 0, k});
    }
    return b;
}

QByteArray Store::partBytes(int i, int leaf) const {
    QMutexLocker lock(&kmimeLock);
    auto m = parsed(i);
    if (!m) return {};
    const QList<KMime::Content *> parts = leaves(m.get());
    return leaf >= 0 && leaf < parts.size() ? parts[leaf]->decodedBody() : QByteArray();
}

void Store::archive(const QByteArray &root) {
    for (int i : thread(root)) {
        Message &m = m_msgs[i];
        if (m.folder != Inbox) continue;
        m.folder = Archive;
    }
    m_base.clear();
}

bool Store::saveDraft(const QString &dir, int replyTo, const QString &to, const QString &cc,
                      const QString &subject, const QString &body, QString *error) {
    QDir d(dir);
    if (!d.mkpath(QStringLiteral("."))) {
        *error = QStringLiteral("cannot create %1").arg(dir);
        return false;
    }
    int next = 0;
    for (const QString &name : d.entryList({QStringLiteral("*.eml")}, QDir::Files))
        next = std::max(next, QFileInfo(name).baseName().toInt());
    for (const Message &m : m_msgs)
        if (m.folder == Drafts) next = std::max(next, QFileInfo(m.file).baseName().toInt());
    ++next;
    const QString name = QStringLiteral("%1.eml").arg(next, 5, 10, QLatin1Char('0'));

    QMutexLocker lock(&kmimeLock);
    KMime::Message m;
    m.from()->fromUnicodeString(QStringLiteral("Ada Okafor <ada@example.com>"));
    m.to()->fromUnicodeString(to);
    if (!cc.trimmed().isEmpty()) m.cc()->fromUnicodeString(cc);
    m.subject()->fromUnicodeString(subject);
    m.date()->setDateTime(QDateTime::fromSecsSinceEpoch(Now, QTimeZone::UTC));
    m.messageID()->from7BitString(QStringLiteral("<draft-%1.%2@example.com>").arg(next).arg(Now).toLatin1());
    if (replyTo >= 0) {
        const Message &o = m_msgs[replyTo];
        m.inReplyTo()->from7BitString(o.mid);
        m.references()->from7BitString((o.references + QList<QByteArray>{o.mid}).join(' '));
    }
    m.contentType()->setMimeType("text/plain");
    m.contentType()->setCharset("utf-8");
    m.contentTransferEncoding()->setEncoding(KMime::Headers::CEquPr);
    m.setBody(body.toUtf8());
    m.assemble();

    QFile f(d.filePath(name));
    if (!f.open(QIODevice::WriteOnly) || f.write(m.encodedContent(KMime::NewlineType::CRLF)) < 0) {
        *error = f.errorString();
        return false;
    }
    f.close();
    // Still locked: the image provider's threads read m_msgs, and add() may move it.
    Parsed p = readMessage({Drafts, folderName(Drafts) + u'/' + name, f.fileName()}, readFile(f.fileName()));
    p.msg.seen = true;
    add(std::move(p));
    return true;
}

QString dateText(qint64 secs, bool japanese) {
    const QDateTime t = QDateTime::fromSecsSinceEpoch(secs, QTimeZone::UTC);
    const QDateTime now = QDateTime::fromSecsSinceEpoch(Now, QTimeZone::UTC);
    if (t.date() == now.date()) return t.toString(QStringLiteral("HH:mm"));
    if (t.date().year() == now.date().year())
        return japanese ? QStringLiteral("%1月%2日").arg(t.date().month()).arg(t.date().day())
                        : QLocale(QLocale::English).toString(t, QStringLiteral("MMM d"));
    return t.toString(QStringLiteral("yyyy-MM-dd"));
}

static QString firstChar(const QString &s, qsizetype at) {
    return s.sliced(at, s.at(at).isHighSurrogate() && at + 1 < s.size() ? 2 : 1);
}

QString initials(const Addr &a) {
    QList<Word> w = wordSpans(a.name);
    const QString &src = w.isEmpty() ? a.address : a.name;
    if (w.isEmpty()) w = wordSpans(a.address);
    QString out;
    for (qsizetype k = 0; k < std::min<qsizetype>(2, w.size()); ++k) out += firstChar(src, w[k].span.start);
    return out.toUpper();
}

int avatarHue(const QString &address) {
    static const auto table = [] {
        std::array<quint32, 256> t{};
        for (quint32 n = 0; n < 256; ++n) {
            quint32 c = n;
            for (int k = 0; k < 8; ++k) c = c & 1 ? 0xedb88320u ^ (c >> 1) : c >> 1;
            t[n] = c;
        }
        return t;
    }();
    quint32 crc = 0xffffffffu;
    for (const char ch : address.toLower().toUtf8()) crc = table[(crc ^ quint8(ch)) & 0xff] ^ (crc >> 8);
    return int((crc ^ 0xffffffffu) % 360);
}

QString formatSize(qint64 bytes, const QLocale &locale) {
    return locale.formattedDataSize(bytes, 1, QLocale::DataSizeSIFormat);
}

QList<Addr> parseAddresses(const QString &field) {
    static const QRegularExpression named(QStringLiteral("^(.*?)\\s*<([^<>]*)>$"));
    QList<Addr> out;
    for (const QString &raw : field.split(u',')) {
        const QString e = raw.trimmed();
        if (e.isEmpty()) continue;
        const auto m = named.match(e);
        if (m.hasMatch()) out.append({m.captured(1).remove(u'"').trimmed(), m.captured(2).trimmed()});
        else out.append({{}, e});
    }
    return out;
}

ToError validateTo(const QString &to) {
    static const QRegularExpression address(QStringLiteral("^[^\\s@<>,]+@[^\\s@<>,.]+(\\.[^\\s@<>,.]+)+$"));
    static const QRegularExpression named(QStringLiteral("^[^<>]*<([^<>]*)>$"));
    bool any = false;
    for (const QString &raw : to.split(u',')) {
        const QString e = raw.trimmed();
        if (e.isEmpty()) continue;
        any = true;
        const auto m = named.match(e);
        if (!address.match(m.hasMatch() ? m.captured(1).trimmed() : e).hasMatch()) return {ToError::Invalid, e};
    }
    return any ? ToError{} : ToError{ToError::Required, {}};
}

} // namespace mail
