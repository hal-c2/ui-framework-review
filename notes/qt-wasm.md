# qt-wasm: the Qt Quick inbox on Qt for WebAssembly

The same app as `../qt` (QML + C++, `QAbstractListModel` + `QSortFilterProxyModel`, Quick Controls
Basic), compiled with emscripten against Qt's WebAssembly kit and drawn by Qt into one WebGL canvas.

- Versions: Qt **6.11.2** `wasm_singlethread` kit (aqtinstall 3.3: `uvx --from aqtinstall aqt install-qt
  all_os wasm 6.11.2 wasm_singlethread -m qtshadertools qtimageformats --outputdir $S/qt-6.11.2`, log in
  `$S/qt-6.11.2/aqtinstall-wasm.out`); host tools from the `gcc_64` 6.11.2 kit next to it (`QT_HOST_PATH`).
  Emscripten **4.0.7** (`$S/sdk/emsdk`, `./emsdk install 4.0.7`), the version the Qt 6.11 "Qt for
  WebAssembly" page names ("The supported version of Emscripten for 6.11.3 is Emscripten 4.0.7"; it is
  fixed per minor release). CMake + Ninja, Release. Note the native `../qt` build is Qt 6.12.0 (the
  system Qt); this one is 6.11.2, the only wasm kit asked for.
- Licence: Qt LGPLv3 / GPLv3 / commercial; a wasm build links Qt statically, so LGPL needs the
  relinkable object files to be offered (or GPL / commercial). App: none set.
- Build (one command): `compare/qt-wasm/build.sh` =
  ```sh
  source $S/sdk/emsdk/emsdk_env.sh
  $S/qt-6.11.2/6.11.2/wasm_singlethread/bin/qt-cmake -S $S/compare/qt -B $S/compare/qt-wasm/build -G Ninja \
    -DCMAKE_BUILD_TYPE=Release -DQT_HOST_PATH=$S/qt-6.11.2/6.11.2/gcc_64
  CAPPED_MIN_FREE_G=90 $S/bin/capped cmake --build $S/compare/qt-wasm/build
  # then copies inbox.js, inbox.wasm, qtloader.js, index.html, the fixture and web-fonts/*.ttf into dist/
  ```
  Clean build 36 s wall through the cap (56 steps, load ~50). (`qt-cmake` from aqt is not executable;
  it is run with `bash`.)
- Serve: `node $S/compare/harness/web/server.mjs $S/compare/qt-wasm/dist <port>`. run.sh adds
  `--isolate` (COOP/COEP); the single-thread build does not need it and runs either way.
- Size (raw / gzip-9): `inbox.wasm` 25,332,993 / 9,344,272; `inbox.js` 260,106 / 59,870;
  `qtloader.js` 12,445 / 4,053; `index.html` 1,829 / 993; fonts 845,292 raw (six shared subsets);
  `issues.json` as everyone's. Transfer at start 10,750,772 B in 35 requests (harness count, gzip from
  server.mjs). The wasm holds QtCore/Gui/Qml/Quick/QuickControls2 (Basic), the compiled QML, both
  translations and the app; nothing is split or lazily loaded.
- Code lines (cloc): the app's are `../qt`'s (QML 758, C++ 370 + headers 188) plus the wasm-only
  `src/wasmsetup.cpp` (17) and `index.html` (48: fetch + start).

## What differs from `../qt` (all wasm-only, the native build is unaffected)

- `../qt/src/main.cpp`: one `#ifdef Q_OS_WASM` call to `inboxWasmSetup()` after `QGuiApplication`.
- `../qt/src/wasmsetup.cpp` (new, compiled only `if(EMSCRIPTEN)`): registers the font files the page
  put in `/fonts` (`QFontDatabase::addApplicationFont`), sets Noto Sans CJK JP as the fallback family
  for Han/Hiragana/Katakana (`addApplicationFallbackFontFamily`), and makes the app font's families
  Noto Sans → Noto Sans CJK JP → Noto Sans Symbols 2 → Noto Sans Symbols.
- `../qt/CMakeLists.txt`: an `if(EMSCRIPTEN)` block adding that file and `-s INITIAL_MEMORY=128MB`.
- `index.html` (here, replaces Qt's generated `inbox.html`): fetches `data/issues.json`, the 24
  avatars and the six font subsets over HTTP, writes them into Emscripten's in-memory file system in
  a `preRun` (`/data`, `/fonts`), and starts the app with `qtLoad({ arguments: ["/data"] })`, so the
  unchanged C++ finds its data directory as argv[1], as natively. The data path through `QFile` and
  the image provider is untouched.

## Smoke (one run, no measurement)

`REPEAT=1 OUT=$S/tmp/c2-qtwasm-smoke $S/compare/harness/web/run.sh qt-wasm chromium` (canvas mode,
SwiftShader, load ~49): FCP 1,264 ms, answers 1,267 ms, every step has a lag (none null), errors `[]`,
idle 0.74 %, PSS 523,927 KiB, a11y_rows 0. Copied to `session-check.json`. A first cold load at
load ~50 took ~32 s to the canvas (wasm compile of 25 MB under contention); the harness's own
startups did not see that again.

Walk (`walk.mjs`, a copy of the harness's with the playwright import by absolute path and a wait for
the canvas; pictures in `shots/walk/`): 7,017 issues with avatars and 李娜/Σοφία names; row click
fills the detail pane; "render crash" → 133; Edit with "Title is required" and Save disabled; save;
dark theme; Settings → 日本語 translates the whole window (受信トレイ, 133 件, 6 時間前) with no tofu.
Console: Qt logs `Conversation.qml:81: TypeError: Cannot read property 'verticalCenter' of null` (a
Repeater delegate anchoring to its parent before it is parented; same QML as native, harmless) and
Chromium's "GPU stall due to ReadPixels" (the screenshots).

## Missing from SPEC, plainly

- Accessibility: the harness finds no list rows in the browser's accessibility tree (a11y_rows 0).
- Reduced motion follows only the app's checkbox / `INBOX_REDUCE_MOTION` (as native); no
  `prefers-reduced-motion`. Theme "System" follows Qt's style hints.
- Everything else as `../qt` (133 vs SPEC's 221, no search debounce, instant theme change).

## DECISIONs

- DECISION: `wasm_singlethread` only; the app runs on it, so `wasm_multithread` was not installed.
- DECISION: modules `qtshadertools qtimageformats` beside the base kit (qtbase, qtdeclarative, qtsvg
  come with it); the app needs only Core/Gui/Qml/Quick/QuickControls2 and LinguistTools (host).
- DECISION: data through the in-memory file system filled from HTTP by the page, not a C++ fetch
  path, so the app's C++ data code stays byte-identical to native.
- DECISION: the shared `web-fonts` subsets with Noto Sans as the UI face (Qt for wasm cannot reach
  the browser's fonts; native used the system's Liberation Sans via fontconfig).
- DECISION: argv[1] instead of Qt's `environment` option for the data path: that option needs `ENV`
  among the exported runtime methods, which the kit's link does not export (it threw at preRun).
