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
- The build is 9.5 MB: a 9.4 MB wasm (two embedded Mail Sans faces, about 355 KB each) and a 103 KB JS loader. It is uncompressed; server.mjs serves it gzip.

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
  - A canvas sees no system fonts. Slint embeds the faces `ui/web.slint` imports: one face, "Mail Sans", Regular and Bold (`fonts/MailSans-*.ttf`, about 355 KB each), and `web.rs` names it.
  - Slint on the web draws a `Text` in the one family it names and falls back to no other embedded face. Probed in this build: naming Noto Sans CJK JP drew Arabic and emoji as boxes; a comma list (`"Noto Sans CJK JP, Noto Sans Arabic, Noto Emoji"`) named no face at all, so Latin came from Slint's default and Arabic and kanji drew blank. A line mixes scripts (an Arabic name, "☕ Budget review"), so every glyph has to be in one face.
  - Mail Sans is three subsets merged (`tools/fonts.mjs` cuts them with harfbuzz, `tools/merge-fonts.py` merges them with fontTools): Noto Sans CJK JP (Latin, kana, kanji), Noto Sans Arabic (with its contextual forms) and Noto Emoji (monochrome). The subset input is the small and large stores' text (`tools/corpus-text.py`), the Japanese catalogue, `ui/*.slint` and `src/*.rs`, where the Japanese date formats (`11月16日`) are written. `fonts/README.md` has the commands.
- **Drafts.** The web has no drafts folder (`Platform::drafts_dir` is `None`). A saved draft goes into the store's Drafts folder, in memory, and is lost on reload.
- **Remote images.** `http://localhost:8737/remote/<name>` is fetched as `store/remote/<name>`, next to the page (SPEC §1), after Load images.
- **Attachment thumbnails** decode one per turn of the event loop (`Timer::single_shot`) instead of on a thread.
- **Open and save.**
  - Save is a download: a Blob URL and a clicked `<a download>`.
  - Open opens the Blob in a new tab.
  - Links open in a new tab with `noopener`.

## The session (SPEC §9, large store)

`node harness/web/session.mjs --url http://127.0.0.1:8885/ --browser chromium --repeat 1 --canvas --name slint-wasm`, served by `server.mjs builds/slint-wasm 8885 --store $S/review3/corpus-large`, in SwiftShader, after the merged font and the highlight marks. The machine's load average was 90–114, so times are slow against an idle machine.
- All 28 steps ran, and the exit code was 0.
- First contentful paint 6 144 ms; the first frame that answers a click 6 111 ms. Most of that is parsing 12 000 messages on one thread.
- Idle CPU 0.12 %, PSS 324 MiB.
- 3.92 MB transferred over 19 requests at startup, plus the 75.5 MB store.
- Steps answer in 1–273 ms. Opening the heavy HTML message is the slowest (273 ms); the search step answers in 70 ms and settles in 2.6 s, because every key scans the store.
- Wheel scrolling: p95 frame interval 33.3 ms.
- The one console line, "Using exceptions for control flow, don't mind me", is winit's web backend saying it is not an error.

## Code measures

`SLINT_LSP=<a wrapper: slint-lsp 1.19.1 reads no stdin from `-`, so `format -` runs as `format /dev/stdin`>` PRETTIER=<prettier 3.6.2> `python3 harness/code-measures.py slint-wasm`: 30 871 tokens, 138 623 chars, 31 743 gzip bytes, 10 files (`code-measures.json`; 30 389 / 136 824 / 31 336 before the window filled). slint-lsp 1.19.1 was installed with `cargo install slint-lsp --locked --version 1.19.1`.

## What is missing from SPEC

- Everything listed in `slint/NOTES.md` (table layout, no system reduced-motion setting).
- Emoji draw in one colour, the text's: the colour emoji face's bitmaps do not survive subsetting (`fonts/README.md`).
- Drafts do not outlive the page.

## DECISIONs

- DECISION: the canvas fills the page (`index.html` is 100 % already) and the window inside it fills the canvas: the same `ui/main.slint` as `../slint`, whose NOTES say how. A canvas window opens at the root's preferred size and nothing outside it resizes it, so `src/web.rs` gives the window the page's inner size and follows the page's `resize` event, as a desktop window follows the frame the user drags.
- DECISION: the web build is the native crate with `desktop` off. It has its own entry point (`web.rs`) and root (`ui/web.slint`), and no other web-only code.
- DECISION: the store is loaded inside Slint's event loop (`spawn_local`), and the loop runs until quit. Showing the window before the loop runs leaves the canvas blank.
- DECISION: drafts are kept in memory. The browser has no folder to write them to.
- DECISION: the fonts are one merged face embedded in the wasm, cut to the corpus, the catalogue and the sources' strings: Slint on the web falls back to no other family, so a family stack cannot work.
- DECISION: emoji come from monochrome Noto Emoji (the `epaint_default_fonts` 0.37.0 crate's copy, OFL): harfbuzz's subsetter keeps no CBDT bitmaps, so a Noto Color Emoji subset has no glyphs.
- DECISION: the merge uses fontTools 4.66 from the machine's uv cache (`PYTHONPATH`), nothing downloaded; the merged faces are committed, so a build needs neither.
- DECISION: thumbnails decode on timers, one per event-loop turn, because the page has one thread.
- All of `slint/NOTES.md`'s DECISIONs hold here too.
