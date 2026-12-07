# Mail in Qt Quick for WebAssembly: implementation notes

**Status, 2026-12-07: rebuilt for the round-4 re-measure; `check.sh` last ran on an earlier build.**
`builds/qt-wasm/` is the 2026-12-07 rebuild of the mail app, 8.6 MB against the 25 MB limit.
The 2026-11-29 build (8 641 681 bytes) was built, run and checked: it ran in headless Chromium on the
small and the large store, the §9 session went through to the end, and search agreement in the page
(`check.sh`) agreed 28/28 on both sets. The qt entry's fixes for Escape and for 6.11 (below) are in
both builds. The 21:14 rebuild took the qt entry's sanitiser fix (3e4f431); `check.sh` was run again
after it. The 2026-12-07 rebuild takes the qt entry's 12-04 changes (5f9fce2–3a8a825) for the round-4
re-measure; `check.sh` was not run again after it. Those changes read the store and fit the HTML
off the GUI thread only where Qt has threads. This build's `wasm_singlethread` kit has none, so it
takes their `#else` branches: `Mail::start` opens the store inline and `updateHtml` sanitises and
fits the HTML inline, on the GUI thread, as before.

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
- `build.sh` writes the following:
  - `inbox.js` (260 KB) and `qtloader.js`;
  - `inbox.wasm.gz` (7.8 MB, gzip -9; the raw wasm is 22.6 MB);
  - `index.html`;
  - `fonts/` (600 KB), cut from the system Noto fonts by `fonts.mjs` and `emoji.py` to the
    characters `chars.py` collected. Those are the characters in the store and the Japanese
    catalogue, plus the ones `QLocale` writes into Japanese dates (年, 月, 日 and the rest).
- It ends with `du -sh` to check the 25 MB limit.
- Code (`PRETTIER=<prettier> harness/code-measures.py qt-wasm --print`): 23935 tokens, 118022
  chars, 27670 gzip bytes, 31 files.

## How it differs from the desktop entry

- **Store.** `index.html` fetches `store/<Folder>.mbox` and `store/flags.json` (SPEC §1). It
  writes them into Emscripten's in-memory file system before `main` runs. `Store::readMboxes`
  reads each mbox once and deletes the file, so only one copy stays in the heap. Bodies are spans
  into that buffer, parsed when a message opens.
- **Parsing.** Single-threaded. The kit has no threads, so `QtConcurrent::blockingMapped` runs
  on the calling thread.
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

## What was hard

- KMime's configure check for `strcasestr` fails to link under Emscripten, although its libc has
  it. KMime's static fallback then clashes with `string.h`. `kf.sh` passes `-DHAVE_STRCASESTR=1`.
- Fonts: everything the canvas draws must be in a shipped subset, including what `QLocale`
  writes, which no file in the store holds.

## DECISIONs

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
