# Mail in egui + eframe (web)

`egui-web` has no source of its own. It is the `egui` entry's crate, built for wasm32 by trunk, so versions, MIME, HTML, search, i18n and the rest are in `../egui/NOTES.md`. This file covers only what the browser changes.

## Build and run

```sh
cd egui
CARGO_TARGET_DIR=$S/fix-targets/review-3/egui-web CAPPED_MIN_FREE_G=90 $S/bin/capped \
  mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ \
  trunk build --release --public-url ./ --dist ../builds/egui-web
node harness/web/server.mjs builds/egui-web <port> --store $S/review3/corpus-large
```

- trunk runs wasm-bindgen and then wasm-opt `-O3`. The wasm features are in `index.html`.
- The dist loads from `./` and fetches `store/…` relative to the page. It needs no cross-origin isolation, so there is no `--isolate`.
- The session runs with `--canvas`: the page is one `<canvas>`.

**Size**
- `builds/egui-web/` is 7.8 MB:
  - the wasm;
  - the JS glue;
  - `index.html`;
  - five Noto font subsets in `fonts/`.
- The session moved 3.24 MB over 8 requests before the store (gzip from the server).

## What differs from native

- **Renderer:** eframe's `glow` backend on WebGL2, as in round 2. The native build uses wgpu.
- **Store:**
  - `platform::load` fetches `store/{Inbox,Sent,Archive,Drafts}.mbox` and `store/flags.json`.
  - `Store::open_mbox` then splits each mbox with mail-parser's mbox iterator (`mail_parser::mailbox::mbox::MessageIterator`). Message k of `Inbox.mbox` becomes `Inbox/{k:05}.eml`.
  - The bytes are kept in memory, since there is no file to read again.
- **Fonts:**
  - A canvas has no system fonts. `web/make-fonts.mjs` cuts subsets of Noto Sans (regular, SemiBold, Bold), Noto Sans Arabic and Noto Sans JP to the corpus's characters.
  - `main.rs::web_fonts` fetches them beside the page and installs them in one `set_fonts` once all have answered. The first frames use egui's built-in fonts meanwhile.
- **Remote images:**
  - The store's `http://localhost:8737/remote/<name>` images are fetched from `store/remote/<name>` beside the page (`platform::remote_url`).
  - egui_extras' http loader uses `ehttp`, which is `fetch` in the browser.
- **Attachments:** Save is a download through a Blob URL, and Open shows the Blob in a new tab.
- **Drafts:** a saved draft goes into the Drafts folder in memory and is gone on reload (SPEC §1).
- **Reduce motion:** it starts from `prefers-reduced-motion`.
- **Theme:** System follows the page's `prefers-color-scheme`.
- **Accessibility:**
  - eframe's `web_screen_reader` feature speaks focused widgets.
  - The page exposes no AccessKit tree to the browser, so the session counts 0 list rows in the accessibility tree.
- **Web shows the same as native**: the same HTML lines, drawn into the canvas, with no iframe or DOM overlay.

## The session (SPEC §9, large store)

`harness/web/session.mjs --canvas`, Chromium 158 headless, SwiftShader (no GPU). Report: `$d/web/egui-web.session.json`.
- All 29 steps ran and settled. No page errors.
- First contentful paint 492 ms. It answers input at 485 ms.
- Idle CPU 4.6 % (SwiftShader), PSS 509 MiB over 6 processes.
- Wheel: p95 frame 50 ms.
- 2000 rows down settles in 14.6 s. Typing "quarterly report" settles in 2.0 s, the To address in 3.3 s, and the body in 5.4 s.
- Every frame is painted in software here, so frame times are about twice native's.

## What is missing from SPEC

- Everything `../egui/NOTES.md` lists.
- The accessibility tree is not exposed to the page.

## DECISIONs

- DECISION: one crate with `egui`; this entry keeps only notes, its code list and excerpts.
- DECISION: glow on WebGL2 rather than wgpu's WebGPU, as round 2, since headless Chromium has no WebGPU without a GPU.
- DECISION: the web fonts are subsets fetched beside the page, not embedded in the wasm, so the first frame does not wait for them.
- DECISION: drafts stay in memory; reduce motion reads `prefers-reduced-motion`.
- DECISION: no `--isolate`: the build uses no threads or SharedArrayBuffer.
- DECISION: the canvas fills the page, and the app fills the canvas through the same `views::lay` as `../egui`, whose NOTES say how.
