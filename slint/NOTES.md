# Mail in Slint (native)

This one crate holds two entries:
- `slint`: the native app. Its notes are this file.
- `slint-wasm`: the web build of the same crate. Its notes, code list and excerpts are in `slint-wasm/`.

All the code is shared except for two pairs of files:
- the entry points: `src/main.rs` and `src/native.rs` for native, `src/web.rs` for the web;
- the root `.slint` file: `ui/app.slint` for native, `ui/web.slint` for the web.

Each entry has its own `code.json`, naming exactly the files that its build compiles.

## Versions and licences

- Slint 1.19.1 (`slint`, `slint-build`).
  - Licence: GPL-3.0-only, or the Slint Royalty-free 2.0 licence, or a commercial licence. A desktop mail client fits the royalty-free licence.
  - Default features: the winit 0.30.13 backend, the femtovg 0.28.0 renderer (OpenGL), and AccessKit.
  - The `fluent` style is set in `build.rs`.
- `mail-parser` 1.0.2 (Apache-2.0 or MIT) parses MIME.
- `mail-builder` 0.4.4 (Apache-2.0 or MIT) writes drafts. It runs without default features, so it does no hostname lookup.
- `ammonia` 4.2.5 (MIT or Apache-2.0) sanitises HTML.
- `scraper` 0.24.0 (ISC) walks the clean DOM.
- `image` 0.25 decodes PNG, JPEG and GIF.
- `ehttp` 0.7 fetches remote images.
- Rust 1.98.1 (`rustc --version` is logged in each build log). The release profile is opt-level 3, thin LTO, 4 codegen units, stripped, panic=abort.
- The binary is 28.0 MB.

## Build and run

```sh
cd slint
CARGO_TARGET_DIR=$S/fix-targets/review-3/slint CAPPED_MIN_FREE_G=90 $S/bin/capped \
  mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; cargo build --release'
MAIL_STORE=$S/review3/corpus-large $S/fix-targets/review-3/slint/release/mail
```

**Environment variables**
- `MAIL_STORE` is the folder of `.eml` folders. The default is `corpus/small`.
- `MAIL_DRAFTS_DIR` is where drafts go. The default is `$MAIL_STORE/Drafts`.
- `MAIL_SAVE_DIR` is where saved attachments go. The default is the current folder.

**Tests**
- `cargo test --release` runs the html tests (3) and the search agreement test.
- `MAIL_STORE_LARGE=$S/review3/corpus-large cargo test --release --test search` adds the large set.

## MIME: mail-parser

**How the store loads**
- `Store::open_dir` reads every `.eml` of the four folders.
- `parse_one` parses each message with `mail_parser::MessageParser::new()` and keeps a summary: sender, date, threading ids, snippet, search words, attachment flag. Every core takes a slice (`parallel_map`, up to 8 threads).
- The raw bytes are not kept. A message is read and parsed again when it is opened.

**What mail-parser handled**
- RFC 2047 headers and charsets (UTF-8, ISO-8859-1).
- Quoted-printable and base64.
- multipart/alternative, related and mixed.
- `cid:` parts, through `content_id`.
- Address lists.

**What we wrote ourselves**
- The mbox reader for the web build (`split_mbox`, `unescape_mboxrd`).
- Threading, from `Message-ID`, `In-Reply-To` and `References` (`rethread`).

## HTML

**How it is shown**
- Slint has no HTML or web view. Its one rich-text element is `StyledText`, which takes a CommonMark subset plus `<u>` and `<font color>`.
- So `html.rs` sanitises the mail with ammonia and walks the clean DOM with scraper into a list of blocks: text paragraphs, images and rules.
- Each block carries what StyledText cannot do itself: font size, weight, alignment, background colour, quote depth and the space above it.
- `BlockView` (`ui/parts.slint`) draws one block, and a `VerticalLayout` stacks them on a white sheet.

**What renders**
- Inline CSS and presentational attributes:
  - `color`, `background(-color)`, `bgcolor`, `font-size`, `font-weight`, `font-style`, the `font` shorthand, `text-align`, `align`, `text-decoration`;
  - `<font color size>`, `<b>`, `<i>`, `<u>`, `<s>`, `<center>`, `h1`–`h6`, `blockquote` (drawn as quote bars), `hr`, `li` (drawn as bullets).
- Background colours, one per block.
- Links. StyledText's links call `open-link`, and only `http(s):` and `mailto:` URLs open.
- `cid:` images, from the message's inline parts.
- Remote images after Load images, fetched with ehttp and decoded off the UI thread.
- RTL: a block whose first strong character is RTL is drawn right-aligned.

**What does not render**
- Tables. Every cell becomes its own block, stacked in document order, so a two-column layout reads as one column.
- `<style>` blocks. ammonia removes them, so only inline styles apply.
- Web fonts. Text uses the app's face at the mail's size and weight.
- Widths, padding, borders, rounded corners and CSS `url()` backgrounds.
- `dir` on its own (direction comes from the text), bidi inside a line, and `<pre>` spacing.

**Sanitiser**
- ammonia's defaults, plus `<font>`, the presentational attributes above, the `cid:` URL scheme, and `<title>` dropped with its content.
- `<script>`, `<style>`, forms, frames, `on*` handlers and `javascript:` URLs never reach the walker. `html::tests::hostile_markup_is_gone` checks this.
- The walker only knows text, images and rules, so nothing else could run anyway.

## The rest

- **i18n:**
  - Slint's `@tr()` with gettext catalogues (`lang/{en,ja}/LC_MESSAGES/mail.po`), bundled at build time (`with_bundled_translations`).
  - `select_bundled_translation` switches language at run time.
  - Dates and numbers are formatted in `app.rs` for each language.
  - `tools/po.py` extracts the strings.
- **Virtualisation:**
  - `ListView` over a custom `Model` (`Rows`) that builds each row's data on demand from the store.
  - Only the visible 72 px rows are instantiated.
  - A new query resets the model, so nothing is copied per row.
- **Search:**
  - A scan with no debounce. `edited` calls Rust on every key, and Rust ranks every conversation in the folder (SPEC §3).
  - Words are lowercased and prefix-matched. CJK queries match substrings.
  - Results: small 28/28 and large 28/28 against `corpus/search.py`, through both loaders (`tests/search.rs`). No row field differs.
- **Highlight:** the matched ranges are drawn bold in the accent colour, through StyledText. StyledText cannot elide, so the marked subject and sender are clipped at the row's edge where plain text would get an ellipsis.
- **Icons:** the `corpus/icons` SVGs, loaded with `@image-url`. Slint renders SVG itself, and `colorize` tints them to the theme.
- **Motion:**
  - `animate` blocks for the row leaving on archive, the composer, the dialogs and the preview.
  - Reduce motion (the settings switch) keeps the fades and drops the movement.
  - Slint 1.19 exposes no system reduced-motion setting, so the switch defaults to off.
- **Accessibility:**
  - Slint's AccessKit roles are set on the list, rows, buttons and fields.
  - Composer errors are each field's `accessible-description`.
  - The dialog and the image preview use the `groupbox` role: there is no dialog role.
- **Idle:** 0.00 % CPU and 0 frames per second while idle. That is Slint's own event loop. The caret blinks only while a field has focus.

## What was hard

- **No HTML view.** Everything in the HTML section is a translation into StyledText blocks, and tables are where it shows.
- **StyledText is narrow.**
  - It takes markdown, not spans: a run's emphasis markers must touch non-space text, or CommonMark ignores them (`emphasis_markers_touch_text`).
  - It has no elision and no per-run size.
- **ListView needs equal rows.** It virtualises fixed slots, so the archive animation slides the rows below inside their own slots rather than moving the list.
- **The off-screen driver's Ctrl+A.**
  - `harness/shots/native.py` and the session send Ctrl+A as `wtype -M ctrl a -m ctrl`, which is only a modifier-state change.
  - winit's Slint backend reads modifiers from key events. It never sees Control, so it inserts "a" (the session's steps 22–25 add "a" to To, and BackSpace removes it again).
  - With a real `Control_L` press around the key (`-M ctrl -P Control_L a -p Control_L -m ctrl`), Slint's own select-all works in every field. The shots in `$d/shots/slint` were taken with that change to a local copy of `native.py`.
  - A real keyboard sends the Control key, so the app has no Ctrl+A code of its own. The harness needs the change (reported to the lead).

## The session (SPEC §9, large store)

`harness/native/run.sh ljos,slint session`, ROUNDS=1, on `$S/review3/corpus-large`.
- All 36 steps ran.
- First frame 867 ms. First frame that answers input 902 ms.
- Settled PSS 293 MiB. Idle CPU 0.00 %. 2.1 wakeups a second while idle.
- PageDown ×200: p95 frame interval 34.9 ms.
- Typing "quarterly report" took up to 84 ms a frame, because each key runs a full scan of the 12 000 messages. Other steps answer in 3–67 ms.
- Steps 22–28 (the composer) show no lag numbers, for both runtimes, because of the harness Ctrl+A above: the To text did not change.

## Code measures

`SLINT_LSP=<a wrapper: slint-lsp 1.19.1 reads no stdin from `-`, so `format -` runs as `format /dev/stdin`>` `python3 harness/code-measures.py slint`: 30 051 tokens, 134 661 chars, 30 444 gzip bytes, 10 files (`code-measures.json`). slint-lsp 1.19.1 was installed with `cargo install slint-lsp --locked --version 1.19.1`.

## What is missing from SPEC

- Tables keep no layout (see HTML).
- The marked subject and sender clip instead of eliding.
- Reduce motion does not follow a system setting: Slint does not expose one.

## DECISIONs

- DECISION: HTML is sanitised by ammonia and drawn as StyledText blocks. Slint has no HTML view, and an embedded web view would not be Slint.
- DECISION: the Cc field sits in the composer's bottom bar, so the pinned To, Subject and Body boxes stay where SPEC puts them.
- DECISION: the composer fields' placeholders are their labels.
- DECISION: Reduce motion defaults to off, because Slint gives no system setting to follow.
- DECISION: matched text is drawn bold in the accent colour, and marked rows use StyledText, which cannot elide.
- DECISION: search is a scan with no debounce.
- DECISION: the settings dialog and the image preview use the `groupbox` accessible role.
- DECISION: moving the selection does not open a conversation. Enter or a click opens it.
- DECISION: Archive acts only in the Inbox (SPEC §4); elsewhere the button does nothing.
- DECISION: mail-builder runs without its hostname feature, and drafts carry their own Message-ID.
- DECISION: no app-level Ctrl+A handling. Slint's widgets select all when a real Control key event arrives, and the harness fix belongs in `harness/`.
