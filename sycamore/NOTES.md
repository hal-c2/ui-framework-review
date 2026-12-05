# Inbox in Sycamore (round 3: the mail client)

- **Framework**: Sycamore 0.9.4 (CSR, fine-grained signals, `view!`), Rust 2024 → wasm32. Licence
  of the entry MIT OR Apache-2.0; Sycamore is MIT. Toolchain rustc 1.98.1, Trunk 0.22.2,
  wasm-bindgen 0.2.130, wasm-opt `-Oz`. The `suspense` feature is on only because
  `sycamore::futures::spawn_local_scoped` lives behind it.
- **Shared code**: the mail model is `dioxus/mail` (crate `mail-core`), the same crate the Dioxus
  entry uses: mbox splitting, MIME, threads, search, sanitising, plain-text paragraphs, drafts,
  dates, validation. This entry is only the UI (≈1 600 lines in `src/`). Styling is one shared
  stylesheet, dioxus/assets/mail.css, linked by Trunk from `index.html`; the entry has no CSS of
  its own.
- **Build** (from `sycamore/`, output in `builds/sycamore/`, set by `Trunk.toml`):

  ```
  CAPPED_MIN_FREE_G=90 $S/bin/capped mise exec -- \
    env CARGO_TARGET_DIR=$S/fix-targets/review-3/sycamore trunk build --release
  ```

  (with `~/.cargo/bin` first on `PATH` inside `mise exec`, so cargo is 1.98.1). Release build
  36.1 s of cargo after the capped queue, deps already built by a `cargo check` of 32.3 s.
- **Run**: `node harness/web/server.mjs builds/sycamore <port> --store <store dir>`; session:
  `node harness/web/session.mjs --url http://127.0.0.1:<port>/ --browser chromium --repeat 1 --name sycamore --out <file>`.
- **Size**: wasm 1 445 385 B (589 470 gzip -9), js 31 710 (6 453), css 17 042 (3 931), html 827
  (482). Most of the wasm is mail-parser, ammonia/html5ever and Fluent, the same as Dioxus.

- **Code measures** (`harness/code-measures.py sycamore --print`, files in `code.json`, prettier
  3.10.1): 14 158 tokens, 58 966 formatted chars, 14 925 gzip bytes, 6 files (13 925 / 57 680 / 14 551
  before the window fill, reproduced).

## Means

- **MIME**: mail-parser 1.0.2 through mail-core; drafts written with mail-builder 2.0.1.
- **HTML**: the sanitised HTML goes in a sandboxed `<iframe srcdoc>` (`sandbox="allow-popups
  allow-popups-to-escape-sandbox"`, no scripts, no same origin, `referrerpolicy=no-referrer`) on
  a white sheet, with a CSP of `default-src 'none'; img-src data:` (plus the page's own
  `store/remote/`, `platform::image_proxy`, once "Load images" is pressed, so a URL the sanitiser
  missed is refused) and `style-src 'unsafe-inline'`. The browser renders it, so layout
  tables, `bgcolor`/background colours, inline `style`, `<style>` blocks, `<font>`/`<center>`
  and `dir=rtl` all render. `cid:` images are inlined as data URLs from the message's parts.
  Links get `target=_blank rel="noopener noreferrer"` and open in a new tab. Remote images are an
  empty box of their declared size until "Load images", then load through the server's
  `store/remote/` proxy. CSS `url()` in `style` attributes and `<style>` blocks goes the same way
  (mail-core `css_urls`); a host the proxy does not serve is dropped, not fetched. An `@import` keeps its rule and an `@font-face` its `src`, but each URL becomes `"data:,"` before and after Load images, which the frame policy refuses (`style-src 'unsafe-inline'`, `default-src 'none'`): never proxied, fetched or counted.
- **What it can't render**: web fonts (`@font-face` and `<link>` stylesheets are blocked by the
  CSP: text falls back to the sheet's Noto Sans), `<link rel=stylesheet>` and any remote CSS,
  `background-image: url(http…)` in CSS before images are loaded (then it comes through
  `store/remote/` like an `<img>`), scripts, forms, embedded
  frames/objects, `javascript:` links. A `cid:` image whose part is missing is dropped.
- **Sanitiser**: ammonia 4.2.5 (html5ever 0.40), configured in mail-core: `style`, `center`,
  `font` tags and `style`, `class`, `dir`, `align`, `valign`, `width`, `height`, `bgcolor`, `role`
  kept; `script`, `title`, `iframe`, `noscript`, `template`, `object` dropped with their content.
- **Plain view**: mail-core's `plain_paras` → `<p dir=auto>` per paragraph, quote depth as
  `--d`, URLs as links.
- **i18n**: Fluent (`fluent-bundle` 0.16) with the Dioxus entry's `en-US.ftl` and `ja-JP.ftl`, a
  catalog per language in a memo, plurals in Fluent; dates and numbers from mail-core.
- **Virtualisation**: hand-written window (`src/list.rs`): ROW_H 72, overscan 4, a sizer of the
  full height, rows placed with `translateY` and `Keyed` by conversation; the window is a
  selector that moves only when the scroll crosses a row.
- **Search**: mail-core's word index, built incrementally after the list shows (`index_some(40)`
  between frames); a search finishes whatever is left first. The query follows the field after a
  150 ms debounce. "quarterly report" on the large store gives 13 conversations, as
  `search-cases.json` says.
- **Icons**: the corpus SVGs (`corpus/icons/*.svg`), put in with `include_str!` and
  `dangerously_set_inner_html`.
- **Attachments**: blob URLs (`ObjUrl`, revoked on drop) for image thumbnails and the preview;
  Open hands the bytes to the browser in a new tab, Save is an `<a download>`.

## Hard / easy

- Easy: mail-core is plain Rust with no Dioxus in it, so the whole model came over unchanged and
  the screenshots are pixel-identical to Dioxus's (max channel difference 2, antialiasing, in 3 of
  14). Selectors (`create_selector`) give the "only when it changes" behaviour the list needs.
- Hard: `view!` wraps any method call in a closure, so owned values (Strings, Rc) must be made
  into locals before the macro, or the closure becomes `FnMut` and won't compile. Quoted
  attribute names are needed for `role`, `style`, `srcdoc`, `sandbox`. `Keyed` rows need a
  "kept" slot so a row leaving the window doesn't flash empty before it is dropped.
- The store is large (75 MB of mbox): it is untracked during indexing so the index never wakes the
  list.

## Session (Chromium, large store, port 8866)

- startup: fcp 108 ms, input ready 1 462 ms (Dioxus 208 / 1 237), transfer 606 358 B in 4
  requests, store 75 531 088 B.
- idle: CPU 0 %, PSS 356 301 KiB, RSS 458 652 KiB.
- steps (lag / settle ms): open row 50/50; 2000 rows down 13.7/7931; search 5.3/1404; open
  heavy HTML 73/73; load images 7.9/7.9; plain 9.4; html 3.8; open large attachment 239;
  image preview 37; reply 7.6; save draft 47.6/220; theme 30.9; Japanese 20.4; archive 12/214.
- wheel: p50 16.7, p95 66.7, max 1 099.9 ms, px_per_notch 0. The session's wheel run starts
  1 500 ms after the load event, and on this store the rows appear about 1 254 ms after it, with
  the mbox parse still running; one check once rows were up gave 100 px per notch.
  FAIRNESS B24: until the list's opaque background (`.list` in dioxus/assets/mail.css), Chromium scrolled the list on the main thread at scale 1 and repainted it each notch (a Chrome trace shows `SCROLL_MAIN_THREAD` on 10–24 frames of the wheel run; 0 since), part of this p95; the next re-measure supersedes it.

## DECISIONs

- DECISION: the entry keeps its own copy of the Dioxus `.ftl` files in `locales/`, so the Fluent
  keys stay the same and `dioxus/` is not touched.
- DECISION: search follows the field after 150 ms without a key (inside SPEC §3's allowance).
- DECISION: Fluent isolating is off: SPEC's strings carry no U+2068/2069.
- DECISION: drafts are kept in memory in the Drafts folder, named `Drafts/draft-{n}.eml` as the
  desktop builds would file them, flagged seen.
- DECISION: the wheel `px_per_notch 0` is a race with the load, the same load path as Dioxus;
  it is noted, not rerun.
- DECISION: `strip = true` in the release profile is kept, as in Dioxus; wasm-bindgen's warning
  about the missing target_features section is harmless.
- DECISION: remote images load through `store/remote/` (mail-core `Remote::StoreProxy`), like a
  mail service's image proxy.
- DECISION: Open uses `window.open` on a blob URL in a new tab.
- DECISION: `excerpts.json` paths are paths in ufr (`sycamore/src/main.rs`), as the brief and Solid have them.
- DECISION: `$S/web-linkfix/node_modules` has no prettier, so the measure ran with the npx
  cache's prettier 3.10.1 (`PRETTIER=~/.npm/_npx/7e4347a8d51f6fca/node_modules/.bin/prettier`);
  `Trunk.toml` is left out of `code.json` because the measure has no TOML lexer.
- DECISION: the window fills whatever size it is given: the shared stylesheet (`dioxus/assets/mail.css`) anchors each region to the window's edges: the sidebar keeps 220 px with Settings at its bottom, the list is `--lw` = clamp(360, 100vw − 800, 480) px, and the message pane takes the rest; below 1140 px wide the pane's tools pack to the left, clear of the HTML/Plain toggle, and the composer's Cc field gives way to Discard. The `.app` minimum is 924 × 480. At 1280 × 800 every box is where it was pinned. The virtualised list measures its height when it is mounted and on a `resize` listener on the window, added in `on_mount` and removed in `on_cleanup`, so a taller window shows more rows before any scroll.

## Missing from SPEC

- No web fonts in mail (blocked by the frame's CSP).
- Nothing else known: every session step has lag and settle, the 14 screenshots match Dioxus.
