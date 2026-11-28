# Inbox in Dioxus

- **Framework**: Dioxus 0.7.10 (web renderer, CSR), Rust 2024 → wasm32. Licence MIT OR Apache-2.0. `dx` CLI 0.7.x. i18n: dioxus-i18n 0.6.0 (Fluent).
- **Build**: `dx build --release --platform web`
- **Run**: `node harness/web/server.mjs dioxus/dist <port>`; session: `node harness/web/session.mjs --url http://127.0.0.1:<port>/ --browser chromium|firefox --repeat 1 --out <file>`
- **Dist**: `dioxus/dist/` (copy of `dioxus/target/dx/inbox/release/web/public`). wasm 796 816 B; gzipped code only (wasm+js+css+html) 339 611 B; **gzip transfer with data/avatars 963 773 B (~1.01 MB measured by the session)**.
- **Build times** (through capped, on a loaded shared machine, queue waits included): clean 215 s (cache of deps warm); incremental 11.3 s client build, 59 s wall including the queue.
- **LOC (tokei)**: Rust 872 (2 files: main.rs, model.rs), CSS 147, FTL/other 119; total 1138 code lines.
- **Time to write**: about 34 min from the `.start` marker to the passing sessions, plus planning before the marker; the later Leptos port is not counted.
- **Idle**: Chromium 0.5 % CPU, PSS 193 MB; Firefox 0.75 %, PSS 415 MB.

## Means
- Virtualisation: hand-written windowed list (ROW_H 64, overscan 4, a sizer div, rows placed with `translateY`, keyed `for`). No maintained Dioxus virtual-list crate was fit for variable scroll containers, so the windowing is ~60 lines.
- Search/debounce: signal plus a 150 ms debounce (DECISION, inside SPEC §3's allowance) via `gloo-timers` future cancelled on the next keystroke.
- i18n: dioxus-i18n 0.6.0, `.ftl` files in `locales/` (en, ja), plural selectors in Fluent. Fluent wraps interpolated values in U+2068/2069; a local `t!` wrapper macro strips them so text and counts read clean.
- Chart: SVG `<rect>`/`<text>` built from signals, bars animated with CSS transitions.
- Dialog: native `<dialog>`, opened with `showModal()` through `eval`/web-sys; Escape and backdrop come for free.
- Animations: CSS only: transform transitions, keyframes for insert, `@starting-style`, ghost row for remove.
- Theme: CSS custom properties keyed on `data-theme` on `:root` (light, dark, system).
- Reduced motion: `data-motion` on `:root` plus `@media (prefers-reduced-motion)`; the setting reduces movement, it does not snap everything.
- Accessibility: Chromium aria snapshot (59 rows) shows searchbox, combobox, navigation, listbox with option rows (`aria-selected`, posinset/setsize), region, tablist/tab, headings, buttons.

## Hard / easy
- Easy: signals and rsx are terse, keyed lists work, hot-path updates are cheap; `public/` dir copies fixture data to the dist root.
- Hard: Dioxus rejects static string keys ("Key must not be a static string", fixed by interpolation); `Dioxus.toml` schema errors (`missing field dev`, removed `[web.resource]`); Fluent bidi isolates in output; the `dx` bundle emits hashed asset names, so the dist has to be copied from the `public/` dir.

## Workarounds
- `t!` wrapper stripping U+2068/2069. Interpolated key `ins-{open}` for the Insights panel so it remounts. Minimal Dioxus.toml.

## DECISIONs
- Hand-written windowing instead of a crate. 150 ms search debounce. Fluent `t!` wrapper. Reduced motion reduces movement only. Open count: see unmet.

## Unmet / discrepancies
- SPEC §9 "221 open issues" is unreachable: the fixture yields **133** matches for the search (187 across all statuses; body and assignee change nothing), same as the Solid app's notes. Every named session step has a `lag_ms` except 'focus search', 'focus title', 'focus description', which change nothing. Chromium and Firefox `errors` are empty.

## Source reading
Framework and crate sources (dioxus-i18n, the Fluent bundle behaviour, dx's asset handling) were read under `~/.cargo/registry/src/` to debug; docs.rs pages returned 404.
