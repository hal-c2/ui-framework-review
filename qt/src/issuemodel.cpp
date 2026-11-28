#include "issuemodel.h"
#include <QDate>
#include <QDateTime>
#include <QFile>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QRegularExpression>
#include <QSet>
#include <QTimeZone>
#include <cmath>

static qint64 parseTime(const QString &s) { return QDateTime::fromString(s, Qt::ISODate).toSecsSinceEpoch(); }
static const qint64 kNow = QDateTime(QDate(2026, 11, 27), QTime(12, 0), QTimeZone::UTC).toSecsSinceEpoch();

void IssueModel::reindex(Issue &i) {
    i.hay = (i.title + QLatin1Char(' ') + i.author + QLatin1Char(' ') + i.tags.join(QLatin1Char(' '))).toLower();
}

bool IssueModel::load(const QString &path) {
    QFile f(path);
    if (!f.open(QIODevice::ReadOnly)) return false;
    const QJsonArray arr = QJsonDocument::fromJson(f.readAll()).array();
    m_issues.reserve(size_t(arr.size()) + 16);
    QSet<QString> people;
    for (const QJsonValue &v : arr) {
        const QJsonObject o = v.toObject();
        Issue i;
        i.id = o["id"].toInt();
        i.key = o["key"].toString();
        i.title = o["title"].toString();
        i.author = o["author"].toString();
        i.assignee = o["assignee"].toString();
        i.avatar = o["avatar"].toString().mid(8, 2).toInt(); // "avatars/NN.png"
        i.closed = o["status"].toString() == QLatin1String("closed");
        i.priority = o["priority"].toInt();
        for (const QJsonValue &t : o["tags"].toArray()) i.tags << t.toString();
        i.starred = o["starred"].toBool();
        i.comments = o["comments"].toInt();
        i.created = parseTime(o["created"].toString());
        i.updated = parseTime(o["updated"].toString());
        i.body = o["body"].toString();
        reindex(i);
        people.insert(i.author);
        if (!i.assignee.isEmpty()) people.insert(i.assignee);
        m_rowOfId.insert(i.id, int(m_issues.size()));
        m_nextId = std::max(m_nextId, i.id + 1);
        m_issues.push_back(std::move(i));
    }
    m_people = QStringList(people.begin(), people.end());
    m_people.sort(Qt::CaseInsensitive);
    return !m_issues.empty();
}

QHash<int, QByteArray> IssueModel::roleNames() const {
    return {{IdRole, "issueId"}, {KeyRole, "key"}, {TitleRole, "title"}, {AuthorRole, "author"},
            {AssigneeRole, "assignee"}, {AvatarRole, "avatar"}, {ClosedRole, "closed"},
            {PriorityRole, "priority"}, {TagsRole, "tags"}, {StarredRole, "starred"},
            {CommentsRole, "comments"}, {CreatedRole, "created"}, {UpdatedRole, "updated"},
            {BodyRole, "body"}};
}

QVariant IssueModel::data(const QModelIndex &idx, int role) const {
    if (!idx.isValid() || idx.row() >= rowCount()) return {};
    const Issue &i = at(idx.row());
    switch (role) {
    case IdRole: return i.id;
    case KeyRole: return i.key;
    case TitleRole: case Qt::DisplayRole: return i.title;
    case AuthorRole: return i.author;
    case AssigneeRole: return i.assignee;
    case AvatarRole: return QString::number(i.avatar).rightJustified(2, '0');
    case ClosedRole: return i.closed;
    case PriorityRole: return i.priority;
    case TagsRole: return i.tags;
    case StarredRole: return i.starred;
    case CommentsRole: return i.comments;
    case CreatedRole: return i.created;
    case UpdatedRole: return i.updated;
    case BodyRole: return i.body;
    }
    return {};
}

int IssueModel::add(Issue issue) {
    const int row = int(m_issues.size());
    beginInsertRows({}, row, row);
    issue.id = m_nextId++;
    issue.key = QStringLiteral("INB-%1").arg(issue.id);
    reindex(issue);
    m_rowOfId.insert(issue.id, row);
    m_issues.push_back(std::move(issue));
    endInsertRows();
    return row;
}

void IssueModel::changed(int row) {
    reindex(m_issues[size_t(row)]);
    emit dataChanged(createIndex(row, 0), createIndex(row, 0));
}

IssueFilterModel::IssueFilterModel(IssueModel *src, QObject *parent) : QSortFilterProxyModel(parent), m_src(src) {
    setSourceModel(src);
    setDynamicSortFilter(true);
    sort(0);
}

void IssueFilterModel::setView(int view, const QString &tag) { beginFilterChange(); m_view = view; m_tag = tag; endFilterChange(); }

void IssueFilterModel::setSearch(const QString &text) {
    beginFilterChange();
    m_words = text.toLower().split(QRegularExpression("\\s+"), Qt::SkipEmptyParts);
    endFilterChange();
}

void IssueFilterModel::setSortKey(int key) { m_sort = key; invalidate(); }
void IssueFilterModel::setCollation(const QLocale &l) { m_collator = QCollator(l); m_keys.clear(); if (m_sort == 3) invalidate(); }

bool IssueFilterModel::filterAcceptsRow(int row, const QModelIndex &) const {
    const Issue &i = m_src->at(row);
    switch (m_view) {
    case 0: if (i.closed) return false; break;
    case 1: if (i.closed || i.assignee != QLatin1String("Ada Okafor")) return false; break;
    case 2: if (!i.starred) return false; break;
    case 3: if (!i.closed) return false; break;
    case 4: if (i.closed || !i.tags.contains(m_tag)) return false; break;
    }
    for (const QString &w : m_words)
        if (!i.hay.contains(w)) return false;
    return true;
}

const QCollatorSortKey &IssueFilterModel::titleKey(int row) const {
    auto &k = m_keys[size_t(row)];
    if (!k) k = m_collator.sortKey(m_src->at(row).title);
    return *k;
}

bool IssueFilterModel::lessThan(const QModelIndex &l, const QModelIndex &r) const {
    const Issue &a = m_src->at(l.row()), &b = m_src->at(r.row());
    auto byUpdated = [&] { return a.updated != b.updated ? a.updated > b.updated : a.id > b.id; };
    switch (m_sort) {
    case 1: return a.created != b.created ? a.created > b.created : a.id > b.id;
    case 2: return a.priority != b.priority ? a.priority < b.priority : byUpdated();
    case 3: {
        if (m_keys.size() < size_t(m_src->rowCount())) m_keys.resize(size_t(m_src->rowCount()));
        const int c = titleKey(l.row()).compare(titleKey(r.row()));
        return c != 0 ? c < 0 : a.id < b.id;
    }
    default: return byUpdated();
    }
}

int IssueFilterModel::rowOfIssue(int id) const {
    const int s = m_src->rowOfId(id);
    if (s < 0) return -1;
    return mapFromSource(m_src->index(s, 0)).row();
}

int IssueFilterModel::idAtRow(int row) const {
    if (row < 0 || row >= rowCount()) return 0;
    return m_src->at(mapToSource(index(row, 0)).row()).id;
}

QVariantMap IssueFilterModel::chart() const {
    // 12 ISO weeks (Monday start) ending with the week that holds NOW.
    const QDate today = QDateTime::fromSecsSinceEpoch(kNow, QTimeZone::UTC).date();
    const QDate monday = today.addDays(1 - today.dayOfWeek());
    const qint64 first = QDateTime(monday.addDays(-77), QTime(0, 0), QTimeZone::UTC).toSecsSinceEpoch();
    int counts[12] = {};
    for (int r = 0, n = rowCount(); r < n; ++r) {
        const qint64 c = m_src->at(mapToSource(index(r, 0)).row()).created;
        if (c < first) continue;
        const int w = int((c - first) / (7 * 86400));
        if (w < 12) counts[w]++;
    }
    QVariantList values, months, days;
    int peak = 0;
    for (int w = 0; w < 12; ++w) {
        values << counts[w];
        peak = std::max(peak, counts[w]);
        const QDate d = monday.addDays(-77 + 7 * w);
        months << d.month();
        days << d.day();
    }
    // y extent: the next 1, 2, 5 x 10^k at or above the peak
    int nice = 10;
    if (peak > 0) {
        const double p = std::pow(10.0, std::floor(std::log10(double(peak))));
        const double m = peak / p;
        nice = int(p * (m <= 1 ? 1 : m <= 2 ? 2 : m <= 5 ? 5 : 10));
    }
    return {{"values", values}, {"months", months}, {"days", days}, {"max", nice}};
}

QVariantMap IssueFilterModel::stats() const {
    int open = 0, closed = 0, pr[4] = {};
    for (int r = 0, n = rowCount(); r < n; ++r) {
        const Issue &i = m_src->at(mapToSource(index(r, 0)).row());
        (i.closed ? closed : open)++;
        pr[std::clamp(i.priority, 0, 3)]++;
    }
    return {{"open", open}, {"closed", closed}, {"p0", pr[0]}, {"p1", pr[1]}, {"p2", pr[2]}, {"p3", pr[3]}};
}
