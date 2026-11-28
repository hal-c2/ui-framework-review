# Inbox in Leptos

- **Framework**: Leptos 0.8.23 CSR, Trunk 0.22.2, Rust 2024 → wasm32. Licence MIT. i18n: leptos_i18n 0.6.4 (features `csr`, `plurals`), JSON locales.
- **Build**: `trunk build --release`
- **Run**: `node harness/web/server.mjs leptos/dist <port>`; sessions as for Dioxus.
- **Dist**: `leptos/dist/`: wasm 612 408 B, js 46 141 B, css 11 379 B, index.html, `data/`. **gzip of the whole dist 896 252 B**; session-measured transfer 905 751 B (Chromium), 893 418 B (Firefox).
- **Build times** (capped, loaded shared machine, queue waits included, deps cache warm so none is a true cold build): first good build 116 s (an earlier 86 s attempt failed in wasm-opt); incremental rebuilds 21–26 s after touching `src/main.rs`.
- **LOC (tokei)**: Rust 903 (2 files), CSS 147, JSON locales 120, HTML 12; total 1182 code lines.
- **Time to write**: the port was done in the same sitting after the Dioxus one, roughly the same effort again; the Japanese plural fix took the longest.
- **Idle**: Chromium 0.50 % CPU, PSS 263 MB; Firefox 0.49–0.62 %, PSS 380 MB.

## Means
- Virtualisation: the same hand-written windowed list (ROW_H 64, overscan 4, sizer div, `translateY`), `<For>` with keys. `leptos-use` was tried and removed.
- Search/debounce: `RwSignal` plus a 150 ms debounce via `set_timeout_with_handle`, cancelled on the next keystroke (DECISION within SPEC §3).
- i18n: leptos_i18n 0.6.4 `load_locales!()`, `locales/en.json`, `ja.json`, compile-time keys; plurals as `_one`/`_other`.
- Chart: SVG elements from signals, CSS transitions.
- Dialog: native `<dialog>` + `showModal()` via web-sys.
- Animations, theme, reduced motion: same CSS as the Dioxus app (`data-theme`, `data-motion`, `@media (prefers-reduced-motion)`).
- Accessibility: Chromium aria snapshot (64 rows): searchbox, combobox, navigation, listbox/options with aria-selected and posinset, region, tablist/tab, headings, buttons.

## Hard / easy
- Easy: fine-grained signals, `view!` and `<For>` fit the list well; compile-time-checked i18n keys.
- Hard: leptos_i18n `t_string!` with interpolation needs the `interpolate_display` option, which exists only through `declare_locales!`/build.rs, not `load_locales!()` and not as a cargo feature, so interpolated text uses `t!` views (`AnyView`); the plural `count` must be a closure (`count = move || n as i32`), not an `i32`; many borrow-checker moves in closures (clone before `view!`); wasm-opt fails if `strip = true` removes `target_features`.
- Japanese uses only the "other" category, yet leptos_i18n reported `Missing key "count"` / `count_other ... ignored` until `ja.json` also carried `_one` entries (duplicate text). Cargo does not track locale JSON, so a rebuild needs `touch src/main.rs`.

## Workarounds
- `strip = "debuginfo"` in the release profile; `data-integrity="none"` on trunk links to avoid a Chromium console warning about integrity on preload; `_one`/`_other` duplicates in `ja.json`; `t!` views for interpolated strings.

## DECISIONs
- Hand-written windowing; 150 ms debounce; JSON locales through `load_locales!()`; duplicate `_one` text in Japanese; reduced motion reduces movement only.

## Unmet / discrepancies
- SPEC §9 "221 open issues" is unreachable; fixture gives **133** (187 all statuses). The walk (screenshots in `walk/`) shows 133 件 and Japanese relative times after the language switch. The only null `lag_ms` steps are 'focus search', 'focus title', 'focus description' (no change). Chromium and Firefox `errors` are empty.

## Source reading
leptos_i18n 0.6.4 sources and its book (`declare/03_plurals.md`, `usage/10_t_plural.md`) and Leptos macros were read in `~/.cargo/registry/src/` to debug; docs.rs pages returned 404.
