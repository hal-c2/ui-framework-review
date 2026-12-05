# Mail in Iced (native)

> **Status: built and run** (2026-11-29, rustc 1.98.1). The search tests pass on both stores, the scripted session runs to the end, and the pictures were taken in light and dark. Accessibility is the gap: Iced 0.14 exposes nothing to a screen reader.

This one crate holds two entries:
- `iced`: the native app. Its notes are this file.
- `iced-web`: the web build of the same crate. Its notes are in `iced-web/`.

What differs between them is `src/platform.rs` (behind `cfg(target_arch = "wasm32")`) and the two `main`s in `src/main.rs`.

## Versions and licences

- Iced 0.14 (iced 0.14.0, iced_widget 0.14.2, iced_winit 0.14.1), MIT, on wgpu 27.0.1, winit 0.30.13 and cosmic-text 0.15.0.
  - Native features: the defaults (wgpu, with iced's tiny-skia fallback when no adapter is found; Wayland and X11 through winit), plus `image-without-codecs`, `svg` and `advanced`.
  - Web features: `wgpu`, `webgl`, `crisp`, `web-colors`, `image-without-codecs`, `svg`, `advanced`.
- The mail core is the egui entry's, copied: `mail.rs` is identical, and `rich.rs` differs in one comment.
  - mail-parser 1.0.2, mail-builder 2.0.1 (no default features), ammonia 4.2.5, html2text 0.17.4 (`css`), html5ever 0.40.1, image 0.25.10 (PNG, JPEG), ehttp 0.7.3, rust-i18n 3.1.5, chrono, serde_json, crc32fast.
- The crate is MIT. The release profile is opt-level 3, thin LTO, stripped. The binary is 25.2 MB.

## Build and run

```sh
cd iced
CARGO_TARGET_DIR=$S/fix-targets/review-3/iced CAPPED_MIN_FREE_G=90 $S/bin/capped \
  mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ cargo build --release
MAIL_STORE=$S/review3/corpus-large $S/fix-targets/review-3/iced/release/mail-iced
```

- **Harness entry:** `iced/apps.json`, `{"command": ["{target:iced}/release/mail-iced"]}`, native Wayland, app id `mail-iced`. `{target:iced}` must resolve to the iced target itself: pass `TARGETS=$S/fix-targets/review-3`, or `CARGO_TARGET_DIR=$S/fix-targets/review-3/iced`. A run with `CARGO_TARGET_DIR=$S/fix-targets/review-3` looks for `review-3/release/mail-iced` and the app "exits" with no frame.
- The environment variables are egui's: `MAIL_STORE`, `MAIL_DRAFTS_DIR`, `MAIL_SAVE_DIR`.
- **Search check:** `MAIL_STORE_LARGE=$S/review3/corpus-large cargo test --release` runs `mail::tests::search_cases_small` and `search_cases_large` (without the variable the large one skips). Both agree with SPEC's cases, 28 of 28 on each store, as do the two `rich` tests (hostile HTML, declared image sizes): 4 passed, 0 failed.

## MIME: mail-parser

The same as `../egui/NOTES.md`:
- `Store::open_dir` parses the `.eml` files on up to 16 threads, run from `Task::perform(platform::load(), …)` (`src/app.rs:235`), the form iced's docs give for asynchronous work: the window shows first ("0 conversations") and the rows arrive as a `Loaded` message.
- The web build reads the mbox files through mail-parser's mbox iterator (`Store::open_mbox`).
- An opened message's attachments are not decoded until Open, Save or the preview asks for one (`Attachment::data`); the size is `decoded_len`, counted without decoding. Images are decoded at open, for their thumbnails (FAIRNESS B11, shared with the web build). An attached message in base64 (a forwarded `.eml`) is one such file: reading the store, `open` and `Attachment::data` parse with `max_encoded_nesting(0)`, so it is not decoded and parsed when the store is indexed or the message holding it opens (`an_encoded_attached_message_is_decoded_on_open_or_save`).
- Threading, `format=flowed` and the HTML search text are our own.

## HTML

**How it is shown**
- Iced has no HTML view.
- The part is sanitised with ammonia (`mail::sanitize`, as egui) and laid out as lines by html2text's rich renderer (`rich::lines`, as egui).
- `view::html_line` draws each text line as one `rich_text` of `span`s on the white sheet. Images become `image` widgets.

**What renders** (seen in the pictures)
- Bold and semibold (real weights), italic, code, strike-through, text colour and span background colour.
- Links, through `span.link` and `on_link_click`, opened with `xdg-open`. They are whatever schemes ammonia keeps: `javascript:` is already gone (the hostile picture shows the link text and no script).
- Headings h1–h6.
- `cid:` images, decoded with the image crate, at their declared size and capped to the sheet.
- Remote images after Load images, fetched with ehttp (the newsletter-images picture).
- RTL: a right-to-left line, and every line of a right-to-left plain-text paragraph, is a shrunk `rich_text` placed at the right edge of a full-width container (`view::to_end`). Not `align_x(Right)`: for a one-line paragraph Iced 0.14's `text::align` skips the relayout it gives right-to-left text, so cosmic-text right-aligns the line in the full width and Iced anchors it at the right again, which pushed Arabic lines past the sheet's edge. With the default alignment Iced lays a right-to-left line out at its own width and draws it at the left, so the container places it. A paragraph's direction is its first strong character; a blank line or a change of quote depth starts a new one. cosmic-text does bidi inside the line, so links in RTL lines stay clickable.

**What does not render**
- These are html2text's limits, as in egui:
  - tables (one cell per line);
  - `<style>` blocks (ammonia removes them);
  - web fonts;
  - block backgrounds, widths, padding, borders and alignment.

**Sanitiser:** ammonia, configured as in egui.

## The rest

- **i18n:** `rust-i18n` with the egui entry's `locales/app.yml` (en, ja). Iced has no i18n of its own.
- **Virtualisation:**
  - Iced has no lazy list. `rows_view` puts the visible 72 px rows, plus three, between two spacers in a `scrollable`. The window comes from `on_scroll`.
  - The archived row is a ghost row whose height shrinks.
- **Search:** egui's vocabulary index, searched on every `on_input`, with no debounce.
- **Highlight:** matched ranges are mark-background spans in a `rich_text`. Elision measures Paragraphs (`view::measure`, `view::elide`).
- **Icons:** the `corpus/icons` SVGs through iced's `svg` widget, tinted with `svg::Style`.
- **Motion:**
  - A `window::frames()` subscription runs only while something animates.
  - Iced cannot fade a subtree, so a fade is a background-coloured cover or palette alpha.
  - Scaling the dialogs uses a small `Scaled` widget (`widgets.rs`) that applies a `Transformation`.
  - Reduce motion keeps the fades and drops the movement. Native defaults to off; the web reads `prefers-reduced-motion`.
- **Focus:** Iced 0.14 has no focus chain for custom widgets, so `app.rs` keeps its own `Focus` model and draws rings.
- **Composer:** one column, not pinned layers. A `Stack` hands a press to its top layer first and stops once that layer captures it, so a field under the body editor never heard the click that should unfocus it, and two carets blinked at once.
- **Select all:** iced's fields select all only on Ctrl and a lowercase `a`; wtype (and Caps Lock) send `A`, so `app.rs` maps Ctrl+`A` to `select_all` on the focused fields.
- **Accessibility:** none. Iced 0.14 has no AccessKit integration, so screen readers see nothing (round 2's check found no AT-SPI application).
- **Idle:** nothing subscribes at rest. The 500 ms caret blink is iced's own and cannot be set.
- **Theme:** Light, Dark or System, through `system::theme()` and `system::theme_changes()`.

## What was hard

- **No lazy list, no subtree opacity, no scale, no focus chain.** Each is written in the app (see above).
- **No accessibility at all.**
- **Stacked layers and focus:** the first composer was a `Stack`, and clicking the body left the To field focused. The column fixed it.

## The session

`harness/native/run.sh ljos,iced session`, round 0 of 1, large store, `TARGETS=$S/fix-targets/review-3`; report `smoke-iced4/session/round-0/report.md` in the lane's directory. The machine was shared and loaded (one-minute load 56 to 69), so times are high for both runtimes. The session ran on the build before the last RTL change, which moves only right-to-left lines.

- First frame 4963 ms, first frame that answers input 5031 ms. The CPU time to the first frame was 1203 ms: most of the wait was the loaded machine and the large store's parse.
- Peak cgroup memory while starting 1113 MiB, settled PSS 345 MiB, settled private PSS 228 MiB, PSS after driving 259 MiB.
- Idle: 0.01 % of one core, 4.1 wakeups a second, no frames.
- Driven: 42 % of one core; median input-to-frame 21.4 ms, p95 1090 ms. The median frame interval was 32.7 ms.
- Every step ran. The 2000-rows PageDown step showed 187 frames (p50 32.6 ms, 11 over 50 ms).
- The "to typed" step counted no changed frame. One off-screen check with the same clicks and keys (reply, click To, Ctrl+A, BackSpace, type the address) shows the address typed into the To field, so the field works. See "The session's pace" below.

## Re-measure lane (2026-12-04)

Spot checks off-screen on a shared machine (one-minute load 221 to 264); they are not the published numbers.

- **Tiny-skia PageDown (FAIRNESS B17), recorded as iced's renderer.** On the `sw-own` pass (`ICED_BACKEND=tiny-skia`) the 2000-rows step showed 79 frames, p50 78.7 ms, p95 112.3 ms; on the gpu pass 199 frames, p50 32.5, p95 38.7. Sampling each thread's CPU from `/proc` over the same 6.6 s of that step (load 264 on tiny-skia, 221 on the gpu pass): the main thread used 5880 ms on tiny-skia (saturated; about 74 ms for each of its 79 frames) and 1400 ms on the gpu pass (about 7 ms for each of its 199). The samples are each thread's total only: they do not split that time between rasterising, building the view, layout and text shaping, and the two runs drew different numbers of frames at different loads. The likely contributor to the difference is tiny-skia rasterising on the main thread the list pane that a PageDown wholly changes; no profile isolates it (a callgrind run did not get past the first layout, valgrind at that load). The list itself is virtualised (`src/view.rs:301-319`: only the visible rows plus spacers are built), so the entry builds no more than it shows.
- **The session's pace.** The session sends each input 80 ms after the last by default (the PageDown step's keys 33 ms), whatever the window has drawn; how a step's frames, lag and settle are bounded is in `../gpui/NOTES.md`. In egui and gpui a "focus to" click that comes before the composer is drawn misses the To field, and the saved draft keeps the old address (their NOTES, `harness/caveats3.json`). In this lane's two Iced runs "to typed" did draw (35 frames on tiny-skia, 10 on the gpu pass, the first 412 ms after its first key), while "to cleared" drew none, and neither run wrote a draft at "save draft". Why Iced answers the address keys so late was not traced in this lane.

## Pictures

In the lane's `shots/iced/` (not committed): inbox, newsletter, newsletter-images, survey, hostile, composer-error and settings-ja, each light and dark.

## What is missing from SPEC

- Accessibility (SPEC's roles and names) cannot be met in Iced 0.14.
- Tables keep no layout, as in egui.
- The caret blinks every 500 ms while a field is focused (iced's fixed blink), so an idle composer draws.

## DECISIONs

- DECISION: one crate for `iced` and `iced-web`, with the egui entry's mail core copied in.
- DECISION: the app's own Focus model and focus rings, since Iced has no focus chain.
- DECISION: fades through a background cover or palette alpha, and dialog scaling through the `Scaled` widget.
- DECISION: elision by measuring Paragraphs.
- DECISION: remote images through ehttp.
- DECISION: the caret blink is iced's fixed 500 ms.
- DECISION: on the web, fonts are embedded with `.font(include_bytes!)`, and italic and monospace have no face.
- DECISION: the system theme through `system::theme()` and `theme_changes()`.
- DECISION: radios and the checkbox in settings are drawn by hand to SPEC's geometry.
- DECISION: an earlier message's expand height is measured through `sensor`.
- DECISION: native text uses the system fonts.
- DECISION: Save validates again before writing.
- DECISION: the composer is one column, not a `Stack`, so a click elsewhere unfocuses a field (bb4c7d9).
- DECISION: Ctrl+`A` (uppercase, as wtype sends it) selects all in the focused fields.
- DECISION: the "to typed" step's missing frames were checked once off-screen and not rerun.
- DECISION: the tiny-skia PageDown cost is recorded, not changed: it is most likely iced's CPU rasteriser (not isolated by a profile), and the entry builds only the visible rows.
- DECISION: the store's task is written `Task::perform(load, Loaded)`, the form iced's docs use; it was `Task::future(load).map(Loaded)`, the same task.
- DECISION: RTL lines are Shrink text in a right-aligned container, not `align_x(Right)`, since Iced 0.14 skips the RTL relayout for one-line paragraphs.
- DECISION: a change of quote depth starts a plain-text paragraph, so a quote under an English "wrote:" line takes its own direction (egui's `app.rs` still carries the old rule).
- DECISION: left as it is in the fill-all round. The window opens at 1280 × 800 but is resizable and its layout is `Fill` below the fixed 220 px sidebar and 480 px list, so the panes already reach the window's right and bottom edges, as iced-web's do. It has no 924 × 480 minimum and its list does not give way to 360 below 1280 wide.
