# Inbox in Rust + CXX-Qt — implementation notes

**Status, 2026-11-29: written but never built.** Both build attempts through
`capped` were refused with exit 75: "82G free on …, under the 90G floor; not
starting the build". So nothing below has been compiled, tested, run or
photographed. Every "how it works" line describes the code as written. Each
claim that needs a build is marked *(unbuilt)*.

## Versions, licence, build and run

- **Framework:** CXX-Qt **0.10.0** (KDAB): `cxx-qt`, `cxx-qt-lib` (features
  `qt_gui`, `qt_qml`), `cxx-qt-build`, all pinned `=0.10.0`, with CXX 1.0.
  It runs over the system Qt **6.12.0** (`qmake6 -query QT_VERSION`): Qt Quick,
  Quick Controls 2 (Basic style), Qt Svg and Qt Linguist's `lrelease`.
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
- **Binary:** `$S/fix-targets/review-3/cxx-qt/release/inbox-cxx-qt` *(unbuilt; size unknown)*.
- **Run:**
  `MAIL_STORE=<store> QT_QPA_PLATFORM=wayland env -u QT_IM_MODULE inbox-cxx-qt`.
  - Drafts go to `MAIL_DRAFTS_DIR`, else `<MAIL_STORE>/Drafts`.
  - Saved attachments go to `MAIL_SAVE_DIR`, else the working directory.
  - With no `MAIL_STORE`, or a store that does not open, it prints why and exits 1.
- **Tests:**
  - App: `cargo test` in `cxx-qt/` (fit, linkify, splitlines, cid keys).
  - Store: `cargo test --release` in `cxx-qt/mailstore`, with `MAIL_LARGE_STORE` for the large cases.
  - *Not run: the build was refused.*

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
messages, as far as the shared store's 28 search cases show; they passed
when the crate was written (commit 75b134b). What it did not handle is
unknown, because this entry never ran.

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
- **Limits** (from Qt's subset page; *not checked on screen*):
  - Tables: `table`, `tr`, `td` and `th` with `width`, `bgcolor`, `cellpadding`, `cellspacing`, `colspan`, `rowspan` and `border` work. There is no CSS table layout.
  - Inline CSS: only the subset's properties apply (colour, background-color, font family, size and weight, text-align, margins, padding on cells). No flex, no grid, no `position`, no `float` outside images, no `max-width`.
  - `<style>`: the sanitiser drops it with its content, so class rules never apply.
  - Web fonts: never loaded; only `font-family` names already on the system apply.
  - Background colours: `bgcolor` and `background-color` work. Background images do not: CSS `url(…)` is removed while remote images are blocked, and the subset ignores them anyway.
  - `cid:` images go through `image://mail/cid/<msg>/<hex cid>` to the C++ image provider, which asks Rust for the part's bytes.
  - RTL: `dir="rtl"` is kept by the sanitiser and the subset honours it on blocks.
  - Links: `onLinkActivated` → `Mail.openLink`, which opens only `http`, `https` and `mailto` through `QDesktopServices`.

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

`Mail.query` → `set_query` → `requery` → `Store::search`, which uses the
shared store's in-memory word index. The model is reset after each search.
There is no debounce, as in the qt entry.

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

**Evidence from the build: none yet.** The build never ran. The evidence to
collect is:

- the `qmlcachegen` invocations or the generated `*_qmlcache*.cpp` files in
  the `OUT_DIR` of `inbox_cxxqt`;
- the `qml_modules/Inbox` tree.

The singleton `Mail` is registered through `#[qml_element]` and `#[qml_singleton]`.
`Main.qml` loads through `loadFromModule("Inbox", "Main")`.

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

## What is missing

- **Never built:** the build was refused with exit 75, twice. So these are not
  checked:
  - compile errors (the bridge's cxx-qt-lib calls, the C++ forward declarations of the two Rust functions);
  - the mailstore tests (small 28/28, large 28/28) and the new `format_flowed_is_seen` test;
  - the §9 session;
  - the screenshots;
  - the qmlcachegen evidence.
- Accessibility is what Qt Quick gives by itself; it was not walked over AT-SPI.

## DECISIONs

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
  I stopped instead of retrying, as the brief says.
- Kept from the mailstore crate (shared with qt-bridge):
  - DECISION: the store agrees with `corpus/search.py` character for character: Python's `isalnum`, `isspace`, `split` and `splitlines` are the reference, not Rust's.
  - DECISION: "now" is the corpus's NOW (2026-11-27T12:00:00Z), never the clock.
  - DECISION: relative and protocol-relative URLs are denied, because a mail has no base URL and such a load would get past the remote-image blocking.
