# flutter-web-canvaskit: the Flutter inbox on the web (dart2js + CanvasKit)

This directory also holds the web source that flutter-web-skwasm builds (same code, `--wasm`).

- Versions: Flutter 3.50.1 (channel stable, framework ae9b586f34, engine 51379e6df4), Dart 3.14.0; `material_ui`, flutter_localizations, intl 0.20.3. Licence: Flutter BSD-3-Clause; CanvasKit (Skia) BSD-3-Clause; this app MIT.
- Source: `lib/`, `l10n.yaml`, `pubspec.*`, `analysis_options.yaml` copied from `../flutter`; `web/` made by `flutter create --platforms web`. Changes for the web:
  - `model.dart`: no `dart:io`/`dart:isolate`; `loadFixture` fetches `data/issues.json` through a `dart:js_interop` binding of `fetch` and decodes it on the page's thread (no isolates on the web).
  - `Image.file` → `Image.network('data/<avatar>')` in the list and detail panes.
  - Fonts bundled in `pubspec.yaml` (`fonts/`, copies of `../web-fonts`): Noto Sans (400, 600), Noto Sans CJK JP (400, 700), Noto Sans Symbols, Symbols 2. Theme `fontFamily: kFamily`, `fontFamilyFallback: kFallback`; the styles built outright (dropdown and field `style:`, chart labels) name them too.
  - `web/flutter_bootstrap.js`: `fontFallbackBaseUrl: "font-fallback/"`, so a missing glyph never reaches Google's CDN.
  - `web/data -> ../../fixture` (copied into `dist/data`).
- Build (capped): `cd $S/compare/flutter-web-canvaskit && PATH=$S/sdk/flutter/bin:$PATH PUB_CACHE=$S/sdk/pub-cache FLUTTER_SUPPRESS_ANALYTICS=true CAPPED_MIN_FREE_G=90 $S/bin/capped flutter build web --release --no-web-resources-cdn --output dist` (36 s).
- Serve: `node $S/compare/harness/web/server.mjs $S/compare/flutter-web-canvaskit/dist <port>`
- Size (raw / gzip), what Chromium fetches: main.dart.js 3,104,780 / 904,479; canvaskit/chromium/canvaskit.wasm 5,463,539 / 2,081,424 (the full canvaskit.wasm for other browsers is 7,315,452 / 2,935,721); canvaskit.js 86,270 / 27,347; flutter_bootstrap.js 14,255 / 5,689; fonts 845 KB raw (subsets + tree-shaken MaterialIcons 2,368). Transfer at start 4.38 MB (42 requests). `dist/` is 49 MB on disk because it carries every renderer variant; only the above are fetched.
- cloc (tokei, generated `app_localizations*` excluded): Dart 1521, JS 9 (bootstrap), YAML (pubspec fonts) 18.
- Session check (`--canvas`, Chromium, SwiftShader): fcp 652 ms, answers 653 ms, 19 of 20 steps measured (lag 3–87 ms; settle 377 ms; the steps under 15 ms are the previous step's animation frames); "close issue" changed nothing (below). Idle CPU 2.6 % (the new-issue dialog is open with the title field focused, so the caret blinks), PSS 613 MB, no errors after the font fix. Screenshots `shots/start.png`, `shots/ja.png`.

## Missing from SPEC
- Accessibility: Flutter web builds its semantics tree only after the user turns it on (the hidden "Enable accessibility" button), so the session's a11y tree has 0 rows; not enabled here.
- "close issue": the conversation content is vertically centred in the detail pane (AnimatedSwitcher's default centred Stack around a content-sized Stack, code unchanged from the native app), so the bench's click at y = 132 lands above the "Close issue" button. Native Flutter runs the same code; not re-checked there.
- "閉じる" wraps onto two lines in the 80 px settings Close button (fixed size from the native code).
- Typing the search: one frame of 1.3–1.7 s while the 7,017 issues are filtered (dart2js).

## DECISIONs
- DECISION: renderer resources local (`--no-web-resources-cdn`); Flutter's default loads CanvasKit from gstatic.
- DECISION: fonts are the shared Noto subsets (`../web-fonts`), bundled as assets; a canvas sees no system fonts, and the engine's own fallback list (Noto from Google's CDN) is pointed at a local path that does not exist, so a missing glyph shows as tofu instead of a CDN fetch. With that, the dropdown's `const TextStyle(fontSize: 14)` (no family) showed tofu in Japanese and asked for Noto Sans JP/TC: every outright style now names the family and fallback.
- DECISION: the fixture is decoded on the main thread; `Isolate.run` does not exist on the web, and `compute` is the same thread there.
- DECISION: the generated `test/widget_test.dart` (counter template) removed; the native app's tests stay in `../flutter`.
