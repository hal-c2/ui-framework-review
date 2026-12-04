#pragma once
#include "text.h"

#include <QByteArray>
#include <QHash>
#include <QList>
#include <QMutex>
#include <QString>
#include <QStringList>

#include <memory>
#include <vector>

namespace KMime {
class Message;
class Content;
}

// The mail store of SPEC §1 and §3: every message's headers and words read once at
// start-up, the bodies parsed again when a message is opened.
namespace mail {

inline constexpr qint64 Now = 1795780800; // 2026-11-27T12:00:00Z
enum Folder { Inbox, Sent, Archive, Drafts, FolderCount };
QString folderName(int folder);

struct Addr {
    QString name, address;
    QString display() const { return name.isEmpty() ? address : name; }
};

struct Message {
    int folder = Inbox;
    QString file; // "Inbox/00042.eml", the key in flags.json
    QString path; // the .eml file, or empty for a message read from an mbox
    int box = -1; // the mbox it came from (web: SPEC §1), with its span there
    qint64 offset = 0, length = 0;
    QByteArray mid, root;
    QList<QByteArray> references;
    QString subject;
    Addr from;
    QList<Addr> to, cc;
    qint64 date = 0;
    QString snippet;
    bool hasHtml = false, hasAttachments = false, seen = false, flagged = false;
    // Sorted dictionary ids of the words of each field: subject, sender, body.
    std::vector<int> words[3];
};

struct Part {
    QString name, mime, cid;
    qint64 size = 0;
    int leaf = -1; // position among the message's leaf parts
};

// An opened message: what the view shows.
struct Body {
    QString text;     // SPEC §4 body text
    QString html;     // the first HTML part, raw
    bool flowed = false; // the text part is format=flowed (RFC 3676)
    QList<Part> attachments;
    QList<Part> inlineParts; // parts a cid: URL can name
};

struct Row {
    QByteArray conversation;
    int newest = -1;
    QList<int> here;   // the conversation's messages in the folder
    int score = -1;    // -1 when not searching
};

class Store {
public:
    Store();
    ~Store();
    // Reads the store. It touches nothing shared, so it may run on any thread.
    bool open(const QString &dir, QString *error);
    // Takes what `other` read, on the thread that reads this store.
    void adopt(Store &&other);

    qsizetype size() const { return m_msgs.size(); }
    const Message &at(int i) const { return m_msgs[i]; }
    // The folder's conversations, newest first; ranked when `query` has words.
    QList<Row> rows(int folder, const QString &query, QStringList *queryWords = nullptr) const;
    const QList<int> &thread(const QByteArray &root) const; // every folder, store order
    QList<int> threadOldestFirst(const QByteArray &root) const;
    int unread(int folder) const;
    int count(int folder) const;
    bool unread(const Row &row) const;
    bool starred(const Row &row) const;
    bool attachment(const Row &row) const;

    Body body(int i) const;
    QByteArray partBytes(int i, int leaf) const;

    void setSeen(int i, bool seen) { m_msgs[i].seen = seen; }
    void setFlagged(int i, bool flagged) { m_msgs[i].flagged = flagged; }
    // Moves the conversation's Inbox messages to Archive.
    void archive(const QByteArray &root);
    // Writes a reply draft as the next NNNNN.eml in `dir` and adds it to Drafts.
    bool saveDraft(const QString &dir, int replyTo, const QString &to, const QString &cc,
                   const QString &subject, const QString &body, QString *error);

    struct Parsed;

private:
    void add(Parsed &&p);
    bool readMboxes(const QString &dir);
    QByteArray raw(int i) const; // the message with LF line ends
    std::shared_ptr<KMime::Message> parsed(int i) const;
    int intern(const QString &w);

    std::vector<Message> m_msgs;
    QByteArray m_mbox[FolderCount]; // the folders' mbox files, when the store is read that way
    QHash<QByteArray, QList<int>> m_threads;
    QHash<QString, int> m_ids;
    QStringList m_dict;
    mutable QHash<int, QList<Row>> m_base; // per folder, until a message moves
    mutable QMutex m_cacheLock;
    mutable QList<std::pair<int, std::shared_ptr<KMime::Message>>> m_cache;
};

// The leaf parts of a message in document order, as Python's walk() yields them.
QList<KMime::Content *> leaves(KMime::Content *c);
bool isAttachment(KMime::Content *c);
QString bodyText(KMime::Message *m, bool *hasHtml = nullptr);

// Row presentation, shared by the UI and the search check.
QString dateText(qint64 secs, bool japanese);
QString initials(const Addr &a);
int avatarHue(const QString &address);
QString formatSize(qint64 bytes, const class QLocale &locale);

// SPEC §5: what is wrong with the To field, or nothing.
struct ToError {
    enum Kind { None, Required, Invalid } kind = None;
    QString entry;
};
ToError validateTo(const QString &to);
QList<Addr> parseAddresses(const QString &field);

} // namespace mail
