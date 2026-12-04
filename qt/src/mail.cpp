#include "mail.h"
#include "images.h"
#include "sanitize.h"

#include <QCoreApplication>
#include <QDateTime>
#include <QDesktopServices>
#include <QDir>
#include <QFile>
#include <QNetworkAccessManager>
#include <QNetworkReply>
#include <QRegularExpression>
#include <QTextDocument>
#include <QTimeZone>
#include <QTranslator>
#include <QtConcurrent/QtConcurrentRun>
#include <QUrl>

#include <optional>

#ifdef Q_OS_WASM
#include "wasm.h"
#endif

using namespace mail;

// ConversationModel

ConversationModel::ConversationModel(const Store *store, QObject *parent) : QAbstractListModel(parent), m_store(store) {}

int ConversationModel::rowCount(const QModelIndex &parent) const { return parent.isValid() ? 0 : int(m_rows.size()); }

static QVariantList marksList(const QString &text, const QStringList &q) {
    QVariantList out;
    if (q.isEmpty()) return out;
    for (const Span &s : marks(text, q)) out.append(QVariant::fromValue(QList<int>{int(s.start), int(s.end)}));
    return out;
}

QVariant ConversationModel::data(const QModelIndex &index, int role) const {
    if (!index.isValid() || index.row() >= m_rows.size()) return {};
    const Row &r = m_rows[index.row()];
    const Message &m = m_store->at(r.newest);
    switch (role) {
    case SenderRole: return m.from.display();
    case SubjectRole: return stripPrefix(m.subject);
    case DateRole: return dateText(m.date, m_japanese);
    case CountRole: return int(m_store->thread(r.conversation).size());
    case UnreadRole: return m_store->unread(r);
    case StarredRole: return m_store->starred(r);
    case AttachmentRole: return m_store->attachment(r);
    case SnippetRole: return m.snippet;
    case InitialsRole: return initials(m.from);
    case HueRole: return avatarHue(m.from.address);
    case SubjectMarksRole: return marksList(stripPrefix(m.subject), m_query);
    case SenderMarksRole: return marksList(m.from.display(), m_query);
    }
    return {};
}

QHash<int, QByteArray> ConversationModel::roleNames() const {
    return {{SenderRole, "sender"},         {SubjectRole, "subject"},       {DateRole, "date"},
            {CountRole, "count"},           {UnreadRole, "unread"},         {StarredRole, "starred"},
            {AttachmentRole, "attachment"}, {SnippetRole, "snippet"},       {InitialsRole, "initials"},
            {HueRole, "hue"},               {SubjectMarksRole, "subjectMarks"}, {SenderMarksRole, "senderMarks"}};
}

void ConversationModel::reset(QList<Row> rows, QStringList queryWords) {
    beginResetModel();
    m_rows = std::move(rows);
    m_query = std::move(queryWords);
    endResetModel();
}

void ConversationModel::remove(int row) {
    beginRemoveRows({}, row, row);
    m_rows.removeAt(row);
    endRemoveRows();
}

void ConversationModel::changed(int row) {
    if (row >= 0 && row < m_rows.size()) emit dataChanged(index(row), index(row));
}

void ConversationModel::changedAll() {
    if (!m_rows.isEmpty()) emit dataChanged(index(0), index(int(m_rows.size()) - 1));
}

void ConversationModel::setJapanese(bool japanese) {
    if (m_japanese == japanese) return;
    m_japanese = japanese;
    if (!m_rows.isEmpty()) emit dataChanged(index(0), index(int(m_rows.size()) - 1), {DateRole});
}

int ConversationModel::find(const QByteArray &conversation) const {
    if (conversation.isEmpty()) return -1;
    for (int i = 0; i < m_rows.size(); ++i)
        if (m_rows[i].conversation == conversation) return i;
    return -1;
}

// Mail

static QQmlEngine *s_engine = nullptr;

static QTranslator *s_translator = nullptr;

// English has its own catalogue too, for the plural forms.
static void applyLanguage(const QString &language) {
    const bool ja = language == QLatin1String("ja");
    const QLocale locale(ja ? QLocale::Japanese : QLocale::English, ja ? QLocale::Japan : QLocale::UnitedStates);
    QLocale::setDefault(locale);
    if (!s_translator) s_translator = new QTranslator(QCoreApplication::instance());
    QCoreApplication::removeTranslator(s_translator);
    if (s_translator->load(locale, QStringLiteral("inbox"), QStringLiteral("_"), QStringLiteral(":/i18n")))
        QCoreApplication::installTranslator(s_translator);
}

Store &Mail::store() {
    static Store s;
    return s;
}

// The store being read (see Mail::start), until Mail takes it.
static std::optional<QFuture<Mail::Loaded>> s_loading;

#ifdef Q_OS_WASM
static QString s_dir;
static Mail *s_mail = nullptr;
static bool s_arrived = false; // before Mail was made
static QString s_failed;       // likewise
#endif

static Mail::Loaded readStore(const QString &dir) {
    Mail::Loaded l;
    l.store = std::make_shared<Store>();
    if (!l.store->open(dir, &l.error)) l.store.reset();
    return l;
}

bool Mail::start(QQmlEngine *engine, const QString &dir, QString *error) {
    s_engine = engine;
    applyLanguage(QStringLiteral("en"));
#if QT_CONFIG(thread)
    // The window shows first, with an empty store; a pool thread reads the store and the
    // rows arrive when Mail takes it over through a QFutureWatcher, once the window's first
    // frame is up (Mail::shown).
    s_loading = QtConcurrent::run(readStore, dir);
    Q_UNUSED(error);
    return true;
#elif defined(Q_OS_WASM)
    // This kit has no threads. The page writes the store's files once the window is up, then
    // calls storeArrived (qt-wasm/src/wasm.cpp), and the store is read there.
    s_dir = dir;
    Q_UNUSED(error);
    return true;
#else
    return store().open(dir, error);
#endif
}

Mail::Mail(QObject *parent) : QObject(parent), m_model(&store()) {
    m_engine = s_engine;
    requery();
    if (s_loading) {
        auto *watcher = new QFutureWatcher<Loaded>(this);
        connect(watcher, &QFutureWatcher<Loaded>::finished, this, [this, watcher] {
            Loaded l = watcher->result();
            watcher->deleteLater();
            s_loading.reset();
            // A small store can be read before the first frame: it waits for it.
            if (m_shown)
                loaded(l);
            else
                m_early = std::move(l);
        });
        watcher->setFuture(*s_loading);
    }
#ifdef Q_OS_WASM
    s_mail = this;
    if (s_arrived) loaded(readStore(s_dir));
    if (!s_failed.isEmpty()) setStoreError(s_failed);
#endif
}

void Mail::shown() {
    if (m_shown) return;
    m_shown = true;
#ifdef Q_OS_WASM
    // A page fetches the store only now, so the fetch does not compete with the first frame.
    wasm::firstFrame();
#endif
    if (m_early) {
        const Loaded l = std::move(*m_early);
        m_early.reset();
        loaded(l);
    }
}

#ifdef Q_OS_WASM
void Mail::storeArrived() {
    // From the page's script: run it from the event loop, as any other event.
    QMetaObject::invokeMethod(
        QCoreApplication::instance(),
        [] {
            if (s_mail)
                s_mail->loaded(readStore(s_dir));
            else
                s_arrived = true;
        },
        Qt::QueuedConnection);
}

void Mail::storeFailed(const std::string &why) {
    QMetaObject::invokeMethod(
        QCoreApplication::instance(),
        [error = QString::fromStdString(why)] {
            if (s_mail)
                s_mail->setStoreError(error);
            else
                s_failed = error;
        },
        Qt::QueuedConnection);
}
#endif

void Mail::setStoreError(const QString &error) {
    if (error == m_storeError) return;
    m_storeError = error;
    emit storeErrorChanged();
}

void Mail::retryStore() {
#ifdef Q_OS_WASM
    s_failed.clear();
    setStoreError({});
    wasm::fetchStore();
#endif
}

void Mail::loaded(const Loaded &l) {
    if (!l.store) {
#ifdef Q_OS_WASM
        // A page that exits leaves a dead canvas: say why, and Retry fetches the store again.
        setStoreError(l.error);
#else
        qCritical("%s", qPrintable(l.error));
        QCoreApplication::exit(1);
#endif
        return;
    }
    store().adopt(std::move(*l.store));
    requery();
    emit countsChanged();
}

Mail *Mail::create(QQmlEngine *engine, QJSEngine *) {
    s_engine = engine;
    return new Mail;
}

void Mail::setFolder(int folder) {
    if (folder == m_folder || folder < 0 || folder >= FolderCount) return;
    m_folder = folder;
    emit folderChanged();
    requery();
}

void Mail::setQuery(const QString &query) {
    if (query == m_query) return;
    m_query = query;
    requery();
    emit queryChanged();
}

void Mail::requery() {
    QStringList words;
    QList<Row> rows = store().rows(m_folder, m_query, &words);
    m_queryWords = words;
    m_model.reset(std::move(rows), words);
    emit rowsChanged();
    emit selectedChanged(); // the selection follows the conversation (SPEC §3)
}

QVariantList Mail::badges() const {
    QVariantList out;
    for (int f = 0; f < FolderCount; ++f) out.append(f == Drafts ? store().count(f) : store().unread(f));
    return out;
}

int Mail::selected() const { return m_model.find(m_selected); }

bool Mail::openStarred() const {
    if (m_open.isEmpty()) return false;
    const QList<int> &t = store().thread(m_open);
    return std::any_of(t.begin(), t.end(), [](int i) { return store().at(i).flagged; });
}

bool Mail::canArchive() const {
    if (m_open.isEmpty()) return false;
    const QList<int> &t = store().thread(m_open);
    return std::any_of(t.begin(), t.end(), [](int i) { return store().at(i).folder == Inbox; });
}

void Mail::select(int row) {
    if (row < 0 || row >= m_model.rowCount()) return;
    m_selected = m_model.row(row).conversation;
    emit selectedChanged();
}

static QVariantList names(const QList<Addr> &list) {
    QVariantList out;
    for (const Addr &a : list) out.append(a.display());
    return out;
}

static QString fileIcon(const QString &mime, const QString &name) {
    const QString ext = QFileInfo(name).suffix().toLower();
    if (mime.startsWith(QLatin1String("image/"))) return QStringLiteral("file-image");
    if (mime == QLatin1String("application/pdf")) return QStringLiteral("file-pdf");
    if (mime == QLatin1String("text/calendar") || ext == QLatin1String("ics")) return QStringLiteral("file-calendar");
    if (mime == QLatin1String("text/csv") || ext == QLatin1String("csv")) return QStringLiteral("file-table");
    if (mime.contains(QLatin1String("zip"))) return QStringLiteral("file-zip");
    if (mime.startsWith(QLatin1String("text/"))) return QStringLiteral("file-text");
    return QStringLiteral("file");
}

QString Mail::headerDate(qint64 secs) const {
    const QDateTime dt = QDateTime::fromSecsSinceEpoch(secs, QTimeZone::UTC);
    const bool ja = m_language == QLatin1String("ja");
    return QLocale(ja ? QLocale::Japanese : QLocale::English, ja ? QLocale::Japan : QLocale::UnitedStates)
        .toString(dt, ja ? QStringLiteral("yyyy年M月d日 H:mm") : QStringLiteral("MMM d, yyyy, HH:mm"));
}

void Mail::open(int row) {
    if (row < 0 || row >= m_model.rowCount()) return;
    m_selected = m_open = m_model.row(row).conversation;
    // Opening marks the conversation read (SPEC §4), every folder's messages.
    for (int i : store().thread(m_open)) store().setSeen(i, true);
    m_loadRemote = false;
    refreshOpen();
    m_model.changed(row);
    emit selectedChanged();
    emit countsChanged();
}

void Mail::refreshOpen() {
    m_message.clear();
    m_earlier.clear();
    m_openMessage = -1;
    if (!m_open.isEmpty()) {
        const QList<int> t = store().threadOldestFirst(m_open);
        m_openMessage = t.last();
        for (qsizetype k = 0; k + 1 < t.size(); ++k) {
            const Message &m = store().at(t[k]);
            m_earlier.append(QVariantMap{{"index", t[k]},
                                         {"sender", m.from.display()},
                                         {"date", dateText(m.date, m_language == QLatin1String("ja"))},
                                         {"snippet", m.snippet}});
        }
        const Message &m = store().at(m_openMessage);
        m_body = store().body(m_openMessage);
        const QLocale locale = QLocale();
        QVariantList attachments;
        for (qsizetype k = 0; k < m_body.attachments.size(); ++k) {
            const Part &p = m_body.attachments[k];
            const bool image = p.mime.startsWith(QLatin1String("image/"));
            attachments.append(QVariantMap{
                {"name", p.name},
                {"type", p.mime},
                {"size", formatSize(p.size, locale)},
                {"icon", fileIcon(p.mime, p.name)},
                {"image", image},
                {"url", QStringLiteral("image://mail/part/%1/%2").arg(m_openMessage).arg(p.leaf)},
            });
        }
        m_message = {
            {"index", m_openMessage},
            {"subject", m.subject},
            {"fromName", m.from.name},
            {"fromAddress", m.from.address},
            {"date", headerDate(m.date)},
            {"to", names(m.to)},
            {"cc", names(m.cc)},
            {"hasHtml", !m_body.html.isNull()},
            {"attachments", attachments},
        };
    }
    updateHtml();
    emit openChanged();
    emit flagsChanged();
}

// The HTML text's width: the 540 px body less the sheet's 12 px insets (SPEC §2, MessageView.qml).
static constexpr qreal HtmlWidth = 516;

void Mail::updateHtml() {
    m_waiting.clear();
    const bool hasHtml = m_openMessage >= 0 && !m_body.html.isNull();
    const int msg = m_openMessage;
    const QList<Part> inlineParts = m_body.inlineParts;
    const auto cidUrl = [msg, &inlineParts](const QString &cid) {
        for (const Part &p : inlineParts)
            if (p.cid == cid) return QStringLiteral("image://mail/part/%1/%2").arg(msg).arg(p.leaf);
        return QString();
    };
    const auto remoteUrl = [this](const QString &url) { return remoteImage(url); };
#if QT_CONFIG(thread)
    // Fitting lays the mail out twice to measure it, most of the cost of opening a newsletter
    // (FAIRNESS B5, qt/NOTES.md). A pool thread does that, as Qt's docs on rich text and threads
    // suggest, and the body arrives when it is through. The filter stays here: it is quick and
    // starts the remote image fetches this object owns. Its document goes to the pool as it is,
    // so the body is the same HTML as filtering and fitting in one go.
    Filtered filtered;
    if (hasHtml) filtered = filter(m_body.html, m_loadRemote, cidUrl, remoteUrl);
    m_blocked = filtered.blocked;
    const int request = ++m_htmlRequest;
    // Another message's body never shows under this one's header, nor remote images once they
    // are blocked again (the newsletter opened anew); otherwise this one's body stays until the
    // new fit replaces it (Load images, the language).
    if (m_htmlMessage != m_openMessage || !hasHtml || (m_htmlRemote && !m_loadRemote)) {
        m_html.clear();
        m_htmlRemote = false;
    }
    m_htmlMessage = m_openMessage;
    m_nextFit.reset();
    emit htmlChanged();
    if (!hasHtml) return;
    Fit fit{std::move(filtered.doc), request, m_loadRemote};
    // One fit at a time: a request made while one runs waits, and a newer one replaces it.
    if (m_fitting)
        m_nextFit = std::move(fit);
    else
        startFit(std::move(fit));
#else
    Sanitized s;
    if (hasHtml) s = sanitize(m_body.html, m_loadRemote, cidUrl, HtmlWidth, remoteUrl);
    m_blocked = s.blocked;
    m_html = s.html;
    emit htmlChanged();
#endif
}

#if QT_CONFIG(thread)
void Mail::startFit(Fit fit) {
    m_fitting = true;
    auto *watcher = new QFutureWatcher<QString>(this);
    connect(watcher, &QFutureWatcher<QString>::finished, this,
            [this, watcher, request = fit.request, remote = fit.remote] {
                watcher->deleteLater();
                m_fitting = false;
                if (request == m_htmlRequest) {
                    m_html = watcher->result();
                    m_htmlRemote = remote;
                    emit htmlChanged();
                }
                if (m_nextFit) {
                    Fit next = std::move(*m_nextFit);
                    m_nextFit.reset();
                    startFit(std::move(next));
                }
            });
    watcher->setFuture(QtConcurrent::run(fitToWidth, std::move(fit.doc), HtmlWidth));
}
#endif

// Load images fetches the remote images itself and shows them through image://mail/remote/
// once all of them are in: Qt 6.12's Text fetches its own but does not repaint when they arrive
// (the window keeps the empty boxes), and changing its text while they load crashes it.
QString Mail::remoteImage(const QString &url) {
    auto it = m_remote.find(url);
    if (it == m_remote.end()) {
        it = m_remote.insert(url, {int(m_remote.size()), false, false});
        if (!m_net) m_net = new QNetworkAccessManager(this);
        QNetworkRequest request{QUrl(url)};
        request.setTransferTimeout(10000);
        QNetworkReply *reply = m_net->get(request);
        connect(reply, &QNetworkReply::finished, this, [this, reply, url] {
            reply->deleteLater();
            Remote &r = m_remote[url];
            const QImage image =
                reply->error() == QNetworkReply::NoError ? QImage::fromData(reply->readAll()) : QImage();
            r.done = true;
            r.ok = !image.isNull();
            if (r.ok) mail::setRemoteImage(r.id, image);
            if (m_waiting.remove(url) && m_waiting.isEmpty()) updateHtml();
        });
    }
    if (!it->done) {
        m_waiting.insert(url);
        return {};
    }
    return it->ok ? QStringLiteral("image://mail/remote/%1").arg(it->id) : QString();
}

void Mail::loadImages() {
    if (m_loadRemote || m_openMessage < 0) return;
    m_loadRemote = true;
    updateHtml();
}

int Mail::newestHere(const QByteArray &conversation) const {
    int best = -1;
    for (int i : store().thread(conversation)) {
        const Message &m = store().at(i);
        if (m.folder != m_folder) continue;
        if (best < 0 || m.date > store().at(best).date || (m.date == store().at(best).date && m.mid > store().at(best).mid))
            best = i;
    }
    return best;
}

void Mail::toggleStar() {
    const int row = selected();
    if (row < 0) return;
    const Row &r = m_model.row(row);
    if (store().starred(r)) {
        for (int i : store().thread(r.conversation)) store().setFlagged(i, false);
    } else {
        store().setFlagged(newestHere(r.conversation), true);
    }
    m_model.changed(row);
    emit flagsChanged();
}

void Mail::toggleRead() {
    const int row = selected();
    if (row < 0) return;
    const Row &r = m_model.row(row);
    if (store().unread(r)) {
        for (int i : r.here) store().setSeen(i, true);
    } else {
        store().setSeen(newestHere(r.conversation), false);
    }
    m_model.changed(row);
    emit countsChanged();
}

void Mail::archive() {
    const int row = selected();
    if (row < 0) return;
    const QByteArray conversation = m_model.row(row).conversation;
    const bool inInbox = m_folder == Inbox;
    store().archive(conversation);
    emit countsChanged();
    if (!inInbox) {
        emit flagsChanged();
        return;
    }
    m_model.remove(row);
    emit rowsChanged();
    // The selection moves to the next row, and the view follows it (SPEC §4 Toolbar).
    if (m_model.rowCount() == 0) {
        m_selected = m_open = {};
        refreshOpen();
        emit selectedChanged();
        return;
    }
    open(std::min(row, m_model.rowCount() - 1));
}

static QString linkify(const QString &line) {
    static const QRegularExpression url(QStringLiteral(R"((https?://[^\s<>"]+[^\s<>".,;:!?)\]]|mailto:[^\s<>"]+))"));
    QString out;
    qsizetype at = 0;
    for (auto it = url.globalMatch(line); it.hasNext();) {
        const auto m = it.next();
        out += line.sliced(at, m.capturedStart() - at).toHtmlEscaped();
        const QString u = m.captured().toHtmlEscaped();
        out += QStringLiteral("<a href=\"%1\">%1</a>").arg(u);
        at = m.capturedEnd();
    }
    out += line.sliced(at).toHtmlEscaped();
    return out;
}

QVariantList Mail::plainBlocks(int message) const {
    if (message < 0 || message >= store().size()) return {};
    const Body b = message == m_openMessage ? m_body : store().body(message);
    QStringList lines = splitLines(b.text);
    if (b.flowed) { // RFC 3676: a line ending in a space continues on the next
        QStringList joined;
        for (const QString &l : std::as_const(lines)) {
            if (!joined.isEmpty() && joined.last().endsWith(u' ') && joined.last() != QLatin1String("-- "))
                joined.last() += l;
            else
                joined.append(l);
        }
        lines = joined;
    }
    QVariantList out;
    for (const QString &line : std::as_const(lines)) {
        int level = 0;
        qsizetype i = 0;
        while (i < line.size() && (line[i] == u'>' || (level > 0 && line[i] == u' '))) {
            if (line[i] == u'>') ++level;
            ++i;
        }
        const QString text = line.sliced(level ? i : 0);
        out.append(QVariantMap{{"text", linkify(text)}, {"level", level}, {"plain", text}});
    }
    return out;
}

QVariantMap Mail::replyFields() const {
    if (m_openMessage < 0) return {};
    const Message &m = store().at(m_openMessage);
    QStringList quoted;
    for (const QString &l : splitLines(m_body.text)) quoted << (l.isEmpty() ? QStringLiteral(">") : QStringLiteral("> ") + l);
    const QString to = m.from.name.isEmpty() ? m.from.address : QStringLiteral("%1 <%2>").arg(m.from.name, m.from.address);
    return {{"to", to},
            {"subject", QStringLiteral("Re: ") + stripPrefix(m.subject)},
            {"date", headerDate(m.date)},
            {"name", m.from.display()},
            {"quoted", quoted.join(u'\n')}};
}

QVariantMap Mail::toError(const QString &to) const {
    const ToError e = validateTo(to);
    return {{"kind", int(e.kind)}, {"entry", e.entry}};
}

bool Mail::saveDraft(const QString &to, const QString &cc, const QString &subject, const QString &body) {
    const QString dir = qEnvironmentVariableIsSet("MAIL_DRAFTS_DIR")
                            ? qEnvironmentVariable("MAIL_DRAFTS_DIR")
                            : qEnvironmentVariable("MAIL_STORE") + QStringLiteral("/Drafts");
    QString error;
    if (!store().saveDraft(dir, m_openMessage, to, cc, subject, body, &error)) {
        qWarning("save draft: %s", qPrintable(error));
        return false;
    }
    emit countsChanged();
    if (m_folder == Drafts) requery();
    return true;
}

QString Mail::saveAttachment(int k) {
    if (k < 0 || k >= m_body.attachments.size()) return {};
    const Part &p = m_body.attachments[k];
#ifdef Q_OS_WASM
    // A page saves through the browser's download.
    wasm::download(QFileInfo(p.name).fileName(), p.mime, store().partBytes(m_openMessage, p.leaf));
    return p.name;
#else
    const QString dir = qEnvironmentVariableIsSet("MAIL_SAVE_DIR") ? qEnvironmentVariable("MAIL_SAVE_DIR") : QDir::currentPath();
    // Only the file name: a part named "../x" must not leave the directory.
    QString name = QFileInfo(p.name).fileName();
    if (name.isEmpty()) name = QStringLiteral("attachment");
    QFile f(QDir(dir).filePath(name));
    if (!f.open(QIODevice::WriteOnly) || f.write(store().partBytes(m_openMessage, p.leaf)) < 0) return {};
    return f.fileName();
#endif
}

void Mail::openAttachment(int k) {
#ifdef Q_OS_WASM
    // The browser shows it in a new tab, as it shows any file it can.
    if (k >= 0 && k < m_body.attachments.size()) {
        const Part &p = m_body.attachments[k];
        wasm::open(p.mime, store().partBytes(m_openMessage, p.leaf));
    }
#else
    const QString path = saveAttachment(k);
    if (!path.isEmpty()) QDesktopServices::openUrl(QUrl::fromLocalFile(path));
#endif
}

void Mail::openLink(const QString &url) {
    const QUrl u(url);
    const QString scheme = u.scheme().toLower();
    if (scheme == QLatin1String("http") || scheme == QLatin1String("https") || scheme == QLatin1String("mailto"))
        QDesktopServices::openUrl(u);
}

void Mail::setLanguage(const QString &language) {
    if (language == m_language || (language != QLatin1String("en") && language != QLatin1String("ja"))) return;
    m_language = language;
    applyLanguage(language);
    if (m_engine) m_engine->retranslate();
    m_model.setJapanese(language == QLatin1String("ja"));
    if (!m_open.isEmpty()) refreshOpen(); // dates and sizes in the new locale
    emit languageChanged();
}
