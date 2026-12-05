# Yew mail reader

SPEC.md's mail reader in Yew, client-side rendered. The DOM and the class names are the Dioxus entry's, so the two
share one stylesheet, `dioxus/assets/mail.css`, and render the same pictures.

## Versions and licence

| Part | Version |
|---|---|
| Yew | 0.23, feature `csr` |
| trunk | 0.22.2 |
| rustc | 1.98.1, edition 2024, target wasm32-unknown-unknown |
| mail-core (shared with dioxus/) | path `../dioxus/mail`: mail-parser, ammonia, mail-builder |
| fluent-bundle | 0.16 |
| gloo-net 0.8, gloo-timers 0.3, web-sys / js-sys / wasm-bindgen | as locked in `Cargo.lock` |

Licence: MIT, as are Yew, trunk and every dependency named above (some dual-licensed MIT / Apache-2.0).

## Build and run

Builds go through `capped`, with the target dir outside the clone. From `yew/`:

```sh
CAPPED_MIN_FREE_G=90 $S/bin/capped mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ \
  env CARGO_TARGET_DIR=$S/fix-targets/review-3/yew trunk build --release
```

`Trunk.toml` writes the build to `../builds/yew` with `public_url = "./"`. From the clone's root, serve it:

```sh
node harness/web/server.mjs builds/yew 8864 --store $S/review3/corpus-large   # the large store
node harness/web/server.mjs builds/yew 8865 --store corpus/small             # the small store
```

The release profile uses opt-level `"s"`, LTO, one codegen unit and `panic = "abort"`. It does not strip, because
wasm-bindgen warns when it gets a stripped module. `index.html` passes round 2's wasm-opt flags for the bulk-memory
and sign-ext features that rustc 1.98 emits.

## How each part works

- **MIME**: mail-parser, through mail-core. `platform::load` fetches the flags sidecar and the four folder mboxes at
  once. `Store::add_mbox` splits each mbox and parses every message's headers and snippet. Opening a message
  parses it in full once (`Mail::opened`): HTML and text parts, cid parts, and attachments.
- **HTML**: mail-core's ammonia sanitiser, written into a sandboxed `<iframe srcdoc>`. The sandbox allows only
  `allow-popups allow-popups-to-escape-sandbox` (with `referrerpolicy="no-referrer"`), so no script runs: the
  session's only console errors are six "Blocked script execution in 'about:srcdoc'" lines. The
  frame's CSP is `default-src 'none'; img-src data:; style-src 'unsafe-inline'`, and after Load images
  `img-src` adds the page's own `store/remote/` and nothing else (`platform::image_proxy`), so a URL the
  sanitiser missed is refused by the browser.
  - It renders:
    - layout tables, with `cellpadding`, `cellspacing`, `border`, `width`, `align`, `valign` and `bgcolor` kept
    - inline `style` attributes and `<style>` blocks
    - `<font color face size>` and `<center>`
    - background colours, as `bgcolor` or as CSS
    - `cid:` images, inlined from their parts as data URLs
    - RTL text, through `dir` on elements and `dir="auto"` on the plain-text paragraphs
    - links, which open a new tab with `rel="noopener noreferrer"`, through `<base target="_blank">` and
      `allow-popups`
  - Remote images are held until "Load images". After that they come through the store's `store/remote/` proxy
    (`Remote::StoreProxy`), never straight from their hosts. CSS `url()` in `style` attributes and `<style>`
    blocks goes the same way (mail-core `css_urls`); a host the proxy does not serve is dropped. An `@import` keeps its rule and an `@font-face` its `src`, but each URL becomes `"data:,"` before and after Load images, which the frame policy refuses (`style-src 'unsafe-inline'`, `default-src 'none'`): never proxied, fetched or counted.
  - It can't render:
    - web fonts: `<link>` is removed, and the CSP has no `font-src`, so `@font-face` downloads are refused and the
      text falls back to the frame's Noto Sans
    - scripts, event handlers, forms, `<iframe>`, `<object>` and `<embed>`, all removed by the sanitiser
    - remote images, `<img>` or CSS `url()`, before "Load images"
  - Plain-text messages show as paragraphs with quote levels and live links (`mail::plain_paras`).
- **Sanitiser**: ammonia, configured in mail-core (`sanitise`). It is shared with the Dioxus entry.
- **i18n**: Fluent through fluent-bundle, with isolation marks off. It reads the shared catalogues
  `dioxus/locales/en-US.ftl` and `ja-JP.ftl` through `include_str!`. Plurals come from `{ $n }`, with the grouped
  number passed as `$num`. Dates use mail-core's `row_date` for each language.
- **Virtualisation**: hand-written in `list.rs`.
  - A sizer div is as tall as all the rows (72 px each).
  - Only the rows in view, plus 4 above and 4 below, are placed in it with `translateY`, keyed by conversation.
  - The list is a `role="listbox"` with `aria-activedescendant`, and each row has `aria-posinset` and
    `aria-setsize`, so a screen reader hears the full count. The a11y tree holds 4 rows at the top (session
    `a11y_rows`).
- **Search**: an index in mail-core (`Store::search`), not a scan.
  - The index is built 40 messages at a time between frames, after the rows have shown
    (`while store.index_some(40) { sleep(0).await }`), so the list never waits for it.
  - Each key in the field restarts a 150 ms debounce. The query then runs through `Store::search`, and the matches
    are marked with `<mark>` (`mail::marks`).
  - "quarterly report" finds 13 conversations on the large store and 3 on the small one, the counts in
    `corpus/search-cases.json`.
- **Icons**: the SVGs in `corpus/icons/`, inlined at build time with `include_str!`.
- **State**: one `use_reducer` (`state::Mail`). The context value is `St(handle, version)`. The version goes up only
  when a reducer step changes something that shows, so a step that changes nothing returns `self` and renders
  nothing.
- **Styles**: one shared stylesheet, `dioxus/assets/mail.css`, linked through trunk
  (`<link data-trunk rel="css" href="../dioxus/assets/mail.css">`). There is no CSS of Yew's own.

## Numbers

Build, release (`builds/yew`):

| File | Raw | gzip -9 |
|---|---|---|
| wasm | 1 611 234 B | 645 167 B |
| js | 38 091 B | 7 274 B |
| css (shared) | 17 042 B | 3 931 B |
| html | 803 B | 476 B |

The incremental release build, after a source change, took 47.3 s of wall time, including the wasm-opt pass and
the wait in capped's queue.

Code (`harness/code-measures.py yew --print`): 13 831 tokens, 58 476 chars, 15 070 gzip bytes, 9 files (13 561 / 56 821 / 14 791 before the window fill, reproduced) (with PRETTIER set to the prettier under $S/site2/npm-cache).

Session (`harness/web/session.mjs`, chromium, large store, one run):

| Measure | Value |
|---|---|
| first contentful paint | 164 ms |
| answers | 4142 ms |
| idle CPU | 0.49 % |
| wheel p95 | 33.4 ms, at 100 px a notch |
| transfer | 664 799 B in 7 requests |
| PSS | 349 560 KiB |

FAIRNESS B24: until the list's opaque background (`.list` in dioxus/assets/mail.css), Chromium scrolled the list on the main thread at scale 1 and repainted it each notch (a Chrome trace shows `SCROLL_MAIN_THREAD` on 10–24 frames of the wheel run; 0 since), which is where this p95 came from; the next re-measure supersedes it.

The slowest step lags are reply (81.8 ms), save draft (75.8 ms), open row 0 (62 ms) and open large attachment
(61.2 ms). Every other step is under 33 ms.

Screenshots (`harness/shots`, small store, 14 PNGs) are pixel-identical to the Dioxus entry's: ImageMagick
`compare -metric AE` gives 0 to 0.08 for each.

## What was hard

- **`inert` is a boolean attribute in Yew 0.23.** `inert={Some("true")}` does not compile, so the code uses
  `inert={modal}`, a bool, which Yew adds or removes.
- **No list virtualisation.** Yew has none of its own, and no maintained crate supports 0.23, so the window, the
  overscan, the slide-up when a row is archived and keeping the selection in view are all in `list.rs` and
  `state.rs`.
- **Context and re-rendering.** The reducer's handle always reads the newest state, so comparing two handles
  cannot tell an old state from a new one, and the context's consumers did not render again reliably. The context
  is now `St(handle, version)`, compared by the version alone. A step that changes something bumps it, and a step
  that changes nothing returns `self`, so nothing renders. The session's idle CPU is 0.49 %. The search index is built into a
  `Rc<RefCell<Store>>` outside the reducer for the same reason: building it renders nothing.
- **wasm-bindgen and wasm-opt flags.** A stripped release makes wasm-bindgen warn, and rustc 1.98's
  bulk-memory and sign-ext output needs wasm-opt to be told about them, so the profile keeps symbols and
  `index.html` passes the features to wasm-opt.

## Missing from SPEC

Nothing known. Every SPEC section is implemented, and the session covers each step.

## DECISIONs

- DECISION: the Fluent catalogues are the Dioxus entry's (`dioxus/locales`), read through `include_str!`, so both
  entries say the same thing.
- DECISION: the list virtualisation is hand-written (72 px rows, overscan 4), because there is no maintained crate
  for Yew 0.23.
- DECISION: search waits 150 ms after the last key (the debounce, within SPEC §3).
- DECISION: all state is in one `use_reducer`, and the context carries a version counter so that consumers
  re-render only when something they show changed.
- DECISION: one shared stylesheet, `dioxus/assets/mail.css`, linked through trunk, with no copy in `yew/`.
- DECISION: the release profile uses opt-level `"s"`, as round 2 did, with no strip.
- DECISION: the screenshots are taken on the small store (port 8865), the store the Dioxus pictures use.
- DECISION: `excerpts.json` paths are paths in ufr (`yew/src/main.rs`), as the brief and Solid have them,
  in solid's shape: arrays keyed by step.
- DECISION: the code is formatted with default rustfmt (edition 2024). `code.json` counts the eight Rust files
  and `index.html`, formatted by the prettier under $S/site2/npm-cache.
- DECISION: the window fills whatever size it is given: the shared stylesheet (`dioxus/assets/mail.css`) anchors each region to the window's edges: the sidebar keeps 220 px with Settings at its bottom, the list is `--lw` = clamp(360, 100vw − 800, 480) px, and the message pane takes the rest; below 1140 px wide the pane's tools pack to the left, clear of the HTML/Plain toggle, and the composer's Cc field gives way to Discard. The `.app` minimum is 924 × 480. At 1280 × 800 every box is where it was pinned. The virtualised list measures its height when it is mounted and on a `resize` listener on the window, added in a `use_effect_with(())` and removed by its cleanup, so a taller window shows more rows before any scroll.
