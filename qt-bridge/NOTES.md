# Mail in Qt Quick with Rust logic through Qt Bridge — implementation notes

> **Status, 2026-11-29: built, run, shot and measured.** The release build of
> `main` ran at 13:55. The screenshots and the §9 session on the large store
> ran off-screen at 14:23–14:40. Search is 28/28 small and 28/28 large. That
> build showed empty boxes after "Load images". afb49f2 (13:59) brought the
> fetcher to `main`: the shared mailstore fetches remote images as `data:`
> URLs, and the shots taken after it show the images. The §9 numbers are from
> the build before it.
>
> The 21:06 build takes the qt entry's QML fixes: Escape closes the image preview (it takes focus),
> the composer resets its scroll through the ScrollView's Flickable, search marks are measured by a
> hidden TextInput (over the flat mark pairs), and Accessible sits on the dialogs' content items. The
> 6.11 reduced-motion fix is not needed on 6.12.
>
> **2026-12-04 (FAIRNESS B3 and the async read):** qt-bridge built again from `main` plus this
> change (rustc 1.98.1, `cargo build --release`, through capped with a 125 GB floor). This build
> reads the store off the GUI thread and changes the rows of a search in place. The pictures in
> `screenshots/qt-bridge/` were taken again off-screen by `harness/shots/native.py` (sway sandbox,
> small store, load 98.9; spot check). "Load images" shows the newsletter's banner and charts in
> light and dark. The store's tests pass: 9 unit tests and 7 case tests, small and large 28/28.
> The §9 numbers above are still from the build before afb49f2. The review measures this
> build again; the numbers are not changed here.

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
- **Binary:** `$S/fix-targets/review-3/qt-bridge/release/inbox-qt-bridge`, 4 297 312 bytes (4.1 MiB), linked against the system Qt 6.12 libraries. The QML is inside it as a 45 685-byte rcc resource.
- **Code** (`harness/code-measures.py qt-bridge --print`): 26 471 tokens, 140 484 characters, 34 872 bytes gzipped, 26 files (`code.json`, which counts the shared mailstore).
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
- `fit.rs` has unit tests; they were not run (the app's `cargo test` was not run).

**On screen.** The newsletter fits the 516 px column with its two-column table; the hostile mail shows its text and link with the form, script and iframe gone. Both look like the qt entry's. Blocked images are grey boxes of their declared size; after "Load images" they show the fetched images (afb49f2: the store inlines them as `data:` URLs).

**Limits, from the design and Qt's documented rich-text subset:**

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

**Open heavy HTML (FAIRNESS B5).** Here the fit is a scan of declared widths over the
sanitiser's output (`src/fit.rs`) and lays nothing out. The qt entry's probe layouts, which
dominated its step when profiled (`qt/NOTES.md`, "Where open heavy HTML goes"), are not part
of this entry. What remains is the Rust sanitiser, the scan, and Text's own parse and layout of
the result. That last part is the same Qt rich-text cost as the qt entry's: 7 + 20 ms for the
large store's newsletter, a spot check at load 101.7. This entry's step was not profiled on its
own in this lane, and nothing here goes upstream.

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
- Checked on screen: Settings → 日本語 switches the whole window, dates (`11月16日`, `2026年11月16日 9:14`) and counts (`7 件の会話`) included (`settings-ja-*` shots). So qtbridge's engine does load `i18n/qml_<lang>.qm` on `Qt.uiLanguage`.

## Virtualisation

- The qt entry's `ListView` with fixed 64 px rows, over `model: Mail`.
- `Mail` is itself the `QListModel`.
- It keeps the folder's `mailstore::Row`s, plus one `OnceCell<Item>` per row, filled the first time `get()` is called. So only the rows the ListView asks for are formatted (date, snippet, initials, marks).
- `QListModelBase` provides set, push, insert, pop, remove and reset (docs.rs/qtbridge 0.4.1):
  - a search changes rows in place: `pop` for the rows past the new count, `changed` for each kept row whose conversation, date or marks changed and that the view has read, and `push` for the new rows past the old count (FAIRNESS B2). `push` goes through the model's `insert_unnotified`, which takes the next row from the requery's queue and leaves its `Item` to be made on first `get()`;
  - a search or folder change that adds or removes more rows than it keeps is a reset, and so are the first rows after the store arrives: Qt Bridge's model API moves one row per signal (there is no range insert), so thousands of single-row signals would cost more than one reset of a list that is mostly new;
  - archive is a remove;
  - star, read and language changes are `set` on that row.

## Search

- `Mail.query` → `Store::search(folder, query)`. That returns the rows ranked by `corpus/search.py`'s score, plus the query words.
- The shared store indexes every message's words once after reading: each word is an id into one sorted vocabulary, as the qt entry's store does, so a query word is looked up there (a prefix is a range of it) and a search compares ids instead of rescanning text (FAIRNESS B2).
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
- **Evidence from the build: the QML is compiled at run time, from source.**
  - `OUT_DIR` (`$S/fix-targets/review-3/qt-bridge/release/build/Inbox-11f0289c61011f09/out/`) holds only `inbox.qrc`, `inbox.rcc` (43 589 bytes), `qml_en.qm` and `qml_ja.qm`. There is no `.cpp`, `.qmlc` or qmlcachegen output anywhere under the target's `build/`.
  - `strings` on the binary finds the QML source text: 23 `import QtQuick…` lines and the `ListView {` blocks.
- Docs: https://docs.rs/qtbridge/0.4.1/qtbridge/ · https://doc.qt.io/qt-6/resources.html · https://doc.qt.io/qt-6/qtqml-qtquick-compiler-tech.html

## Session (§9) and screenshots

- **Run:** `harness/native/run.sh ljos,qt-bridge session`, large store, off-screen sway, 14:37. Report: `$S/tmp/r3-L2.beqD/smoke-qt-bridge/session/round-0/report.md`. The machine's load average was 87–98, so these are one loaded run; the lead re-measures.

  | Measure | qt-bridge | Ljós, same run |
  |---|---:|---:|
  | First frame / answers input | 1025 / 1129 ms | 301 / 336 ms |
  | CPU to first frame | 867 ms | 417 ms |
  | Peak memory while starting (cgroup) | 271 MiB | 65.9 MiB |
  | Settled private (PSS anon) | 243 MiB | 59.2 MiB |
  | PSS after driving | 252 MiB | 168 MiB |
  | Idle CPU / wakeups | 0.00 % / 0.1 s⁻¹ | 39.1 % / 374 s⁻¹ |
  | Input-to-frame p50 / p95 while driven | 31.3 / 3059 ms | 29.9 / 95.8 ms |
  | Mapped install | 564 MiB | 253 MiB |

- **Step notes:**
  - "2000 rows down" settles in 6598 ms, with 234 frames at p50 32.6 ms.
  - "Open heavy HTML" lags 157 ms and settles in 413 ms.
  - "Search attachment" lags 373 ms.
  - "To typed" lags 412 ms, and "focus body" and "body typed" show no frames. The qt and cxx-qt entries show the same, so it is how the sandbox's frame capture sees a Qt text field. It drives the p95.
- **Screenshots** (1280×800, `$S/tmp/r3-L2.beqD/shots/qt-bridge/`, read by me):
  - `inbox`, `newsletter`, `survey`, `hostile`, `composer-error` and `settings-ja`, light and dark: they match the qt entry.
  - `newsletter-images`: retaken after afb49f2 (`$S/tmp/lead-reshoot/qt-bridge/`), the fetched images show after "Load images".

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
- **No start hook for a `#[qobject]`.** The store is read on a thread that `main` starts before the QML loads (`mail::read_store`). Qt Bridge's documented way back to the GUI thread is `QmlObject::get_thread_handle`, which must be called on the Qt thread for an object living there, and `QThreadHandle::invoke_mut` (docs.rs/qtbridge 0.4.1). `Default` runs before the object is attached, so Main.qml calls the `start` slot, which takes the handle and starts a thread that joins the reader and invokes `loaded` on the GUI thread. It calls it on the window's first `frameSwapped` (a `Connections` that disables itself), so the window shows with an empty list and the rows arrive after its first frame, also when the store is read sooner. Qt Bridge has no C++ side to connect the signal from, as the qt and cxx-qt entries do; the render thread emits it, and QML runs the handler on the GUI thread (checked with qml6 under `QSG_RENDER_LOOP=threaded`: a handler that parents a new item to `contentItem` gets no cross-thread warning).
- **Width fit in Rust.** It works on the sanitised HTML, so it has to parse html5ever's serialisation without a DOM. The scan is quote-aware.

## What is missing

- **Remote images after "Load images"** are no longer missing (afb49f2). The measured build left the blank SVG `data:` URLs in place, because nothing fetched them.
  - `mail.rs:251` calls `mailstore::sanitize_remote` with `mailstore::remote::data_url`. That fetches each `http://` image once and inlines it as a `data:` URL, which fits this entry's no-image-provider design.
  - The store tests pass with it: 9 unit and 7 case tests, search 28/28 small and large.
  - The §9 session measured the build before afb49f2; the shots after it show the images.
- The app's own `fit.rs`/`text.rs` unit tests were not run.
- Build time was not recorded.
- `cid:` and remote images without declared sizes are not measured by the width fit.
- `<style>` blocks are dropped (by the sanitiser, for every entry).

## DECISIONs

- DECISION: the store is read on a thread of our own; its result reaches `Mail` through `QThreadHandle::invoke_mut`, taken in a `start` slot that Main.qml calls on the window's first `frameSwapped` (FAIRNESS: idiomatic async reading; review of #22: rows after the first frame, as in the qt entry). It used to be read in `main` before the QML loaded. A store that cannot be read prints why and exits 1, now after the window shows: `loaded` emits `storeFailed` and Main.qml calls `Qt.exit(1)`, so the event loop ends with 1 and `main` exits with it. `std::process::exit(1)` from inside the slot, with the render thread still drawing, crashed on the way out (SIGSEGV, exit 139, in the sandbox).
- DECISION: a search changes rows in place with `pop`/`changed`/`push` instead of `reset` (FAIRNESS B2), unless it adds or removes more rows than it keeps; then it resets, as every search did before. A new row's `Item` stays unmade until the view reads it, as before.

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
- DECISION: the Cargo package is named `Inbox`, so qtbridge's QML module is `import Inbox` and the qt QML imports stay unchanged. The binary is still `inbox-qt-bridge`.
- DECISION: the QML, a qmldir without a `module` line, and the `.qm` files go in one `rcc -binary` resource under `qrc:/inbox/`, not `qrc:/qt/qml/Inbox/` (which is on the default import path and would clash with qtbridge's registered `Inbox`).
- DECISION: `Mail` is itself the list model (`Base = QListModel, Singleton`), and the QML uses `model: Mail` instead of `Mail.conversations`. This avoids reentrant borrows of a second object.
- DECISION: list items are made lazily (`OnceCell` per row) and refreshed with `set`.
- DECISION: images are `data:` URLs (SVG for icons and blocked placeholders, the decoded bytes for `cid:` parts and image attachments).
- DECISION: format=flowed is read in the entry with mail-parser =1.0.2, and mailstore is left unchanged, because another worker edits it in parallel.
- DECISION: links and attachments open through `xdg-open`, spawned from Rust and reaped on a thread.
- DECISION: the language is switched through `Qt.uiLanguage`, and dates and sizes are formatted in Rust.
- DECISION: no mailstore DECISIONs in the old cxx-qt notes applied (they concern the issue tracker).
- DECISION: after capped's exit 75 the build was reported, not retried in a loop. A later build ran once the disk allowed it.
- DECISION: character counts use `Array.from(s)`, not `[...s]`, because qmlformat 6.12 exits 1 on the spread and code-measures needs the file formatted.
- DECISION: `excerpts.json` is keyed by feature (`list`, `search`, `html`, `attachments`, `validation`), as the other entries have it.
- DECISION: remote images are fetched in Rust and inlined as `data:` URLs (`l2-remote-images`). afb49f2 brought it to `main` once a build showed it working.
