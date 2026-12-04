#pragma once
#include "store.h"

#include <QAbstractListModel>
#include <QFutureWatcher>
#include <QHash>
#include <QSet>
#include <QQmlEngine>
#include <QVariant>

#include <optional>
#include <string>

class QNetworkAccessManager;
class QTextDocument;

// The open folder's conversations, one row each (SPEC §2 "The list row", §3).
class ConversationModel : public QAbstractListModel {
    Q_OBJECT
    QML_ANONYMOUS
public:
    enum Role {
        SenderRole = Qt::UserRole + 1,
        SubjectRole,
        DateRole,
        CountRole,
        UnreadRole,
        StarredRole,
        AttachmentRole,
        SnippetRole,
        InitialsRole,
        HueRole,
        SubjectMarksRole,
        SenderMarksRole,
    };
    explicit ConversationModel(const mail::Store *store, QObject *parent = nullptr);

    int rowCount(const QModelIndex &parent = {}) const override;
    QVariant data(const QModelIndex &index, int role) const override;
    QHash<int, QByteArray> roleNames() const override;

    void reset(QList<mail::Row> rows, QStringList queryWords);
    void remove(int row);
    void changed(int row);
    void changedAll();
    void setJapanese(bool japanese);
    const mail::Row &row(int i) const { return m_rows[i]; }
    int find(const QByteArray &conversation) const;

private:
    const mail::Store *m_store;
    QList<mail::Row> m_rows;
    QStringList m_query;
    bool m_japanese = false;
};

// Everything the QML reads and does: the store, the selection, the open conversation.
class Mail : public QObject {
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(int folder READ folder WRITE setFolder NOTIFY folderChanged)
    Q_PROPERTY(QString query READ query WRITE setQuery NOTIFY queryChanged)
    Q_PROPERTY(bool searching READ searching NOTIFY queryChanged)
    Q_PROPERTY(ConversationModel *conversations READ conversations CONSTANT)
    Q_PROPERTY(int count READ count NOTIFY rowsChanged)
    Q_PROPERTY(QVariantList badges READ badges NOTIFY countsChanged)
    Q_PROPERTY(int selected READ selected NOTIFY selectedChanged)
    Q_PROPERTY(bool hasOpen READ hasOpen NOTIFY openChanged)
    Q_PROPERTY(QVariantMap message READ message NOTIFY openChanged)
    Q_PROPERTY(QVariantList earlier READ earlier NOTIFY openChanged)
    Q_PROPERTY(bool openStarred READ openStarred NOTIFY flagsChanged)
    Q_PROPERTY(bool canArchive READ canArchive NOTIFY flagsChanged)
    Q_PROPERTY(QString html READ html NOTIFY htmlChanged)
    Q_PROPERTY(int blocked READ blocked NOTIFY htmlChanged)
    Q_PROPERTY(QString language READ language WRITE setLanguage NOTIFY languageChanged)
    // Why the store could not be loaded; empty while it loads and once it has. Only a page sets it
    // (Q_OS_WASM): on the desktop a store that cannot be read ends the app (main.cpp).
    Q_PROPERTY(QString storeError READ storeError NOTIFY storeErrorChanged)

public:
    explicit Mail(QObject *parent = nullptr);
    static Mail *create(QQmlEngine *engine, QJSEngine *);
    // Starts reading the store before QML loads; the engine retranslates on a language change.
    static bool start(QQmlEngine *engine, const QString &store, QString *error);
    static mail::Store &store();
#ifdef Q_OS_WASM
    // The page has written the store's files (qt-wasm/index.html): read them, and the rows arrive.
    static void storeArrived();
    // The page could not fetch the store (qt-wasm/index.html): the list says why and offers Retry.
    static void storeFailed(const std::string &why);
#endif
    struct Loaded {
        std::shared_ptr<mail::Store> store; // null when it could not be read
        QString error;
    };

    int folder() const { return m_folder; }
    void setFolder(int folder);
    QString query() const { return m_query; }
    void setQuery(const QString &query);
    bool searching() const { return !m_queryWords.isEmpty(); }
    ConversationModel *conversations() { return &m_model; }
    int count() const { return m_model.rowCount(); }
    QVariantList badges() const;
    int selected() const;
    bool hasOpen() const { return !m_open.isEmpty(); }
    QVariantMap message() const { return m_message; }
    QVariantList earlier() const { return m_earlier; }
    bool openStarred() const;
    bool canArchive() const;
    QString html() const { return m_html; }
    int blocked() const { return m_blocked; }
    QString language() const { return m_language; }
    void setLanguage(const QString &language);
    QString storeError() const { return m_storeError; }

    Q_INVOKABLE void select(int row);
    Q_INVOKABLE void open(int row);
    Q_INVOKABLE void toggleStar();
    Q_INVOKABLE void toggleRead();
    Q_INVOKABLE void archive();
    Q_INVOKABLE void loadImages();
    // The body text as paragraphs: {text (styled, links made links), level (quote depth)}.
    Q_INVOKABLE QVariantList plainBlocks(int message) const;
    Q_INVOKABLE QVariantMap replyFields() const;
    // {kind: 0 none, 1 required, 2 invalid; entry}
    Q_INVOKABLE QVariantMap toError(const QString &to) const;
    Q_INVOKABLE bool saveDraft(const QString &to, const QString &cc, const QString &subject, const QString &body);
    Q_INVOKABLE QString saveAttachment(int k);
    Q_INVOKABLE void openAttachment(int k);
    Q_INVOKABLE void openLink(const QString &url);
    // Fetches the store again after storeError (a page only).
    Q_INVOKABLE void retryStore();

public slots:
    // The window has swapped its first frame (main.cpp): the store's rows may come in now.
    void shown();

signals:
    void folderChanged();
    void queryChanged();
    void rowsChanged();
    void countsChanged();
    void selectedChanged();
    void openChanged();
    void flagsChanged();
    void htmlChanged();
    void languageChanged();
    void storeErrorChanged();

private:
    void loaded(const Loaded &l);
#if QT_CONFIG(thread)
    struct Fit {
        std::shared_ptr<QTextDocument> doc; // filtered, waiting to be fitted (sanitize.h)
        int request = 0;
        bool remote = false; // its remote images load
    };
    void startFit(Fit fit);
#endif
    void setStoreError(const QString &error);
    void requery();
    void refreshOpen();
    void updateHtml();
    QString remoteImage(const QString &url);
    int newestHere(const QByteArray &conversation) const;
    QString headerDate(qint64 secs) const;

    QQmlEngine *m_engine = nullptr;
    ConversationModel m_model;
    int m_folder = mail::Inbox;
    QString m_query;
    QStringList m_queryWords;
    QByteArray m_selected, m_open;
    int m_openMessage = -1;
    mail::Body m_body;
    QVariantMap m_message;
    QVariantList m_earlier;
    bool m_loadRemote = false;
    // Remote images the app fetched (by URL), and those the shown HTML still waits for.
    struct Remote {
        int id = 0;
        bool done = false, ok = false;
    };
    QHash<QString, Remote> m_remote;
    QSet<QString> m_waiting;
    QNetworkAccessManager *m_net = nullptr;
    QString m_html;
#if QT_CONFIG(thread)
    int m_htmlMessage = -1;       // whose body m_html is
    bool m_htmlRemote = false;    // whether m_html shows remote images
    int m_htmlRequest = 0;        // the latest fit asked of the pool (updateHtml)
    bool m_fitting = false;       // one fit is on the pool
    std::optional<Fit> m_nextFit; // the newest request while it runs
#endif
    // The store, if it was read before the first frame was up: it waits for shown().
    bool m_shown = false;
    std::optional<Loaded> m_early;
    int m_blocked = 0;
    QString m_language = QStringLiteral("en");
    QString m_storeError;
};
