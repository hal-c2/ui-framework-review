# Sycamore implementation of the Inbox

- Framework: Sycamore 0.9.4 (CSR, fine-grained signals, `view!` macro). Licence: MIT.
- Toolchain: rustc 1.98.1, Trunk 0.22.2, wasm32-unknown-unknown.
- Reading framework source: yes. To debug three runtime panics I read parts of `sycamore-view-parser`, `sycamore-reactive` and `sycamore-web` (the `(expr)` wrapping rule, the signal `with` borrow, the root lookup in callbacks). Public docs alone did not explain them.

## Build and run

```
cd sycamore
trunk build --release
node ../harness/web/server.mjs dist   # serve dist/ (restart after each rebuild: it caches gzip by path)
```

`dist/` is `sycamore/dist/`. Same wasm-opt params and `data-integrity="none"` as the Yew app (see DECISIONs). The `suspense` feature is enabled only because `sycamore::futures` lives behind it.

## Numbers

- `dist/` gzip -9: wasm 205 552 B (594 196 raw), js 6 258 B (31 212 raw), css 3 244 B, html 486 B = about 215 KB. Whole transfer measured by the harness, fixture and avatars included: Chromium 870 KB (53 requests), Firefox 859 KB.
- Clean release build through capped (wasm target dir cleaned first): 21.7 s wall, user 21 s. Load average was 17 and rising on a shared machine. (The Yew clean build took 2 min 43 s wall at load 30 with about the same CPU time, so compare user time, not wall.)
- Incremental release build after touching `src/app.rs`: 12.9 s wall at load 33.
- LOC (tokei): Rust 1 136 code in 7 files (1 226 lines), CSS 221, HTML 12, TOML 26, Fluent 2 files 119 lines.
- Time to write: about 15 min of wall clock from `.started` to the measurements (clock difference), after Yew, with the Yew design reused; includes the debugging below.

## Session harness

- Chromium: all steps work, errors empty. FCP 96 ms, first answering frame 205 ms, idle 0.62 %, PSS about 266 MiB, a11y_rows 76. Every DOM-changing step has a lag figure (3–26 ms; Japanese switch is the largest at 26 ms). Steps with no lag figure change no DOM.
- Firefox: all steps work, errors empty. FCP 171 ms, answers 251 ms, idle 0.25 %.
- Idle: no timers, polling or loops; the only timer is a 240 ms one-shot for row motion. The harness figure is browser baseline.
- Checked by screenshot: layout, 7 017 → 133 for "render crash", "Title is required" with Save disabled, the settings dialog in Japanese, the chart in Japanese.

## Means

| Concern | How |
|---|---|
| Virtualisation | Hand-written window, `list.rs`: spacer of rows × 64 px, a `layout` memo of the window rows (overscan 20) plus the leaving ghost, absolutely positioned with `translateY`, `aria-posinset`/`aria-setsize`. Rows are `Keyed` by issue id. |
| Search | Case-insensitive all-words match on a precomputed lower-cased string, in a memo over the query signal, on every keystroke. |
| i18n | `fluent-bundle` 0.16 + `unic-langid`, same `.ftl` files as Yew, plurals in Fluent. `Intl.NumberFormat`, `DateTimeFormat`, `Collator` through `js_sys`. A catalog memo follows the language signal. |
| Chart | Inline SVG in `view!`, 12 ISO-week bars, `role="img"` with label. |
| Dialog | Native `<dialog>`, `show_modal()` driven by an effect on the `settings_open` signal; `on:close` syncs state. |
| Animations | CSS transitions/keyframes; a ghost row for the exit, a 240 ms `gloo_timers::Timeout` ended through `use_global_scope().run_in`. |
| Theme / reduced motion | CSS custom properties; an effect writes `data-theme`, `data-reduced`, `lang` on `<html>`; plus the media query. |
| Accessibility | listbox/option with `aria-activedescendant`, tablist/tab/tabpanel, labelled controls, `role="alert"` errors with `aria-invalid`, native dialog focus handling. |
| State | A `Copy` `Store` struct of signals and memos, passed by context (`provide_context`/`use_context`). Edit form uses local signals and a validation memo. |

## Hard and easy

- Easy: signals fit well. A `Copy` store of signals needs no cloning boilerplate and only the touched DOM updates; memos give the filtered view, tags, people and selection position for free.
- Easy: web-sys/js-sys interop and `create_node_ref`.
- Hard: the `view!` macro wraps any `(expr)` that is not a literal, path or closure in `move ||`, so values borrowed from locals or moved out of captures fail with "cannot move out of value in FnMut closure" or "does not live long enough". The fix is to bind to a local first.
- Hard: `view!` has no `attr:` directive. Dashed names work directly (`aria-label=`), others as quoted keys (`"role"="img"`), keywords as `r#type`.
- Hard: reading a memo inside another signal's `with` panics with "RefCell already borrowed", cascading to "cannot update signal while reading". Use `get_clone`.
- Hard: callbacks outside the reactive tree (timers, spawned futures) hit "no root found". Use `spawn_local_scoped` (needs `suspense`) and `use_global_scope().run_in(...)`.
- Hard: keyed rows are not reactive in their data; each row must look up its own entry in the layout memo for `translateY` to follow.
- Hard: under `panic = "abort"` a release panic shows only "unreachable". A `#[cfg(debug_assertions)]` panic hook plus a debug build gave the messages.
- Hard: no maintained virtual-list crate, so the window is written by hand (about 90 lines).
- Bundle: wasm is 594 KB raw vs Yew 509 KB, but gzip is the same (205 KB vs 204 KB); the JS glue is 6.3 KB vs 7.1 KB gzip.

## DECISIONs

- DECISION: virtualise by hand; no maintained Sycamore virtual-list crate.
- DECISION: i18n with `fluent-bundle`; `rust-i18n` has no plural support. `set_use_isolating(false)`; the formatted number is passed as `$text` while `$n` selects the plural.
- DECISION: no search debounce; filtering is fast.
- DECISION: New issue clears the search and switches to Inbox so its row can show.
- DECISION: Insights shows even with nothing selected.
- DECISION: chart weeks start on Monday (ISO).
- DECISION: the Body label is `sr-only` with a placeholder (pinned layout leaves no room).
- DECISION: Enter in search selects the first row only if nothing is selected; Down with a selection outside the view selects row 0.
- DECISION: SPEC counts 7 051 / 221 are stale; the fixture gives 7 017 open issues and 133 results for "render crash".
- DECISION: the row's relative date uses `updated`; the conversation uses `created`.
- DECISION: title sort uses `Intl.Collator` for the active locale.
- DECISION: wasm-opt stays on, with feature flags in `data-wasm-opt-params`; `strip` not used.
- DECISION: `data-integrity="none"` on Trunk links.
- DECISION: enable the `suspense` feature only to get `spawn_local_scoped`.

## Unmet SPEC

None known.
