# Inbox in Flutter for the web, CanvasKit

The same Flutter project as the `flutter` and `flutter-web-skwasm` entries: the source is `../flutter/`, and
`../flutter/NOTES.md` has the versions, the MIME library, the HTML means and what they can't render, the
sanitiser, search, i18n, fonts and the DECISIONs. This entry is that project compiled to JavaScript (dart2js) and
drawn by CanvasKit. `code.json` names what this build compiles.

- **What differs from the desktop**: the store is fetched (`store/<Folder>.mbox` and `store/flags.json`, all
  folders at once) and split as mboxrd in `lib/mail/mbox.dart`; remote images are fetched from
  `store/remote/<name>`; the HTML body is a sandboxed `<iframe srcdoc>`, so tables, `<style>` and background
  colours render as in a browser (web fonts and CSS `url()` still don't); drafts stay in memory and Save is a
  download; no isolates, so the bodies are parsed for the index in 8 ms slices between frames. The store is read
  the web's way, `fetch` and `await` (`lib/app/platform_web.dart`, `_fetch` and `loadStore`), all folders at once.
- **Build** (from `flutter/`, `PATH=$S/sdk/flutter/bin:$PATH PUB_CACHE=$S/sdk/pub-cache`):
  `CAPPED_MIN_FREE_G=90 $S/bin/capped flutter build web --release --no-web-resources-cdn --output <out>`.
  `--no-web-resources-cdn` serves CanvasKit from the build instead of gstatic; `web/flutter_bootstrap.js` sets
  `fontFallbackBaseUrl` to `font-fallback/` (a path the server 404s), so no glyph is asked of Google's font CDN,
  and the app loads its own Noto subsets from `fonts/` before the first frame.
- **Dist** (`../builds/flutter-web-canvaskit/`, 19 395 791 bytes): the build with `<base href="./">` (set in
  `web/index.html`), without the debug symbols (`*.symbols`), source maps, `.last_build_id` and the renderers
  this build does not load (`canvaskit/wimp*`, `canvaskit/webparagraph`, `canvaskit/skwasm*`), as
  `builds/README.md` describes. CanvasKit and its Chromium variant stay.
- **Run**: `node harness/web/server.mjs builds/flutter-web-canvaskit <port> --store $S/review3/corpus-large`,
  then `http://127.0.0.1:<port>/`. The session needs `--canvas` (the UI is one canvas; changes are pixel changes).

## Session (large store, Chromium, `harness/web/session.mjs --repeat 1 --canvas`)

Headless Chromium 158, software WebGL (SwiftShader), the server's large store (75.5 MB of mbox, flags and remote
images fetched over the run).

- Start-up: first contentful paint 980 ms, first answering frame 990 ms; 15 requests, 3.99 MB transferred
  besides the store.
- Idle (whole browser, last 8 s of the idle step): CPU 5.29 %, PSS 659 MiB (674526 KiB), 6 processes.
- Wheel: 133 frames, p50 16.7 ms, p95 16.8 ms, max 433 ms.
- 26 of 28 steps settle. Lag / settle (ms): PageDown ×200 1026 / 1043, search 215 / 3182, first result
  119 / 252, open heavy HTML 158 / 242, search attachment 126 / 1609, image preview 11 / 461, reply 74 / 224,
  to typed 49 / 3266, focus body 64 / 298, body typed 43 / 3076, save draft 118 / 268, theme 168 / 218,
  japanese 14 / 164, archive 81 / 298.
- No load errors; no request went to a CDN.
- Re-check after the attachment card change (same command, machine at load 90–110 from other work, so the
  times are not comparable with the run above): first contentful paint 3748 ms, first answering frame 15721 ms,
  15 requests, 3.99 MB; idle PSS 730 MiB (747783 KiB); 26 of 28 steps settle; search 143 / 2777, search
  attachment 167 / 2317, open heavy HTML 486 / 802, image preview 405 / 521.
- Re-check on this build (`harness/web/run.sh flutter-web-canvaskit flutter-web-skwasm` with `REPEAT=1`,
  load 104 at the start, a spot check on a busy machine, not the published number): first contentful paint
  3028 ms, first answering frame 35282 ms, 15 requests; idle CPU 0.00 %, PSS 564 MiB (577488 KiB), 6 processes;
  wheel p95 83.4 ms; `a11y_rows` 14; open large attachment 662 / 1246.

### Semantics A/B and the idle step

- `a11y_rows` is 14: `main.dart` calls `SemanticsBinding.instance.ensureSemantics()` on the web, so the
  semantics tree is built without waiting for assistive technology to ask, and the session's probe finds the rows.
  (Earlier versions of these notes said 0; that was before the call.)
- A/B in one sitting (`tools/web-ab.sh` in the lane folder: the session with `ensureSemantics` removed, this
  build, and origin/main; one run each, load 55–64, a spot check): first contentful paint 1100 / 1280 / 1356 ms,
  first answering frame 7631 / 9010 / 7355 ms, idle CPU 5.68 / 5.78 / 3.73 %, wheel p95 66.7 / 99.9 / 166.6 ms,
  `a11y_rows` 0 / 14 / 14. With one run per setting, this A/B did not detect a change in the step lags or the
  idle CPU from `ensureSemantics`. That does not show the semantics tree has no part in the lag (2–3× the other
  canvas entries'); it would take several runs per setting to bound its share. DECISION: keep `ensureSemantics`:
  this A/B did not detect a cost, and without it SPEC §8's accessibility tree is absent until a screen reader
  asks. Flutter's docs offer no cheaper way to have the tree built.
- The idle step, traced (`tools/session-trace.mjs`, the same A/B): the renderer's main thread runs no animation
  frame and no timer in the idle window; its time is one V8 major garbage collection (about 160 ms in two parts)
  left from the session's work. The rest of the idle CPU is the browser's other processes (GPU, network,
  browser). So the idle CPU is not the app's work; it is the browser cleaning up after it.

## Unmet / discrepancies

- "open row 0" changes no pixel within its step: the click lands while the store is still being parsed and
  indexed on the main thread (no isolates on the web), so the row opens later, in the next step's slot.
- "open large attachment" blocks the main thread for about 0.6 s. The card no longer decodes the 8 MB part to
  show its size (the size comes from the part's encoded length, `parse.dart` `_decodedSize`); the part is decoded
  when Open or Save asks for its bytes. What is left is the three JPEG previews' image decode and the size count.
  Before, the open blocked for 2.1–3.7 s (the base64 decode and the garbage collection after it). Evidence:
  `tools/open-trace.mjs` in the lane folder, origin/main and this build alternated, 2 runs each, load 80–112,
  a spot check: longest main-thread task 3708 / 2107 ms before, 647 / 582 ms after. Flutter has no documented way
  to run Dart off the main thread on the web: `compute` and `Isolate.run` run on the main thread there, so the
  decode stays on the main thread, only later and only when asked.
- The HTML body is a sandboxed iframe of the pane's width; wide fixed-width HTML scrolls inside it rather than
  scaling down.
- The HTML sheet stays white in dark mode, as natively.

## DECISIONs

- DECISION: one Flutter project for the three entries (the framework's own way to target desktop and web), with
  conditional exports (`platform.dart`, `html_view.dart`) choosing the desktop or web half.
- DECISION: the web loads every folder's mbox at start-up (SPEC §1 allows it) and shows the rows from the headers
  first; the bodies follow for search.
- DECISION: the fonts are subsets of the Noto files cut to the corpus and the UI's strings (`tool/fonts.mjs`),
  about 850 KB, rather than the whole families (over 20 MB with CJK).
- DECISION: code.json counts Dart only: no prettier on the machine for the 8-line `flutter_bootstrap.js`.
- DECISION: the page fills the browser window, as the desktop build fills its window (`../flutter/NOTES.md`).
