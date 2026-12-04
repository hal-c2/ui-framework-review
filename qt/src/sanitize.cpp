#include "sanitize.h"

#include <QTextBlock>
#include <QTextCursor>
#include <QTextDocument>
#include <QTextFragment>
#include <QTextTable>
#include <QUrl>

#include <memory>
#include <tuple>

namespace mail {

static QString blank(const QTextImageFormat &f) {
    // An empty box of the declared size (SPEC §4); 1 × 1 when the mail declares none.
    return QStringLiteral("image://mail/blank/%1x%2").arg(qMax(1, qRound(f.width()))).arg(qMax(1, qRound(f.height())));
}

static QTextLength scaled(const QTextLength &l, qreal f) {
    return l.type() == QTextLength::FixedLength ? QTextLength(QTextLength::FixedLength, l.rawValue() * f) : l;
}

static void scaleFrames(QTextFrame *frame, qreal f) {
    for (QTextFrame *child : frame->childFrames()) {
        if (auto *table = qobject_cast<QTextTable *>(child)) {
            QTextTableFormat t = table->format();
            t.setWidth(scaled(t.width(), f));
            t.setLeftMargin(t.leftMargin() * f);
            t.setRightMargin(t.rightMargin() * f);
            t.setCellPadding(t.cellPadding() * f);
            QList<QTextLength> columns = t.columnWidthConstraints();
            for (QTextLength &c : columns) c = scaled(c, f);
            t.setColumnWidthConstraints(columns);
            table->setFormat(t);
            for (int r = 0; r < table->rows(); ++r)
                for (int c = 0; c < table->columns(); ++c) {
                    QTextTableCell cell = table->cellAt(r, c);
                    if (cell.row() != r || cell.column() != c) continue; // spanned
                    QTextTableCellFormat cf = cell.format().toTableCellFormat();
                    cf.setLeftPadding(cf.leftPadding() * f);
                    cf.setRightPadding(cf.rightPadding() * f);
                    cell.setFormat(cf);
                }
        }
        scaleFrames(child, f);
    }
}

// Scales every image's declared size by `f`, collected first like the filter's edits.
static void scaleImages(QTextDocument &doc, qreal f) {
    QList<std::tuple<int, int, QTextImageFormat>> edits;
    for (QTextBlock b = doc.begin(); b != doc.end(); b = b.next())
        for (auto it = b.begin(); !it.atEnd(); ++it) {
            const QTextFragment frag = it.fragment();
            if (!frag.charFormat().isImageFormat()) continue;
            QTextImageFormat image = frag.charFormat().toImageFormat();
            if (image.width() > 0) image.setWidth(image.width() * f);
            if (image.height() > 0) image.setHeight(image.height() * f);
            edits.append({frag.position(), frag.length(), image});
        }
    QTextCursor cursor(&doc);
    for (const auto &[position, length, format] : std::as_const(edits)) {
        cursor.setPosition(position);
        cursor.setPosition(position + length, QTextCursor::KeepAnchor);
        cursor.setCharFormat(format);
    }
}

static void fit(QTextDocument &doc, qreal fitWidth) {
    // Margins the scaling cannot reach (the document's own, text) keep a little over;
    // three rounds bring every corpus mail within the width.
    // The width is measured on a copy: once a document has a layout, every table and cell
    // format set on it lays the whole document out again, which took the newsletters 2 s
    // a pass on the GUI thread. `doc` never gets a layout, so its edits only record.
    doc.setDocumentMargin(0);
    const auto idealWidth = [&doc, fitWidth] {
        const std::unique_ptr<QTextDocument> probe(doc.clone());
        probe->setDocumentMargin(0);
        probe->setTextWidth(fitWidth);
        return probe->idealWidth();
    };
    qreal ideal = idealWidth();
    for (int round = 0; round < 3 && ideal > fitWidth + 0.5; ++round) {
        const qreal f = fitWidth / ideal;
        scaleFrames(doc.rootFrame(), f);
        scaleImages(doc, f);
        ideal = idealWidth();
    }
}

static QString proxyFrom, proxyTo;

void setImageProxy(const QString &from, const QString &to) {
    proxyFrom = from;
    proxyTo = to;
}

static int filterInto(QTextDocument &doc, const QString &html, bool loadRemote,
                      const std::function<QString(const QString &)> &cidUrl,
                      const std::function<QString(const QString &)> &remoteUrl) {
    int blocked = 0;
    doc.setHtml(html);
    // Collected first: changing a format merges fragments under a live iterator.
    QList<std::tuple<int, int, QTextCharFormat>> edits;
    for (QTextBlock b = doc.begin(); b != doc.end(); b = b.next()) {
        for (auto it = b.begin(); !it.atEnd(); ++it) {
            const QTextFragment frag = it.fragment();
            QTextCharFormat format = frag.charFormat();
            bool changed = false;
            if (format.isImageFormat()) {
                QTextImageFormat image = format.toImageFormat();
                const QUrl url(image.name());
                const QString scheme = url.scheme().toLower();
                QString name;
                if (scheme == QLatin1String("cid")) {
                    name = cidUrl(url.path());
                    if (name.isEmpty()) name = blank(image);
                } else if (scheme == QLatin1String("http") || scheme == QLatin1String("https")) {
                    if (loadRemote) {
                        name = image.name();
                        if (!proxyFrom.isEmpty() && name.startsWith(proxyFrom)) name = proxyTo + name.sliced(proxyFrom.size());
                        if (remoteUrl) name = remoteUrl(name);
                        if (name.isEmpty()) name = blank(image);
                    } else {
                        name = blank(image);
                        ++blocked;
                    }
                } else {
                    name = blank(image); // data:, file: and relative URLs read nothing
                }
                if (name != image.name()) {
                    image.setName(name);
                    format = image;
                    changed = true;
                }
            }
            if (format.isAnchor()) {
                const QString scheme = QUrl(format.anchorHref()).scheme().toLower();
                if (scheme != QLatin1String("http") && scheme != QLatin1String("https") && scheme != QLatin1String("mailto")) {
                    format.setAnchor(false);
                    format.setAnchorHref({});
                    // Qt's reader drew it blue and underlined; a dead link must not look like one.
                    format.clearForeground();
                    format.setFontUnderline(false);
                    changed = true;
                }
            }
            if (changed) edits.append({frag.position(), frag.length(), format});
        }
    }
    QTextCursor cursor(&doc);
    for (const auto &[position, length, format] : std::as_const(edits)) {
        cursor.setPosition(position);
        cursor.setPosition(position + length, QTextCursor::KeepAnchor);
        cursor.setCharFormat(format);
    }
    return blocked;
}

Sanitized sanitize(const QString &html, bool loadRemote, const std::function<QString(const QString &)> &cidUrl,
                   qreal fitWidth, const std::function<QString(const QString &)> &remoteUrl) {
    Sanitized out;
    QTextDocument doc;
    out.blocked = filterInto(doc, html, loadRemote, cidUrl, remoteUrl);
    if (fitWidth > 0) fit(doc, fitWidth);
    out.html = doc.toHtml();
    return out;
}

Filtered filter(const QString &html, bool loadRemote, const std::function<QString(const QString &)> &cidUrl,
                const std::function<QString(const QString &)> &remoteUrl) {
    Filtered out;
    out.doc = std::make_shared<QTextDocument>();
    out.blocked = filterInto(*out.doc, html, loadRemote, cidUrl, remoteUrl);
    // No thread owns it from here, so another may lay it out and delete it.
    out.doc->moveToThread(nullptr);
    return out;
}

QString fitToWidth(const std::shared_ptr<QTextDocument> &doc, qreal width) {
    fit(*doc, width);
    return doc->toHtml();
}

} // namespace mail
