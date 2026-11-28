# Inbox in Qt Quick with Rust logic through CXX-Qt — implementation notes

## Facts

- **Framework:** CXX-Qt **0.10.0** (crates `cxx-qt`, `cxx-qt-lib` with `qt_gui` + `qt_qml`, `cxx-qt-build`; all 0.10.0) on CXX **1.0.205**, over the system Qt **6.12.0** (Qt Quick, Quick Controls Basic, Linguist tools). Same Qt as the `qtquick` entry (`qt/`).
- **Language / toolchain:** QML (copied from `qt/qml`) + Rust 2024 edition, cargo release build; a small C++ file compiled by cxx-qt-build through the `cc` crate (GCC 16.2.1).
- **Licence:** CXX-Qt is MIT OR Apache-2.0 (KDAB). Qt as in the qt entry (LGPLv3 when dynamically linked). App: none set.
- **Directory:** `cxx-qt/`. Data: `fixture/` (argv[1], or `INBOX_DATA`).
- **Build:** `cd cxx-qt && cargo build --release` (qmake6 on PATH; the Qt 6 `lrelease` is `/usr/lib/qt6/bin/lrelease`, override with `LRELEASE`).
- **Release profile:** opt-level 3, thin LTO, `strip = true`, default codegen units, panic unwind.
- **Run:** `QT_QPA_PLATFORM=wayland <target>/release/inbox-cxx-qt fixture` (`harness/native/apps-like.json` also unsets `QT_IM_MODULE`, as the qt entry's does). `INBOX_REDUCE_MOTION=1` starts with reduced motion. Set `QT_FORCE_STDERR_LOGGING=1` to see QML warnings on stderr; without it Qt sends them to journald.
- **Binary:** `inbox-cxx-qt` **2 372 832 bytes, stripped** (cargo `strip = true`). QML (qmlcachegen AOT C++), the qmldir and both `.qm` catalogues are inside the binary. Dynamically linked to the system Qt; the Qt libraries are not included. (qt entry: 1 066 520 stripped, built without LTO.)
- **LOC (cloc, hand-written):**
  - Rust **877** (`src/logic.rs` 395 lines incl. comments — the model logic, identical to the qt-bridge entry's; `src/inbox.rs` 543 — the bridge; `src/main.rs` 25; `build.rs`);
  - QML **774** (15 files; the qt entry's QML with 28 changed lines, see DECISIONs);
  - C++ glue **59** (`cpp/glue.cpp` 53 code + `glue.h` 6 code; 71 lines with blanks and comments);
  - Qt Linguist `.ts` 770 (copied from the qt entry), TOML 18.
  - **Generated bridge code, not counted above** (in `OUT_DIR`, regenerated each build): `inbox.cxxqt.cpp` 696 + `inbox.cxxqt.h` 317 + `inbox.cxx.cpp` 1 652 + `inbox.cxx.h` 740 = **3 405 lines** of C++ from the `#[cxx_qt::bridge]`, plus `moc_inbox.cxxqt.h.cpp` 497 from moc and the qmlcachegen/qmltyperegistrar output.
- **Build times** (through capped; load average about 7 at the time, other lanes may have built; sccache state unknown — read as rough):
  - first build of the crate and its dependencies (cxx-qt-lib's C++ included): **69 s** wall from `build.start` to `build.end`, including capped's wait;
  - incremental after a QML edit (every file re-run through qmlcachegen): **8.5 s**; another incremental build: **4.6 s** (cargo's figures).
- **Time to write:** about 25 min wall for this entry and the qt-bridge entry together, from `start.epoch` (both entries share `logic.rs`, written once). Not a person's time.
- **Backend:** native Wayland (`QT_QPA_PLATFORM=wayland`), Controls Basic style, same as the qt entry.

## How each requirement is met

| Need | Means |
|---|---|
| Model | One CXX-Qt `#[qobject]` `Inbox` with `#[base = QAbstractListModel]`, `#[qml_element]`, `#[qml_singleton]` (`src/inbox.rs:37-61`): it is both the list model (14 roles, `data`/`roleNames`/`rowCount` overridden in Rust, `src/inbox.rs:510-542`) and the state object (18 `#[qproperty]`s). Filtering, sorting, search, chart and stats are plain Rust in `src/logic.rs` (a visible-row index over the records; no QSortFilterProxyModel). |
| Virtualised list | The qt entry's `ListView` over this model (`model: Inbox`), fixed 64 px rows. |
| Search | `search` property, `set_search` re-filters in Rust and resets the model (`src/inbox.rs:342-351`); AND of lowercase words over title, author and tags; no debounce (as the qt entry). |
| Row changes | Close and new issue call `beginRemoveRows`/`beginInsertRows`/`beginMoveRows` from Rust through `#[inherit]` (`src/inbox.rs:307-340`), so the ListView's `add`/`remove`/`displaced` transitions run; search, sort, view change and save reset the model with `animateRows` off. |
| i18n | The qt entry's `qsTr` + `.ts` → `lrelease` in `build.rs`, `.qm` bytes `include_bytes!`'d; the switch goes through C++ glue (`QTranslator::load` from memory, `QLocale::setDefault`, `engine.setUiLanguage` + `retranslate()`), `cpp/glue.cpp:49-61`. Japanese checked on screen. |
| Avatars | The qt entry's `image://avatar/NN/px` provider, kept in C++ glue (`cpp/glue.cpp:11-35`): CXX-Qt 0.10 binds no `QQuickImageProvider`. |
| Chart, stats, issue | `#[qinvokable]`s returning `QVariant` maps/lists (`src/inbox.rs:488-508`); the QML is the qt entry's. |
| Dialog, animation, theme | Unchanged qt-entry QML (Dialog transitions, Behaviors, ListView transitions, Theme singleton). The system colour scheme is pushed into Rust from QML with a `Binding` on `Inbox.systemDark`. |
| Accessibility | Qt Quick's AT-SPI bridge, as in the qt entry. **Not walked over AT-SPI in this lane.** |

## Checks

- Pictures (`screenshots/cxx-qt/`, made by the review harness's `native.py` in the cua sandbox): light, dark and settings-light differ from the qtquick entry's pictures by **0 pixels** (ImageMagick AE, fuzz 2 %). Japanese looked at by eye: whole UI in Japanese, dates in the Japanese format.
- Smoke: `READY` — the SPEC §9 session through `harness/native/run.sh`, outcome ok, 25/25 steps, exit 0; the app log has only Mesa EGL warnings. Its numbers belong to the lead's measured runs, not quoted here.
- QML errors: none on stderr with `QT_FORCE_STDERR_LOGGING=1`.

## DECISIONs

- DECISION: the singleton is itself the list model (`#[base = QAbstractListModel]`), as one object, rather than a separate model object plus a state singleton; the QML reads `model: Inbox`.
- DECISION: filtering and sorting live in Rust (`logic.rs`), not in a QSortFilterProxyModel: the point of the entry is Rust logic. Close/new issue emit row insert/remove/move signals the way a proxy would; search, sort, view and save reset the model quietly (the qt entry also turns the transitions off for those).
- DECISION: title sort is a lowercase compare, not a locale collation (the qt entry uses `QCollatorSortKey`); cxx-qt-lib has no QCollator.
- DECISION: C++ glue (71 lines) for what CXX-Qt 0.10 does not bind — QTranslator, QLocale::setDefault, `retranslate`, `QQuickStyle::setStyle("Basic")`, the image provider, `loadFromModule`. Counted separately from the Rust.
- DECISION: QML changes from the qt entry (28 diff lines): every file adds `import Inbox`, because cxx-qt-build puts the QML files at `qrc:/qt/qml/Inbox/qml/`, below the module's qmldir, so the module's own types are not implicitly visible; `ListPane` uses `model: Inbox`; `SideBar` passes an explicit `""` tag to `showView` (invokables take no default arguments); `Main.qml` binds `Inbox.systemDark` to `Application.styleHints.colorScheme`.
- DECISION: `logic.rs` is shared byte for byte with the qt-bridge entry, so the two bridge entries differ only in the bridge.
- DECISION: the SPEC's "221 results" and "7 051 open" are stale; on the pinned fixture this app, like every other entry, gives 133 and 7 017.

## Easy / hard

- **Easy:** the QML moved over unchanged in substance; `#[qproperty]` with `NOTIFY` gives normal Qt bindings; overriding `data`/`roleNames`/`rowCount` and calling the inherited `beginInsertRows` etc. from Rust works as in C++, so ListView transitions came for free; `cxx-qt-build` runs moc, qmlcachegen and rcc from `build.rs`, no CMake.
- **Hard:** anything outside cxx-qt-lib's bindings needs C++ (translator, style, image provider, `loadFromModule`); the generated `qrc` layout broke implicit same-module type lookup (an empty window with `ReferenceError: Inbox is not defined`, visible only with `QT_FORCE_STDERR_LOGGING=1`); `Pin<&mut Self>` plus `rust_mut()` on every write and `unsafe` on the inherited model calls; the bridge is a long attribute list (`cxx_name` per camelCase name).

## Unmet SPEC requirements (as the qt entry, plus)

- Title sort is not locale-aware (lowercase compare).
- Reduced motion does not follow the system (env var and checkbox only), as the qt entry.
- Theme change has no cross-fade, as the qt entry.
- Accessibility was not walked over AT-SPI in this lane.
