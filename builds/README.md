# Web builds, as the site serves them

Each directory is the measured `dist/` of one web entry, built as its `NOTES.md` says. The Pages
workflow (`bin/site.py`) copies each one to `run/<entry>/` and puts the fixture in
`run/<entry>/data/` next to it, as `bin/data.sh` does. The builds were not rebuilt for the site.
Three of them were built for the site's root, so their `index.html` was edited to load from
`./` instead:

- `yew/`, `sycamore/`: the asset paths in `index.html` are relative (`./…` instead of `/…`).
- `dioxus/`: the same, plus the wasm path in the loader (`module_or_path:"./assets/…"`), and
  a `<link>` to the stylesheet. The wasm itself still asks for `/assets/main-….css` at the root.
  Under a sub-path that request fails, and the added link loads the same file instead.

`ljos-web/` holds its data and avatars in its own bundle, so it gets no fixture copy.

## Second round

The second round's builds keep to the same rule: the measured `dist/`, never rebuilt for the site.
What was changed to serve them from `run/<entry>/` on GitHub Pages, each build under 25 MB:

- `egui-web/`, `iced-web/`, `slint-wasm/` (trunk builds): `index.html` loads from `./` instead of
  `/`. egui's wasm asks for its avatars at `<origin>/data/avatars/`; a small `fetch` wrapper in
  `index.html` sends those requests to `data/avatars/` next to the page instead.
- `flutter-web-canvaskit/`: `<base href="./">`, and only the renderer files this build loads
  (CanvasKit and its Chromium variant); the debug symbols, source maps and the unused renderers
  (wimp, webparagraph, skwasm) are left out. 49 MB as built, 18 MB here.
- `flutter-web-skwasm/`: only the files that differ from the CanvasKit build (the wasm, its
  bootstrap, the skwasm renderer, one font). `entries.json` names `build_base`, and `bin/site.py`
  lays this build over the CanvasKit one. skwasm needs a cross-origin isolated page (COOP and
  COEP), which GitHub Pages cannot send, so `coi-sw.js` (added for the site, a few lines) is a
  service worker that adds those headers, and `index.html` registers it and reloads once.
  Without service workers Flutter takes its CanvasKit fallback.
- `qt-wasm/`: `inbox.wasm` (25 MB) is stored as `inbox.wasm.gz`; a `fetch` wrapper in
  `index.html` answers the loader's request for `inbox.wasm` from it, inflated in the page.
- `ljos-web-compile/`: the app's sources are fetched from `src/`, so the fixture goes to
  `src/data/` (`data_dir` in `entries.json`).
- `ljos-web/` was rebuilt at ljos-web 9955b1b, the commit the other two ljos-web strategies
  (`ljos-web-wasm/`, `ljos-web-compile/`) were built from. Its measured numbers are still the
  e7fa0c30 build's.
- `declare-canvas/` and `ljos-web-wasm/` run as built.
