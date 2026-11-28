#pragma once
#include "issuemodel.h"
#include <QAbstractItemModel>
#include <QLocale>
#include <QObject>
#include <QQmlEngine>
#include <QTranslator>

// The one object the QML talks to: the list, the filters, the selection,
// edits, and the settings. Everything else is declarative UI.
class InboxController : public QObject {
    Q_OBJECT
    QML_NAMED_ELEMENT(Inbox)
    QML_SINGLETON
    Q_PROPERTY(QAbstractItemModel *model READ model CONSTANT)
    Q_PROPERTY(int view READ view NOTIFY viewChanged)
    Q_PROPERTY(QString tag READ tag NOTIFY viewChanged)
    Q_PROPERTY(QString search READ search WRITE setSearch NOTIFY searchChanged)
    Q_PROPERTY(int sortKey READ sortKey WRITE setSortKey NOTIFY sortKeyChanged)
    Q_PROPERTY(int count READ count NOTIFY countChanged)
    Q_PROPERTY(int currentId READ currentId NOTIFY currentIdChanged)
    Q_PROPERTY(int openId READ openId NOTIFY openIdChanged)
    Q_PROPERTY(int tab READ tab WRITE setTab NOTIFY tabChanged)
    Q_PROPERTY(int revision READ revision NOTIFY revisionChanged)
    Q_PROPERTY(QStringList people READ people CONSTANT)
    Q_PROPERTY(QStringList tags READ tags CONSTANT)
    Q_PROPERTY(int themeMode READ themeMode WRITE setThemeMode NOTIFY themeModeChanged)
    Q_PROPERTY(bool dark READ dark NOTIFY themeModeChanged)
    Q_PROPERTY(QString language READ language WRITE setLanguage NOTIFY languageChanged)
    Q_PROPERTY(bool reduceMotion READ reduceMotion WRITE setReduceMotion NOTIFY reduceMotionChanged)
    Q_PROPERTY(bool animateRows READ animateRows NOTIFY animateRowsChanged)
    Q_PROPERTY(QString me READ me CONSTANT)
public:
    explicit InboxController(IssueModel *model, QQmlEngine *engine);
    static InboxController *create(QQmlEngine *, QJSEngine *) { QJSEngine::setObjectOwnership(s_instance, QJSEngine::CppOwnership); return s_instance; }
    static InboxController *s_instance;

    QAbstractItemModel *model() { return &m_proxy; }
    int view() const { return m_view; }
    QString tag() const { return m_tag; }
    QString search() const { return m_search; }
    void setSearch(const QString &s);
    int sortKey() const { return m_sort; }
    void setSortKey(int k);
    int count() const { return m_proxy.rowCount(); }
    int currentId() const { return m_current; }
    int openId() const { return m_open; }
    int tab() const { return m_tab; }
    void setTab(int t) { if (t != m_tab) { m_tab = t; emit tabChanged(); } }
    int revision() const { return m_revision; }
    QStringList people() const { return m_model->people(); }
    QStringList tags() const { return m_tags; }
    int themeMode() const { return m_themeMode; }
    void setThemeMode(int m);
    bool dark() const;
    QString language() const { return m_language; }
    void setLanguage(const QString &l);
    bool reduceMotion() const { return m_reduce; }
    void setReduceMotion(bool r) { if (r != m_reduce) { m_reduce = r; emit reduceMotionChanged(); } }
    bool animateRows() const { return m_animate; }
    QString me() const { return QStringLiteral("Ada Okafor"); }

    Q_INVOKABLE void showView(int view, const QString &tag = {});
    Q_INVOKABLE void select(int id, bool open); // a click
    Q_INVOKABLE int step(int delta);            // keyboard: returns the new row
    Q_INVOKABLE int stepTo(bool end);           // Home / End
    Q_INVOKABLE void openCurrent();
    // `revision` is unused: passing it makes a binding depend on it.
    Q_INVOKABLE QVariantMap issue(int id, int revision = 0) const;
    Q_INVOKABLE void save(int id, const QString &title, const QString &tags, int priority, const QString &assignee, const QString &body);
    Q_INVOKABLE void toggleClosed(int id);
    Q_INVOKABLE void newIssue();
    Q_INVOKABLE QVariantMap chart(int = 0) const { return m_proxy.chart(); }
    Q_INVOKABLE QVariantMap stats(int = 0) const { return m_proxy.stats(); }

signals:
    void viewChanged(); void searchChanged(); void sortKeyChanged(); void countChanged();
    void currentIdChanged(); void openIdChanged(); void tabChanged(); void revisionChanged();
    void themeModeChanged(); void languageChanged(); void reduceMotionChanged(); void animateRowsChanged();
    void scrollToTop(); void scrollToRow(int row);

private:
    void bump();
    void quietly(const std::function<void()> &change); // a change the list should not animate
    void setCurrent(int id) { if (id != m_current) { m_current = id; emit currentIdChanged(); } }
    void setOpen(int id) { if (id != m_open) { m_open = id; emit openIdChanged(); } }

    IssueModel *m_model;
    IssueFilterModel m_proxy;
    QQmlEngine *m_engine;
    QTranslator m_translator;
    int m_view = 0, m_sort = 0, m_current = 0, m_open = 0, m_tab = 0, m_revision = 0, m_themeMode = 2;
    bool m_reduce = false, m_animate = false, m_bumpPending = false;
    QString m_tag, m_search, m_language;
    QStringList m_tags;
};
