# Inbox in Leptos

The SPEC mail client in Leptos, behaving like the Dioxus entry: the same DOM and class names, so one shared
stylesheet, dioxus/assets/mail.css, styles both; the same mail core (`dioxus/mail`, crate `mail-core`) for MIME,
the store, search, sanitising and drafts.

- **Framework**: Leptos 0.8.23, client-side rendering (`csr`), Rust 1.98.1 edition 2024 → wasm32. Licence MIT.
  Bundler Trunk 0.22.2. i18n: leptos_i18n 0.6.4 (+ leptos_i18n_build 0.6.4). Crate name `mail-leptos`.
- **MIME**: mail-parser 1.0.2 through mail-core (`mail::open`, `Store::add_mbox`).
- **Sanitiser**: ammonia 4.2.5 through `mail::sanitise` and `mail::srcdoc` (mail-core).
- **Build** (from `leptos/`; writes `../builds/leptos`, `public_url = "./"`):
  `CAPPED_MIN_FREE_G=90 $S/bin/capped mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ env CARGO_TARGET_DIR=$S/fix-targets/review-3/leptos trunk build --release`
- **Run**: `node harness/web/server.mjs builds/leptos <port> --store <store dir>` (large: `$S/review3/corpus-large`,
  small: `corpus/small`), then open `http://127.0.0.1:<port>/`.
- **Dist**: 1 695 820 B: wasm 1 614 681 B, JS glue 46 240 B, CSS 17 042 B, index.html 815 B. The session measured
  674 577 B transferred (gzip), not counting the store.
- **Release profile**: round 2's web settings: `opt-level = "z"`, `lto = true`, `codegen-units = 1`,
  `panic = "abort"`, `strip = "debuginfo"` (`true` makes wasm-opt fail, as round 2 found).

## Session (large store, Chromium, `harness/web/session.mjs --repeat 1`)

- Startup: first contentful paint 276 ms; input ready 3788 ms; 4 requests; 674 577 B transferred; no errors.
  The machine's load average was about 50 during the run. A profile of both entries under the same load put the
  rows on screen at 2059 ms (Leptos) and 1813 ms (Dioxus).
- Steps: every step has lag and settle except `focus search`, `focus search again`, `focus to` and `focus body`.
  Lag ranges from 1.8 ms (`body typed`) to 62.7 ms (`open large attachment`). `open row 0` lags 53.6 ms.
  `2000 rows down` settles in 9500 ms (Dioxus: 8479 ms). `search` lags 8.5 ms and settles in 1638 ms with one
  long task (Dioxus: 24 ms, 18 long tasks). The settle includes the typing and the 150 ms debounce.
- Wheel: p50 16.7 ms, p95 33.4 ms, no long frames, 100 px per notch.
  FAIRNESS B24: until the list's opaque background (`.list` in dioxus/assets/mail.css), Chromium scrolled the list on the main thread at scale 1 and repainted it each notch (a Chrome trace shows `SCROLL_MAIN_THREAD` on 10–24 frames of the wheel run; 0 since), which is where this p95 came from; the next re-measure supersedes it.
- Idle: 0 % CPU; PSS 362 766 KiB (Dioxus: 364 810 KiB).
- Errors: only seven "Blocked script execution in 'about:srcdoc'" messages, which show the sandbox holds.
- Search check: "quarterly report" on the large Inbox shows "13 conversations", the count search-cases.json pins,
  with "Quarterly report: November 2026" first.

## Means

- **HTML**: mail-core sanitises the message, then it is shown as `srcdoc` in
  `<iframe sandbox="allow-popups allow-popups-to-escape-sandbox" referrerpolicy="no-referrer">`, with no
  allow-scripts and no allow-same-origin. The frame's CSP is `default-src 'none'; img-src data:` until
  "Load images", then also the page's own `store/remote/` and nothing else (`platform::image_proxy`), so a URL
  the sanitiser missed is refused; `style-src 'unsafe-inline'`.
  - Renders: layout tables (cellpadding, cellspacing, border); inline `style`; `<style>` blocks; `bgcolor` and
    CSS background colours; `<center>` and `<font>`; `cid:` images, inlined as data URLs; RTL through `dir`;
    links, which open in a new tab (`target=_blank`, `rel="noopener noreferrer"`, popups escape the sandbox).
  - Can't render: web fonts (`font-src` falls under `default-src 'none'`, so text falls back to the system
    fonts); external stylesheets (`<link>` is stripped); scripts, event handlers, forms, frames, `<object>`;
    remote CSS `url()` images before Load images.
  - The frame fills the pane (`.sheet iframe` is 100 % tall) and scrolls on its own. Without scripts the parent
    can't read the content height, so the frame is not sized to its content.
- **Remote images**: blank boxes of the declared size until "Load images", then fetched through `store/remote/`
  (`Remote::StoreProxy`), as a mail service's image proxy would. CSS `url()` in `style` attributes and `<style>`
  blocks goes the same way (mail-core `css_urls`); a host the proxy does not serve is dropped, not fetched. An `@import` keeps its rule and an `@font-face` its `src`, but each URL becomes `"data:,"` before and after Load images, which the frame policy refuses (`style-src 'unsafe-inline'`, `default-src 'none'`): never proxied, fetched or counted.
- **Attachments**: image previews and Open/Save use blob URLs made from the decoded parts (`platform::ObjUrl`,
  revoked when dropped). Save is a download; Open opens a new tab.
- **Virtualisation**: a hand-written windowed list. Rows are 72 px tall; the list renders the rows in view plus 4
  above and below. A sizer div gives the full height, and the rows are keyed in a `<For>` and placed with
  `translateY`. Keyboard: arrows, PageUp/PageDown by 10, Home/End, Enter.
- **Search**: `Store::search` over mail-core's index, 150 ms after the last key. The store is parsed and the rows
  shown first; then the index is built 40 messages at a time between frames (`index_some(40)` +
  `sleep(0)`), through `with_untracked` so the list is not notified. A search finishes any indexing left itself.
- **i18n**: leptos_i18n with `locales/en.json` and `locales/ja.json`, the strings exactly as SPEC's table, plurals
  through the `plurals` feature. `build.rs` runs leptos_i18n_build with `interpolate_display(true)`, so
  interpolated messages can be plain strings for attributes, the window title and the reply's quote line.
- **Icons**: `corpus/icons/*.svg`, read at build time with `include_str!` and set as inner HTML.
- **Dialogs**: the image preview and Settings are `role="dialog" aria-modal="true"` elements, as in the Dioxus
  DOM. They and the composer leave with 150–200 ms animations driven by phase signals, so mail.css animates both
  entries the same way.

## Hard / easy

- Easy: mail-core and mail.css carried over unchanged. Fine-grained signals make row updates (read, star,
  archive) touch only their own row. Trunk's `data-trunk rel="css"` pulls in the shared stylesheet directly.
- Hard: leptos_i18n 0.6's plural `count` takes a value (`count = n as u64`), not the closure its examples show.
  Japanese has no `one` category, but leptos_i18n still wants `conversations_one` for `ja`: without it the build
  fails with "Missing key"; with it there is only a warning that `ja` does not use `_one`. Interpolated strings
  need `interpolate_display` before they can be strings. `<For>` needs a key covering every field a row shows,
  or rows don't update.

## DECISIONs

- DECISION: the UI starts in English (SPEC §6 names no default); Japanese is chosen in Settings.
- DECISION: search runs 150 ms after the last key, inside SPEC §3's allowance and the same as Dioxus.
- DECISION: a hand-written windowed list rather than a crate, as in Dioxus (same 72 px rows, overscan 4, DOM).
- DECISION: leptos_i18n through `build.rs` with `interpolate_display(true)`, so translated text can be a `String`.
- DECISION: `ja.json` repeats `conversations_one` (same text as `_other`), which leptos_i18n requires.
- DECISION: translated strings go through a plain `fn tr(impl Display) -> String` around `t_string!`, not a
  `macro_rules!` wrapper. The code-measures harness strips comments with Pygments, which lexes `$var` in
  `macro_rules!` as a preprocessor comment, so the stripped copy no longer passes rustfmt.
- DECISION: excerpts.json paths are relative to the repository root ("leptos/src/main.rs",
  "dioxus/mail/src/lib.rs"), like Solid's, because some excerpts point into the shared mail core.
- DECISION: screenshots on the small store (shared with the lane: plan.json's hostile-message search lands only
  there).
- DECISION: one shared stylesheet, dioxus/assets/mail.css, linked by Trunk; no Leptos-only CSS.
- DECISION: the crate is `mail-leptos`, so its dist files don't collide with round 2's names.
- DECISION: the lane's session and screenshots ran on a build with the `tr!` macro; its rebuild after switching
  to `fn tr` was refused by capped (exit 75: 89 GB free, under the 90 GB floor) and not retried. The lead rebuilt
  `builds/leptos` from this source (`fn tr`) once the drive was back over the floor; the two only differ in
  `t_string!(…).to_string()` versus `tr(t_string!(…))`.
- DECISION: the window fills whatever size it is given: the shared stylesheet (`dioxus/assets/mail.css`) anchors each region to the window's edges: the sidebar keeps 220 px with Settings at its bottom, the list is `--lw` = clamp(360, 100vw − 800, 480) px, and the message pane takes the rest; below 1140 px wide the pane's tools pack to the left, clear of the HTML/Plain toggle, and the composer's Cc field gives way to Discard. The `.app` minimum is 924 × 480. At 1280 × 800 every box is where it was pinned. The virtualised list measures its height in an `Effect` once it is mounted and on `window_event_listener(ev::resize)`, so a taller window shows more rows before any scroll.

## Unmet / discrepancies

- The HTML frame is the pane's height, not the message's (no scripts in the sandbox to measure it), as in Dioxus.
- `search` settles later than Dioxus (1638 ms vs 24 ms) because results wait for the 150 ms debounce after the
  last key. Dioxus settles at once but with 18 long tasks.
- Nothing else in SPEC is missing that the session, the 14 screenshots (light and dark, matching the Dioxus
  pictures) or the search count check showed.

## Source reading

Leptos and leptos_i18n behaviour came from their documentation and the compiler's errors. No Qt or Slint source.
