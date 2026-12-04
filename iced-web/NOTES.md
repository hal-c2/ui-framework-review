# Mail in Iced (web)

> **Status: built and run** (2026-11-29, rustc 1.98.1, trunk 0.22.2). The dist is in `builds/iced-web/` (13 MB: an 11.9 MB wasm, 145 KB of JS, and the store worker's 0.85 MB wasm and 24 KB of JS since FAIRNESS B11). The scripted session ran to the end in Chromium on a canvas, and the pictures were taken in light and dark. Accessibility is the gap, as native: the canvas exposes no rows (`a11y_rows` 0).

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

- `index.html` has a second `rel="rust"` link (FAIRNESS B11, a change to the build): the `store-worker` binary as trunk's worker target (`data-bin="store-worker" data-type="worker" data-cargo-features="web-worker"`), with its loader `web/store-worker_loader.js` copied beside it (`rel="copy-file"`), and the app's link names its binary (`data-bin="mail-iced"`), since the crate now has two. The same `trunk build` builds both, and the dist gains `store-worker.js` and `store-worker_bg.wasm` (trunk names a worker's files without a hash) and the loader. The binary needs the `web-worker` feature, so native builds never see it.
- **Harness entry:** `iced-web/apps.json`: dist `{repo}/builds/iced-web`, `--canvas`, no `--isolate`. `harness/web/run.sh` already lists iced-web among its canvas entries.
- The page loads everything from `./`, so the dist works from any path.

## What differs from native

- **Renderer:** iced's wgpu on WebGL2 (the `webgl` feature). Iced replaces the page's `<div id="iced">` with its canvas.
- **Store (FAIRNESS B11): a web worker reads it.**
  - `src/bin/store-worker.rs`, a dedicated worker built by trunk's worker target, fetches `store/{Inbox,Sent,Archive,Drafts}.mbox` and `store/flags.json` with `ehttp::fetch_async` (the browser's `fetch`, awaited).
  - It runs `Store::open_mbox`, which splits each mbox with mail-parser's mbox iterator (`mail_parser::mailbox::mbox::MessageIterator`) and parses and indexes every message. Message k of `Inbox.mbox` becomes `Inbox/{k:05}.eml`.
  - It posts the store without its bytes (`mail::wire`, bincode) and one buffer holding every message's bytes, both transferred, so nothing is copied between the threads. The page (`platform::load`) decodes the index and parses nothing; each message is a range of that buffer, since there is no file to read again.
  - `Task::future(platform::load())` awaits it, so the window and the empty list show first.
- **Attachments decode on Open and Save (FAIRNESS B11).** An opened message keeps each attachment's part id and the message's bytes; `Attachment::data` decodes the part when Open, Save or the preview asks. The size is `decoded_len`, counted without decoding. Images are decoded at open, for their thumbnails. The native build shares this code.
- **Fonts:** a canvas has no system fonts. The seven Noto subsets in `iced/web/fonts/` (made by `egui/web/make-fonts.mjs`) are embedded with `.font(include_bytes!)`. Since FAIRNESS B28 they include Noto Sans Italic and Noto Sans Mono (`make-fonts.mjs --italic-mono`, cut to the same characters), so italic spans draw in the italic face and code spans in `Noto Sans Mono`, the family cosmic-text maps `Font::MONOSPACE` to.
- **Remote images:** fetched from `store/remote/<name>` beside the page.
- **Attachments:** Save is a download through a Blob URL, and Open is a new tab.
- **Drafts:** they stay in memory.
- **Reduce motion:** it starts from `prefers-reduced-motion`.
- **RTL:** the same as native: a right-to-left line is shrunk and placed at the right (`view::to_end`), since `align_x(Right)` double-offsets it in Iced 0.14. The `rtl` picture shows the Arabic thread at the right.
- **The same picture as native:** the same widgets in the canvas, with no iframe or DOM overlay.

## The store worker (FAIRNESS B11), spot checks

Off-screen, headless Chromium with SwiftShader, large store, `harness/web/session.mjs`'s startup measure (input ready = the first row opens), this build against the one before the worker, alternating. These are spot checks on a loaded machine, not the published numbers:
- load 95: input ready 8309 ms before, 7723 ms with the worker; fcp 2124 and 1580 ms.
- load 89: 6735 and 10753 ms; fcp 1332 and 1136 ms.
- load 112: 9316 and 13993 ms; fcp 1972 and 1980 ms.
- Where the time goes (one pair, load 149–165: before, the page finished parsing at 19516 ms and was ready at 24085 ms; with the worker, it started at 4126 ms, posted at 8294 ms, and the page was ready at 9002 ms).
- What it costs: the worker's own wasm and its loader. The session moves 4.71 MB over 6 requests before the store, against 4.31 MB over 3.

Input ready moves with the load at least as much as with the build, so these runs do not say whether it is faster; the lead's re-measure decides that. What they do show is that the main thread no longer parses the store.

## The session

The numbers below predate the store worker (FAIRNESS B11).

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
- Tables keep no layout, as native.

## DECISIONs

- DECISION: one crate with `iced`; this entry keeps only notes, its code list and excerpts.
- DECISION: the old `builds/iced-web/` dist was removed, since it showed round 2's app, not the mail reader.
- DECISION: fonts are embedded in the wasm, since iced loads fonts before the first frame.
- DECISION: the store worker is a plain `web_sys::Worker` started on trunk's worker target, as trunk's own worker example does, not gloo-worker: gloo-worker's codecs serialise into a copy and cannot transfer a buffer, and the messages are 113 MB on the large store.
- DECISION: the worker's loader is our own file, trunk's loader shim (`importScripts` then `wasm_bindgen(…)`) plus a `catch` that rethrows outside the promise. The shim drops the promise, so a failed load of the worker's wasm fired no `error` event on the page and the page waited for a store forever. Rethrown, it fires one, and the page runs on an empty store whose list says "Could not read the mail" (メールを読めませんでした), so drafts and settings still work.
- DECISION: the worker sends one buffer of all the messages' bytes, not ranges of the mboxes: mail-parser's mbox iterator unescapes `>From ` lines, so a message's bytes are not a range of its mbox.
- DECISION: images are still decoded when their message opens, for their thumbnails; every other attachment waits for Open or Save.
- DECISION: the italic and monospace faces are subsets like the others (`make-fonts.mjs --italic-mono`), about 87 KB and 70 KB, not whole faces.
