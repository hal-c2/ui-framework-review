# iced-web: the Iced inbox on the web (winit canvas, wgpu over WebGL2)

- Versions: iced 0.14.0 (iced_wgpu 0.14.0, wgpu 27.0.1, cosmic-text 0.15.0), ehttp 0.7.3, wasm-bindgen 0.2.130, web-sys 0.3.107, trunk 0.22.2, wasm-opt version_131. Licence: Iced MIT; this app MIT.
- Source: `src/`, `locales/` copied from `../iced`; changes: `iced::time::Instant` (web-time) for `std::time`, `data::parse(bytes)`, issues/avatars/fonts fetched in `boot` with `Task::perform` + ehttp, the view stays empty until fonts and issues are in, `default_font` = Noto Sans.
- Features: `iced` default-features off, `wgpu`, `webgl`, `crisp`, `web-colors`, `image`, `canvas` (no tokio, no fira-sans).
- Build (capped):
  `cd $S/compare/iced-web && CARGO_TARGET_DIR=$S/fix-targets/compare-2/iced-web PATH=$HOME/.cargo/bin:$PATH CAPPED_MIN_FREE_G=90 $S/bin/capped trunk build --release --dist dist`
- Serve: `node $S/compare/harness/web/server.mjs $S/compare/iced-web/dist <port>`
- Size (raw / gzip): wasm 8,338,411 / 2,816,992; js 143,395 / 22,965; index.html 998 / 643; fonts 544,056 / 371,250 (Noto Sans 45,710, SemiBold 46,252, Symbols 38,244, Symbols 2 38,914, JP 202,130). Transfer at start 3.88 MB (33 requests).
- cloc (tokei): Rust 1532, YAML 56, HTML 18.
- Session check (`--canvas`, Chromium, SwiftShader): fcp 272 ms, answers 326 ms (rerun after the canvas-mode FCP change; first run 192 / 465), all 20 steps measured (lag 9–240 ms, settle step 240; the steps under 15 ms are frames of the previous step's animation, which canvas mode counts as changes), idle CPU 0.00 % (first run 0.37), PSS 413 MB, no errors. Screenshots `shots/start.png`, `shots/open.png`, `shots/ja.png` (Japanese settings, dark): the bench clicks land on the right widgets.

## Missing from SPEC
- Accessibility: none (Iced 0.14 has no AccessKit; on the web nothing at all reaches the browser).
- As native Iced: no Tab focus order, no focus return after the dialog, dialog fades and rises instead of scaling, no ellipsis (cut by estimate), 133 search results (fixture).
- Title collation is plain lowercase.

## DECISIONs
- DECISION: fonts are the shared Noto subsets (`../web-fonts/make-ui.mjs` for Latin regular/semibold and symbols, `make.mjs` for CJK) loaded with `iced::font::load`; Fira Sans (iced's web default) has no semibold, ★, ☾/☀ or ⚙, so titles and icons drew nothing.
- DECISION: nothing is drawn until fonts and issues have arrived: `pick_list` keeps the paragraph it shaped first and showed an empty "Updated" when fonts landed later.
- DECISION: wgpu with the `webgl` backend (WebGL2); no WebGPU path is tried first ("No available adapters" warning from wgpu's probe, harmless).
- DECISION: avatars start as 1x1 transparent handles and are replaced as each PNG arrives.
