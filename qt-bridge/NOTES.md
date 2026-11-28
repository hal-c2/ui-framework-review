# Inbox in Qt Quick with Rust logic through Qt Bridge — implementation notes

## Facts

- **Framework:** Qt Bridge for Rust, crate **`qtbridge` 0.4.1** (The Qt Company / Qt Group; repo `https://code.qt.io/cgit/qt/qtbridge-rust.git/`, examples `https://github.com/qt/qtbridge-rust-examples`), over the system Qt **6.12.0** (Qt Quick, Quick Controls Basic, Linguist tools). Same Qt as the `qtquick` entry. Status: "Technology Preview" on doc.qt.io/qtbridges (APIs, platforms and requirements may change). Its dependency tree pulls in CXX-Qt's `cxx-qt`/`cxx-qt-lib`/`cxx-qt-build` 0.10.0 and CXX 1.0.205 (`Cargo.lock`).
- **Requirements met here:** Qt ≥ 6.10 with the private headers (qtbase-private), qmake on PATH; the docs ask for Rust ≥ 1.87.
- **Language / toolchain:** QML (copied from `qt/qml`) + Rust 2024 edition, cargo release build. **No C++ of our own.** `build.rs` runs Qt's `lrelease` and `rcc` (found through `qmake -query`).
- **Licence:** `qtbridge` is `LicenseRef-Qt-Commercial OR LGPL-3.0-only` (crates.io). Qt as in the qt entry. App: none set.
- **Directory:** `qt-bridge/`. Data: `fixture/` (argv[1], or `INBOX_DATA`).
- **Build:** `cd qt-bridge && cargo build --release` (qmake6 on PATH).
- **Release profile:** opt-level 3, thin LTO, `strip = true`, default codegen units, panic unwind.
- **Run:** `QT_QPA_PLATFORM=wayland <target>/release/inbox-qt-bridge fixture` (`harness/native/apps-like.json` also unsets `QT_IM_MODULE`). `INBOX_REDUCE_MOTION=1` starts with reduced motion. `QT_FORCE_STDERR_LOGGING=1` shows QML warnings on stderr.
- **Binary:** `inbox-qt-bridge` **2 036 128 bytes, stripped**. The QML files, a hand-written qmldir and both `.qm` catalogues are in one `rcc -binary` resource embedded with `include_bytes!` and registered at start. The QML is **not** compiled ahead of time (no qmlcachegen; the engine compiles it at load). Dynamically linked to the system Qt; the Qt libraries are not included.
- **LOC (cloc, hand-written):**
  - Rust **873** (`src/logic.rs` 395 lines incl. comments — identical to the cxx-qt entry's; `src/inbox.rs` 447 — the bridge; `src/avatar.rs` 74; `src/main.rs` 32; `build.rs`);
  - QML **775** (15 files + a 15-line `qmldir`; the qt entry's QML with 40 changed diff lines);
  - C++ **0**; Qt Linguist `.ts` 770 (copied), TOML 16.
  - **Generated bridge code:** none on disk; `#[qobject]`, `qproperty!` and `#[derive(QModelItem)]` expand inside rustc (proc macros), so there is no file to count. `OUT_DIR` holds only the qrc, the two `.qm` and the `.rcc`.
- **Build times** (through capped; load average about 7, other lanes may have built; sccache state unknown — read as rough):
  - first build with all dependencies: **71 s** wall from `build.start` to `build.end`, including capped's wait (that run stopped on one error in our `main.rs`, after every dependency had built);
  - incremental after that one-line fix: **2.5 s** (cargo's figure).
- **Time to write:** about 25 min wall for this entry and the cxx-qt entry together (shared `logic.rs`). Not a person's time. The qtbridge crate's source was not read; the API came from docs.rs and doc.qt.io.
- **Backend:** native Wayland, Controls Basic style (set through `QT_QUICK_CONTROLS_STYLE=Basic` in `main.rs`).

## How each requirement is met

| Need | Means |
|---|---|
| Model | One Rust struct `Inbox` with `#[qobject(Base = QListModel, Singleton, ConvertToCamelCase)]` (`src/inbox.rs:146-165`): the singleton is the list model and holds 18 `qproperty!`s. `impl QListModel` (`len`, `get`, `*_unnotified`) over a `Vec<Row>`; `Row` is `#[derive(QModelItem)]` with the 14 roles as fields (`src/inbox.rs:16-34`). Filtering, sorting, chart and stats are `src/logic.rs`. |
| Virtualised list | The qt entry's `ListView` over this model (`model: Inbox`), fixed 64 px rows. The model keeps a `Row` copy of every visible record (`rows`), rebuilt on reset. |
| Search | `search` property; `set_search` re-filters in Rust and resets the model (`src/inbox.rs:197-206`); no debounce. |
| Row changes | Close and new issue use `QListModelBase::remove`/`insert`/`set` (`src/inbox.rs:293-319`), which emit the row signals, so the ListView `add`/`remove`/`displaced` transitions run. There is no move: a moved row is a remove plus an insert. |
| i18n | `qsTr` + the qt entry's `.ts`; `build.rs` runs `lrelease` into `i18n/qml_<lang>.qm` inside the resource, next to `Main.qml`. Qt Bridge binds no translator, so `Main.qml` sets `Qt.uiLanguage` and the engine loads the catalogue itself. No default-locale setter either, so `Fmt.qml` formats with `Qt.locale(lang === "ja" ? "ja_JP" : "en_US")`. Japanese checked on screen. |
| Avatars | No image provider in the API: the `avatar(nn, px)` slot reads the fixture PNG, scales it, cuts it round with an antialiased edge and returns a `data:image/png;base64,` URL, cached per size (`src/avatar.rs`, `src/inbox.rs:436-446`). |
| Chart, stats, issue | `#[qslot]`s returning `serde_json::Value` (feature `serde_json`), which QML sees as JS objects (`src/inbox.rs:419-434`). |
| Dialog, animation, theme | Unchanged qt-entry QML. The system colour scheme is pushed into Rust with a `Binding` on `Inbox.systemDark`. |
| Accessibility | Qt Quick's AT-SPI bridge, as in the qt entry. **Not walked over AT-SPI in this lane.** |

## Checks

- Pictures (`screenshots/qt-bridge/`, review harness `native.py` in the cua sandbox): light, settings-light and dark differ from the qtquick entry's by about **155, 95 and 184 pixels** (ImageMagick AE, fuzz 2 %): the avatars, resampled in Rust instead of by QPainter. Everything else matches. Japanese looked at by eye: whole UI in Japanese, Japanese dates; it differs from the cxx-qt entry's Japanese picture by 189 pixels (avatars).
- Smoke: `READY` — the SPEC §9 session through `harness/native/run.sh`, outcome ok, 25/25 steps, exit 0; only Mesa EGL warnings in the app log. Its numbers belong to the lead's runs.
- QML errors: none on stderr with `QT_FORCE_STDERR_LOGGING=1`.

## DECISIONs

- DECISION: the singleton is itself the list model (`Base = QListModel, Singleton` on one impl block; the combination works), as in the cxx-qt entry.
- DECISION: QML, qmldir and `.qm` go into one rcc resource built in `build.rs` and registered with `qresource::register_bytes`, loaded with `load_qml_from_file("qrc:/inbox/Main.qml")`; Qt Bridge has no QML module build step. A qmldir lists `Theme` and `Fmt` as singletons.
- DECISION: avatars are `data:` URLs made in Rust (no image provider in the API).
- DECISION: translations through `Qt.uiLanguage` and the engine's `i18n/` lookup; the locale through `Fmt.loc(lang)`; the Controls style through the `QT_QUICK_CONTROLS_STYLE` environment variable, set in `main()` before Qt starts.
- DECISION: a moved row is remove + insert (`QListModelBase` has no move), so after a save that re-sorts a row the list would show a remove and an insert, not a move; save resets quietly anyway, as in the other Qt entries.
- DECISION: title sort is a lowercase compare, not a locale collation.
- DECISION: QML changes from the qt entry: `import inbox_qtbridge` where `Inbox` is used; avatar `source:` calls `Inbox.avatar(…)`; `Fmt.loc(lang)` replaces `Qt.locale()`; `model: Inbox`; explicit `""` tag for `showView`; the `systemDark` Binding; `Qt.uiLanguage` follows `Inbox.language`.
- DECISION: `logic.rs` is shared byte for byte with the cxx-qt entry.
- DECISION: the qtbridge crate's source was not read (clean room covers Qt's code; docs only).
- DECISION: the SPEC's "221 results" and "7 051 open" are stale; on the pinned fixture this app, like every other entry, gives 133 and 7 017.

## Easy / hard

- **Easy:** no C++ and no CMake; a plain Rust struct with `qproperty!(…, Member = field, Notify = …)` lines and `#[qsignal]`/`#[qslot]`; `#[derive(QModelItem)]` turns a struct into roles; `QListModelBase` insert/remove/set emit the right model signals; `serde_json::Value` crosses to QML as an object; `ConvertToCamelCase` keeps Rust names snake_case.
- **Hard:** the API covers a backend object and models only — no translator, locale default, style, image provider or QML module build (each needed a workaround above); `rcc` for Qt 6 lives in libexec, not next to `lrelease`; the model keeps its own copy of the visible rows; no move signal; a Technology Preview: 0.1.0 (August 2025) to 0.4.1 (October 2026) on crates.io, with no stability promise yet.

## Unmet SPEC requirements (as the qt entry, plus)

- Title sort is not locale-aware (lowercase compare).
- Avatars are resampled by our own code, a few pixels off the Qt entry's.
- Reduced motion does not follow the system; theme change has no cross-fade (as the qt entry).
- Accessibility was not walked over AT-SPI in this lane.
