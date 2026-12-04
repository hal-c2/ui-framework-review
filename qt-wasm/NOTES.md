# Mail in Qt Quick for WebAssembly: implementation notes

**Status, 2026-12-04: rebuilt, run and checked.** `builds/qt-wasm/` is this build of the mail app,
8.5 MB (8 477 996 bytes) against the 25 MB limit. The page now draws its window before it fetches the
store, and the build is `MinSizeRel` at `-Oz` plus `wasm-opt` (FAIRNESS B6, below). Search agreement
in the page (`check.sh`) agrees 28/28 on both sets. In headless Chromium on the large store the window
showed with an empty list before the first mbox request, and the rows arrived once the mboxes were in.
The §9 session (`session.mjs --canvas`, one run) went through every step. All of this ran as a spot
check on a loaded machine (load 85 to 137), not as a measurement.

## What it is

- The qt entry (`../qt`), built with Qt for WebAssembly. Its QML and C++ are unchanged except for
  the `Q_OS_WASM` branches in `qt/src/main.cpp`, `mail.cpp` and `store.cpp`.
- What only a page needs is in `src/wasm.cpp` (67 lines) and `index.html`.
- Qt **6.11.2** `wasm_singlethread` kit (`$S/qt-6.11.2/6.11.2/wasm_singlethread`) with its
  matching emsdk **4.0.7** (`$S/sdk/emsdk`). The system Qt 6.12 ships no wasm kit.
- MIME: **KMime 6.31.0** and **KCodecs 6.31.0**, the same as the desktop entry, as static
  libraries (`kf.sh`).
- HTML: Qt's rich text (`Text.RichText`), through the qt entry's sanitiser, as on the desktop.
  The qt entry's notes list what it cannot render: the newsletter's `<body>` background and its
  rounded button.
- Licence: Qt under the LGPL-3.0, as in the qt entry. KMime and KCodecs are LGPL-2.0-or-later.

## Build and run

```
S=$S qt-wasm/kf.sh        # once: KCodecs and KMime for the kit, into $S/sdk/kf-wasm/install
S=$S qt-wasm/build.sh     # the app into builds/qt-wasm/ (cmake --build runs through capped)
node harness/web/server.mjs builds/qt-wasm 8820 --store $S/review3/corpus-large
```

- The build is single-threaded, so it needs no `--isolate` (the session below ran with it, as
  every canvas entry's does). Measure it with `session.mjs --canvas`: the page is one canvas,
  with no DOM to query.
- `build.sh` builds `MinSizeRel` at `-Oz` for compile and link, runs binaryen's `wasm-opt -Oz`
  (from the same emsdk) over the linked wasm, and gzips that (FAIRNESS B6). Until 2026-12-04 it
  built `Release` (`-O3`) and gzipped the linked wasm as it was. The KF libraries (`kf.sh`) were
  not rebuilt at `-Oz`. `cmake --build` runs through `capped` with a 125 GB floor, or directly
  with `IN_CAPPED=1` when the caller's script already holds a slot.
- `build.sh` writes the following:
  - `inbox.js` and `qtloader.js`;
  - `inbox.wasm.gz` (7 599 126 bytes, gzip -9; the raw wasm is 21 487 729 bytes before `wasm-opt`, 21 474 862
    after; the `Release` build's gzip was 7 752 515 bytes). The extra `wasm-opt` pass saves only
    about 13 KB because emcc's link already runs `wasm-opt` at the link's `-Oz`. It is passed
    the wasm features by hand (bulk memory, sign-ext, mutable globals, non-trapping float-to-int)
    because the linked wasm carries no `target_features` section;
  - `index.html`;
  - `fonts/` (600 KB), cut from the system Noto fonts by `fonts.mjs` and `emoji.py` to the
    characters `chars.py` collected. Those are the characters in the store and the Japanese
    catalogue, plus the ones `QLocale` writes into Japanese dates (年, 月, 日 and the rest).
- It ends with `du -sh` to check the 25 MB limit.
- Code (`PRETTIER=<prettier> harness/code-measures.py qt-wasm --print`): 23935 tokens, 118022
  chars, 27670 gzip bytes, 31 files.

## How it differs from the desktop entry

- **Store: the window first, the rows after (FAIRNESS B6).** `index.html` fetches only the
  fonts before `main` runs, because the first frame draws with them. `main` shows the window with
  an empty list. Then the page fetches `store/<Folder>.mbox` and `store/flags.json` (SPEC §1),
  the web's own way to read a file asynchronously, writes them into Emscripten's in-memory file
  system and calls `Module.storeArrived()` (an Embind function, `src/wasm.cpp`). That posts the
  read to Qt's event loop like any other event, and the rows arrive. Until this change the page
  fetched the whole store before `main`, so nothing showed until the 110 MB had come in.
  `Store::readMboxes` reads each mbox once and deletes the file, so only one copy stays in the
  heap. Bodies are spans into that buffer, parsed when a message opens.
- **Parsing.** Single-threaded. The kit has no threads (`QT_CONFIG(thread)` is off), so the
  desktop's `QtConcurrent::run` and `blockingMapped` give way to a plain loop on the one thread
  (`qt/src/store.cpp`, `qt/src/mail.cpp`). The read happens after the window is up, not before.
  The same holds for the HTML fit, which the desktop does on a pool thread.
- **Images.** "Load images" goes through the same QNAM path as on the desktop.
  `http://localhost:8737/remote/` is rewritten to `store/remote/` next to the page
  (`mail::setImageProxy`), the way a mail service's image proxy works.
- **Files.** "Save" is a Blob download through an `<a download>`. "Open" is `window.open` of a
  Blob URL. Both object URLs are revoked after 60 s.
- **Fonts.** A canvas cannot use the browser's fonts, so the build ships Noto subsets:
  - Noto Sans regular and bold;
  - Noto Sans Arabic;
  - face 0 of Noto Sans CJK;
  - a CBDT subset of Noto Color Emoji, because the npm subsetter drops colour bitmaps.
- **Memory.** `QT_WASM_INITIAL_MEMORY` is 320 MB and the maximum is 2 GB. The large store's mbox
  files are 110 MB.
- **`inbox.wasm.gz`.** The raw wasm is over the per-build limit. `index.html` wraps `fetch` so
  the loader's request for `inbox.wasm` is answered from `inbox.wasm.gz`, inflated with
  `DecompressionStream`.
- **Qt 6.11, not 6.12.** The qt entry is written against the desktop's 6.12. The first build
  logged four things on the 6.11 kit and lost what they drive. The qt entry now runs the same on
  both (`../qt/NOTES.md`, §"Focus, Escape and 6.11"), and this build logs none of them:
  - Search highlights: `Text` has no `positionToRectangle` on 6.11 (nor on 6.12, where the
    desktop drew none either). `Marked.qml` now asks a hidden read-only `TextInput` with the same
    text, font and size. The highlights show on the small and the large store, Arabic lines
    marked at the right.
  - Reduced motion: `Theme.qml` reads the system's preference only where `Qt.MotionPreference`
    exists. On 6.11 the setting in the app alone decides, without an error.
  - Accessible role and name: on the preview's and the settings dialog's content items, which
    6.11 accepts, not on the `Popup`/`Dialog`.

## Checked

- **Start.** On the large store (2000+ messages, 110 MB of mbox) in headless Chromium:
  - about 3.7 s to the inbox in a plain page load;
  - in the session's own measure (SwiftShader, screencast running), first paint at 5.5 s and the
    first answer to input at 5.7 s.

  Most of it is downloading the store and parsing it with KMime on one thread.
- **Pictures**, light and dark, by `harness/shots/web.mjs` on the small store, all looked at:
  inbox, newsletter, newsletter with images, survey, hostile, composer error and settings-ja.
  Retaken on this build: the search shots now show their highlights.
  - Remote images load after the click. The survey shows Plain, the attachment strip and three
    JPEG thumbnails.
  - The hostile mail shows two paragraphs, one live link and "Claim your prize" as text.
  - The composer shows "Add a recipient" in red, with Save draft disabled.
  - The HTML body sits on a white sheet in dark, as on the desktop.
  - In the first build, the Japanese dates read "11 16日" because the font subset had no 月. That
    is fixed in this build (see `chars.py`).
- **Session** (`session-large.json`): `server.mjs builds/qt-wasm 8833 --store corpus-large
  --isolate`, then `session.mjs --browser chromium --canvas --repeat 1`, one run. Idle CPU is
  0.25 % and PSS 333 MiB. Every step with input settles. In detail:
  - **2000 rows down.** Settles 34 s after the first key. The 200 PageDowns are sent over 6.6 s,
    with 173 long frames, so the list falls about 27 s behind.
  - **Open heavy HTML / load images.** Lag 5.8 s and 5.7 s: Qt's rich-text layout of the
    newsletter, on one thread.
  - **Search.** "quarterly report" settles 3.3 s after the first key, about 2 s after the last.
  - **Preview closed: nothing happened in this run.** Escape did not close the image preview:
    `Popup.CloseOnEscape` needs the popup to have active focus, and `ImagePreview.qml` did not
    take it. So "reply" only closed the popup, the To and body steps changed nothing, and "save
    draft" clicked the attachment strip. The steps from "theme" to "archive" ran as written.
    `session-large.json` is from that build.

    Fixed since: the preview takes focus when it opens and gives it back when it closes. Walked
    again step by step on this build with pictures (small store): Escape closes the preview,
    "reply" opens the composer, and typing goes into To. The session itself is re-measured by the
    review, not here.
- **Search agreement.** Small: 28/28 cases agree, summary agrees. Large: 28/28 cases agree,
  summary agrees (12 012 messages loaded in 1.1 s in the page). `check.sh` builds the qt entry's
  `searchcheck` for this kit and runs it in a page (`check/index.html`) the way the app runs:
  the store is fetched into MEMFS, then `main(cases, set, "/store")`. `check/searchcheck.mjs`
  reads the result line. The code under test, `store.cpp` and `text.cpp`, is the desktop's,
  which also agrees 28/28 on both sets.

  ```
  S=$S LARGE=$S/review3/corpus-large PLAYWRIGHT=<playwright module> qt-wasm/check.sh [small] [large]
  ```

## Accessibility (FAIRNESS B8)

The review's sessions count 0 accessible rows for this build. Checked on 2026-12-04 with a probe
of the page as the harness loads it (headless Chromium, `server.mjs` on the small store,
Playwright's `ariaSnapshot()`, the same query as `harness/web/session.mjs`):

- **Off until the user turns it on.** Qt's page ("Qt for WebAssembly", "Accessibility and Screen
  Readers") says the support "is disabled by default" and that "the end user can activate it by
  selecting an "activate screen reader" button using the screen reader". Before that the tree
  is one textbox and one button, "Enable Screen Reader". The documentation names no option for
  the app or the page (no `qtLoad` setting, environment variable or CMake switch) to start
  with it on.
- **On, the rows are still not there.** After pressing that button, Qt adds shadow HTML
  elements for the buttons (Dark, Settings, Reply, Archive, Star, Mark unread, HTML, Plain,
  Load images, Discard, Save draft), the search field, the scroll bars and static text. The
  conversation list (`Accessible.role: Accessible.List`, `ConversationList.qml:45`) and its rows
  (`Accessible.role: Accessible.ListItem`, `ConversationRow.qml:25`), and the folder list, get
  no element: 0 `option`/`row`/`listitem`/`treeitem` before and after. Qt's page says "more
  complex UI elements such as table or tree views may have missing support".
- **So nothing in the entry turns it on.** The QML already gives every row its role, name and
  selection, as on the desktop, where the review reads the rows over AT-SPI. The 0 is what Qt
  for WebAssembly 6.11 exposes to a browser. It is drafted as an upstream report, not filed.

DECISION: the page does not press "Enable Screen Reader" itself. Qt leaves that choice to the
user, and pressing it would still not expose the rows.

## What was hard

- On this machine, the emsdk's `upstream/emscripten/node_modules` is missing, so the linker's
  `acorn-optimizer.mjs` (which runs for 2 GB memory and for minifying) cannot import `acorn`.
  The 2026-12-04 build ran with `NODE_OPTIONS=--import=<dir>/register.mjs`, a Node resolve hook
  that maps `acorn` to a copy of acorn 8.19.0 (MIT) outside the repository. The emsdk and the
  recipe are otherwise unchanged; an emsdk with its `node_modules` needs neither.

- KMime's configure check for `strcasestr` fails to link under Emscripten, although its libc has
  it. KMime's static fallback then clashes with `string.h`. `kf.sh` passes `-DHAVE_STRCASESTR=1`.
- Fonts: everything the canvas draws must be in a shipped subset, including what `QLocale`
  writes, which no file in the store holds.

## DECISIONs

- DECISION (B6): the fonts are fetched before `main`, the store after it: the first frame needs
  the fonts, and nothing else in the window needs the store.
- DECISION (B6): the page keeps serving `inbox.wasm.gz` and inflating it with
  `DecompressionStream`, and the harness serves the build as it serves every other entry.
- DECISION (B6): `kf.sh` is unchanged: KMime and KCodecs stay as built.

- DECISION: the page fills the browser window: `#screen` is 100 % of it and the QML is the
  desktop entry's, which fills its window (qt/NOTES.md).
- DECISION: KMime and KCodecs are cross-built with `KF_IGNORE_PLATFORM_CHECK=ON`, because KF lists
  no Emscripten platform. They are static, with no tests, QCH or Python bindings.
- DECISION: `-DHAVE_STRCASESTR=1` for KMime: Emscripten's libc declares and has it.
- DECISION: the Qt 6.11.2 kit, not 6.12: it is the wasm kit on this machine, and its emsdk is
  pinned to it. The 6.11 gaps above are fixed in `qt/`, which this entry builds unchanged, with
  documented API that 6.11 and 6.12 share.
- DECISION: the mbox files go into MEMFS and are deleted after reading; messages are lazy spans
  into the one buffer.
- DECISION: parsing runs on one thread: the single-threaded kit avoids SharedArrayBuffer and the
  cross-origin isolation it needs.
- DECISION: remote images come through a rewrite to `store/remote/` (SPEC §1), fetched by the
  app's QNAM as on the desktop.
- DECISION: Save is a Blob download and Open is `window.open`; the page has no file system of its
  own.
- DECISION: fonts are Noto subsets of what the store, the catalogue and Japanese dates show, plus
  a CBDT emoji subset written by `emoji.py`.
- DECISION: 320 MB initial memory, 2 GB maximum, for the app and for `searchcheck`.
- DECISION: search agreement runs the desktop's `searchcheck` built for this kit, in a page,
  rather than a second checker.
- DECISION: the session report is kept here as `session-large.json`. The pictures stay out of
  the repository, because the site takes its own.
- DECISION: `check.sh` and `check/` are not counted in `code.json`: they test the entry, they are
  not the entry.
