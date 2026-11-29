#include "text.h"

#include <QHash>
#include <QRegularExpression>
#include <QSet>

namespace mail {

static char32_t codePointAt(const QString &s, qsizetype i, qsizetype *len) {
    const QChar c = s.at(i);
    if (c.isHighSurrogate() && i + 1 < s.size() && s.at(i + 1).isLowSurrogate()) {
        *len = 2;
        return QChar::surrogateToUcs4(c, s.at(i + 1));
    }
    *len = 1;
    return c.unicode();
}

QList<Word> wordSpans(const QString &text) {
    QList<Word> out;
    qsizetype i = 0, start = -1;
    while (i < text.size()) {
        qsizetype len;
        const char32_t c = codePointAt(text, i, &len);
        if (QChar::isLetterOrNumber(c)) {
            if (start < 0) start = i;
        } else if (start >= 0) {
            out.append({{start, i}, text.sliced(start, i - start).toLower()});
            start = -1;
        }
        i += len;
    }
    if (start >= 0) out.append({{start, i}, text.sliced(start).toLower()});
    return out;
}

QStringList words(const QString &text) {
    QStringList out;
    for (const Word &w : wordSpans(text)) out.append(w.lower);
    return out;
}

bool isCjk(const QString &word) {
    if (word.isEmpty()) return false;
    for (qsizetype i = 0; i < word.size();) {
        qsizetype len;
        const char32_t c = codePointAt(word, i, &len);
        const bool cjk = (c >= 0x3040 && c <= 0x30ff) || (c >= 0x3400 && c <= 0x4dbf) ||
                         (c >= 0x4e00 && c <= 0x9fff) || (c >= 0xf900 && c <= 0xfaff) || (c >= 0xff66 && c <= 0xff9f);
        if (!cjk) return false;
        i += len;
    }
    return true;
}

bool matches(const QString &q, const QString &w, bool last) {
    if (isCjk(q)) return w.contains(q);
    return last ? w.startsWith(q) : w == q;
}

QList<Span> marks(const QString &text, const QStringList &q) {
    QList<Span> out;
    for (const Word &w : wordSpans(text)) {
        for (qsizetype i = 0; i < q.size(); ++i) {
            const bool last = i == q.size() - 1;
            if (!matches(q[i], w.lower, last)) continue;
            if (isCjk(q[i])) {
                const qsizetype k = w.lower.indexOf(q[i]);
                out.append({w.span.start + k, w.span.start + k + q[i].size()});
            } else {
                out.append(last ? Span{w.span.start, w.span.start + q[i].size()} : w.span);
            }
            break;
        }
    }
    return out;
}

QStringList splitLines(const QString &text) {
    // Python's str.splitlines(): every line boundary Unicode knows.
    static const QRegularExpression breaks(QStringLiteral("\r\n|[\n\r\v\f\x1c\x1d\x1e\x{85}\x{2028}\x{2029}]"));
    QStringList lines = text.split(breaks);
    if (!lines.isEmpty() && lines.last().isEmpty()) lines.removeLast();
    return lines;
}

static QString decodeEntity(const QString &html, qsizetype *i) {
    static const QHash<QString, QString> named{
        {"amp", "&"}, {"lt", "<"}, {"gt", ">"}, {"quot", "\""}, {"apos", "'"}, {"nbsp", QString(QChar(0xa0))},
        {"copy", QString(QChar(0xa9))}, {"reg", QString(QChar(0xae))}, {"middot", QString(QChar(0xb7))},
        {"hellip", QString(QChar(0x2026))}, {"mdash", QString(QChar(0x2014))}, {"ndash", QString(QChar(0x2013))},
        {"rsquo", QString(QChar(0x2019))}, {"lsquo", QString(QChar(0x2018))}, {"rdquo", QString(QChar(0x201d))},
        {"ldquo", QString(QChar(0x201c))}, {"euro", QString(QChar(0x20ac))}, {"trade", QString(QChar(0x2122))}};
    const qsizetype semi = html.indexOf(u';', *i);
    if (semi > *i + 1 && semi - *i <= 10) {
        const QString name = html.sliced(*i + 1, semi - *i - 1);
        QString value;
        if (name.startsWith(u'#')) {
            bool ok = false;
            const uint cp = name.startsWith(QLatin1String("#x"), Qt::CaseInsensitive) ? name.sliced(2).toUInt(&ok, 16)
                                                                                        : name.sliced(1).toUInt(&ok, 10);
            if (ok) value = QString::fromUcs4(reinterpret_cast<const char32_t *>(&cp), 1);
        } else {
            value = named.value(name);
        }
        if (!value.isEmpty()) {
            *i = semi + 1;
            return value;
        }
    }
    *i += 1;
    return QStringLiteral("&");
}

QString htmlText(const QString &html) {
    static const QSet<QString> skip{"head", "style", "script", "template", "noscript", "title"};
    static const QSet<QString> block{"p", "div", "br", "tr", "li", "h1", "h2", "h3", "h4", "h5", "h6",
                                     "table", "blockquote", "hr", "td", "th"};
    QString out;
    out.reserve(html.size());
    int skipping = 0;
    const qsizetype n = html.size();
    qsizetype i = 0;
    while (i < n) {
        const QChar c = html.at(i);
        if (c == u'&') {
            const QString text = decodeEntity(html, &i);
            if (!skipping) out += text;
            continue;
        }
        if (c != u'<') {
            if (!skipping) out += c;
            ++i;
            continue;
        }
        if (html.sliced(i).startsWith(QLatin1String("<!--"))) {
            const qsizetype e = html.indexOf(QLatin1String("-->"), i + 4);
            i = e < 0 ? n : e + 3;
            continue;
        }
        if (i + 1 < n && (html.at(i + 1) == u'!' || html.at(i + 1) == u'?')) {
            const qsizetype e = html.indexOf(u'>', i);
            i = e < 0 ? n : e + 1;
            continue;
        }
        const bool closing = i + 1 < n && html.at(i + 1) == u'/';
        const qsizetype nameStart = i + (closing ? 2 : 1);
        qsizetype k = nameStart;
        while (k < n && html.at(k).isLetterOrNumber()) ++k;
        if (k == nameStart) { // a lone '<' is text
            if (!skipping) out += c;
            ++i;
            continue;
        }
        const QString tag = html.sliced(nameStart, k - nameStart).toLower();
        QChar quote;
        while (k < n) {
            const QChar d = html.at(k);
            if (!quote.isNull()) {
                if (d == quote) quote = QChar();
            } else if (d == u'"' || d == u'\'') {
                quote = d;
            } else if (d == u'>') {
                break;
            }
            ++k;
        }
        const bool selfClosing = k < n && k > 0 && html.at(k - 1) == u'/';
        i = k < n ? k + 1 : n;
        if (skip.contains(tag)) {
            if (!closing) ++skipping;
            if ((closing || selfClosing) && skipping) --skipping;
        }
        out += block.contains(tag) ? u'\n' : u' ';
        if (selfClosing) continue;
        if (!closing && (tag == QLatin1String("script") || tag == QLatin1String("style"))) {
            // Raw text up to the closing tag, as an HTML parser reads it.
            const qsizetype e = html.indexOf(QLatin1String("</") + tag, i, Qt::CaseInsensitive);
            i = e < 0 ? n : e;
        }
    }
    QStringList lines;
    for (const QString &line : splitLines(out)) {
        const QString s = line.simplified();
        if (!s.isEmpty()) lines.append(s);
    }
    return lines.join(u'\n');
}

QString snippet(const QString &text) {
    static const QRegularExpression wrote(QStringLiteral("^On .* wrote:$"));
    QStringList keep;
    for (const QString &line : splitLines(text)) {
        const QString t = line.trimmed();
        if (t.startsWith(u'>') || wrote.match(t).hasMatch()) continue;
        keep.append(line);
    }
    const QString s = keep.join(u' ').simplified();
    // 140 characters, not 140 UTF-16 units: an emoji is one.
    qsizetype i = 0;
    for (int count = 0; i < s.size() && count < 140; ++count) {
        qsizetype len;
        codePointAt(s, i, &len);
        i += len;
    }
    return s.first(i);
}

QString stripPrefix(const QString &subject) {
    static const QRegularExpression prefix(QStringLiteral("^\\s*((re|fwd?|aw|sv|vs)\\s*:\\s*)+"),
                                           QRegularExpression::CaseInsensitiveOption |
                                               QRegularExpression::UseUnicodePropertiesOption);
    return QString(subject).remove(prefix);
}

} // namespace mail
