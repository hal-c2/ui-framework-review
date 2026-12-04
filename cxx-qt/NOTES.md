# Inbox in Rust + CXX-Qt — implementation notes

**Status, 2026-11-29: built, run, shot and measured.** The release build of
`main` ran at 13:32. The screenshots and the §9 session on the large store ran
off-screen at 14:23–14:40. Search is 28/28 small and 28/28 large. That build
showed empty boxes after "Load images". afb49f2 (13:59) brought the fetcher to
`main`: the shared mailstore fetches remote images as `data:` URLs, and the
shots taken after it show the images. The §9 numbers are from the build before it.

The 21:06 build takes the qt entry's QML fixes: Escape closes the image preview (it takes focus),
the composer resets its scroll through the ScrollView's Flickable, search marks are measured by a
hidden TextInput, and Accessible sits on the dialogs' content items. The 6.11 reduced-motion fix is
not needed on 6.12.

**2026-12-04 (FAIRNESS B3 and the async read):** cxx-qt built again from `main` plus this
change (rustc 1.98.1, `cargo build --release`, through capped with a 125 GB floor). This build
reads the store off the GUI thread and changes the rows of a search in place. The pictures in
`screenshots/cxx-qt/` were taken again off-screen by `harness/shots/native.py` (sway sandbox,
small store, load 98.9; spot check). "Load images" shows the newsletter's banner and charts in
light and dark. The store's tests pass: 9 unit tests and 7 case tests, small and large 28/28.
The app's `cargo test` passes: 5 tests.
The §9 numbers above are still from the build before afb49f2. The review measures this
build again; the numbers are not changed here.

## Versions, licence, build and run

- **Framework:** CXX-Qt **0.10.0** (KDAB): `cxx-qt`, `cxx-qt-lib` (features
  `qt_gui`, `qt_qml`), `cxx-qt-build`, all pinned `=0.10.0`, with CXX 1.0.
  It runs over the system Qt **6.12.0** (`qmake6 -query QT_VERSION`): Qt Quick,
  Quick Controls 2 (Basic style), Qt Svg and Qt Linguist's `lrelease`.
- **Code** (`harness/code-measures.py cxx-qt --print`): 28 028 tokens, 147 267 characters, 35 447 bytes gzipped, 26 files (`code.json`, which counts the shared mailstore).
- **Rust:** 1.98.1, edition 2024. The release profile is opt-level 3,
  `lto = "thin"` and `strip = true`.
- **Licences:**
  - cxx-qt, cxx-qt-lib and cxx-qt-build: MIT OR Apache-2.0 (crates.io).
  - CXX: MIT OR Apache-2.0.
  - mail-parser: Apache-2.0 OR MIT.
  - ammonia: MIT OR Apache-2.0.
  - Qt: LGPL-3.0 or commercial, as in the qt entry.
- **Layout:**
  - `Cargo.toml` and `build.rs`.
  - `src/main.rs` (start), `src/bridge.rs` (the QObject), `src/fit.rs` (HTML width pass).
  - `cpp/glue.{h,cpp}` (C++ glue).
  - `qml/` (the qt entry's QML) and `translations/` (the qt entry's `.ts`).
  - `mailstore/`: the store crate this entry shares with qt-bridge. It is its own workspace.
- **Build** (from `cxx-qt/`):
  `CARGO_TARGET_DIR=$S/fix-targets/review-3/cxx-qt CAPPED_MIN_FREE_G=90 $S/bin/capped mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ cargo build --release`
  It needs `qmake6` on PATH and `lrelease` at `/usr/lib/qt6/bin/lrelease`. Set `LRELEASE` to use another.
- **Binary:** `$S/fix-targets/review-3/cxx-qt/release/inbox-cxx-qt`, 5 024 736 bytes (4.8 MiB, stripped), linked against the system Qt 6.12 libraries.
- **Run:**
  `MAIL_STORE=<store> QT_QPA_PLATFORM=wayland env -u QT_IM_MODULE inbox-cxx-qt`.
  - Drafts go to `MAIL_DRAFTS_DIR`, else `<MAIL_STORE>/Drafts`.
  - Saved attachments go to `MAIL_SAVE_DIR`, else the working directory.
  - With no `MAIL_STORE`, or a store that does not open, it prints why and exits 1.
- **Tests:**
  - App: `cargo test` in `cxx-qt/` (fit, linkify, splitlines, cid keys).
  - Store: `cargo test --release` in `cxx-qt/mailstore`, with `MAIL_LARGE_STORE` for the large cases.
  - Store, run at 14:40 through capped (on `l2-remote-images`, `main`'s store plus `remote.rs`, which afb49f2 brought to `main`): 9 unit tests and 7 case tests passed. `search_cases_agree_with_the_reference` asserts small 28/28 and large 28/28; `format_flowed_is_seen` passes too.
  - The app's own `cargo test` was not run.

## MIME

`mailstore` uses **mail-parser 1.0.2** and **mail-builder 2.0.1**, shared with
qt-bridge:

- Leaf parts are walked in Python's `walk()` order, descending into `message/rfc822`.
- Content types are read as Python reads them (lowercase, `text/plain` when missing).
- Header fields are taken raw and unfolded.
- Attachments come from Content-Disposition or a file name.
- `cid:` parts are looked up by Content-ID.
- Drafts are written with mail-builder.

This entry added `Store::flowed(idx)`. It reports `format=flowed` on the
first non-attachment `text/plain` part, so the plain view can join flowed
lines (RFC 3676) as the qt entry does with KMime.

mail-parser handled the corpus's charsets, encoded words and nested
messages, as far as the shared store's 28 search cases show (28/28 on both
stores, rerun 2026-11-29). On screen, the Arabic and Japanese subjects and
snippets, the Icelandic names and the survey's three JPEG attachments show as
they do in the qt entry (`survey-*`, `inbox-*` shots).

## HTML: the means and its limits

- **Means:** Qt Quick `Text` with `textFormat: Text.RichText`. That is Qt's
  rich-text HTML subset (https://doc.qt.io/qt-6/richtext-html-subset.html),
  not a browser engine. It is the same means as the qt entry, so the two
  should look alike.
- **Fit to width:** Rust pass `src/fit.rs`, after sanitising.
  - The `Text` is 516 px wide: the 540 px sheet less 12 px insets (SPEC §2).
  - Rich text does not shrink a 600 px table, so the pass scales every declared px size by 516/widest. That covers:
    - the `width`, `height`, `cellpadding`, `cellspacing`, `hspace` and `vspace` attributes;
    - style `width`, `height`, min/max, `padding*` and `margin*`.
  - Font sizes are left alone.
  - Narrower mail is unchanged.
- **On screen:** the newsletter fits the 516 px column with its two-column
  table and serif heading; the hostile mail shows its text and link with the
  form, script and iframe gone. Both look like the qt entry's. The blocked
  images are grey boxes of their declared size. After "Load images" they show
  the fetched images (afb49f2: the store inlines them as `data:` URLs).
- **Limits** (from Qt's subset page):
  - Tables: `table`, `tr`, `td` and `th` with `width`, `bgcolor`, `cellpadding`, `cellspacing`, `colspan`, `rowspan` and `border` work. There is no CSS table layout.
  - Inline CSS: only the subset's properties apply (colour, background-color, font family, size and weight, text-align, margins, padding on cells). No flex, no grid, no `position`, no `float` outside images, no `max-width`.
  - `<style>`: the sanitiser drops it with its content, so class rules never apply.
  - Web fonts: never loaded; only `font-family` names already on the system apply.
  - Background colours: `bgcolor` and `background-color` work. Background images do not: CSS `url(…)` is removed while remote images are blocked, and the subset ignores them anyway.
  - `cid:` images go through `image://mail/cid/<msg>/<hex cid>` to the C++ image provider, which asks Rust for the part's bytes.
  - RTL: `dir="rtl"` is kept by the sanitiser and the subset honours it on blocks.
  - Links: `onLinkActivated` → `Mail.openLink`, which opens only `http`, `https` and `mailto` through `QDesktopServices`.

**Open heavy HTML (FAIRNESS B5).** Here the fit is a scan of declared widths over the
sanitiser's output (`src/fit.rs`) and lays nothing out. The qt entry's probe layouts, which
dominated its step when profiled (`qt/NOTES.md`, "Where open heavy HTML goes"), are not part
of this entry. What remains is the Rust sanitiser, the scan, and Text's own parse and layout of
the result. That last part is the same Qt rich-text cost as the qt entry's: 7 + 20 ms for the
large store's newsletter, a spot check at load 101.7. This entry's step was not profiled on its
own in this lane, and nothing here goes upstream.

## Sanitiser

The shared `mailstore::sanitize` uses **ammonia 4.2.5**, with an explicit
list of tags and attributes. It handles each case like this:

| Case | Handling |
|---|---|
| Forms | `form`, `input`, `button`, `select` and `textarea` are not on the list. The tags go and their text stays. |
| Iframes, object, embed | Dropped with their content. |
| Scripts | `script`, `noscript` and `template` are dropped with their content. `on*` attributes are not on the list. |
| `<style>`, `<title>` | Dropped with their content. |
| `javascript:` links | URL schemes are limited to http, https, mailto and cid. Relative and protocol-relative URLs are denied (mail has no base). Links get `rel="noopener noreferrer"`. |
| Remote images | Until "Load images": every `http(s)` `<img>` becomes `image://mail/blank/<w>x<h>` (an empty grey box of its declared size) and is counted in `Mail.blocked`. CSS declarations holding `url(` are removed. |
| Missing `cid:` parts | The image is dropped. |

## i18n

- Text is marked with `qsTr`; the `.ts` files are the qt entry's
  (`translations/inbox_{en,ja}.ts`).
- `build.rs` runs `lrelease` into `OUT_DIR`, and the `.qm` bytes are embedded with `include_bytes!`.
- Switching language (`Mail.language`) calls `inbox_set_language` in
  `cpp/glue.cpp`. That function:
  - loads the catalogue into a `QTranslator`;
  - sets `QLocale::setDefault` (`ja_JP` or `en_US`) and `uiLanguage`;
  - calls `QQmlEngine::retranslate()`.
- Dates and sizes are formatted through `QLocale` in the same file, with the qt entry's patterns.

## Virtualisation

Qt Quick `ListView` over the `Mail` model, with fixed 64 px rows and
`cacheBuffer: 144`.

- `data()` builds a row's roles on demand.
- Snippets are made the first time a row shows (`OnceCell` per message).
- Search marks are UTF-16 ranges from `mailstore::marks_utf16`.

## Search

`Mail.query` → `set_query` → `requery` → `Store::search`. The shared store indexes every
message's words once, after reading the store: each word is an id into one sorted vocabulary, as
the qt entry's store does. A query word is looked up in that vocabulary (a prefix is a range of
it), so a search compares ids and never rescans the text (FAIRNESS B2). A folder's unsearched
list is made once and kept until a message moves or arrives.

The model is not reset after a search. `replace_rows` removes the rows past the new count, sends
one `dataChanged` over the kept rows whose conversation, date or marks changed, and inserts the
rows past the old count, so the ListView keeps its delegates. There is no debounce, as in the qt
entry.

## Icons

The 21 corpus SVGs (`corpus/icons/`) are compiled into the binary with
`include_str!` and served through `image://mail/icon/<name>/<rrggbb>`.

- The C++ provider replaces `currentColor` with the theme colour.
- It then draws the SVG with `QSvgRenderer` at the requested size.

## How the QML is compiled

`build.rs` uses `CxxQtBuilder::new_qml_module(QmlModule::new("Inbox").qml_files(…))`,
with `Theme.qml` as a singleton. In cxx-qt-build 0.10 that is the
`qt_add_qml_module` equivalent:

- The docs for `new_qml_module`
  (https://docs.rs/cxx-qt-build/0.10/cxx_qt_build/struct.CxxQtBuilder.html)
  say the module is "registered with the Qt Resource System in the default
  QML import path `qrc:/qt/qml/uri/of/module/`".
- The same docs say: "When using Qt 6, this will run qmlcachegen to compile
  the specified `.qml` files ahead-of-time".
- `QmlModule`: https://docs.rs/cxx-qt-build/0.10/cxx_qt_build/struct.QmlModule.html
- The book's build-systems page
  (https://kdab.github.io/cxx-qt/book/concepts/build_systems.html) says the
  module's `.qmltypes` are written under `target/cxxqt/qml_modules` for
  qmllint and qmlls.

**Evidence from the build: the QML is compiled ahead of time.**

- `$S/fix-targets/review-3/cxx-qt/release/build/inbox_cxxqt-2b05e6332d63fbcb/out/qmlcachegen/Inbox/`
  holds one `<File>.qml.cpp` for each of the 17 QML files, plus
  `qmlcache_loader.cpp`.
- Every `.qml.cpp` carries qmlcachegen's compilation unit and an
  `aotBuiltFunctions[]` table, which holds the bindings and functions that
  qmlcachegen compiled to C++.
- `qmlcache_loader.o` is linked into the binary.
- `$S/fix-targets/review-3/cxx-qt/cxxqt/qml_modules/Inbox/` holds `qmldir`,
  `plugin.qmltypes` and `plugin_init.o`.

The singleton `Mail` is registered through `#[qml_element]` and `#[qml_singleton]`.
`Main.qml` loads through `loadFromModule("Inbox", "Main")`.

## Session (§9) and screenshots

- **Run:** `harness/native/run.sh ljos,cxx-qt session`, large store, off-screen
  sway, 14:35. Report: `$S/tmp/r3-L2.beqD/smoke-cxx-qt/session/round-0/report.md`.
  The machine's load average was 77–91, so these are one loaded run; the lead
  re-measures.

  | Measure | cxx-qt | Ljós, same run |
  |---|---:|---:|
  | First frame / answers input | 1247 / 1346 ms | 301 / 335 ms |
  | CPU to first frame | 869 ms | 405 ms |
  | Peak memory while starting (cgroup) | 252 MiB | 66.4 MiB |
  | Settled private (PSS anon) | 221 MiB | 61.0 MiB |
  | PSS after driving | 296 MiB | 172 MiB |
  | Idle CPU / wakeups | 0.00 % / 0.2 s⁻¹ | 39.0 % / 339 s⁻¹ |
  | Input-to-frame p50 / p95 while driven | 30.7 / 3058 ms | 29.5 / 96.7 ms |
  | Mapped install | 565 MiB | 253 MiB |

- **Step notes:**
  - "2000 rows down" settles in 6645 ms, with 212 frames at p50 32.6 ms.
  - "Open heavy HTML" lags 142 ms and settles in 307 ms.
  - The steps "to typed", "focus body" and "body typed" show no frame or a
    late one (lag 418 ms for "to typed"). The qt entry shows the same, so it
    is how the sandbox's frame capture sees a Qt text field. It is what
    drives the p95 of 3058 ms.
- **Screenshots** (1280×800, `$S/tmp/r3-L2.beqD/shots/cxx-qt/`, read
  by me):
  - `inbox`, `newsletter`, `survey`, `hostile`, `composer-error` and
    `settings-ja`, light and dark: they match the qt entry.
  - `newsletter-images`: retaken after afb49f2
    (`$S/tmp/lead-reshoot/cxx-qt/`), the fetched images show after "Load images".

## What was hard

- **No pointer properties in the documented bridge.** A `QAbstractListModel`
  cannot be a property of another QObject, so the singleton is itself the
  model. Its open message, earlier messages and badges are `QVariant`
  maps and lists.
- **What CXX-Qt 0.10 does not bind** is done in about 120 lines of C++:
  - the style;
  - `addImageProvider`;
  - `QTranslator` and `retranslate`;
  - `loadFromModule`;
  - the `QLocale` date and size formats;
  - `QDesktopServices`.
- **The image provider runs on Qt's image threads**, so the store lives in a
  process-wide `RwLock` and not in the QObject. The provider reads it while
  the model writes flags.
- **The store is read off the GUI thread.** `main` starts a thread reading it
  (`bridge::read_store`) before the QML loads. The `Mail` singleton is made
  by the engine, so its `cxx_qt::Initialize` hook takes the reader, and a
  second thread joins it and hands the store over with
  `qt_thread().queue(…)`, which runs the closure on the GUI thread
  (CXX-Qt book, "Threading"; docs.rs/cxx-qt 0.10 `CxxQtThread::queue`). The
  window shows with an empty list and the rows arrive after it: a store read
  before the first frame waits for it. `inbox_load_main` (cpp/glue.cpp)
  connects the window's first `QQuickWindow::frameSwapped` once, queued to the
  GUI thread, to `inbox_first_frame` (Rust), which lets the hand-over go.

## What is missing

- **Remote images after "Load images"** are no longer missing (afb49f2). The
  measured build left them blank, because nothing fetched them and Qt's
  RichText `Text` does not repaint images it fetches itself.
  - `mailstore::remote::data_url` fetches each `http://` image once (2 s
    timeout, 16 MB cap, image types only) and inlines it as a `data:` URL;
    `bridge.rs:671` calls `sanitize_remote` with it.
  - The §9 session measured the build before afb49f2; the shots after it show
    the images.
- The app's own unit tests (`cargo test` in `cxx-qt/`) were not run.
- Accessibility is what Qt Quick gives by itself; it was not walked over AT-SPI.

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
- DECISION: the store is read on a thread of our own and handed to the GUI thread with
  `qt_thread().queue`, CXX-Qt's documented way to reach a QObject from another thread
  (`impl cxx_qt::Threading for Mail`). The window shows first; the rows arrive after its
  first frame, also when the store is read sooner (review of #22: the qt entry's order).
  It used to be read in `main` before the QML loaded (FAIRNESS: idiomatic async reading).
- DECISION: the store cannot be read → the queued closure prints why and exits 1, as before,
  only now after the window has shown.
- DECISION: a search changes rows in place (remove, `dataChanged`, insert) instead of resetting
  the model; `#[inherit]` declares `beginInsertRows`/`endInsertRows` for it (FAIRNESS B2).
- DECISION: the Settings dialog is centred in the window (`anchors.centerIn: Overlay.overlay`).
- DECISION: the `Mail` singleton is the `QAbstractListModel` itself
  (`#[qml_singleton]` with `#[base = QAbstractListModel]`). The only QML change
  for this is `model: Mail` in ConversationList.qml (the qt entry has
  `Mail.conversations`).
- DECISION: `import Inbox` was added to Icon.qml and IconButton.qml. Every other QML
  file is the qt entry's, byte for byte.
- DECISION: a C++ glue file (`cpp/glue.cpp`) holds what CXX-Qt does not bind:
  the Basic style, the `image://mail` provider, the translator and
  `retranslate`, `loadFromModule`, the QLocale dates and sizes, and
  `QDesktopServices`. All logic stays in Rust.
- DECISION: dates and sizes use QLocale in C++ rather than Rust formatting, so
  the text matches the qt entry exactly.
- DECISION: icons are compiled in with `include_str!`, not a qrc. The corpus
  is outside the crate, and the cxx-qt docs tie qrc paths to the crate directory.
- DECISION: the HTML fit-to-516-px pass is written in Rust over the
  sanitiser's html5ever output (`src/fit.rs`). The qt entry does the same
  in C++.
- DECISION: mailstore gained `Store::flowed` and one test. The change only adds
  code; qt-bridge needs no change.
- DECISION: after the second refusal (exit 75, 82G free under the 90G floor),
  I stopped instead of retrying, as the brief says. A later build ran once the
  disk allowed it.
- DECISION: character counts use `Array.from(s)`, not `[...s]`, because
  qmlformat 6.12 exits 1 on the spread and code-measures needs the file formatted.
- DECISION: `excerpts.json` is keyed by feature (`list`, `search`, `html`,
  `attachments`, `validation`), as the other entries have it.
- DECISION: remote images are fetched in Rust and inlined as `data:` URLs
  (`l2-remote-images`), not by `Text`'s own loader. afb49f2 brought it to
  `main` once a build showed it working.
- Kept from the mailstore crate (shared with qt-bridge):
  - DECISION: the store agrees with `corpus/search.py` character for character: Python's `isalnum`, `isspace`, `split` and `splitlines` are the reference, not Rust's.
  - DECISION: "now" is the corpus's NOW (2026-11-27T12:00:00Z), never the clock.
  - DECISION: relative and protocol-relative URLs are denied, because a mail has no base URL and such a load would get past the remote-image blocking.
