# slint-wasm: the Slint inbox on the web (winit canvas, femtovg over WebGL2)

- Versions: slint 1.19.1 (i-slint-renderer-femtovg 1.19.1, femtovg 0.28.0, winit 0.30.13), ehttp 0.7.3, image 0.25.10, wasm-bindgen 0.2.130, trunk 0.22.2, wasm-opt version_131. Licence: Slint GPLv3 / royalty-free / commercial (this comparison uses it under the royalty-free licence terms for evaluation; GPLv3 also fits); this app MIT.
- Source: `ui/`, `lang/`, `build.rs` copied from `../slint`; `src/main.rs` became `src/lib.rs` (cdylib: trunk sees two artefacts when both exist). Changes: `#[wasm_bindgen(start)] main` spawns `load()`, which fetches `data/issues.json` and the 24 avatars over HTTP with ehttp (`futures::join_all`), decodes the PNGs with the `image` crate into `SharedPixelBuffer`s, then runs the old `main` body as `start(issues, avatars)`. `ui/main.slint` imports the CJK subsets and sets `default-font-family`.
- Build (capped):
  `cd $S/compare/slint-wasm && CARGO_TARGET_DIR=$S/fix-targets/compare-2/slint-wasm PATH=$HOME/.cargo/bin:$PATH CAPPED_MIN_FREE_G=90 $S/bin/capped trunk build --release --dist dist`
  (the "target_features custom section is missing" warning comes from `strip = true`; trunk's wasm-opt gets the features by `data-wasm-opt-params`, harmless).
- Serve: `node $S/compare/harness/web/server.mjs $S/compare/slint-wasm/dist <port>`
- Size (raw / gzip): wasm 8,430,119 / 3,280,767 (fonts embedded: JP Regular 263,852 + JP Bold 270,964 raw); js 103,594 / 15,472; index.html 1,021 / 653. Transfer at start 4.01 MB (44 requests, avatars and issues.json included).
- cloc (tokei): Slint 1222, Rust 621, PO 160, SVG 9.
- Session check (`--canvas`, Chromium, SwiftShader): fcp 476 ms, first canvas frame 44 ms, answers 477 ms, all 20 steps measured (lag 0–82 ms; "title typed" 0 ms and "new issue" 5 ms are frames of the previous step's animation), idle CPU 0.25 %, PSS 428 MB, one console error (below). Screenshots `shots/start.png` (row 0 open, light) and `shots/ja.png` (dark, Japanese, settings closed): the bench clicks land on the right widgets, bold weights correct in both scripts.

## Missing from SPEC
- Accessibility on the web: none reaches the browser (no AccessKit/ARIA bridge for Slint's wasm canvas; the session's a11y tree has 0 rows). Native Slint exposes 46 named AT-SPI nodes.
- Keyboard: typing into the clicked search, title and description fields works (session steps); Tab order, focus return and IME composition on the web not checked.
- As native Slint: theme cross-fade dropped (a global cannot `animate`), 133 search results (fixture).

## DECISIONs
- DECISION: `default-font-family: "Noto Sans CJK JP"` with the JP Regular and Bold subsets imported (`../web-fonts/make.mjs`, `CJK_TTC=…Bold.ttc` for Bold). An imported font is not a glyph fallback in Slint 1.19 (docs only name `font-family`/`default-font-family`), so Japanese drew tofu; with the CJK face as default family, Latin is drawn by Noto Sans CJK's Latin glyphs, not Slint's bundled default. Without the Bold face every 600/700 weight fell back to Regular.
- DECISION: fonts embedded in the wasm by the Slint compiler (no separate font requests).
- DECISION: avatars decoded with `image` (png only) because `Image::load_from_path` has no file system on the web.
- DECISION: crate keeps `name = "inbox"`: the bundled translations are looked up by crate name.
- DECISION: the console error "Using exceptions for control flow, don't mind me. This isn't actually an error!" is winit's way out of `run()` on the web; it is counted in `errors` but is not a fault.
- DECISION (harness): Chromium gives Slint's WebGL canvas no `first-contentful-paint` until after input, and session.mjs waited out its 30 s FCP timeout before clicking, so "answers" read 30117 ms. Canvas mode now stops waiting at FCP or the first changed canvas frame, whichever is first, and reports `first_frame_ms`; DOM mode is unchanged.
