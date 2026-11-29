#pragma once
#include <QString>

#include <functional>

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
Sanitized sanitize(const QString &html, bool loadRemote, const std::function<QString(const QString &cid)> &cidUrl,
                   qreal fitWidth = 0);

} // namespace mail
