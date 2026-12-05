# Inbox in Flutter for the web, skwasm

The same Flutter project as the `flutter` and `flutter-web-canvaskit` entries: the source is `../flutter/`, and
`../flutter/NOTES.md` has the versions, the MIME library, the HTML means and what they can't render, the
sanitiser, search, i18n, fonts and the DECISIONs; `../flutter-web-canvaskit/NOTES.md` has what the web build does
differently from the desktop. This entry is that project compiled to WebAssembly (dart2wasm, `--wasm`) and drawn
by skwasm, Flutter's wasm renderer, which needs a cross-origin isolated page. `code.json` names what this build
compiles (the same files as the CanvasKit entry).

- **Build** (from `flutter/`, `PATH=$S/sdk/flutter/bin:$PATH PUB_CACHE=$S/sdk/pub-cache`):
  `CAPPED_MIN_FREE_G=90 $S/bin/capped flutter build web --release --wasm --no-web-resources-cdn --output <out>`.
- **Dist** (`../builds/flutter-web-skwasm/`, 13 522 251 bytes): only the files that differ from the CanvasKit build, as
  `builds/README.md` describes: `main.dart.wasm`, `main.dart.mjs`, `flutter_bootstrap.js`,
  `canvaskit/skwasm.{js,wasm}`, `canvaskit/skwasm_heavy.{js,wasm}`, the tree-shaken
  `assets/fonts/MaterialIcons-Regular.otf`, `coi-sw.js` and `index.html`. The site lays it over
  `builds/flutter-web-canvaskit` (`build_base`). `index.html` is this build's with the loader script replaced by
  the one that registers `coi-sw.js` (a service worker adding COOP/COEP, which GitHub Pages can't send) and
  reloads once; without service workers or isolation Flutter takes its CanvasKit fallback.
- **Run**: lay the build over the CanvasKit one (`cp -r builds/flutter-web-canvaskit <dir>`, then
  `builds/flutter-web-skwasm` on top), then `node harness/web/server.mjs <dir> <port> --store
  $S/review3/corpus-large --isolate`. The session needs `--canvas` and the server `--isolate`.

## Session (large store, Chromium, `harness/web/session.mjs --repeat 1 --canvas`)

Headless Chromium 158, software WebGL (SwiftShader), cross-origin isolated (`--isolate`), the server's large
store (75.5 MB over the run).

- Start-up: first contentful paint 508 ms, first answering frame 651 ms; 18 requests, 3.80 MB transferred
  besides the store.
- Idle (whole browser, last 8 s of the idle step): CPU 2.86 %, PSS 643 MiB (658177 KiB), 6 processes.
- Wheel: 149 frames, p50 16.7 ms, p95 16.7 ms, max 117 ms.
- 26 of 28 steps settle. Lag / settle (ms): PageDown ×200 146 / 163, search 169 / 2636, first result 77 / 211,
  open heavy HTML 138 / 238, search attachment 97 / 1997, image preview 28 / 445, reply 71 / 238, to typed
  33 / 2816, focus body 49 / 316, body typed 36 / 3103, save draft 107 / 207, theme 17 / 250, japanese 6 / 189,
  archive 73 / 256.
- No load errors; no request went to a CDN.
- Re-check after the attachment card change (same command, machine at load 90–110 from other work): first
  contentful paint 647 ms, first answering frame 855 ms, 18 requests, 3.80 MB; idle CPU 3.31 %, PSS 532 MiB
  (544668 KiB); 27 of 28 steps settle; search 487 / 2070, search attachment 129 / 1612, open heavy HTML
  183 / 333, image preview 122 / 539.
- Re-check on this build (`harness/web/run.sh` with `REPEAT=1`, load 87 at the start, a spot check on a busy
  machine, not the published number): first contentful paint 981 ms, first answering frame 6105 ms, 18 requests;
  idle CPU 5.81 %, PSS 476 MiB (487409 KiB), 6 processes; wheel p95 50.0 ms; `a11y_rows` 14; open row 0 141 / 208;
  open large attachment 340 / 507.
- `a11y_rows` is 14 (`ensureSemantics` on the web; the A/B and the DECISION to keep it are in
  `../flutter-web-canvaskit/NOTES.md`). The idle CPU is the browser's garbage collection after the session and its
  other processes, not the app: the idle trace there shows no animation frame or timer on the main thread.

## Unmet / discrepancies

- "open row 0" can change no pixel within its step: the click lands while the store is still being parsed and
  indexed on the main thread (no isolates on the web), so the row opens later, in the next step's slot. Whether it
  answers depends on how far the index got (it answered in the re-check above, not in the runs before).
- "open large attachment" no longer decodes the 8 MB part on the main thread when the message opens: the card
  shows the size from the part's encoded length and decodes the part when Open or Save asks for its bytes (see
  `../flutter-web-canvaskit/NOTES.md` for the trace). There is no documented way to run Dart off the main thread on
  the web (`compute` and `Isolate.run` run on the main thread there), so the decode stays on it, only later.
- The HTML body is a sandboxed iframe of the pane's width; wide fixed-width HTML scrolls inside it rather than
  scaling down.
- The HTML sheet stays white in dark mode, as natively.

## DECISIONs

- DECISION: `skwasm_heavy.{js,wasm}` ship too: flutter.js picks it where the browser lacks image codecs or
  Chromium's break iterators (Firefox, Safari), so the site works there as well.
- DECISION: in an isolated page the sandboxed HTML frame can't load `store/remote/…` itself (COEP and a null
  origin), so the page fetches remote images and hands the frame `data:` URIs; the CanvasKit entry does the same.
- DECISION: the other DECISIONs are the project's, in `../flutter/NOTES.md` and `../flutter-web-canvaskit/NOTES.md`.
