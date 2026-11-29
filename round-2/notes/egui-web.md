# egui-web: the egui inbox on the web (eframe WebRunner, glow/WebGL2 canvas)

- Versions: eframe/egui/egui_glow/egui_extras 0.37.0, ehttp 0.7.3, wasm-bindgen 0.2.130, web-sys 0.3.107, trunk 0.22.2, wasm-opt version_131. Licence: egui MIT OR Apache-2.0; this app MIT.
- Source: `src/`, `locales/` copied from `../egui`; `data.rs` parses bytes, `main.rs` fetches `data/issues.json` and the font over HTTP (ehttp), avatars are `http` image URIs.
- Build (capped):
  `cd $S/compare/egui-web && CARGO_TARGET_DIR=$S/fix-targets/compare-2/egui-web PATH=$HOME/.cargo/bin:$PATH CAPPED_MIN_FREE_G=90 $S/bin/capped trunk build --release --dist dist`
- Serve: `node $S/compare/harness/web/server.mjs $S/compare/egui-web/dist <port>`
- Size (gzip): wasm 4,660,751 B (1,751,748), js 82,466 B (12,454), index.html 668, font 248,176 B (201,962). Transfer at start 2.63 MB (29 requests, avatars included).
- cloc (tokei): Rust 1389, YAML 56, HTML 14.
- Session check (`--canvas`, Chromium, SwiftShader): fcp 236 ms, answers 395 ms, all 20 steps measured (lag 6–81 ms, theme slowest), idle CPU 4.1 %, PSS 423 MB, no errors. a11y_rows 0: canvas only.

## Missing from SPEC
- No accessibility tree on the web: egui's `web_screen_reader` only speaks via TTS; AccessKit has no web adapter in eframe 0.37.
- System reduced-motion is not queried (as on native egui).
- Title collation is plain lowercase, not locale-aware.

## DECISIONs
- DECISION: CJK glyphs come from a shared Noto Sans JP subset (`../web-fonts/NotoSansJP-inbox.ttf`, 622 chars) fetched at start and added as a fallback; egui's default fonts have no CJK and the browser's fonts are not reachable from a canvas.
- DECISION: glow (WebGL2), not wgpu: smaller wasm and works without WebGPU.
- DECISION: wasm-opt needs explicit feature flags (bulk-memory, nontrapping-float-to-int, sign-ext, reference-types, multivalue) because Rust 1.98's wasm32 default emits them.
