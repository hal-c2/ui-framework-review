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
- `index.html` has a second `rel="rust"` link (FAIRNESS B11, a change to the build): the `store-worker` binary as trunk's worker target (`data-bin="store-worker" data-type="worker" data-cargo-features="web-worker"`), with its loader `web/store-worker_loader.js` copied beside it (`rel="copy-file"`), and the app's link names its binary (`data-bin="mail-egui"`), since the crate now has two. The same `trunk build` builds both, and the dist gains `store-worker.js` and `store-worker_bg.wasm` (trunk names a worker's files without a hash) and the loader. The binary needs the `web-worker` feature, so native builds never see it.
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
- **Store (FAIRNESS B11): a web worker reads it.**
  - `src/bin/store-worker.rs`, a dedicated worker built by trunk's worker target, fetches `store/{Inbox,Sent,Archive,Drafts}.mbox` and `store/flags.json` with `ehttp::fetch_async` (the browser's `fetch`, awaited).
  - It runs `Store::open_mbox`, which splits each mbox with mail-parser's mbox iterator (`mail_parser::mailbox::mbox::MessageIterator`) and parses and indexes every message. Message k of `Inbox.mbox` becomes `Inbox/{k:05}.eml`.
  - It posts the store without its bytes (`mail::wire`, bincode) and one buffer holding every message's bytes, both transferred, so nothing is copied between the threads. The page (`platform::load`) decodes the index and parses nothing; each message is a range of that buffer, since there is no file to read again.
  - The first frames show the empty store meanwhile, as before.
- **Attachments decode on Open and Save (FAIRNESS B11).** An opened message keeps each attachment's part id and the message's bytes; `Attachment::data` decodes the part when Open, Save or the preview asks. The size is `decoded_len`, counted without decoding. Images are decoded at open, for their thumbnails. The native build shares this code.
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

## The store worker (FAIRNESS B11), spot checks

Off-screen, headless Chromium with SwiftShader, large store, `harness/web/session.mjs`'s startup measure (input ready = the first row opens), this build against the one before the worker, alternating. These are spot checks on a loaded machine, not the published numbers:
- load 96: input ready 5914 ms before, 7718 ms with the worker; first contentful paint 672 and 792 ms.
- load 109 and 115: 15217 and 8661 ms; fcp 3088 and 1156 ms.
- load 110 and 158: 19985 and 11961 ms; fcp 2584 and 2604 ms.
- Where the time goes (one pair, load 148–153: before, the page finished parsing at 18214 ms and was ready at 23668 ms; with the worker, it started at 1349 ms, posted its 9.58 MB index and 112.8 MB of messages at 10611 ms, and the page was ready at 13769 ms). A CPU profile of the page from the worker's message to input ready (load 117, 6757 ms sampled): 5403 ms idle, 553 ms in the program, no parse.
- What it costs: the worker's own wasm and its loader. The session moves 3.56 MB over 11 requests before the store, against 3.24 MB over 8.

Input ready moves with the load at least as much as with the build, so these runs do not say whether it is faster; the lead's re-measure decides that. What they do show is that the main thread no longer parses the store.

## Idle CPU (FAIRNESS B15)

The review measured 3.11 % and 3.59 % idle CPU where the DOM entries measured 0.00 %. Profiled off-screen before deciding (`harness/web/idle-probe.mjs`'s states and CPU measure, 20 s after load, with counts of the page's `requestAnimationFrame` callbacks, timers and WebGL `clear()` calls over 8 s; headless Chromium, SwiftShader, large store; load average 64–73, a spot check, not the published number):
- nothing focused: 3.7–4.0 % CPU, 506–516 rAF callbacks, 0 timers, 0 WebGL clears;
- the search field focused: about 20 %, 14 clears (the caret blink).

With nothing focused the app paints nothing, yet about 64 animation frames a second run. eframe 0.37.0's web runner always asks for the next one (`src/web/events.rs:17-27`, `paint_and_schedule`: "It will only paint if needed, but will always call `request_animation_frame` immediately"). The entry requests no repaint of its own, so the cost is eframe's: written up as a draft for upstream, not changed here.

## The session (SPEC §9, large store)

The numbers below predate the store worker (FAIRNESS B11).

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
- DECISION: no `--isolate`: the build uses no SharedArrayBuffer; the store worker shares nothing, it transfers its buffers.
- DECISION: the store worker is a plain `web_sys::Worker` started on trunk's worker target, as trunk's own worker example does, not gloo-worker: gloo-worker's codecs serialise into a copy and cannot transfer a buffer, and the messages are 113 MB on the large store.
- DECISION: the worker's loader is our own file, trunk's loader shim (`importScripts` then `wasm_bindgen(…)`) plus a `catch` that rethrows outside the promise. The shim drops the promise, so a failed load of the worker's wasm fired no `error` event on the page and the page waited for a store forever. Rethrown, it fires one, and the page runs on an empty store whose list says "Could not read the mail" (メールを読めませんでした), so drafts and settings still work.
- DECISION: the worker sends one buffer of all the messages' bytes, not ranges of the mboxes: mail-parser's mbox iterator unescapes `>From ` lines, so a message's bytes are not a range of its mbox.
- DECISION: images are still decoded when their message opens, for their thumbnails; every other attachment waits for Open or Save.
- DECISION: the idle CPU stays: it is eframe's always-armed animation frame (FAIRNESS B15, above), and the entry has no repaint to remove.
- DECISION: the canvas fills the page, and the app fills the canvas through the same `views::lay` as `../egui`, whose NOTES say how.
