# Mail in Slint (web)

This entry has no source of its own. It is the `slint` entry's crate, built for `wasm32` by
trunk, and drawn by Slint into one WebGL canvas.

The two entries share a codebase:
- shared: `src/lib.rs`, `app.rs`, `store.rs`, `html.rs` and `ui/{main,parts,theme}.slint`;
- web only: `src/web.rs` (the entry point), `src/bin/store-worker.rs` (the store worker) and `ui/web.slint` (the root, with the embedded fonts), plus `index.html`;
- native only: `src/main.rs`, `src/native.rs` and `ui/app.slint`.

Everything about MIME, HTML, the sanitiser, search, i18n, virtualisation, motion and
accessibility is in `slint/NOTES.md`, and holds here too. This file covers only what the
browser changes. `code.json` here names exactly what the wasm build compiles.

## Versions

- Slint 1.19.1, femtovg on WebGL, winit's web backend. The `fluent` style is used.
- trunk, with wasm-bindgen and `wasm-opt -O3`. `rustc --version` and `trunk --version` are in the build log.
- Rust 1.98.1.
- The other crates are those in `slint/NOTES.md`. `mail-builder` runs without default features: its hostname lookup has no wasm build.
- The build is 11.4 MB: a 9.4 MB wasm (two embedded Mail Sans faces, about 355 KB each), a 106 KB JS loader, and since FAIRNESS B11 the store worker's 1.9 MB wasm and 19 KB of JS (its stream reading added 4 KB of wasm and 2 KB of JS in review; the timer that signals a channel instead of a promise added 1.3 KB of wasm and took 0.3 KB of JS away). It is uncompressed; server.mjs serves it gzip.

## Build and run

```sh
cd slint
CARGO_TARGET_DIR=$S/fix-targets/review-3/slint-wasm CAPPED_MIN_FREE_G=90 $S/bin/capped \
  mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; trunk build --release --public-url ./ --dist <dist>'
node harness/web/server.mjs builds/slint-wasm 8880 --store $S/review3/corpus-large
```

- `index.html` builds the library with `data-cargo-no-default-features`. The `mail` binary needs the `desktop` feature, so trunk builds the library alone.
- `index.html` has a second `rel="rust"` link (FAIRNESS B11, a change to the build): the `store-worker` binary as trunk's worker target (`data-bin="store-worker" data-type="worker" data-cargo-features="web-worker"`), with its loader `web/store-worker_loader.js` copied beside it (`rel="copy-file"`). The same `trunk build` builds both, and the dist gains `store-worker.js` and `store-worker_bg.wasm` (trunk names a worker's files without a hash) and the loader. The binary needs the `web-worker` feature, so native builds never see it.
- The page loads from `./`, so it runs under any sub-path.
- It needs `--canvas` in `session.mjs`: nothing in the document changes when the UI does.
- It does not need `--isolate`: it uses one thread.

## What the browser changes

- **The store is read in a web worker (FAIRNESS B11).**
  - `src/bin/store-worker.rs`, a dedicated worker built by trunk's worker target, fetches `store/{Inbox,Sent,Archive,Drafts}.mbox` and `store/flags.json` (SPEC §1) with the browser's `fetch`, awaited, deciding on the status before reading a body. The first mbox that fails fails the store at once (`try_join_all`); `flags.json` may fail, and may not hold the store back: it races the mboxes, and once they are in it gets 5 s more (`FLAGS_GRACE_MS`, headers and body) before the store goes without flags and the worker says so on the console. Each file is read as a stream, and a read that waits 30 s for its next bytes (`STALL_MS`: the response, then each part of the body) fails and is aborted, so a required mbox whose server stops sending fails the store as a 404 does; a body that keeps moving is read however long it takes. Each wait races a timer on the worker's own `setTimeout` whose callback sends on a Rust channel; a wait the read wins clears the timer and drops the callback, so nothing is kept per body part (8e2bde0 waited on a JS promise for its timer, and wasm-bindgen's `JsFuture` keeps its two callbacks until its promise settles, which a cleared timer's never does: two per read and per response, for the life of the worker; PR #20 review). DECISION: 30 s, not flags.json's 5 s: firing here fails the whole store rather than dropping optional flags, and an honest server is quiet for seconds at a time (server.mjs gzips each mbox on its first request in one synchronous call, 1.7 s for the large store's three big mboxes at load 19; TCP retransmission backs off 1 + 2 + 4 + 8 s).
  - It runs `Store::from_mboxes`, which splits each mbox (`split_mbox`, `unescape_mboxrd`) and numbers the messages in the `.eml` files' order, and parses and indexes them. It takes `store.rs` by `#[path]`, not through the library, whose `web.rs` starts the app.
  - It posts the store without its message bytes (`store::wire`, bincode) and the four mboxes, all as transferred buffers, so nothing is copied between the threads. The page decodes the index and parses none of the store's mail; each message stays a range of its folder's mbox, as before. The one mail the page parses is the drafts kept in its localStorage (below), once, after the store arrives: Web Storage is not exposed to workers, so the worker cannot read them, and each is a short text-only message the composer wrote (`app::draft`), parsed as Save draft parses one, with one vocabulary merge and one rethread for all of them (`Store::add_drafts`). A fresh profile, as each harness run has, keeps none (PR #20 review: these notes used to say the page parses nothing).
  - The rest of the store is the native one. Search agrees on 28/28 cases on the small set and 28/28 on the large set, through the mbox loader too (`tests/search.rs`).
  - A store it could not read is not an empty one. `slint/load-check.mjs` serves this dist seven times: with `Inbox.mbox` answering 404, with four empty mboxes, with `flags.json` never answering, with `flags.json` sending its headers and never its body, with `Inbox.mbox` never answering, with `Inbox.mbox` sending its 200 and half its body and then nothing, and with a one-message `Inbox.mbox` sent in nine slices 5 s apart, 40 s in all. Each run starts with a kept draft in `localStorage`, which the page adds to Drafts only once it has put the worker's store in place, so the check first clicks Drafts and waits to read that draft's subject: delivery to the page is not enough. Then it clicks Inbox and reads the canvas with tesseract: the 404 and the two stalled Inboxes must say "Could not read the mail", the slow Inbox its message's subject, the others "No conversations match". The cases where the worker must outwait the stall window or the slices get 90 s to answer, the others 30 s. It fails a worker that never answers and a page that never applies the answer. It also serves the worker's script with a probe before it, which counts the worker's body reads and the wasm-bindgen callbacks it has registered for finalization and not yet unregistered or seen finalized, a second after the worker posts: between its first store request and its answer that count may grow by the case's own allowance, however many parts it read: two in the two `flags.json` cases (the callbacks of that one request, still pending when the worker goes without flags), none in every other case, the stalled Inboxes included, whose request the worker aborts (PR #20 review: a shared allowance of two let a build whose `AbortController.abort()` does nothing pass them). On 8e2bde0's build every case fails it, and the count grows with the reads: 10 callbacks kept on the 404 after 0 body reads, 20 on the empty store after 4, 36 on the slow Inbox after 13; this build keeps 0, or 2 with a `flags.json` held open. A case name that names no case is refused, exit 2 with the list of cases, before the browser starts (PR #20 review: a typo used to run nothing and exit 0). In the two `flags.json` cases the proxy must also have received the worker's `flags.json` request and still be holding it, unanswered, when the worker answers, so a worker that skips the request, or gets its answer from anywhere but the server, fails them. The same holds for `Inbox.mbox` in its two stalled cases, and there the worker must also have closed that request before its answer is forwarded (the probe holds the answer until the proxy has its counts, so a close the proxy has seen by then is the worker's own abort, not the page ending the worker); the slow Inbox must have been sent whole, over more than the 30 s window, before the worker answers. On 3441d60's build, which read each body with `array_buffer()`, both stalled cases fail with a worker that never answers. The page is opened at device scale factor 1: at 2 this build draws at twice its size, cropped, while its input stays at 1, so tesseract's word boxes do not land where a click goes. Run off-screen from the repository root: `node slint/load-check.mjs` (Chromium inside `unshare -rn`, lo up; needs tesseract with English data).
- **The window shows first.**
  - `show()` draws nothing until the loop spins. So the window is built in `slint::spawn_local`, once the loop is up, over an empty store, and shown; the worker's store replaces it (`app::set_store`), as the native build's thread does. What was selected, open or being answered on the empty store (a draft saved before the worker answered: localStorage keeps it, so it is in the worker's store too, at another index and in another conversation) is found again there by its Message-ID, its conversation and earlier messages taken from the new store, and is let go when the new store lacks it. That change to the state (`swap_store`) is tested without a window over worker stores where each old index is another message (`slint/tests/unit/swap_store.rs`, the app module's own tests; PR #20 review).
  - The loop has no window to keep it alive until then, so it runs with `run_event_loop_until_quit`.
  - An earlier build that built the window before the loop ran drew a blank canvas.
- **Parsing.** The worker has one thread, so the store's `parallel_map` runs on that one.
- **Attachments decode on Open and Save (FAIRNESS B11).** Opening a message keeps each attachment's part id and the message's bytes; `Attachment::data` decodes the part when Open, Save or the preview asks. The card's size is counted without decoding (`decoded_size`: base64 by the rules of mail-parser's tolerant decoder, since its own `decoded_len` decodes a part with one stray byte, a `!` say, in a new buffer just to measure it; PR #20 review). `slint/tests/open_encoded.rs` opens a message with a 768 KiB base64 attachment carrying one `!`, and a 256 KiB PDF labelled `application/octet-stream` that an HTML `<img>` shows by its Content-ID behind 1 MiB runs that decode to little or nothing (spaces, CRLFs or stray bytes in base64, a padded soft break, soft breaks or bare CRs in quoted-printable), and fails if opening any of them allocates 64 KiB or more: such a part is sniffed from 16 bytes decoded into a fixed buffer (PR #20 review; on 77e2e5a they allocated 794 927 bytes for each base64 run and about 2.92 MB for each quoted-printable one). Images are decoded at open, for their thumbnails. The native build shares this code.
- **Fonts.**
  - A canvas sees no system fonts. Slint embeds the faces `ui/web.slint` imports: one face, "Mail Sans", Regular and Bold (`fonts/MailSans-*.ttf`, about 355 KB each), and `web.rs` names it.
  - Slint on the web draws a `Text` in the one family it names and falls back to no other embedded face. Probed in this build: naming Noto Sans CJK JP drew Arabic and emoji as boxes; a comma list (`"Noto Sans CJK JP, Noto Sans Arabic, Noto Emoji"`) named no face at all, so Latin came from Slint's default and Arabic and kanji drew blank. A line mixes scripts (an Arabic name, "☕ Budget review"), so every glyph has to be in one face.
  - Mail Sans is three subsets merged (`tools/fonts.mjs` cuts them with harfbuzz, `tools/merge-fonts.py` merges them with fontTools): Noto Sans CJK JP (Latin, kana, kanji), Noto Sans Arabic (with its contextual forms) and Noto Emoji (monochrome). The subset input is the small and large stores' text (`tools/corpus-text.py`), the Japanese catalogue, `ui/*.slint` and `src/*.rs`, where the Japanese date formats (`11月16日`) are written. `fonts/README.md` has the commands.
- **Drafts (FAIRNESS B12).** The web has no drafts folder (`Platform::drafts_dir` is `None`). A saved draft goes into the store's Drafts folder in memory, as SPEC §1 says, and `web::keep_draft` also keeps it in the page's localStorage under `mail-draft:<id>`. The id (`web::draft_id`) is the time in fixed-width hex and 64 random bits, and the draft's Message-ID carries it too: tabs of one page share its localStorage, and two of them can count to the same file number, so the number alone would let one tab's draft replace the other's. At start, the kept drafts are added to the Drafts folder after the store arrives, in the order of their ids (the time in ms, then the random bits: drafts kept in one millisecond, or across a clock step back, are not restored in save order; SPEC asks for no order), numbered after the store's own, so a reload keeps them. They are added in one pass (`Store::add_drafts`): their new words join the vocabulary and every message's ids move once, and the conversations are rebuilt once, however many drafts there are (`tests/drafts.rs`).
  - If localStorage refuses the draft (none, full, blocked), Save draft keeps nothing and the composer stays open with "Could not save the draft" under the body, so the user can try again or copy the text out. The native build is unchanged: it still writes the file and keeps the draft in memory if the write fails. A fresh browser profile, as each harness run has, starts with none, so a run never sees an earlier run's draft.
- **Remote images.** `http://localhost:8737/remote/<name>` is fetched as `store/remote/<name>`, next to the page (SPEC §1), after Load images.
- **Attachment thumbnails** decode one per turn of the event loop (`Timer::single_shot`) instead of on a thread.
- **Open and save.**
  - Save is a download: a Blob URL and a clicked `<a download>`.
  - Open opens the Blob in a new tab.
  - Links open in a new tab with `noopener`.

## The store worker (FAIRNESS B11), spot checks

Off-screen, headless Chromium with SwiftShader, large store, `harness/web/session.mjs`'s startup measure (input ready = the first row opens), this build against the one before the worker, alternating. These are spot checks on a loaded machine, not the published numbers:
- load 100 and 99: first contentful paint 8812 ms before, 1056 ms with the worker; input ready 8840 and 6390 ms.
- load 96 and 93: fcp 7032 and 2268 ms; ready 7666 and 8714 ms.
- load 115: fcp 7428 and 2504 ms; ready 8189 and 8395 ms.
- Where the time goes (one pair, load 138–145): before, the page finished reading and parsing the store at 5003 ms and first painted at 8568 ms, since the window was built after the store; with the worker, the window paints at 2776 ms, the worker starts at 855 ms and posts its 9.09 MB index and the 113 MB of mboxes at 9351 ms, and the page is ready at 12341 ms. A CPU profile of the page from the worker's message to input ready (load 114, 6667 ms sampled): 5145 ms idle, 506 ms in the program, no parse (a fresh profile keeps no drafts).
- What it costs: the worker's own wasm and its loader. The session moves 4.64 MB over 22 requests before the store, against 3.92 MB over 19.

The window now paints several seconds sooner. Input ready moves with the load at least as much as with the build, so these runs do not say whether it is faster; the lead's re-measure decides that.

## The session (SPEC §9, large store)

The numbers below predate the store worker and the drafts in localStorage.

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

## DECISIONs

- DECISION: the canvas fills the page (`index.html` is 100 % already) and the window inside it fills the canvas: the same `ui/main.slint` as `../slint`, whose NOTES say how. A canvas window opens at the root's preferred size and nothing outside it resizes it, so `src/web.rs` gives the window the page's inner size and follows the page's `resize` event, as a desktop window follows the frame the user drags.
- DECISION: the web build is the native crate with `desktop` off. It has its own entry point (`web.rs`) and root (`ui/web.slint`), and no other web-only code.
- DECISION: the window is built inside Slint's event loop (`spawn_local`), and the loop runs until quit. Showing the window before the loop runs leaves the canvas blank.
- DECISION: the store worker is a plain `web_sys::Worker` started on trunk's worker target, as trunk's own worker example does, not gloo-worker: gloo-worker's codecs serialise into a copy and cannot transfer a buffer, and the four mboxes are 113 MB on the large store.
- DECISION: the worker's loader is our own file, trunk's loader shim (`importScripts` then `wasm_bindgen(…)`) plus a `catch` that rethrows outside the promise. The shim drops the promise, so a failed load of the worker's wasm fired no `error` event on the page and the page waited for a store forever. Rethrown, it fires one, and the page falls back to an empty store whose list says "Could not read the mail" (`load-failed`), rather than an empty mailbox's "No conversations match".
- DECISION: the worker sends the mboxes back rather than a copy of each message, since a message is a range of its mbox (`Source::Mbox`) and is unescaped only when read.
- DECISION: drafts are kept in memory and in localStorage (FAIRNESS B12), keyed by an id of their own (time and random bits), not their file number, which two tabs can both pick. localStorage holds strings, so a draft is kept as its UTF-8 text, which is what `draft()` writes.
- DECISION: the fonts are one merged face embedded in the wasm, cut to the corpus, the catalogue and the sources' strings: Slint on the web falls back to no other family, so a family stack cannot work.
- DECISION: emoji come from monochrome Noto Emoji (the `epaint_default_fonts` 0.37.0 crate's copy, OFL): harfbuzz's subsetter keeps no CBDT bitmaps, so a Noto Color Emoji subset has no glyphs.
- DECISION: the merge uses fontTools 4.66 from the machine's uv cache (`PYTHONPATH`), nothing downloaded; the merged faces are committed, so a build needs neither.
- DECISION: thumbnails decode on timers, one per event-loop turn, because the page has one thread.
- All of `slint/NOTES.md`'s DECISIONs hold here too.
