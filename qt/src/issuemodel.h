#pragma once
#include <QAbstractListModel>
#include <QCollator>
#include <QHash>
#include <QSortFilterProxyModel>
#include <QStringList>
#include <optional>
#include <vector>

struct Issue {
    int id = 0;
    QString key, title, author, assignee, body;
    QString hay; // lower-cased title, author and tags: what search looks at
    int avatar = 0;
    bool closed = false;
    int priority = 2;
    QStringList tags;
    bool starred = false;
    int comments = 0;
    qint64 created = 0, updated = 0; // seconds since the epoch
};

// All records, in memory. A flat QAbstractListModel: Qt's documented way to
// give a view a lot of C++ data.
class IssueModel : public QAbstractListModel {
    Q_OBJECT
public:
    enum Roles {
        IdRole = Qt::UserRole + 1, KeyRole, TitleRole, AuthorRole, AssigneeRole,
        AvatarRole, ClosedRole, PriorityRole, TagsRole, StarredRole, CommentsRole,
        CreatedRole, UpdatedRole, BodyRole
    };
    explicit IssueModel(QObject *parent = nullptr) : QAbstractListModel(parent) {}
    bool load(const QString &jsonPath);
    int rowCount(const QModelIndex &p = {}) const override { return p.isValid() ? 0 : int(m_issues.size()); }
    QVariant data(const QModelIndex &i, int role) const override;
    QHash<int, QByteArray> roleNames() const override;
    const Issue &at(int row) const { return m_issues[size_t(row)]; }
    int rowOfId(int id) const { return m_rowOfId.value(id, -1); }
    int add(Issue issue); // returns the row
    void changed(int row); // call after editing at(row) through mutate()
    Issue &mutate(int row) { return m_issues[size_t(row)]; }
    QStringList people() const { return m_people; }
    int nextId() const { return m_nextId; }
    static void reindex(Issue &i);

private:
    std::vector<Issue> m_issues;
    QHash<int, int> m_rowOfId;
    QStringList m_people;
    int m_nextId = 1;
};

// The list the view shows: filtered by the sidebar and the search field,
// sorted by the selector. QSortFilterProxyModel keeps it up to date when a
// record changes, so a saved issue moves by itself.
class IssueFilterModel : public QSortFilterProxyModel {
    Q_OBJECT
public:
    explicit IssueFilterModel(IssueModel *src, QObject *parent = nullptr);
    void setView(int view, const QString &tag);
    void setSearch(const QString &text);
    void setSortKey(int key);
    void setCollation(const QLocale &l);
    IssueModel *issues() const { return m_src; }
    int rowOfIssue(int id) const;
    int idAtRow(int row) const;
    QVariantMap chart() const;
    QVariantMap stats() const;
    void forget(int srcRow) { if (size_t(srcRow) < m_keys.size()) m_keys[size_t(srcRow)].reset(); }

protected:
    bool filterAcceptsRow(int row, const QModelIndex &) const override;
    bool lessThan(const QModelIndex &l, const QModelIndex &r) const override;

private:
    const QCollatorSortKey &titleKey(int row) const;
    IssueModel *m_src;
    int m_view = 0, m_sort = 0;
    QString m_tag;
    QStringList m_words;
    QCollator m_collator;
    mutable std::vector<std::optional<QCollatorSortKey>> m_keys; // collation keys, made on the first Title sort
};
