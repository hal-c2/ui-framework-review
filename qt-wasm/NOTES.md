# Mail in Qt Quick for WebAssembly: implementation notes

**Status, 2026-11-29: written, not built.** Every build here goes through
`$S/bin/capped`. With the data drive at 83 GB free, under its 90 GB floor,
capped refused (exit 75) and nothing was retried. KCodecs 6.31.0 is cross-built
(`$S/sdk/kf-wasm/install/lib/libKF6Codecs.a`). KMime and the app are not.
`builds/qt-wasm/` still holds the second round's build of the old app; it is
replaced when `build.sh` runs.

## What it is

- The qt entry (`../qt`), built with Qt for WebAssembly. Its QML and C++ are
  unchanged except for the `Q_OS_WASM` branches in `qt/src/main.cpp`,
  `mail.cpp` and `store.cpp`.
- What only a page needs is in `src/wasm.cpp` (67 lines) and `index.html`.
- Qt **6.11.2** `wasm_singlethread` kit (`$S/qt-6.11.2/6.11.2/wasm_singlethread`)
  with its matching emsdk **4.0.7** (`$S/sdk/emsdk`). The system Qt 6.12 ships
  no wasm kit.
- MIME: **KMime 6.31.0** and **KCodecs 6.31.0**, the same as the desktop entry,
  as static libraries (`kf.sh`).
- Licence: Qt under the LGPL-3.0, as in the qt entry. KMime and KCodecs are
  LGPL-2.0-or-later.

## Build and run

```
S=$S qt-wasm/kf.sh        # once: KCodecs and KMime for the kit, into $S/sdk/kf-wasm/install
S=$S qt-wasm/build.sh     # the app into builds/qt-wasm/ (cmake --build runs through capped)
node harness/web/server.mjs builds/qt-wasm 8820 --store $S/review3/corpus-large
```

- `build.sh` writes the following:
  - `inbox.js` and `qtloader.js`;
  - `inbox.wasm.gz` (gzip -9);
  - `index.html`;
  - `fonts/`, cut from the system Noto fonts by `fonts.mjs` and `emoji.py` to the characters `chars.py` collected from the store and the Japanese catalogue.
- It ends with `du -sh` to check the 25 MB limit.
- Code (`PRETTIER=<prettier> harness/code-measures.py qt-wasm --print`): 23482 tokens, 115220 chars,
  27190 gzip bytes, 31 files.
- Session: `session.mjs --canvas`. The page is one canvas, so there is no DOM
  to query.

## How it differs from the desktop entry

- **Store.** `index.html` fetches `store/<Folder>.mbox` and
  `store/flags.json` (SPEC §1). It writes them into Emscripten's in-memory
  file system before `main` runs. `Store::readMboxes` reads each mbox once and
  deletes the file, so only one copy stays in the heap. Bodies are spans into
  that buffer, parsed when a message opens.
- **Parsing.** Single-threaded. The kit has no threads, so
  `QtConcurrent::blockingMapped` runs on the calling thread.
- **Images.** "Load images" goes through the same QNAM path as on the
  desktop. `http://localhost:8737/remote/` is rewritten to `store/remote/`
  next to the page (`mail::setImageProxy`), the way a mail service's image
  proxy works.
- **Files.** "Save" is a Blob download through an `<a download>`. "Open" is
  `window.open` of a Blob URL. Both object URLs are revoked after 60 s.
- **Fonts.** A canvas cannot use the browser's fonts, so the build ships
  Noto subsets:
  - Noto Sans regular and bold;
  - Noto Sans Arabic;
  - face 0 of Noto Sans CJK;
  - a CBDT subset of Noto Color Emoji, because the npm subsetter drops colour bitmaps.
- **Memory.** `QT_WASM_INITIAL_MEMORY` is 320 MB and the maximum is 2 GB. The
  large store's mbox files are 110 MB.
- **`inbox.wasm.gz`.** The raw wasm is over the per-build limit. `index.html`
  wraps `fetch` so the loader's request for `inbox.wasm` is answered from
  `inbox.wasm.gz`, inflated with `DecompressionStream`.

## Not yet checked (needs the build)

- size;
- search 28/28 (the same `store.cpp`/`text.cpp` as the desktop's 28/28);
- §9 session;
- screenshots;
- how long the single-threaded start takes on the large store.

## DECISIONs

- DECISION: KMime and KCodecs are cross-built with `KF_IGNORE_PLATFORM_CHECK=ON`,
  because KF lists no Emscripten platform. They are static, with no tests, QCH or
  Python bindings.
- DECISION: the Qt 6.11.2 kit, not 6.12: it is the wasm kit on this machine, and
  its emsdk is pinned to it.
- DECISION: the mbox files go into MEMFS and are deleted after reading; messages
  are lazy spans into the one buffer.
- DECISION: parsing runs on one thread: the single-threaded kit avoids
  SharedArrayBuffer and the cross-origin isolation it needs.
- DECISION: remote images come through a rewrite to `store/remote/` (SPEC §1),
  fetched by the app's QNAM as on the desktop.
- DECISION: Save is a Blob download and Open is `window.open`; the page has no
  file system of its own.
- DECISION: fonts are Noto subsets of what the store and the catalogue show,
  plus a CBDT emoji subset written by `emoji.py`.
- DECISION: 320 MB initial memory, 2 GB maximum.
- DECISION: the build was not retried after capped's exit 75, as the brief says.
