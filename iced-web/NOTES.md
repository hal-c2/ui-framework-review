# Mail in Iced (web)

> **Status: built and run** (2026-11-29, rustc 1.98.1, trunk 0.22.2). The dist is in `builds/iced-web/` (12 MB: an 11.7 MB wasm and 144 KB of JS). The scripted session ran to the end in Chromium on a canvas, and the pictures were taken in light and dark. Accessibility is the gap, as native: the canvas exposes no rows (`a11y_rows` 0).

`iced-web` has no source of its own. It is the `iced` crate built for wasm32. Versions, MIME, HTML, search and the rest are in `../iced/NOTES.md`; this file covers only what the browser changes.

## Build and run

```sh
cd iced
CARGO_TARGET_DIR=$S/fix-targets/review-3/iced-web CAPPED_MIN_FREE_G=90 $S/bin/capped \
  mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ \
  trunk build --release --public-url ./ --dist ../builds/iced-web
cd ..
node harness/web/server.mjs builds/iced-web 8841 --store $S/review3/corpus-large
node harness/web/session.mjs --url http://127.0.0.1:8841/ --browser chromium --repeat 1 --name iced-web --canvas --out iced-web.session.json
```

- **Harness entry:** `iced-web/apps.json`: dist `{repo}/builds/iced-web`, `--canvas`, no `--isolate`. `harness/web/run.sh` already lists iced-web among its canvas entries.
- The page loads everything from `./`, so the dist works from any path.

## What differs from native

- **Renderer:** iced's wgpu on WebGL2 (the `webgl` feature). Iced replaces the page's `<div id="iced">` with its canvas.
- **Store:** `platform::load` fetches `store/{Inbox,Sent,Archive,Drafts}.mbox` and `store/flags.json`. `Store::open_mbox` splits each mbox with mail-parser's mbox iterator.
- **Fonts:** a canvas has no system fonts. The five Noto subsets in `iced/web/fonts/` (made by `egui/web/make-fonts.mjs`) are embedded with `.font(include_bytes!)`. There are no italic or monospace faces, so italic and code spans are drawn upright in the sans face.
- **Remote images:** fetched from `store/remote/<name>` beside the page.
- **Attachments:** Save is a download through a Blob URL, and Open is a new tab.
- **Drafts:** they stay in memory.
- **Reduce motion:** it starts from `prefers-reduced-motion`.
- **RTL:** the same as native: a right-to-left line is shrunk and placed at the right (`view::to_end`), since `align_x(Right)` double-offsets it in Iced 0.14. The `rtl` picture shows the Arabic thread at the right.
- **The same picture as native:** the same widgets in the canvas, with no iframe or DOM overlay.

## The session

`harness/web/session.mjs`, Chromium 158 headless with no GPU (ANGLE on SwiftShader), large store, one round. The result is `iced-web.session.json` in the lane's directory. The machine was shared and loaded, so times are high. The session ran on the build before the last RTL change, which moves only right-to-left lines.

- First contentful paint 2440 ms. The first frame that answers input came at 9239 ms: the 75 MB of mbox is parsed in the page on one thread.
- Transfer 4.31 MB in 3 requests, besides the store. No blocked scripts, no errors.
- Idle 0.12 % CPU; PSS 338 MB across 6 processes.
- Wheel: 92 frames, p50 16.7 ms, p95 133 ms, 18 long.
- Every step ran. The slowest settles were "2000 rows down" (3255 ms, 740 frames), "to typed" (3407 ms) and "body typed" (4692 ms).

## Pictures

In the lane's `shots/iced-web/` (not committed): inbox, newsletter-blocked, newsletter-loaded, hostile, strip, preview, composer-error and settings-ja, each light and dark, and rtl (the Arabic thread, light).

## What is missing from SPEC

- Accessibility: nothing in the canvas reaches the accessibility tree.
- Italic and monospace faces (see Fonts).
- Tables keep no layout, as native.

## DECISIONs

- DECISION: one crate with `iced`; this entry keeps only notes, its code list and excerpts.
- DECISION: the old `builds/iced-web/` dist was removed, since it showed round 2's app, not the mail reader.
- DECISION: fonts are embedded in the wasm, since iced loads fonts before the first frame.
- DECISION: the store is parsed on the page's one thread. Iced's wasm build has no worker of its own, so the input-ready time includes the whole parse.
