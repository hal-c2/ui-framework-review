# Inbox in Qt Quick (C++ host)

SPEC.md's mail client in Qt Quick and Qt Quick Controls (Basic style), with a C++ store, search
and sanitiser behind one `Mail` singleton. Two builds of the same code: **qtquick** (QML compiled
ahead of time by qmlcachegen) and **qtquick-jit** (QML shipped as source and compiled when it
loads). `qt-wasm/` builds this same code for the browser.

## Versions and licence

- Qt 6.12.0 from the system (Arch `qt6-base 6.12.0-3`, `qt6-declarative 6.12.0-2`,
  `qt6-svg 6.12.0-1`), shared libraries. Qt is LGPL-3.0 (or GPL, or commercial).
- KMime 6.31.0, built from the KDE release tarball into `$S/sdk/kmime/install` (not packaged on
  Arch); KCodecs 6.31.0 from the system. Both LGPL-2.0-or-later.
- GCC 16.2.1, CMake 4.4.4, Ninja 1.13.2; `CMAKE_BUILD_TYPE=Release`, C++20.

## Build and run

```sh
# configure once (KMime is the only thing outside the system)
cmake -S qt -B qt/build -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH=$S/sdk/kmime/install
CAPPED_MIN_FREE_G=90 $S/bin/capped cmake --build qt/build
MAIL_STORE=$S/review3/corpus-large MAIL_DRAFTS_DIR=$TMPDIR/drafts qt/build/inbox

# qtquick-jit: the same app, QML not compiled ahead of time
cmake -S qt -B qt/build-jit -G Ninja -DCMAKE_BUILD_TYPE=Release -DINBOX_NO_CACHEGEN=ON \
      -DCMAKE_PREFIX_PATH=$S/sdk/kmime/install
CAPPED_MIN_FREE_G=90 $S/bin/capped cmake --build qt/build-jit
QML_DISABLE_DISK_CACHE=1 MAIL_STORE=… qt/build-jit/inbox

# search check against corpus/search-cases.json, and the sanitiser on one file
qt/build/searchcheck corpus/search-cases.json large $S/review3/corpus-large
qt/build/sanitizecheck mail.html remote 516
```

Harness entries (apps json): `"qtquick": {"command": ["env","-u","QT_IM_MODULE",
"QT_QPA_PLATFORM=wayland","{repo}/qt/build/inbox"]}` and the same with `qt/build-jit/inbox` and
`QML_DISABLE_DISK_CACHE=1` for `qtquick-jit`. The binary reads MAIL_STORE, MAIL_DRAFTS_DIR and
MAIL_SAVE_DIR and ignores its arguments.

## How the QML is compiled

`qt_add_qml_module(inbox URI Inbox …)` (CMakeLists.txt) makes the QML a module compiled into the
binary. Per Qt's docs ([qt_add_qml_module](https://doc.qt.io/qt-6/qt-add-qml-module.html),
[qmlcachegen](https://doc.qt.io/qt-6/qtqml-qtquick-compiler-tech.html)) it runs qmlcachegen on
every QML file unless `NO_CACHEGEN` is given; qmlcachegen writes the byte code, and C++ for the
bindings and functions whose types it can see.

- **qtquick** (`INBOX_NO_CACHEGEN=OFF`): `build.ninja` has 36 qmlcachegen rules; the build writes
  `.rcc/qmlcache/inbox_qml_<File>_qml.cpp` for all 18 files plus `inbox_qmlcache_loader.cpp`,
  each compiled to `CMakeFiles/inbox.dir/.rcc/qmlcache/*.cpp.o`. The loader's rule is
  `/usr/lib/qt6/qmlcachegen --resource-name qmlcache_inbox -o …/inbox_qmlcache_loader.cpp
  @…/inbox_qml_loader_file_list.rsp`. The `.aotstats` qmlcachegen writes beside each file count
  **428 of 510 bindings and functions compiled to C++**; the other 82 stay byte code for the
  interpreter/JIT, each with its reason, e.g. "Functions without type annotations won't be
  compiled" (Theme.hex, MessageHeader.people), "Cannot load property hasHtml from
  MessageView::message with type QVariant" (the `QVariantMap` message), "storing an array in a
  non-sequence type" (JS array models).
- **qtquick-jit** (`INBOX_NO_CACHEGEN=ON`, passed as `NO_CACHEGEN`): `build.ninja` has no
  qmlcachegen rule and `.rcc/qmlcache` holds only `aotstats_empty_modules.txt`; the QML goes into
  the binary as source and is compiled at load. Run with `QML_DISABLE_DISK_CACHE=1` so no `.qmlc`
  cache from an earlier run is used.

## MIME: KMime

KMime 6.31 parses every message (`KMime::Message::parse` on the LF-converted bytes): headers with
RFC 2047 words (`Subject`, `From`, `To`, `Cc` mailboxes), `multipart/alternative`, `mixed` and
`related`, quoted-printable and base64 bodies, charsets (`decodedText`; the corpus has UTF-8 and ISO-8859-1), `Content-Disposition`
filenames, `Content-ID`, and
the `format=flowed` parameter (read here, unwrapped by our own code). What it did not do for us:
the files are CRLF and KMime wants LF (`KMime::CRLFtoLF` first); it caches charsets in shared
state without a lock, so parsing on several threads crashed in `KMime::cachedCharset`. Those
caches (`KMime::cachedCharset`, `KCodecs::Codec`'s charset cache) are reached from header parsing
and encoding, and `Content::parse()` parses every header, so start-up holds one lock around
`setContent` + `parse()` only; reading the parsed headers, decoding the body text and walking the
parts touch only that message's own objects and run unlocked on every core (FAIRNESS B4; until
then the lock was held over all of it). Opening a message and saving a draft still hold it for all their
KMime work (`Store::body()`, `Store::partBytes()`, `Store::saveDraft()`; see the DECISION below); and it has no mbox
reader: `qt-wasm` reads the corpus's mboxrd files with our own splitter (store.cpp `mboxSpans`).

## HTML: Qt's rich text

The stock way: `Text { textFormat: Text.RichText }`, Qt's
[supported HTML subset](https://doc.qt.io/qt-6/richtext-html-subset.html). On the corpus:

- **Tables**: yes, with `width`, `cellpadding`, `cellspacing`, `bgcolor`, `align`; cell
  backgrounds paint. Nested tables lay out; a fixed 600 px newsletter is scaled to fit (below).
- **Inline CSS**: the subset (colour, background-colour, font family/size/weight/style,
  text-decoration, margins and padding on blocks and cells, `vertical-align`, `text-align`).
  Not: `max-width`, `display`, `border-radius`, `box-shadow`, `margin: 0 auto` centring (the
  `align` attribute centres instead), borders other than table borders.
- **`<style>`**: read; type, class and id selectors apply, pseudo-classes (`:hover`) do not.
- **Web fonts**: no (`@font-face` is ignored); families fall back to the system's.
- **Background colours**: on cells and text; not on `<body>`/`<div>` (the newsletter's grey
  page shows only as the band of its outer cell).
- **cid:** images: shown, from the part, through the `image://mail/part/…` provider.
- **RTL**: `dir="rtl"` and Arabic text lay out right to left.
- **Links**: http, https and mailto open the system browser through `QDesktopServices` on click;
  a hover shows the pointing hand.
- **Fit**: a 600 px mail in the 516 px body is scaled: fixed table widths, margins, paddings and
  image sizes are multiplied evenly until `QTextDocument::idealWidth` fits (sanitize.cpp).
- **Remote images** after *Load images*: fetched by the app (below), then shown at their
  declared, scaled size.

## The sanitiser

Qt has no HTML sanitiser, so Qt's own HTML reader is the filter, then a walk over the document:
`QTextDocument::setHtml` keeps only the documented subset, so `<script>` (with its text),
`<form>`/`<input>`, `<iframe>` and every `on…` attribute never reach the document. The walk then
blocks remote images (each becomes `image://mail/blank/<w>x<h>`, a grey box of the declared size,
counted for the *Remote images are blocked* bar), resolves `cid:` to the part, sends `data:`,
`file:` and relative image URLs to the blank box, and unlinks every anchor that is not http,
https or mailto (`javascript:` among them), drawing it as plain text so it does not look like a
link. `QTextDocument::toHtml` writes what is left. The hostile mail shows its two paragraphs,
one live link and *Claim your prize* as text.

Fitting a mail to the 516 px column scales its tables, cells and images, and the width it
measures is read from a clone (`QTextDocument::clone`), never from the document being scaled.
Read from that document, as before, it gave the document a layout, and with a layout every
`QTextTable`/cell `setFormat` laid the whole document out again: 1.9 s for the large store's
newsletter, on the GUI thread, once on open, once on *Load images* and once when the images
arrived. From *open heavy HTML* the window drew no frame until that was through (the session's
0 frames up to *to typed*; eu-stack samples of the GUI thread all in `mail::scaleFrames` →
`QTextDocumentLayout::doLayout`). Now 0.10 s blocked and 0.25 s with images, with the same
output on all 5998 distinct HTML bodies of the large and small stores.

**Where open heavy HTML goes (FAIRNESS B5).** The step was split off-screen, on the large store's
newsletter (`htmlcost`: the entry's `sanitize`, then Qt's rich text on its result as the Text item
gets it, 516 px, 14 px font). Spot check at load 101.7 on 32 cores, median of 21, ms:

| part | blocked | remote |
|---|---|---|
| the entry's filter (`sanitize`, no fit) | 4.1 | 4.6 |
| the entry's fit pass | 37.8 | 41.7 |
| Qt rich text: parse the result | 7.1 | 8.0 |
| Qt rich text: lay it out at 516 px | 20.0 | 21.5 |

callgrind on the same program (3 runs, instruction counts, so load does not move them) puts
the fit pass's two `QTextDocument::idealWidth` calls at 60 % of all instructions. That is the
probe layouts: one before scaling and one to check the result fits. Text's own parse and
layout (the part an upstream report would be about) is about 40 % of the step and does not
dominate. So the cost is the entry's, and it stays here; nothing goes upstream.

DECISION: the fit runs on a pool thread (`QtConcurrent::run(mail::fitToWidth, …)` and a
`QFutureWatcher`, `Mail::updateHtml`), as Qt's docs on threads and rich text suggest
(QTextDocument is reentrant, and a document is handed to another thread for processing).
The filter stays on the GUI thread. It takes 4 ms, and it starts the remote image fetches that
`Mail` owns. The header draws on open, and the body follows when its fit is through. One fit is
on the pool at a time: a request made while it runs waits, and a newer request replaces the
waiting one, so fast switching fits the running body and the latest one, never the ones in
between; a result that is no longer the latest is dropped. Another message's body is cleared at
once, and so is a body showing remote images once they are blocked again (the newsletter opened
anew); otherwise the same message's body stays until the new fit replaces it. The filter's
document goes to the pool as it is (`mail::filter` moves it to no thread,
`QObject::moveToThread(nullptr)`), not as HTML to parse again: Qt's HTML does not come back the same through `toHtml` and `setHtml`, so a first
version that re-parsed it fitted a slightly different document. The output is the same HTML as
filtering and fitting in one go (`htmlcost` checks it). qt-wasm has no threads and fits in
place, as before.

## i18n

`qsTr` in the QML, `inbox_ja.ts` and `inbox_en.ts` (English plural forms) through
`qt_add_translations` (lupdate and lrelease at build time, `.qm` in the resources). Switching the
language installs the other `QTranslator` and calls `QQmlEngine::retranslate()`; dates and the
list's day labels use `QLocale(Japanese, Japan)`; numbers in counts follow the catalogue.

## Virtualisation

`ListView` over a `QAbstractListModel` (`ConversationModel`); only the visible rows and the cache
buffer exist. Archive removes a row with `beginRemoveRows`, so the `remove` transition animates.

## Search

An index built at start-up: every message's subject, sender and body words as sorted dictionary
ids (text.cpp follows corpus/search.py: Unicode letter/digit runs, lowercased; Han, Hiragana and
Katakana match as substrings). Each key press resolves the query words to dictionary ids once and
ranks the folder; no debounce. Highlights: `Marked.qml` draws a rectangle in the theme's highlight
colour behind each matched span of the row's plain text. `Text` has no `positionToRectangle` on
Qt 6.11 or 6.12 (only `TextInput`/`TextEdit` document it), so the spans are measured by a hidden
read-only `TextInput` with the row's text, font and size, made only while the row has marks. Its
horizontal alignment is left unset so right-to-left lines lay out as the `Text` does; set, the
marks of right-aligned Arabic lines sat at the left edge. Until this change the desktop build
logged a TypeError per marked row and drew no highlights at all; the log went to the journal
(Qt logs there unless `QT_FORCE_STDERR_LOGGING=1`), so nobody saw it. Agreement: small **28/28**, large **28/28** (`searchcheck`), and the large store read from its
mbox files only (a directory of symlinks to them) **28/28**.

## Icons

`corpus/icons/*.svg` compiled into the resources and drawn by Qt Svg in the image provider
(`image://mail/icon/<name>/<rrggbb>`), `currentColor` replaced by the theme's colour.

## Session (§9, large store, off-screen)

`harness/native/run.sh ljos,qtquick session`, one round, on the large store, AOT build; report
`smoke-qt/session/round-0/report.md` in the lane's clone (the lead re-measures every entry).

- First frame 1783 ms, first frame that answers input 1884 ms (ljos 283 / 300); CPU to first
  frame 1757 ms. Most of it is parsing 2000+ messages with KMime at start-up.
- Peak memory while starting 348 MiB, settled 295 MiB; private (PSS, anonymous) after driving
  215 MiB (ljos 27.6). Idle CPU 0, no frames while idle.
- Every step ran. In this run the steps from open heavy HTML to typing To showed no settle and
  0 frames; that was the app, not the capture: the sanitiser held the GUI thread (see *The
  sanitiser*), fixed since. Read those rows from the lead's run.

## Focus, Escape and 6.11

- The image preview (`ImagePreview.qml`) takes focus when it opens and gives it back to whatever
  had it when it closes: `Popup.CloseOnEscape` acts only while the popup has active focus, which
  it does not take unasked. Before, Escape left the preview open on the desktop too, and the
  next *reply* opened no composer.
- `Composer.qml` resets its body's scroll through the `ScrollView`'s Flickable; `TextArea` has
  no `flickable`, and the TypeError it threw stopped the To field getting focus on reply.
- `Accessible` role and name sit on the dialogs' content items: Qt refuses the attached property
  on `Popup`/`Dialog`, which are not Items, and logged a warning for both on 6.12.
- `Theme.reduceMotion` reads `styleHints.accessibility.motionPreference` only when
  `Qt.MotionPreference` exists (Qt 6.12); on 6.11 it starts off with no error and the settings
  dialog's checkbox still decides.

## What was hard

- Qt 6.12's `Text` with rich text: changing its text while its images are still loading crashed
  in `QQuickText::resourceRequestFinished` or kept blank boxes; and the remote images it fetched
  itself arrived (the server logged all 13) but the window never repainted them, while
  `grabToImage` of the same item showed them. Both are worked around (fresh `Text` per HTML; the
  app fetches the images).
- KMime's unlocked charset cache under parallel parsing.
- The 600 px newsletter in a 516 px body: Qt's rich text does not shrink fixed widths.

## Missing

- The newsletter's `<body>` background and its rounded button do not render (Qt's subset).

## DECISIONs

- DECISION: the app fills its window. The panes are anchored: the top bar spans the width, the
  folder column (220) and the list keep their widths, the message pane and the composer take the
  rest, every pane runs to the bottom, and Settings is anchored to the bottom of the folder
  column. The window opens at 1280 × 800, where every control is where it was (the before and
  after pictures differ only by Qt's own text-rendering noise, at most 5 levels a channel).
- DECISION: below 1280 wide the list gives way first, from 480 to 360
  (`Math.max(360, Math.min(480, window.width - 800))`), then the message pane. The window's
  minimum is 924 × 480 (220 + 360 + 344).
- DECISION: under 560 px the message pane's Reply and Archive are icons only (each keeps its
  accessible name), and Star and Mark unread move up beside them.
- DECISION: the HTML fit-to-width pass still scales to 516 px. A wider pane leaves room at the
  right; a narrower one cuts a fixed-width newsletter, as before.
- DECISION: the Settings dialog is centred in the window (`anchors.centerIn: Overlay.overlay`).
- DECISION: *Load images* on a loaded machine is a matter of time, in both builds: the images
  always arrive, never later than 20 s here. With the machine at a load average of 88–170 on 32
  cores, the plan's `newsletter` shot was taken before the queued Return had opened the message.
  The *Load images* click queued behind it. Shots every 0.5 s after the click: qtquick-jit
  showed an empty message pane until about 4.5 s, grey boxes from about 5 s and the images at
  about 8.4 s; qtquick showed grey boxes and then the images at about 7.2 s. Single shots at
  2 s / 7 s / 20 s: qtquick-jit showed grey boxes at 2 s and images at 7 s in one run, and in
  another an empty pane at 2 s, grey boxes at 7 s and images by 20 s. qtquick has shown images
  only by 20 s in another run. The plan's 2 s wait is enough only on an idle machine.
- DECISION: Qt's stock rich text (`Text.RichText`) for HTML, with Qt's HTML reader as the
  sanitiser (Qt ships no sanitiser) plus a walk that blocks images and unlinks unsafe links.
- DECISION: fit-to-width: fixed widths, margins, paddings and image sizes scaled evenly to 516 px.
- DECISION: a fresh `Text` per HTML (`Repeater { model: [Mail.html] }`), never a text change.
- DECISION: *Load images* fetches the remote images with the app's `QNetworkAccessManager` and
  shows them through `image://mail/remote/<n>` when all have arrived (failures stay blank boxes);
  Qt's `Text` does not repaint the images it fetches itself.
- DECISION (start-up indexing only): while the store is read, KMime parsing (`setContent` +
  `parse()`, `src/store.cpp:88–95`, the lock at `:90`) is held under one lock and the rest of
  indexing a message is not: `readMessage` (`src/store.cpp:152–184`) reads the parsed headers,
  decodes the body text and walks the parts unlocked (`:162–183`). Parsing is spread over all cores
  with `QtConcurrent::blockingMapped` (`src/store.cpp:239`), single-threaded where Qt has no threads
  (wasm). After start-up the lock still covers all of a message's work: `Store::body()`
  (`src/store.cpp:398`, the lock at `:399`) and `Store::partBytes()` (`:426`, the lock at `:427`)
  hold `kmimeLock` while they parse or take the cached message and decode its body and parts, and
  `Store::saveDraft()` holds it from `:458` while it builds and writes the draft.
- DECISION: the window shows first, with an empty store. `Mail::start` reads the store on a pool
  thread with `QtConcurrent::run` (the `blockingMapped` above runs inside it, off the GUI thread),
  and `Mail` takes it over on the GUI thread when its `QFutureWatcher` reports `finished`, then
  requeries. It used to be read on the GUI thread before the QML loaded.
- DECISION (review of #22): the rows come after the first frame always, not only when the read
  is slower than the window. A small store can be read before the first frame, so `Mail` holds
  the result until the window's first `QQuickWindow::frameSwapped` (connected once in `main.cpp`,
  `Qt::SingleShotConnection`, queued to the GUI thread from the render thread) calls
  `Mail::shown`. A store that cannot be read logs and exits 1 from there too, after the first
  frame. cxx-qt and qt-bridge hold their stores the same way. On `qt-wasm` the same
  `Mail::shown` asks the page for the store, which only then starts its requests.
- `Mail.storeError` and the list's Retry under it are for `qt-wasm`, whose store comes over the
  network; the desktop never sets it.
- DECISION: bodies are parsed again when a message opens; start-up keeps headers and words only.
- DECISION: Cc sits above To in the composer: §2 pins To at y 112–148 and Subject at 176–212.
- DECISION: no search debounce; the index is built at start-up.
- DECISION: attachment sizes in SI units (`51.5 kB`).
- DECISION: earlier messages of a conversation show as collapsed rows above the open one.
- DECISION: QtWebEngine not used for the entry: Qt Quick's stock way to show text is `Text`,
  and a Chromium per message is not what a Qt Quick mail view ships. It does run (below).

## QtWebEngine, checked

The system's QtWebEngine 6.11.2 loads under Qt 6.12.0: a `WebEngineView` given the newsletter's
HTML (`loadHtml`, base `http://localhost:8737/`) reports `LoadSucceededStatus` and draws it in
full, remote images and CSS included (`webengine-newsletter.png`, 600 × 800, offscreen). It needs
a Chromium process per profile and its own sanitising (a `WebEngineProfile` with JavaScript off
and a C++ URL request interceptor), so it would be a different entry, not this one.
