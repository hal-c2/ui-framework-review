# Yew implementation of the Inbox

- Framework: Yew 0.23 (CSR), function components and hooks. Licence: MIT OR Apache-2.0.
- Toolchain: rustc 1.98.1, Trunk 0.22.2 (wasm-bindgen via Trunk), wasm32-unknown-unknown.
- Reading framework source: none was needed.

## Build and run

```
cd yew
trunk build --release
node ../harness/web/server.mjs dist   # serve dist/ (restart it after each rebuild: it caches gzip by path)
```

`dist/` is `yew/dist/`. Trunk runs `wasm-opt -O` in release by default.
It needed `data-wasm-opt-params` to enable bulk-memory, sign-ext, mutable-globals,
multivalue, reference-types and nontrapping-float-to-int, because rustc 1.98 emits them
and the bundled wasm-opt rejected the module otherwise (see DECISIONs).

## Numbers

- `dist/` code, gzip -9: wasm 204 169 B, js 7 110 B, css 3 217 B, html 470 B = about 215 KB.
  Whole transfer measured by the harness, fixture and avatars included: about 855 KB
  (Chromium 855 KB, Firefox 859 KB, 29 requests). The wasm is 508 931 B raw.
- Clean release build through capped: 2 min 43 s wall (user 20 s). Load average was about 30 on a shared machine, so the wall time is mostly waiting.
- Incremental release build after touching `src/app.rs`: 11.7 s wall. Same loaded machine.
- LOC (tokei): Rust 1 174 code in 7 files (1 264 lines), CSS 221, HTML 12, TOML 26, Fluent 2 files 119 lines.
- Time to write: about 27 min of wall clock from `.started` to the last measurement, including debugging and verification.

## Session harness

- Chromium: all steps work; every step that changes the DOM has a lag figure (1–57 ms). Steps with no lag figure change no DOM (focus search, open-by-Enter, focus title, focus description). Errors empty. Startup FCP 64 ms, first answering frame 167 ms. a11y_rows 76. Idle 0.48 %, PSS about 219 MiB.
- Firefox: all steps work, errors empty. FCP 217 ms, answers 303 ms, idle 1.49 %, a11y_rows 76.
- Idle: a separate probe of the browser processes with the same page, waiting 8 s, showed about 0 % (one process 0.125 %). The app has no timers, polling or animation loops; the only timer is a 240 ms one-shot for row motion. The harness figure is browser baseline.
- Checked by screenshot: pinned layout, search count 7 017 → 133, "Title is required" with Save disabled, Save moves the edited issue to the top of Updated sort and keeps it selected, the settings dialog, Japanese, theme toggle, the chart in Japanese.

## Means

| Concern | How |
|---|---|
| Virtualisation | Hand-written windowed list, `list.rs`: spacer of rows × 64 px, rows absolutely positioned with `translateY`, window from `scrollTop`, overscan 20, `aria-posinset`/`aria-setsize` on each option. |
| Search | Case-insensitive all-words match on a precomputed lower-cased title+author+tags string, on every keystroke (no debounce, 7 k records filter in a few ms). |
| i18n | `fluent-bundle` 0.16 + `unic-langid`, one `.ftl` per language, plurals in Fluent. `Intl.NumberFormat`, `Intl.DateTimeFormat`, `Intl.Collator` through `js_sys`. |
| Chart | Inline SVG built by a component (12 ISO-week bars, nice-ceiling axis, labels), `role="img"` with a label. |
| Dialog | Native `<dialog>`, `showModal()` from an effect, `onclose` syncs state; `@starting-style` plus `allow-discrete` transitions. |
| Animations | CSS transitions/keyframes. Insert/remove: `slide` class on the list enables the transform transition; a ghost row plays the leaving fade; a 240 ms `gloo_timers::Timeout` ends it. Tab panels slide by direction. |
| Theme | CSS custom properties on `:root`, `data-theme` on `<html>` (system / light / dark). |
| Reduced motion | `prefers-reduced-motion` media query plus the setting, mirrored to `data-reduced` on `<html>`; reduced removes movement, keeps fades. |
| Accessibility | listbox/option with `aria-activedescendant`, tablist/tab/tabpanel, labelled controls, `role="alert"` errors with `aria-invalid`, native dialog focus trap and focus return. Verified through the Chromium accessibility snapshot (a11y_rows 76). |
| State | One `use_reducer` store with an `Action` enum, passed as `UseReducerDispatcher`; `ContextProvider<I18n>`. |

## Hard and easy

- Easy: reducer + context fits this app. Keyed children and `Rc` props make the list cheap to re-render; props compare by `PartialEq` so unchanged rows skip rendering.
- Easy: web-sys covers dialog, matchMedia, scroll metrics.
- Hard: toolchain friction. wasm-opt (Trunk default) fails on rustc 1.98 output without feature flags; `strip = true` removes the `target_features` section and wasm-bindgen warns.
- Hard: Yew's `html!` macro rejects `<textarea>` children (use `value`). `html!` has no spread for computed attributes, so ARIA values are stringified by hand.
- Hard: no maintained virtual-list crate for Yew 0.23, so the window is written by hand (about 90 lines).
- The animated remove needs a ghost copy of the row, since Yew removes nodes at once; there is no exit-transition hook.
- Chart: in Japanese the 12 date labels on the x axis nearly touch at 540 px.

## DECISIONs

- DECISION: virtualise by hand. `yew-virtualized` 0.2.0 targets Yew 0.20, `yew-virtual-scroller` dates from 2020, `yew-virtual` 0.2.0 is a headless engine with 61 downloads; none is an established choice for 0.23.
- DECISION: i18n with `fluent-bundle` (`yew-i18n` 0.1.3 needs Yew 0.21); `set_use_isolating(false)`; the formatted number is passed as `$text` while `$n` selects the plural.
- DECISION: no search debounce; filtering is fast enough and the harness measures it.
- DECISION: New issue clears the search and switches to the Inbox filter so its row can show.
- DECISION: Insights shows even with nothing selected.
- DECISION: chart weeks start on Monday (ISO); the last label is 11/23.
- DECISION: the Body label is `sr-only` with a placeholder, because the pinned layout leaves no room for a visible one.
- DECISION: Enter in search selects the first row only if nothing is selected; Down with a selection outside the view selects row 0.
- DECISION: SPEC counts 7 051 / 221 are stale; the fixture gives 7 017 open issues and 133 results for "render crash" (the Flutter implementation found the same).
- DECISION: the row's relative date uses `updated`; the conversation uses `created`.
- DECISION: title sort uses `Intl.Collator` for the active locale.
- DECISION: wasm-opt stays on (Trunk default), with feature flags in `data-wasm-opt-params`; `strip` dropped from the release profile.
- DECISION: `data-integrity="none"` on Trunk links to avoid the Chromium preload integrity console warning.

## Unmet SPEC

None known. The two idle figures above differ by browser, and the harness reports 0.48 % / 1.49 %, which I attribute to the browser rather than the app (probe above).
