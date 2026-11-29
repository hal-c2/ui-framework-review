# Mail in Iced (native)

> **Status: not built.** This source has never been compiled. The data drive had 82–84 G free, under capped's 90 G floor, so `capped` exited 75 and the build did not run (2026-11-29). There is no binary, no session, no search run and no pictures for this entry. Everything below describes the code as written, not measured behaviour.

This one crate holds two entries:
- `iced`: the native app. Its notes are this file.
- `iced-web`: the web build of the same crate. Its notes are in `iced-web/`.

What differs between them is `src/platform.rs` (behind `cfg(target_arch = "wasm32")`) and the two `main`s in `src/main.rs`.

## Versions and licences

- Iced 0.14 (iced 0.14.0, iced_widget 0.14.2, iced_winit 0.14.1), MIT.
  - Native features: the defaults (wgpu, with iced's tiny-skia fallback when no adapter is found; Wayland and X11 through winit), plus `image-without-codecs`, `svg` and `advanced`.
  - Web features: `wgpu`, `webgl`, `crisp`, `web-colors`, `image-without-codecs`, `svg`, `advanced`.
- The mail core is the egui entry's, copied: `mail.rs` is identical, and `rich.rs` differs in one comment.
  - `mail-parser` 1.0, `mail-builder` 2.0 (no default features), `ammonia` 4, `html2text` 0.17 (`css`), `html5ever` 0.40, `image` 0.25 (PNG, JPEG), `ehttp` 0.7, `rust-i18n` 3, chrono, serde_json, crc32fast.
- The crate is MIT. The release profile is opt-level 3, thin LTO, stripped.

## Build and run

```sh
cd iced
CARGO_TARGET_DIR=$S/fix-targets/review-3/iced CAPPED_MIN_FREE_G=90 $S/bin/capped \
  mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ cargo build --release
MAIL_STORE=$S/review3/corpus-large $S/fix-targets/review-3/iced/release/mail-iced
```

- The one attempt is logged in the lane's `logs/iced-build.log`: "83G free … under the 90G floor; not starting the build", exit 75.
- **Harness entry** (`harness/native/apps.json`): `{"bin": "{target:iced}/release/mail-iced"}`, native Wayland, app id `mail-iced`.
- The environment variables are egui's: `MAIL_STORE`, `MAIL_DRAFTS_DIR`, `MAIL_SAVE_DIR`.
- The search tests are in `mail.rs` (`cargo test --release`), the same as egui's, where they pass small 28/28 and large 28/28. They have not run in this crate.

## MIME: mail-parser

The same as `../egui/NOTES.md`:
- `Store::open_dir` parses the `.eml` files on up to 16 threads, run from an iced `Task` (`platform::load`).
- The web build reads the mbox files through mail-parser's mbox iterator (`Store::open_mbox`).
- Threading, `format=flowed` and the HTML search text are our own.

## HTML

**How it is shown**
- Iced has no HTML view.
- The part is sanitised with ammonia (`mail::sanitize`, as egui) and laid out as lines by html2text's rich renderer (`rich::lines`, as egui).
- `view::html_line` draws each text line as one `rich_text` of `span`s on the white sheet. Images become `image` widgets.

**What renders** (by the code)
- Bold and semibold (real weights), italic, code, strike-through, text colour and span background colour.
- Links, through `span.link` and `on_link_click`, opened with `xdg-open` (a new tab on the web). They are whatever schemes ammonia keeps: `javascript:` is already gone.
- Headings h1–h6.
- `cid:` images, decoded with the image crate, at their declared size and capped to the sheet.
- Remote images after Load images, fetched with ehttp. Before that, each is an empty box of its declared size with its alt text.
- RTL: a line whose first strong character is RTL is right-aligned. cosmic-text does bidi inside the line, so links in RTL lines stay clickable.

**What does not render**
- These are html2text's limits, as in egui:
  - tables (one cell per line);
  - `<style>` blocks (ammonia removes them);
  - web fonts;
  - block backgrounds, widths, padding, borders and alignment.
- On the web there are no italic or monospace faces: those spans use the regular subset.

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
- **Accessibility:** none. Iced 0.14 has no AccessKit integration, so screen readers see nothing (round 2's check found no AT-SPI application).
- **Idle:** nothing subscribes at rest. The 500 ms caret blink is iced's own and cannot be set.
- **Theme:** Light, Dark or System, through `system::theme()` and `system::theme_changes()`.

## What was hard

- **No lazy list, no subtree opacity, no scale, no focus chain.** Each is written in the app (see above).
- **No accessibility at all.**
- **Not compiled.** The API was checked against the iced 0.14 registry source, but nothing has been built, so type errors are likely on a first build.

## The session

Not run: there is no binary.

## What is missing from SPEC

- Everything is unmeasured.
- Accessibility (SPEC's roles and names) cannot be met in Iced 0.14.
- Tables keep no layout, as in egui.

## DECISIONs

- DECISION: one crate for `iced` and `iced-web`, with the egui entry's mail core copied in.
- DECISION: commit the source unbuilt, rather than keep round 2's issue tracker, because capped refused the build (exit 75, disk floor). The lane ran it once, as the brief says.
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
