# flutter-web-skwasm: the Flutter inbox on the web (dart2wasm + skwasm)

Same source as `../flutter-web-canvaskit` (see its NOTES for the web changes); this is its `--wasm` build.

- Versions: Flutter 3.50.1, Dart 3.14.0 (dart2wasm, WasmGC). Licence: Flutter BSD-3-Clause, Skia BSD-3-Clause; this app MIT.
- Build (capped): `cd $S/compare/flutter-web-canvaskit && PATH=$S/sdk/flutter/bin:$PATH PUB_CACHE=$S/sdk/pub-cache FLUTTER_SUPPRESS_ANALYTICS=true CAPPED_MIN_FREE_G=90 $S/bin/capped flutter build web --release --wasm --no-web-resources-cdn --output ../flutter-web-skwasm/dist` (36 s).
- Serve: `node $S/compare/harness/web/server.mjs $S/compare/flutter-web-skwasm/dist <port> --isolate` (COOP/COEP; `crossOriginIsolated` is true and Chromium loads `canvaskit/skwasm.wasm` + `main.dart.wasm`, checked from the resource timing list). Without `--isolate` Flutter picks a different path; not measured.
- Size (raw / gzip), what Chromium fetches: main.dart.wasm 2,627,378 / 964,901; main.dart.mjs 32,091 / 7,678; canvaskit/skwasm.wasm 3,612,593 / 1,549,023; skwasm.js 63,987 / 17,085; flutter_bootstrap.js 14,996 / 5,792; fonts as canvaskit. Transfer at start 3.94 MB (45 requests). `dist/` also holds main.dart.js and CanvasKit as the fallback for browsers without WasmGC.
- cloc: as flutter-web-canvaskit (Dart 1521).
- Session check (`--canvas`, Chromium, SwiftShader, `--isolate` server): fcp 559 ms, answers 533 ms, 19 of 20 steps measured; lags 1–114 ms except "search" 2,211 ms (1,539 ms in a second run: the first typed key shows nothing for 1.5–2.2 s, while CanvasKit shows it in 56 ms), "close issue" changed nothing (as canvaskit). Idle CPU 1.5 % (caret in the open new-issue dialog), PSS 527 MB, no errors. Screenshots `shots/start.png`, `shots/ja.png` match the CanvasKit build.

## Missing from SPEC
- As flutter-web-canvaskit: semantics off until enabled (0 a11y rows), "close issue" click misses the centred button, "閉じる" wraps.
- The first search key press answers in 1.5–2.2 s (dart2wasm/skwasm); cause not traced.

## DECISIONs
- DECISION: one source tree, two outputs; the skwasm dist is written by `--output` from the canvaskit directory so the two cannot drift.
- DECISION: `server.mjs` got an opt-in `--isolate` (COOP/COEP headers) for this entry; every other entry is served as before.
