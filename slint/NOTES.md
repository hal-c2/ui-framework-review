# Inbox in Slint — notes

## Versions and licence
Slint 1.19.1 (winit backend, femtovg renderer, fluent style), Rust edition 2024, `slint-build` 1.19.1,
`icu_collator` 2 / `icu_locale_core` 2 (Title sort), serde / serde_json.
Slint licence options: GPLv3, royalty-free (with attribution, desktop/mobile/web terms), or commercial.

## Build and run
```
cd slint
cargo build --release
slint/target/release/inbox [data-dir]     # or INBOX_DATA=…; default <manifest>/data
```
Binary: `slint/target/release/inbox`, 22 623 576 bytes stripped (opt 3, thin LTO, strip, panic=abort).
Build times (capped, loaded machine): incremental after touching main.slint = 26.8 s compile, 140 s wall incl. queue wait.
Clean build: NOT measured (would have meant wiping a shared target dir on a loaded machine).
The session was driven by `ljos bench` (harness/native); the implementer's own drive script and pictures are not in this repository.

## Size
Rust `src/main.rs` 657 lines; `ui/*.slint` 1 282 lines (main 977, parts 195, theme 110); Japanese catalogue 204 lines;
build.rs 8. Total 2 157 lines (`wc -l`; tokei not installed). Time to write: not tracked precisely, roughly one long session.

## Means used per feature
- Layout/UI: `.slint` with std-widgets (LineEdit, ComboBox, Button, CheckBox, ScrollView, ListView); Radio and tabs are custom.
- List of 7 017 rows: `ListView` over a hand-written `Model` (`RowsModel`) that builds a row from a `Vec<usize>` view on demand.
- Load/sort/filter/search: Rust. Title sort uses ICU4X collation. No debounce (search is cheap enough).
- i18n: `@tr` with plurals, bundled translations (`lang/ja/LC_MESSAGES/inbox.po`), `select_bundled_translation`. Dates and
  grouped numbers are formatted in Rust. Japanese relayout works (pinned layout holds, CJK renders via femtovg).
- Chart: 12 ISO weeks drawn with Rectangles; Rust computes bins and a nice y extent.
- Animation: states with in/out `animate` (opacity, y), `Timer::single_shot` flips flags; tab slide/fade; detail fade; list
  remove/insert as fade + slide of rows below inside fixed 64 px slots.
- A11y: `accessible-*` properties on rows, nav, buttons, fields. AT-SPI tree (via cua `get_window_state`) lists 46 named
  elements: search, buttons, nav rows, tags, 12 virtualised list rows by title, tabs, form fields. Roles come back empty in
  that tool's output, so role correctness was not verified there.

## Session (SPEC §9) — all steps walked in the sandbox, release binary
Start at 1280×800 with focus; row select, PageDown, search "render crash" (133 results, see below); Down+Return opens the
first result; Edit tab; empty title shows "Title is required" with Save disabled; typing re-validates; body edit; Save moves
the record to the top and returns to Conversation; theme toggle; Settings → 日本語 (all strings, plurals, dates switch);
Close; close issue (animated removal, counter 7 017 → 7 016, neighbour selected); New issue (animated insert, 7 016 → 7 017,
shown at top, Edit tab open); idle 10 s = 0 CPU ticks (utime+stime delta 0). RSS 117 MB after the session.
The modal settings dialog correctly blocked clicks behind it.

## Hard / easy
Easy: virtualised list, bundled translations with plurals, states/animations, std-widgets, 0 % idle out of the box.
Hard: no animated height in a ListView (equal row heights required), globals cannot animate, `row` is reserved, warnings
(deprecated `viewport-*`) fail slint-build, no `dialog` role, no reduce-motion system query, translation extraction tooling
is separate.

## Workarounds
Remove/insert animate opacity and y offsets inside fixed 64 px slots instead of height. Selectable body text is a read-only
TextInput. Settings dialog uses the `groupbox` role. `.po` written by hand.

## DECISIONs
- DECISION: theme cross-fade dropped (a global cannot have `animate`; SPEC marks it optional). Light/dark switch is instant.
- DECISION: "Reduce motion" starts false (no system query in Slint); when on it removes movement and keeps fades.
- DECISION: settings dialog exposed as `groupbox` (no `dialog` role).
- DECISION: translations hand-written, not produced with slint-tr-extractor.
- DECISION: New issue clears search/filter if the new row would be hidden by them.
- DECISION: selection is kept when the selected record leaves the view (not selected-by-position).
- DECISION: closing an issue selects the neighbour and animates the removal.
- DECISION: new issue's default title "Untitled issue" is not translated (it is data, not UI chrome).

## SPEC inconsistencies in the fixture
The fixture has 7 017 open issues (SPEC says 7 051) and "render crash" under Inbox gives 133 (SPEC says 221). Both
recomputed independently in Python from the rule as written; the app follows the data and the rule.

## Unmet / weak
Theme cross-fade; true height animation of removed/inserted rows; clean-build time; tokei LOC; role names unverified in the
AT-SPI dump; no system reduce-motion default; the Edit/Conversation tab slide was not frame-sampled.
