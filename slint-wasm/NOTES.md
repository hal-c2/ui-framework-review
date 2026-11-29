# Mail in Slint (web)

This entry has no source of its own. It is the `slint` entry's crate, built for `wasm32` by
trunk, and drawn by Slint into one WebGL canvas.

The two entries share a codebase:
- shared: `src/lib.rs`, `app.rs`, `store.rs`, `html.rs` and `ui/{main,parts,theme}.slint`;
- web only: `src/web.rs` (the entry point) and `ui/web.slint` (the root, with the embedded fonts), plus `index.html`;
- native only: `src/main.rs`, `src/native.rs` and `ui/app.slint`.

Everything about MIME, HTML, the sanitiser, search, i18n, virtualisation, motion and
accessibility is in `slint/NOTES.md`, and holds here too. This file covers only what the
browser changes. `code.json` here names exactly what the wasm build compiles.

## Versions

- Slint 1.19.1, femtovg on WebGL, winit's web backend. The `fluent` style is used.
- trunk, with wasm-bindgen and `wasm-opt -O3`. `rustc --version` and `trunk --version` are in the build log.
- Rust 1.98.1.
- The other crates are those in `slint/NOTES.md`. `mail-builder` runs without default features: its hostname lookup has no wasm build.
- The build is 9.4 MB: a 9.3 MB wasm and a 103 KB JS loader. It is uncompressed; server.mjs serves it gzip.

## Build and run

```sh
cd slint
CARGO_TARGET_DIR=$S/fix-targets/review-3/slint-wasm CAPPED_MIN_FREE_G=90 $S/bin/capped \
  mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; trunk build --release --public-url ./ --dist <dist>'
node harness/web/server.mjs builds/slint-wasm 8880 --store $S/review3/corpus-large
```

- `index.html` builds the library with `data-cargo-no-default-features`. The `mail` binary needs the `desktop` feature, so trunk builds the library alone.
- The page loads from `./`, so it runs under any sub-path.
- It needs `--canvas` in `session.mjs`: nothing in the document changes when the UI does.
- It does not need `--isolate`: it uses one thread.

## What the browser changes

- **The store.**
  - `web.rs` fetches `store/{Inbox,Sent,Drafts,Archive}.mbox` and `store/flags.json` (SPEC §1).
  - `Store::from_mboxes` splits each mbox (`split_mbox`, `unescape_mboxrd`) and numbers the messages in the `.eml` files' order.
  - The rest of the store is the native one. Search agrees on 28/28 cases on the small set and 28/28 on the large set, through the mbox loader too (`tests/search.rs`).
- **The loader runs in Slint's event loop.**
  - `show()` draws nothing until the loop spins. So the fetches run in `slint::spawn_local`, and the window is built and shown when they finish.
  - The loop has no window to keep it alive until then, so it runs with `run_event_loop_until_quit`.
  - An earlier build that built the window before the loop ran drew a blank canvas.
- **Parsing.** The browser has one thread, so the store's `parallel_map` runs on that one.
- **Fonts.**
  - A canvas sees no system fonts. Slint embeds the faces `ui/web.slint` imports.
  - These are subsets of Noto Sans JP and Noto Sans Arabic, regular and bold, cut to the characters the corpus and the catalogues use (`tools/corpus-text.py`, `tools/arabic-font.mjs`, `fonts/README.md`).
  - Emoji have no face, so they do not show.
  - **Bug: Arabic shows as boxes.** The page names one family (`Noto Sans CJK JP`), and Slint on the web does not fall back from it to the embedded Arabic face. So Arabic senders, subjects and bodies draw as missing glyphs. The shots show it (`inbox-light.png`).
  - **Bug: 月 is missing.** The Japanese dates (`11月16日`) are formatted in `src/app.rs`, which was not in the subset's input, so 月 draws as a box (`settings-ja-light.png`).
  - The fix to try for both: add `src/app.rs` to the subset input, and name a family stack (`"Noto Sans CJK JP, Noto Sans Arabic"`) or merge the Arabic glyphs into the CJK subset. Neither has been built: capped refused the build because the data drive was under its 90G floor (exit 75).
- **Drafts.** The web has no drafts folder (`Platform::drafts_dir` is `None`). A saved draft goes into the store's Drafts folder, in memory, and is lost on reload.
- **Remote images.** `http://localhost:8737/remote/<name>` is fetched as `store/remote/<name>`, next to the page (SPEC §1), after Load images.
- **Attachment thumbnails** decode one per turn of the event loop (`Timer::single_shot`) instead of on a thread.
- **Open and save.**
  - Save is a download: a Blob URL and a clicked `<a download>`.
  - Open opens the Blob in a new tab.
  - Links open in a new tab with `noopener`.

## The session (SPEC §9, large store)

`node harness/web/session.mjs --url http://127.0.0.1:8880/ --browser chromium --repeat 1 --canvas --name slint-wasm`, served by `server.mjs builds/slint-wasm 8880 --store $S/review3/corpus-large`, in SwiftShader.
- All 28 steps ran, and the exit code was 0.
- First contentful paint 4 564 ms; the first frame that answers a click 4 555 ms. Most of that is parsing 12 000 messages on one thread.
- Idle CPU 0.12 %, PSS 362 MiB.
- 3.98 MB transferred over 19 requests at startup, plus the 75.5 MB store.
- Steps answer in 7–163 ms. Opening the first row is the slowest (163 ms); the search step answers in 96 ms and settles in 2.5 s, because every key scans the store.
- The one console line, "Using exceptions for control flow, don't mind me", is winit's web backend saying it is not an error.

## Code measures

`SLINT_LSP=<a wrapper: slint-lsp 1.19.1 reads no stdin from `-`, so `format -` runs as `format /dev/stdin`>` PRETTIER=<prettier 3.6.2> `python3 harness/code-measures.py slint-wasm`: 30 328 tokens, 136 610 chars, 31 285 gzip bytes, 10 files (`code-measures.json`). slint-lsp 1.19.1 was installed with `cargo install slint-lsp --locked --version 1.19.1`.

## What is missing from SPEC

- Everything listed in `slint/NOTES.md` (table layout, clipped marked rows, no system reduced-motion setting).
- Arabic text and the 月 of Japanese dates draw as boxes (see Fonts above).
- Emoji do not render: the embedded fonts have none.
- Drafts do not outlive the page.

## DECISIONs

- DECISION: the web build is the native crate with `desktop` off. It has its own entry point (`web.rs`) and root (`ui/web.slint`), and no other web-only code.
- DECISION: the store is loaded inside Slint's event loop (`spawn_local`), and the loop runs until quit. Showing the window before the loop runs leaves the canvas blank.
- DECISION: drafts are kept in memory. The browser has no folder to write them to.
- DECISION: the fonts are subsets embedded in the wasm, cut to the corpus and the catalogues. Emoji are left out, to keep the build small.
- DECISION: thumbnails decode on timers, one per event-loop turn, because the page has one thread.
- All of `slint/NOTES.md`'s DECISIONs hold here too.
