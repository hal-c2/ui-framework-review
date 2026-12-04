#pragma once
#include <QString>

#include <functional>
#include <memory>

class QTextDocument;

namespace mail {

struct Sanitized {
    QString html;    // Qt rich text, safe to give a Text item
    int blocked = 0; // remote images drawn as empty boxes
};

// SPEC §4: what an HTML part may show. Qt's own HTML reader is the filter: it keeps only
// the subset QTextDocument documents (no script, form, iframe or event handler survives
// it), and the result is walked to block remote images, resolve cid: URLs and drop every
// link that is not http, https or mailto.
// A mail laid out wider than `fitWidth` (a 600 px newsletter in a 516 px body) has its fixed
// table widths, margins, paddings and image sizes scaled down evenly until it fits.
//   cidUrl: the image:// URL of a cid: part, or an empty string when the message has none.
// A web build loads remote images through its own server, as a mail service's image proxy does
// (SPEC §1): an image URL that starts with `from` is fetched from `to` + the rest instead.
void setImageProxy(const QString &from, const QString &to);
//   remoteUrl (with loadRemote): the URL to show for a remote image, given its (proxied) URL;
//   an empty string leaves the empty box. Without it the remote URL itself is kept.

Sanitized sanitize(const QString &html, bool loadRemote, const std::function<QString(const QString &cid)> &cidUrl,
                   qreal fitWidth = 0, const std::function<QString(const QString &url)> &remoteUrl = {});

// `sanitize` in two halves, for a caller that fits on a pool thread (FAIRNESS B5): `filter` is
// everything but the fit and keeps the filtered document as it is; `fitToWidth` fits that document
// and writes its HTML, which is the same HTML `sanitize` gives with that fitWidth. `filter` takes
// the document off its thread (QObject::moveToThread(nullptr)), so the thread that runs
// `fitToWidth` may use it and drop it: Qt's rich-text classes are reentrant.
struct Filtered {
    std::shared_ptr<QTextDocument> doc;
    int blocked = 0;
};
Filtered filter(const QString &html, bool loadRemote, const std::function<QString(const QString &cid)> &cidUrl,
                const std::function<QString(const QString &url)> &remoteUrl = {});
QString fitToWidth(const std::shared_ptr<QTextDocument> &doc, qreal width);

} // namespace mail
