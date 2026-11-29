# Mail in Qt Quick with Rust logic through Qt Bridge — implementation notes

> **Status: written, not yet built.** The one capped release build this
> entry asked for was refused with exit 75: 82 GB free on the data drive,
> under capped's 90 GB floor. Per the brief it was reported and not
> retried in a loop. So nothing below has been compiled, run, tested or
> shot yet. Each claim that needs a build says so.

## Versions

- **Qt Bridge for Rust**, crate **`qtbridge` =0.4.1**, with the `serde_json` feature. Its status on doc.qt.io/qtbridges is "Technology Preview". It pulls in CXX-Qt 0.10.0 and CXX 1.0.205 (`Cargo.lock`).
- **Qt 6.12.0**, the system install: Qt Quick, Quick Controls Basic, Linguist tools, and the SVG image plugin for the `data:image/svg+xml` icons. qtbridge needs Qt ≥ 6.10 with qtbase-private and qmake on PATH.
- **Rust 1.98.1**, edition 2024.
- **Rust dependencies:**
  - `mailstore`, the shared crate, at `../cxx-qt/mailstore`;
  - `mail-parser` =1.0.2, used only to read `format=flowed`;
  - `serde_json` =1.0.154;
  - `base64` =0.22.1.
- **Code of our own:**
  - Rust: `src/` is 1242 lines, plus `build.rs`.
  - QML: the qt entry's 17 files, with 6 small edits (listed under "What was hard").
  - C++: none.

## Licence

- `qtbridge` is `LicenseRef-Qt-Commercial OR LGPL-3.0-only` (crates.io).
- Qt is used under the LGPL, as in the qt entry.
- `mailstore` and the app have no licence set.

## Build and run

- **Build:**
  ```
  cd qt-bridge; CARGO_TARGET_DIR=$S/fix-targets/review-3/qt-bridge \
    CAPPED_MIN_FREE_G=90 $S/bin/capped mise exec -- bash -c \
    'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ cargo build --release
  ```
- `build.rs` finds Qt's `lrelease` and `rcc` through `qmake6 -query`. You can override them with `LRELEASE` and `RCC`.
- **Run:**
  ```
  MAIL_STORE=<corpus> [MAIL_DRAFTS_DIR=…] [MAIL_SAVE_DIR=…] \
    env -u QT_IM_MODULE QT_QPA_PLATFORM=wayland $S/fix-targets/review-3/qt-bridge/release/inbox-qt-bridge
  ```
  The binary ignores its arguments.
- **Release profile:** opt-level 3, thin LTO, stripped.
- **Style:** Basic. Qt Bridge has no style API, so `main.rs` sets `QT_QUICK_CONTROLS_STYLE=Basic` before `QApp::new()`.

## MIME

All MIME handling is `mailstore`, through mail-parser 1.0.2:

- the store, threads and folders;
- text bodies, HTML bodies, attachments, `cid:` parts and drafts (mail-builder).

The entry adds one thing. `Mail::flowed` (`src/mail.rs`) re-reads the message and checks the `format` parameter of its first non-attachment text/plain part. mailstore does not keep that parameter (see the DECISION below).

Plain text runs through `text::plain_blocks`:

- lines are split the way Python's `splitlines` splits them;
- for RFC 3676 flowed text, a line ending in a space joins the next one, except the `-- ` signature line;
- the quote depth is the count of `>` characters;
- URLs and `mailto:` links are linkified with the qt entry's regex, matched by hand, and the text is HTML-escaped.

## HTML: means and limits

**Means.** HTML is shown with `Text { textFormat: Text.RichText }`, which is Qt's QTextDocument HTML subset:

- The text is ammonia-sanitised by `mailstore::sanitize`.
- `fit::fit` then fits it into 516 px (the 540 px body less 12 px insets).
- A fresh Text is created for each message, through `Repeater { model: [Mail.html] }` (MessageView.qml, unchanged).

**Width fit.** It is a Rust pass over html5ever's serialisation (`src/fit.rs`).

- Measuring:
  - Each element's own fixed width comes from `width="N"`/`Npx`, or a CSS `width`/`min-width` in px. Percentages are not fixed widths.
  - Margins and paddings come from `margin`/`padding`, including the shorthand forms.
  - A cell also counts 2 × cellpadding plus cellspacing; a table counts cellspacing plus 2 × border.
  - Row width is the sum of its cells; any other element is the widest of its children.
- If the widest layout is over 516 px, every px length is scaled by 516/W. That covers `width`, `cellpadding`, `cellspacing`, an image's `height`, and the CSS `width`, `min-width`, `max-width`, `margin*` and `padding*`.
- Scaled values are floored, with a minimum of 1 px.
- It runs up to three rounds, because the floors and the unscaled default spacing can leave a few px over.
- `fit.rs` has unit tests; they have not been run yet.

**Limits, from the design and Qt's documented rich-text subset (not yet checked on screen):**

| Feature | Behaviour |
|---|---|
| Tables | `table`/`tr`/`td` with width, cellpadding, cellspacing, bgcolor and align, scaled to fit. Nested layout tables work, within QTextDocument's table model. |
| Inline CSS | Only Qt's supported subset (colour, background-color, font-*, text-align, margin, padding, width on tables and images). There is no flex, grid, float, position, or max-width layout. |
| `<style>` | Dropped with its content by the sanitiser (`DROP_WITH_CONTENT`), so class-based styling is lost. |
| Web fonts | None: `@font-face` lives in `<style>`, which is dropped, and remote fonts are never fetched. `face=` falls back to system fonts. |
| Background colours | `bgcolor` and CSS `background-color` on cells and blocks. CSS `background-image: url(…)` is stripped while remote content is blocked. |
| `cid:` | The part is inlined as a `data:<mime>;base64` URL (`Mail::update_html`). A missing part drops the image (mailstore). |
| Blocked remote images | An SVG `data:` URL of the declared size (`images::blank`), #eeeeee with a #c8c8c8 edge. `blocked` counts them for the Load images bar. An image without a declared size becomes 1×1. |
| Image natural size | Not known before layout. A `cid:` image or loaded remote image with no width attribute is not counted by the fit, and may push past 516 px. |
| RTL | `dir=` is kept by the sanitiser. QTextDocument picks direction per paragraph from the text. |
| Links | `onLinkActivated` → `Mail.openLink`. It opens http, https and mailto only, through `xdg-open`, because there is no QDesktopServices binding. |

## Sanitiser

The sanitiser is `mailstore::sanitize` (ammonia 4.2.5):

- an allow-list of tags and attributes;
- `script`, `style`, `iframe` and similar elements are dropped with their content;
- URL schemes limited to http, https, mailto and cid; relative URLs are denied;
- `rel="noopener noreferrer"` on links;
- comments are stripped;
- while remote content is blocked, CSS `url(…)` is stripped and remote `<img>` becomes a placeholder.

The entry does not add a second sanitiser. `fit.rs` only rewrites numbers inside attributes the sanitiser already allowed. It writes the values back exactly as they came, still escaped.

## i18n

- `translations/inbox_en.ts` and `inbox_ja.ts` are the qt entry's, copied.
- `build.rs` runs `lrelease` on them into `qml_en.qm` and `qml_ja.qm`, aliased in the resource as `i18n/qml_<lang>.qm`, beside `Main.qml`.
- Qt Bridge has no QTranslator API. Main.qml therefore sets `Qt.uiLanguage = Mail.language`, at start and on `languageChanged`. The QML engine then loads `i18n/qml_<lang>.qm` from the main file's directory and retranslates (Qt docs: "Qt.uiLanguage", and QQmlApplicationEngine's automatic translation loading).
- English has its own catalogue for the plural forms.
- There is no `QLocale::setDefault`:
  - dates (`text::date_text`, `header_date`) and sizes (`format_size`, SI with one decimal, like `QLocale::formattedDataSize`) are formatted in Rust per language;
  - QML numbers use `Theme.locale`.
- A language change re-sends only the model rows the view has read, then rebuilds the open message.
- Not yet run: whether qtbridge's engine is a QQmlApplicationEngine that does this loading. The earlier qt-bridge entry relied on the same mechanism.

## Virtualisation

- The qt entry's `ListView` with fixed 64 px rows, over `model: Mail`.
- `Mail` is itself the `QListModel`.
- It keeps the folder's `mailstore::Row`s, plus one `OnceCell<Item>` per row, filled the first time `get()` is called. So only the rows the ListView asks for are formatted (date, snippet, initials, marks). On the large store, a reset costs one `search`, not one item per conversation.
- `QListModelBase` provides set, remove and reset:
  - a requery is a reset;
  - archive is a remove;
  - star, read and language changes are `set` on that row.

## Search

- `Mail.query` → `Store::search(folder, query)`. That returns the rows ranked by `corpus/search.py`'s score, plus the query words.
- `Mail.searching` is "the query has words".
- Highlights use `marks_utf16` against the subject and sender. They are flattened to `[start, end, …]` because a QModelItem role holds lists of numbers, not lists of pairs. Marked.qml reads the pairs.

## Icons

- The 21 `corpus/icons/*.svg` files are compiled in with `include_str!`.
- `Mail.icon(name, rrggbb)` replaces `currentColor` and returns a `data:image/svg+xml;base64` URL. Results are cached per (name, colour).
- Icon.qml sets `source: Mail.icon(name, Theme.hex(color))` with a 16 px `sourceSize`.
- Image attachments become `data:` URLs of their bytes the same way, since Qt Bridge has no `QQuickImageProvider`.

## How the QML is compiled

**Design:** the QML is loaded from an rcc resource at run time and compiled by the engine when it loads. There is no qmlcachegen or AOT step.

- `build.rs` writes `OUT_DIR/inbox.qrc` with prefix `/inbox`. It lists every `qml/` file and the two `.qm` catalogues, then runs `rcc -binary`.
- `main.rs` embeds the result with `include_bytes!`, registers it with `qtbridge::qresource::register_bytes`, and loads `qrc:/inbox/Main.qml` through `QApp::load_qml_from_file`.
- Qt Bridge's documented API (docs.rs/qtbridge 0.4.1: `QApp`, `qresource`, `include_bytes_qml!`) has no step that runs qmlcachegen, and no `qt_add_qml_module` equivalent. qmlcachegen's AOT output is C++ that a CMake/qmake build compiles in, and this cargo build compiles no C++ of ours.
- The qmldir has no `module` line. It is read as the implicit import of the `qrc:/inbox/` directory, for `singleton Theme` and the components.
- `import Inbox` is the module that qtbridge registers for the `#[qobject]` types, named after the Cargo package (`name = "Inbox"`).
- **Evidence still owed (needs the build):**
  - a listing of `OUT_DIR`: only `inbox.qrc`, `qml_*.qm` and `inbox.rcc` are expected, with no `.cpp` or `.qmlc`;
  - the build log, with no qmlcachegen invocation;
  - `strings` on the binary showing the QML source text inside the resource.
- Docs: https://docs.rs/qtbridge/0.4.1/qtbridge/ · https://doc.qt.io/qt-6/resources.html · https://doc.qt.io/qt-6/qtqml-qtquick-compiler-tech.html

## What was hard

- **No image provider.** Icons, placeholders, `cid:` parts and attachment previews all became `data:` URLs (`src/images.rs`). Large inline images make the HTML string large.
- **No QDesktopServices, QLocale default or QTranslator.** These were replaced by `xdg-open`, Rust formatting and `Qt.uiLanguage`.
- **`get()` returns `&Item`.** Lazy rows needed a `OnceCell` per row, not a computed value.
- **Roles hold only primitives, strings and lists of primitives.** That forced the flat mark pairs.
- **Reentrancy.** Objects live in `Rc<RefCell>`. A separate model object called from Mail's slots, while QML reads it, risks a borrow panic. So Mail is the model, as in the earlier qt-bridge entry.
- **QML changes** to the qt entry's files:
  - `model: Mail` (ConversationList);
  - flat mark pairs (Marked);
  - `Mail.icon` and `import Inbox` (Icon);
  - `Qt.uiLanguage` and a Connections block (Main);
  - one comment (Theme).
- **Width fit in Rust.** It works on the sanitised HTML, so it has to parse html5ever's serialisation without a DOM. The scan is quote-aware.

## What is missing

- **Everything that needs a build** (capped exit 75: 82 GB free < 90 GB floor):
  - compiling the code, fixing compile errors, and running the `fit.rs`/`text.rs` unit tests;
  - the mailstore tests (small 28/28, large 28/28);
  - the §9 session on the large store;
  - the screenshots;
  - the "How the QML is compiled" evidence;
  - binary size and build times.
- `cid:` and remote images without declared sizes are not measured by the width fit.
- `<style>` blocks are dropped (by the sanitiser, for every entry).

## DECISIONs

- DECISION: the Cargo package is named `Inbox`, so qtbridge's QML module is `import Inbox` and the qt QML imports stay unchanged. The binary is still `inbox-qt-bridge`.
- DECISION: the QML, a qmldir without a `module` line, and the `.qm` files go in one `rcc -binary` resource under `qrc:/inbox/`, not `qrc:/qt/qml/Inbox/` (which is on the default import path and would clash with qtbridge's registered `Inbox`).
- DECISION: `Mail` is itself the list model (`Base = QListModel, Singleton`), and the QML uses `model: Mail` instead of `Mail.conversations`. This avoids reentrant borrows of a second object.
- DECISION: list items are made lazily (`OnceCell` per row) and refreshed with `set`.
- DECISION: images are `data:` URLs (SVG for icons and blocked placeholders, the decoded bytes for `cid:` parts and image attachments).
- DECISION: format=flowed is read in the entry with mail-parser =1.0.2, and mailstore is left unchanged, because another worker edits it in parallel.
- DECISION: links and attachments open through `xdg-open`, spawned from Rust and reaped on a thread.
- DECISION: the language is switched through `Qt.uiLanguage`, and dates and sizes are formatted in Rust.
- DECISION: no mailstore DECISIONs in the old cxx-qt notes applied (they concern the issue tracker).
- DECISION: after capped's exit 75 the build was reported, not retried in a loop.
