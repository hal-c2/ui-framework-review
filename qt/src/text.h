#pragma once
#include <QList>
#include <QString>
#include <QStringList>

// The text rules of SPEC §3 and §4, as corpus/search.py states them.
namespace mail {

struct Span {
    qsizetype start, end; // UTF-16 offsets, [start, end)
    bool operator==(const Span &) const = default;
};

struct Word {
    Span span;
    QString lower;
};

// Maximal runs of Unicode letters and digits, lowercased.
QList<Word> wordSpans(const QString &text);
QStringList words(const QString &text);
// Han, Hiragana and Katakana match as substrings: Japanese has no spaces.
bool isCjk(const QString &word);
bool matches(const QString &q, const QString &w, bool last);
// What a row highlights: the whole word, or the typed prefix of the last one.
QList<Span> marks(const QString &text, const QStringList &q);
// The text of an HTML part: head, style, script, template, noscript and title left out,
// every tag a word break, block tags line breaks.
QString htmlText(const QString &html);
QString snippet(const QString &text);
QString stripPrefix(const QString &subject);
QStringList splitLines(const QString &text);

} // namespace mail
