# Inbox in Iced — implementation notes

## Facts

- **Framework:** Iced **0.14.0** (iced_widget 0.14.2, crates.io latest stable), features `image`, `canvas`, `tokio`; `rust-i18n` 3, serde_json, chrono. Renderer: Iced's default (wgpu with tiny-skia fallback).
- **Toolchain:** Rust 1.98.1, edition 2024. **Licence:** Iced MIT (app: none set).
- **Directory:** `iced/` (`data/` is the fixture, copied there by `bin/data.sh`; `INBOX_DATA` overrides).
- **Build:** `cd iced && cargo build --release`
- **Run:** `iced/target/release/inbox-iced`
- **Binary:** **20 457 352 bytes** stripped (opt 3, `strip`, thin LTO).
- **Build times** (through capped, load average 35–40, sccache warm; rough): deps-only stub build was quick (sccache hits, not timed precisely); incremental after editing `ui.rs`: **19.7 s** cargo, **88 s** wall including capped's wait. No cold, sccache-less build.
- **LOC (tokei):** Rust 1 483 code lines (1 585 total; `main.rs` 754, `ui.rs` 663, `data.rs` 183 wc lines; `data.rs` is copied from the egui app) + 56 lines YAML.
- **Time to write:** about 10 min of file time (Cargo.toml 21:49 → last edit 21:57 on 2026-11-27) after the egui app, whose `data.rs` and locale file were reused. Not a person's time.
- **Backend:** native **Wayland** was checked for first frame, focus (sway reports the window focused at start) and idle CPU. The click-through walk ran under **X11/XWayland** with xdotool, because the sandbox seat has no pointer.
- **Reading framework source:** I read the registry source (`~/.cargo/registry/src/*/iced-0.14.0`, `iced_widget-0.14.2`) to get the API right: `application` builder, `listen_with`, `operation::scroll_to`/`focus`, `scrollable::on_scroll`, canvas `Text`, `stack`/`opaque`. No other source.

## How each requirement is met

| Need | Means |
|---|---|
| Virtualised list | **Iced has no lazy list.** `scrollable` holds a column of a top spacer, only the visible rows (+3) and a bottom spacer; the offset comes from `on_scroll`, and keyboard moves use `operation::scroll_to`. Row heights are fixed 64 px, and animated rows get an in-between height. |
| Search / sort / filter | Same plain-Rust view index as the egui app (AND of words over title, author, tag; lowercase sort, id-desc tiebreak). No debounce. |
| i18n | `rust-i18n` 3, same `locales/app.yml` as egui. Iced has no i18n of its own. |
| Japanese | Works with no setup: cosmic-text finds the system CJK font by fallback (seen in the screenshots). |
| Chart | `canvas` widget with `fill_rectangle`/`fill_text` (12 weeks, nice y-max). |
| Dialog | `stack` + `opaque(mouse_area(..))` over the whole app. Iced cannot scale a subtree, so it fades and rises 8 px (fade only with reduced motion). |
| Animation | Hand-driven: a `window::frames()` subscription only while something animates, with times kept in state; fades are an alpha-overlay rectangle over the subtree. Nothing is subscribed at rest. |
| Theme | Custom `Theme::custom` palette plus our own `Pal` for colours; Light / Dark / System (system through `iced::system::theme()`). |
| Accessibility | **None.** Iced 0.14 has no AccessKit integration. The AT-SPI check showed no `inbox-iced` application at all (egui's app listed 13 named list items). Screen readers cannot use it. |

## Session (SPEC §9) — walked once under XWayland

Steps 2–16 work: detail pane; scrolling the list; search "render crash" gives **133** results; Down+Return opens the first one; Edit tab shows "Title is required" with Save disabled; typing, 3-paragraph body, Save keeps the record on top; theme toggle; Japanese Settings dialog with relayout; Close issue fades the row out and selects the next. Screenshots `a*.png`, `b*.png`, `m1.png`, `m2.png`.

**Idle CPU:** 0 clock ticks over 10 s (Wayland build). RSS 248 MB with 10 000 records.

## DECISIONs

- DECISION: same search rule and results as egui (133, not the SPEC's 221; see egui NOTES).
- DECISION: no debounce; lowercase sort with id-desc tiebreak; dark default in the sandbox.
- DECISION: titles are cut by an estimated text width and given "…" by hand (Iced text has no ellipsis).
- DECISION: dialog fades and rises instead of scaling 0.96→1 (no transforms in Iced).
- DECISION: avatars are decoded to `image::Handle`s at start (24 of them).

## Easy / hard

- **Easy:** Elm-style update/view keeps state obvious; theming and layout with `row`/`column`/`container` is quick; canvas chart is simple; 0 % idle for free.
- **Hard:** no virtualised list; no ellipsis, transform, scale or text selection; fades need overlay tricks; an absolute pinned layout needs fixed spacers; buttons are not focusable, so Tab traversal and focus return after the dialog are missing; Escape/Down/Enter have to come from a global event subscription; `pick_list` needs a Display wrapper for translated labels; the API shifted between 0.13 and 0.14 (`application(boot, update, view)`, `widget::Id`).

## Unmet SPEC requirements

- "221 results" (fixture gives 133).
- **Accessibility:** none, not implementable in 0.14.
- **Keyboard focus:** no Tab order, no focus return to the Settings button after the dialog closes (buttons aren't focusable).
- Dialog scale animation replaced by fade + rise.
- Click without prior pointer motion not verified under Wayland (no pointer in the sandbox).
