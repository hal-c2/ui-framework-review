# Inbox in egui + eframe — implementation notes

## Facts

- **Framework:** egui / eframe **0.37.0** (crates.io latest), egui_extras 0.37 (image loaders), `rust-i18n` 3, serde_json, chrono, image 0.25.
- **Toolchain:** Rust 1.98.1, edition 2024. **Licence:** egui/eframe MIT OR Apache-2.0 (app: no licence set).
- **Directory:** `egui/` (`data/` is the fixture, copied there by `bin/data.sh`, so `data/issues.json` loads at start; `INBOX_DATA` overrides).
- **Build:** `cd egui && cargo build --release`
- **Run:** `egui/target/release/inbox-egui` (from anywhere; finds `data/` via cwd, else the manifest dir).
- **Binary:** `egui/target/release/inbox-egui`, **22 379 720 bytes** stripped (profile: opt 3, `strip`, thin LTO).
- **Build times** (through capped, on a shared machine with load average 55–60 and other lanes building, sccache warm; read as rough):
  - clean, dependencies only (stub main): **44 s** wall (`clean-build.log`);
  - incremental after editing one `.rs` file: **25.5 s** cargo time, 73 s wall including capped's wait.
  - I did not do a cold, sccache-less full build.
- **LOC (tokei):** Rust 1 373 code lines (1 482 total) in 4 files (`main.rs` 641, `views.rs` 589, `data.rs` 183, `theme.rs` 84, wc lines) + 56 lines of YAML strings.
- **Time to write:** about 23 min wall from `Cargo.toml` to the last edit (21:25–21:47 on 2026-11-27, file times), including fixing the 0.37 API breaks and walking the session. The code was written in one pass from SPEC.md; the figure is not a person's time.
- **Backend:** the binary runs as a native **Wayland** client (xdg-shell, `app_id inbox-egui`, floating 1280×800) and was checked that way: first frame, focus, idle CPU, AT-SPI. The sandbox seat has no pointer, so for my own click-through walk I ran the same binary under **X11 (XWayland, `env -u WAYLAND_DISPLAY`)** and drove it with xdotool. The bench's virtual pointer is what drives the Wayland build.
- **Reading framework source:** I grepped `~/.cargo/registry/src/*/egui-0.37.0`, `eframe-0.37.0` and `egui_extras-0.37.0` for API names that changed in 0.37 (`App::ui`, `global_style`, `all_styles_mut`, `ScrollState::offset`, accesskit setters). No other source was read.

## How each requirement is met

| Need | Means |
|---|---|
| Virtualised list | `ScrollArea::show_rows` with a fixed 64 px row. While a row insert/remove animation runs the heights are not uniform, so only then a hand-written `show_viewport` path draws the visible window. |
| Sort / filter / search | Plain Rust over a `Vec<usize>` view rebuilt on change (`refresh_view`): filter, AND of lowercase words over a per-issue haystack (title, author, tags), sort with an id-descending tiebreak. Chart and counts are cached from the same pass. **No debounce**: it recomputes on the frame of the key. |
| i18n | `rust-i18n` 3 with `locales/app.yml` (en, ja; `%{n}` counts). Locale switches live. |
| Japanese font | **egui ships no CJK font.** Noto Sans CJK JP is read from `/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc` at start and added as a Proportional fallback. On a machine without that file Japanese shows boxes. |
| Chart | Painter (`rect_filled` bars, grid lines, nice y-max); `egui_plot` not used. 12 ISO weeks ending at NOW, for the current filter and search. |
| Dialog | `egui::Modal`; scale 0.96→1 through a transform layer and a fade with `animate_bool_with_time`. Focus returns to the Settings button on close. |
| Animation | `animate_value_with_time` (tab slide+fade, selection fade, row insert/remove). "Reduce motion" setting shortens to a fade rather than snapping. egui has no system reduce-motion query. |
| Theme | Light / Dark / System through `Context::set_visuals_of` + our own palettes (`theme.rs`); the top-bar toggle and the dialog agree. |
| Accessibility | eframe `accesskit` feature. **Checked over AT-SPI** in the sandbox (after setting `org.a11y.Status.IsEnabled`, which egui's adapter waits for): the app registers as `inbox-egui` and exposes the search entry, a combo box, 3 page tabs, 22 toggle buttons, a `list` and **13 `list item`s named by title** (the visible window only — virtualised). Rows carry position-in-set / size-of-set. Validation sets `invalid` + description. |

## Session (SPEC §9) — walked once, all steps work

Step 2 detail filled; step 3 PageDown ×200 scrolls the list; step 6 "render crash" → **133** results; 8 Down+Return opens the first result; 9–13 Edit tab, "Title is required" with Save disabled, validated typing, 3-paragraph text area typing, Save moves the record to the top; 14 theme re-colours; 15 Japanese dialog opens/closes with relayout; 16 Close issue animates the row out and selects the next one.

**Idle CPU:** 0 clock ticks over 10 s on the Wayland build; the app repaints only on input or animation. RSS 220 MB with 10 000 records loaded.

## DECISIONs

- DECISION: the SPEC §9 "221 open issues" cannot be met by the SPEC's own search rule. With the pinned fixture (sha matches; **7 017** open, not the 7 051 in §1) "render crash" with every word in title/author/tag has **133** open matches; any-word gives 2 114. I implemented the rule text (AND over title, author, tag).
- DECISION: no search debounce.
- DECISION: sorting uses lowercase comparison (no locale collation in std); ties break by id descending, which matches Ljós's reference order.
- DECISION: the system default theme is dark in the sandbox, so the first frame is dark; the Light preset is one click.
- DECISION: Down from the search field always lands on the first result (selection cleared first), then Return opens it.
- DECISION: avatars are loaded as files through `egui_extras` image loaders (`file://`), not embedded.

## Easy / hard

- **Easy:** the virtualised list (`show_rows`), live search, and 0 % idle: immediate mode redraws only on events. Layout pinned at exact rects with child Uis is straightforward.
- **Hard:** fine styling: no semibold weight, no icon font (☀/🌙 are glyphs, the settings gear comes from the emoji fallback), and heterogeneous row heights during the insert/remove animation need a custom path. Focus and keyboard routing is manual: Down/Enter from search to the list, focus return after the dialog, list arrow keys through `set_focus_lock_filter`. The 0.37 API moved (`App::ui`, `global_style`), so older snippets fail.
- **First click:** egui reacts to a press only after a pointer move has set hover; a click with no preceding motion in X11 did nothing in my test. Under Wayland the bench's virtual pointer sends enter+motion before the button.

## Unmet SPEC requirements

- "221 results" (see DECISION; the fixture gives 133).
- "Takes keyboard focus at start" verified (sway reports the window focused); "doesn't need a mouse move before a click" is **not guaranteed** under X11 (see above); I did not verify the Wayland pointer case end to end because the sandbox seat has no pointer.
- No tooltips / text-selection extras (not in the SPEC).
