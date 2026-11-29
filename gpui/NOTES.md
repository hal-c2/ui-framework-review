# Issue inbox in gpui

> **Round 3 status: not started.** This is still round 2's issue tracker, not the SPEC.md mail app. The round-3 port (gpui-kit 0.11.0, gpui-component 0.11.0 with TextView html, run as an X11 client through `harness/native/x11.sh`) was not written: capped refused every build on 2026-11-29 (exit 75, the data drive at 82–84 G, under its 90 G floor), and Iced came first in the lane. The Wayland panic under the bench's virtual keyboard was **not re-checked**, since that needs a build.
>
> DECISION: keep round 2's gpui entry intact rather than delete it with nothing to replace it.

## Facts
- Framework: **gpui** as published on crates.io through **gpui-kit 0.11.0** (pins `gpui-pre 0.3.14`, Zed's gpui republished; the crates.io `gpui` name itself is stale). Widgets: **gpui-component 0.11.0** (re-exported as `gpui_kit::component`), `gpui-base 0.11.0`, assets `gpui_kit::assets`. Licence: Apache-2.0 (gpui-kit, gpui-component, gpui). Rust-side extras: rust-i18n 4.2, serde, serde_json, anyhow, unicode-normalization.
- Toolchain: rustup's cargo (stable, edition 2024). No missing system package: Vulkan, Wayland and X11 libs were all present, nothing recorded as a drawback.
- Build: `cargo build --release`
- Run: `gpui/target/release/inbox-gpui [data-dir]` (default data dir `$CARGO_MANIFEST_DIR/data`).
- Binary: `gpui/target/release/inbox-gpui`, 44,667,136 B stripped (release: opt 3, strip, lto thin, cgu 16).
- Build times via capped: clean (deps + app, includes queue wait) ≈ 424 s (.build_start→.build_end); incremental app-only ≈ 107 s.
- LOC (tokei): Rust 1,546 code lines (main.rs 1,397 + model.rs 267 raw lines), YAML locales 58, Cargo.toml 19.
- Time to write: ≥ 27 min of wall time from the `.started` marker to the final check; the marker was set after the first skeleton, so real time is longer (several build/fix cycles of ≈ 2–7 min each).
- Memory: 125 MB RSS after the session. Idle CPU: 1 tick (10 ms) per 5 s ≈ 0 %.

## Means used
- Virtualisation: `v_virtual_list` (gpui-component) with a per-item `Rc<Vec<Size<Pixels>>>` of heights, which also lets the insert/remove animation change one row's height. 10 000 rows, only visible ones built. Keyboard moves use `scroll_to_item`.
- Search: no debounce (DECISION below): lower-cased `hay` per issue is prebuilt, every word must be a substring; filtering 10 000 rows is below a frame.
- i18n: rust-i18n (`locales/app.yml`, `t!`), en/ja, `%{n}` interpolation, plus `component::set_locale`. Numbers are grouped by own `group_thousands` (no ICU).
- Sort by title: own NFKD + strip-combining-marks + lowercase key (no ICU collation).
- Chart: gpui-component `BarChart` (`.appear(false)`), 12 ISO weeks, nice-max axis, value labels, week labels.
- Dialog: `window.open_dialog` (Settings 480×360; language, theme, reduce motion).
- Animations: own `Instant` tweens (`Clock`, `RowAnim`) driven by `window.request_animation_frame()`: row insert/remove, tab slide 24 px + fade 180 ms. `with_animation` was not used because the tweens must follow an app-owned reduce-motion flag.
- Theme: `Theme::change` + `sync_system_appearance`, light/dark/system.
- Accessibility: AccessKit via gpui-pre-linux; `.role()`, `.aria_label`, `.aria_selected`, `.aria_position_in_set`, `.aria_size_of_set`. AT-SPI check (`atspi-tree.txt`): application, frame, 2 headings, 26 buttons, entry, combo box "Sort", list "7,017 issues", 13 list items with SELECTED state, 3 page tabs. Only the visible virtualised rows are exposed.
- Source read to debug (declared): gpui-component-0.11.0 (button, select, input, theme, dialog, list, blink), gpui-base-0.11.0 (input state, blink_cursor, component traits), gpui-kit-0.11.0 (lib.rs, Cargo.toml), gpui-pre-0.3.14 (div.rs, accessibility). No Qt or Slint source and no Ljós bench/inbox code was opened.

## Backend
Opens at 1280×800 by itself, no titlebar (the window is undecorated), focuses the list on start (`cx.activate(true)`), first click works without a mouse move. Native **Wayland** run works on llvmpipe Vulkan (screenshot taken). The §9 session was driven through **XWayland** (`WAYLAND_DISPLAY` unset) with xdotool because wtype cannot click and ydotool is absent; X11 prints MESA/DRI3 warnings only.

## DECISIONs
- No search debounce: filtering is instant on prebuilt `hay`.
- New issue clears the search, sets filter Inbox, selects the new issue, opens the Edit tab, animates the insert.
- Reduce motion is an app flag; `cx.set_reduce_motion(false)` is set because gpui's own switch is all-or-nothing and SPEC §7 forbids snapping everything. Reduced motion shortens movement only.
- Caret blink: `CursorBlink` idle timeout 3 s so an idle app is 0 % CPU (otherwise 5.9 %).
- Title sort via an ICU-less NFKD key.
- Layout uses fixed absolute offsets for the 1280×800 design; settings dialog radios/checkbox use explicit margins.
- AT-SPI only activates when the bus `IsEnabled` flag is true; the check set it by hand (cua-driver was not running).
- Avatars through `img(path)` from the data dir.
- Search count: SPEC says 221 results for its example query, but applying the SPEC's own rule (all words, case-insensitive substring over title, author, tags) to this fixture gives 133. Implemented the rule, not the number.

## Hard / easy
- Easy: entities + `Render`, theme switching, dialog, select, bar chart, virtual list once per-item sizes were understood, i18n via rust-i18n.
- Hard: the docs are thin (read gpui-component source to learn Button `Disableable`, `Select` footers, input blink); no pointer-driving on Wayland in the sandbox; the textarea/select visuals need manual margins; reduce-motion all-or-nothing; the 3.5-minute-plus cold builds.

## What gpui lacks (plainly)
- No stable API: gpui is a Zed internal republished (`gpui-pre`), signatures changed between the versions I tried; gpui-component/gpui-kit are pre-1.0.
- Almost no docs: examples in the repos are the documentation.
- No built-in i18n, number/date formatting, collation or plural rules (rust-i18n and hand-written helpers fill in).
- Accessibility is young: AccessKit wiring exists but is only on when a screen reader enables the bus, roles must be set by hand, virtual lists expose only visible rows.
- Reduce-motion is a single global switch.

## Unmet SPEC requirements
- The search count 221 (see DECISION): 133 shown.
- Light-theme contrast was glanced at only, not measured.
- Reduced-motion checkbox effect was not re-driven after the last build.
- Pointer driving via native Wayland was not exercised (XWayland used).
