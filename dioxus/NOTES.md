# Mail in Dioxus (web)

One codebase, three entries: this one (`dioxus`, the browser), `dioxus-desktop` (wry over
WebKitGTK) and `dioxus-native` (Blitz) build the same `src/` with a different Cargo feature.
`mail/` (crate `mail-core`) is the mail model that the Leptos, Yew and Sycamore entries reuse too, and
`assets/mail.css` is **one shared stylesheet, dioxus/assets/mail.css**, used unchanged by
Dioxus, Leptos, Yew and Sycamore (they emit the same DOM and class names).

## Versions, licences

- Dioxus 0.7.10 and `dx` 0.7.10 (MIT OR Apache-2.0), web renderer, CSR, Rust 1.98.1, edition 2024 → wasm32.
- dioxus-i18n 0.6.0 (MIT, Fluent); mail-parser 1.0.2 and mail-builder 2.0.1 (Apache-2.0 OR MIT);
  ammonia 4.2.5 (MIT OR Apache-2.0); html5ever 0.40 (text extraction for snippets and search).
- The entry is MIT.

## Build and run

```sh
# from dioxus/; the profile is [profile.release]: opt-level "z", lto, codegen-units 1, panic abort, strip
CAPPED_MIN_FREE_G=90 $S/bin/capped mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ \
  env CARGO_TARGET_DIR=$S/fix-targets/review-3/dioxus dx build --platform web --release
CARGO_TARGET_DIR=$S/fix-targets/review-3/dioxus ./dist.sh   # copies the page, js and wasm to builds/dioxus with ./ paths
node harness/web/server.mjs builds/dioxus <port> --store <store dir>
```

`builds/dioxus`: 1.9 MB (wasm 1 871 923 B, js 51 924 B, index.html); the stylesheet and icons are compiled in.
The page fetches `store/Inbox.mbox`, `Sent.mbox`, `Archive.mbox`, `Drafts.mbox` and `store/flags.json` beside itself.

## Session (Chromium 158, large store, one run: `$S/tmp/r3-L4.ZWVW/sessions/dioxus.session.json`)

- First paint 208 ms, input ready 1 237 ms, 776 212 B transferred in 3 requests (the store is 75.5 MB more).
- Idle 0 % CPU, PSS 364 810 KiB. Wheel p95 33.4 ms, 100 px a notch, no long frames.
  FAIRNESS B24: until the list's opaque background (`.list` in dioxus/assets/mail.css), Chromium scrolled the list on the main thread at scale 1 and repainted it each notch (a Chrome trace shows `SCROLL_MAIN_THREAD` on 10–24 frames of the wheel run; 0 since), which is where this p95 came from; the next re-measure supersedes it.
- Every step has lag and settle except `settle` and the four `focus …` steps (focus moves).
  Search "quarterly report" 24 ms; open heavy HTML 468 ms; open large attachment 707 ms; 2000 rows down settles in 8 479 ms.
- Errors: only "Blocked script execution in 'about:srcdoc'", i.e. the sandbox stops the hostile message's script.

## Means

- **MIME**: mail-parser 1.0.2 through `mail-core`: the web build splits the mboxrd files (`Store::add_mbox`),
  desktop and native read the `.eml` files (`Store::load_dir`, parsed on up to 16 threads, off the UI thread). A message is parsed in full only when opened
  (`mail::open`); attachments are its parts, decoded by mail-parser.
- **HTML**: `mail::sanitise` runs ammonia, then `mail::srcdoc` wraps the result in a page with a CSP
  (`default-src 'none'; img-src data:` — after Load images plus the page's own `store/remote/` on the web
  (`platform::image_proxy`), so a URL the sanitiser missed is refused by the browser, and `http: https:` on
  desktop; `style-src 'unsafe-inline'`),
  `<base target=_blank>` and a white sheet. It shows in `<iframe sandbox="allow-popups allow-popups-to-escape-sandbox" srcdoc=…>`:
  no `allow-scripts`, no `allow-same-origin`.
  - Renders: layout tables (cellpadding/cellspacing/border/width/align/valign/bgcolor kept), inline CSS (`style`
    kept), `<style>` blocks (content kept, sandboxed with the page), background colours, `<font>`/`<center>`,
    `cid:` images (rewritten to data URLs from the message's parts), RTL (`dir` kept; the list's rows are `dir=auto`),
    links (open a new tab, `rel=noopener noreferrer`).
  - Can't render: web fonts (`<link>` is removed and the CSP has no `font-src`; text falls back to Noto Sans),
    external stylesheets, scripts and event handlers, forms, iframes/objects/embeds; remote CSS `url()` images
    (in `style` attributes and `<style>` blocks, `image-set()` included) before Load images.
  - Remote images: blocked (a placeholder box) until Load images; then the web build rewrites them to
    `store/remote/<name>` (`Remote::StoreProxy`); desktop and native load them directly from the corpus's
    remote server (`Remote::Direct`). CSS `url()` follows the same rule (`mail::css_urls`, cssparser's
    tokenizer, so escapes cannot hide one): counted and blanked before Load images, `store/remote/<name>` after
    it, and dropped when the proxy does not serve the host (tests/sanitise.rs). An `@import` keeps its rule and an `@font-face` its `src`, but each URL becomes `"data:,"` before and after Load images, which the frame policy refuses (`style-src 'unsafe-inline'`, `default-src 'none'`): never proxied, fetched or counted.
- **Sanitiser**: ammonia 4.2.5, the allow-list in `mail::sanitise` (tags and attributes above; `title`, `iframe`,
  `noscript`, `template`, `object` dropped with their content; ammonia's default URL schemes plus `cid`, which
  is then rewritten to a data URL; `rel=noopener noreferrer` on links).
- **i18n**: dioxus-i18n (Fluent) with `locales/en-US.ftl` and `ja-JP.ftl`; a `t!` wrapper strips Fluent's
  U+2068/U+2069 isolates. Dates and numbers come from `mail-core` per language (`row_date`, `long_date`, `number`).
- **Virtualisation**: hand-written windowed list: 72 px rows, 4 rows of overscan, a sizer div, rows keyed by thread.
- **Search**: an inverted index (word → message, field mask), built after the list shows, 40 messages between
  frames (`index_some`); a search first finishes whatever is left. The field follows typing after a 150 ms
  debounce; Down applies a pending search at once and moves to its first result. `mail/tests/search.rs` passes 28/28 cases on the small store and on
  the large store (`MAIL_LARGE`), from the `.eml` files and from the mbox copies.
- **Icons**: `corpus/icons/*.svg`, `include_str!`ed and inlined.
- **Drafts**: mail-builder writes the RFC 5322 message; the web build keeps it in memory, desktop and native
  write `$MAIL_DRAFTS_DIR/draft-<n>.eml`.

## What was hard

- The mail model is the work: threading, a search that answers 28 pinned cases on both stores, and a sanitiser
  that keeps newsletter layout while dropping scripts. Dioxus itself was quick.
- Loading the 73 MB Inbox fast in wasm: parsing all of it and building the index in one go took seconds, so
  the index is built between frames after the list shows.
- In the desktop renderer, a controlled `value` patched back after `oninput` arrives after the keys typed
  in the meantime and eats them. The fields are uncontrolled (`initial_value`), and Escape clears search by
  remounting the field under a new key.
- Focus goes through `onmounted` handles (`set_focus`), never `document::eval`, which does nothing in the native
  renderer (round 2's Blitz entry lost its dialog, theme and focus to that).

## Missing from SPEC

- Nothing in the web build that the session or the screenshots show.
- `builds/dioxus` was rebuilt by the lead from the source at 6a25e78, which has the uncontrolled fields (the
  lane's session and screenshots above ran on the earlier 440fc63 build; round 3's interleaved runs use this one).

## DECISIONs

- DECISION: one codebase for web, desktop and native; the renderer is the Cargo feature `dx` or cargo picks.
- DECISION: mail-core and mail.css are shared with Leptos, Yew and Sycamore; Dioxus's code.json counts them, the others' don't.
- DECISION: search waits 150 ms after the last key.
- DECISION: hand-written windowing (no maintained Dioxus 0.7 virtual list).
- DECISION: the UI starts in English (SPEC names no default).
- DECISION: screenshots are taken on the small store (the hostile message is what plan.json's search finds there).
- DECISION: excerpts.json paths are paths in ufr (`dioxus/src/main.rs`), as the brief and Solid have them.
- DECISION: code.json was measured with a copy of `harness/code-measures.py` that keeps `Comment.Preproc` tokens.
  Pygments lexes Rust macro metavariables (`$($a:tt)*`) as Comment.Preproc, so the harness strips them and
  rustfmt rejects the result. The result is 26 289 tokens, 111 746 chars, 28 959 gzip bytes over 4 files.
  The UI files alone (main.rs, platform.rs) are 12 455 tokens, 53 760 chars and 13 405 gzip bytes.
  (Before the window fill: 26 008 / 110 748 / 28 716, UI files 12 369 / 53 351 / 13 329, both reproduced; the stock harness now gives the committed numbers too.)
- DECISION: the lane kept builds/dioxus at the 440fc63 build after capped refused the rebuild (exit 75); the lead
  rebuilt it from 6a25e78 once the drive was back over the floor.
- DECISION: the window fills whatever size it is given: the shared stylesheet (`dioxus/assets/mail.css`) anchors each region to the window's edges: the sidebar keeps 220 px with Settings at its bottom, the list is `--lw` = clamp(360, 100vw − 800, 480) px, and the message pane takes the rest; below 1140 px wide the pane's tools pack to the left, clear of the HTML/Plain toggle, and the composer's Cc field takes its own row above Discard and Save, the full width, with the message ending above it. The `.app` minimum is 924 × 480. At 1280 × 800 every box is where it was pinned. The virtualised list follows its own height through `onresize` (a ResizeObserver in web and desktop), so a taller window shows more rows before any scroll. Desktop opens at 1280 × 800 with a 924 × 480 minimum.
