#include "controller.h"
#include <QDateTime>
#include <QGuiApplication>
#include <QRegularExpression>
#include <QStyleHints>
#include <QTimer>

InboxController *InboxController::s_instance = nullptr;
static const qint64 kNow = QDateTime(QDate(2026, 11, 27), QTime(12, 0), QTimeZone::UTC).toSecsSinceEpoch();

InboxController::InboxController(IssueModel *model, QQmlEngine *engine)
    : m_model(model), m_proxy(model), m_engine(engine) {
    s_instance = this;
    QSet<QString> tags;
    for (int i = 0; i < model->rowCount(); ++i) for (const QString &t : model->at(i).tags) tags.insert(t);
    m_tags = QStringList(tags.begin(), tags.end());
    m_tags.sort();
    m_reduce = qEnvironmentVariableIntValue("INBOX_REDUCE_MOTION") != 0;
    // Qt has no query for the desktop's reduced-motion setting, so the system's
    // value is the environment's (INBOX_REDUCE_MOTION=1), off otherwise.
    connect(&m_proxy, &QAbstractItemModel::rowsInserted, this, &InboxController::bump);
    connect(&m_proxy, &QAbstractItemModel::rowsRemoved, this, &InboxController::bump);
    connect(&m_proxy, &QAbstractItemModel::modelReset, this, &InboxController::bump);
    connect(&m_proxy, &QAbstractItemModel::layoutChanged, this, &InboxController::bump);
    connect(&m_proxy, &QAbstractItemModel::dataChanged, this, &InboxController::bump);
    connect(QGuiApplication::styleHints(), &QStyleHints::colorSchemeChanged, this, &InboxController::themeModeChanged);
}

// Several signals of one change collapse to one notification for the bindings.
void InboxController::bump() {
    if (m_bumpPending) return;
    m_bumpPending = true;
    QTimer::singleShot(0, this, [this] {
        m_bumpPending = false;
        ++m_revision;
        emit revisionChanged();
        emit countChanged();
    });
}

void InboxController::quietly(const std::function<void()> &change) {
    if (m_animate) { m_animate = false; emit animateRowsChanged(); }
    change();
}

void InboxController::setSearch(const QString &s) {
    if (s == m_search) return;
    m_search = s;
    quietly([&] { m_proxy.setSearch(s); });
    emit searchChanged();
    emit scrollToTop();
}

void InboxController::setSortKey(int k) {
    m_sort = k;
    quietly([&] { m_proxy.setSortKey(k); });
    emit sortKeyChanged();
    emit scrollToTop();
}

void InboxController::showView(int view, const QString &tag) {
    m_view = view; m_tag = tag;
    quietly([&] { m_proxy.setView(view, tag); });
    emit viewChanged();
    emit scrollToTop();
}

void InboxController::select(int id, bool open) {
    setCurrent(id);
    if (open) setOpen(id);
}

int InboxController::step(int delta) {
    const int n = m_proxy.rowCount();
    if (n == 0) return -1;
    const int at = m_proxy.rowOfIssue(m_current);
    const int row = at < 0 ? (delta > 0 ? 0 : n - 1) : std::clamp(at + delta, 0, n - 1);
    setCurrent(m_proxy.idAtRow(row));
    return row;
}

int InboxController::stepTo(bool end) { return step(end ? m_proxy.rowCount() : -m_proxy.rowCount()); }

void InboxController::openCurrent() { if (m_current) setOpen(m_current); }

QVariantMap InboxController::issue(int id, int) const {
    const int row = m_model->rowOfId(id);
    if (row < 0) return {};
    const Issue &i = m_model->at(row);
    return {{"id", i.id}, {"key", i.key}, {"title", i.title}, {"author", i.author}, {"assignee", i.assignee},
            {"avatar", QString::number(i.avatar).rightJustified(2, '0')}, {"closed", i.closed},
            {"priority", i.priority}, {"tags", i.tags}, {"starred", i.starred}, {"comments", i.comments},
            {"created", i.created}, {"updated", i.updated}, {"body", i.body.split("\n\n")}, {"bodyText", i.body}};
}

void InboxController::save(int id, const QString &title, const QString &tags, int priority, const QString &assignee, const QString &body) {
    const int row = m_model->rowOfId(id);
    if (row < 0) return;
    quietly([&] {
        Issue &i = m_model->mutate(row);
        i.title = title;
        i.tags = tags.split(QRegularExpression("\\s+"), Qt::SkipEmptyParts);
        i.priority = priority;
        i.assignee = assignee;
        i.body = body;
        i.updated = kNow;
        m_proxy.forget(row);
        m_model->changed(row);
    });
    setTab(0);
    ++m_revision;
    emit revisionChanged();
    emit scrollToTop();
}

void InboxController::toggleClosed(int id) {
    const int row = m_model->rowOfId(id);
    if (row < 0) return;
    // The selection moves to the row after the one that leaves, before it leaves.
    const int at = m_proxy.rowOfIssue(id);
    int next = 0;
    const bool leaves = (m_view == 0 || m_view == 1 || m_view == 4) != m_model->at(row).closed || m_view == 3;
    if (leaves && at >= 0) {
        next = m_proxy.idAtRow(at + 1);
        if (!next) next = m_proxy.idAtRow(at - 1);
    }
    m_animate = true;
    emit animateRowsChanged();
    m_model->mutate(row).closed = !m_model->at(row).closed;
    m_model->mutate(row).updated = kNow;
    m_model->changed(row);
    if (leaves) { setCurrent(next); setOpen(next); }
    ++m_revision;
    emit revisionChanged();
}

void InboxController::newIssue() {
    Issue i;
    i.title = QStringLiteral("Untitled issue");
    i.author = me();
    i.priority = 2;
    i.created = i.updated = kNow;
    i.avatar = 0;
    // A new row has to be visible to be inserted: leave a search or view that hides it.
    if (m_view != 0 && m_view != 1) showView(0);
    if (!m_search.isEmpty()) { m_search.clear(); quietly([&] { m_proxy.setSearch({}); }); emit searchChanged(); }
    m_animate = true;
    emit animateRowsChanged();
    const int row = m_model->add(i);
    const int id = m_model->at(row).id;
    setCurrent(id);
    setOpen(id);
    setTab(1);
    emit scrollToTop();
    ++m_revision;
    emit revisionChanged();
}

void InboxController::setThemeMode(int m) { if (m != m_themeMode) { m_themeMode = m; emit themeModeChanged(); } }

bool InboxController::dark() const {
    if (m_themeMode == 2) return QGuiApplication::styleHints()->colorScheme() == Qt::ColorScheme::Dark;
    return m_themeMode == 1;
}

void InboxController::setLanguage(const QString &l) {
    if (l == m_language) return;
    m_language = l;
    QCoreApplication::removeTranslator(&m_translator);
    const QLocale loc(l == "ja" ? QLocale::Japanese : QLocale::English, l == "ja" ? QLocale::Japan : QLocale::UnitedStates);
    QLocale::setDefault(loc);
    if (m_translator.load(loc, "inbox", "_", ":/i18n")) QCoreApplication::installTranslator(&m_translator);
    m_proxy.setCollation(loc);
    m_engine->setUiLanguage(l);
    m_engine->retranslate();
    emit languageChanged();
}
