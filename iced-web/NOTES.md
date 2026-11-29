# Mail in Iced (web)

> **Status: not built.** This is the `iced` crate for wasm32, and it has never been compiled: capped exited 75 (the data drive was under its 90 G floor), so `builds/iced-web/` holds no dist. Round 2's dist there showed the old issue tracker, so it was removed. See `../iced/NOTES.md`.

`iced-web` has no source of its own. Versions, MIME, HTML, search and the rest are in `../iced/NOTES.md`. This file covers only what the browser changes.

## Build and run (once capped allows)

```sh
cd iced
CARGO_TARGET_DIR=$S/fix-targets/review-3/iced-web CAPPED_MIN_FREE_G=90 $S/bin/capped \
  mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ \
  trunk build --release --public-url ./ --dist ../builds/iced-web
node harness/web/server.mjs builds/iced-web <port> --store $S/review3/corpus-large
```

The session runs with `--canvas` and without `--isolate`.

## What differs from native

- **Renderer:** iced's wgpu on WebGL2 (the `webgl` feature). Iced replaces the page's `<div id="iced">` with its canvas.
- **Store:** `platform::load` fetches `store/{Inbox,Sent,Archive,Drafts}.mbox` and `store/flags.json`. `Store::open_mbox` splits each mbox with mail-parser's mbox iterator.
- **Fonts:** a canvas has no system fonts. The five Noto subsets in `iced/web/fonts/` (made by `egui/web/make-fonts.mjs`) are embedded with `.font(include_bytes!)`. There are no italic or monospace faces.
- **Remote images:** fetched from `store/remote/<name>` beside the page.
- **Attachments:** Save is a download through a Blob URL, and Open is a new tab.
- **Drafts:** they stay in memory.
- **Reduce motion:** it starts from `prefers-reduced-motion`.
- **Web shows the same as native:** the same widgets in the canvas, with no iframe or DOM overlay.

## DECISIONs

- DECISION: one crate with `iced`; this entry keeps only notes, its code list and excerpts.
- DECISION: the old `builds/iced-web/` dist was removed, since it showed round 2's app, not the mail reader.
- DECISION: fonts are embedded in the wasm, since iced loads fonts before the first frame.
