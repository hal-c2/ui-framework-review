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
