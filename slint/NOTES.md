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
- `cargo test --release --config 'profile.release.panic="unwind"'` runs the html tests (3) and the search agreement test.
- `MAIL_STORE_LARGE=$S/review3/corpus-large cargo test --release --config 'profile.release.panic="unwind"' --test search` adds the large set.
- The `--config` is needed: the release profile aborts on panic, and with the library also a `cdylib` (for the web) a plain `cargo test --release` builds the library twice, once per panic strategy, and fails (`no method named run`, "requires panic strategy abort").

## MIME: mail-parser

**How the store loads**
- `Store::open_dir` reads every `.eml` of the four folders.
- `parse_one` parses each message with `mail_parser::MessageParser::new()` and keeps a summary: sender, date, threading ids, snippet, search words, attachment flag. Every core takes a slice (`parallel_map`, up to 8 threads).
- The raw bytes are not kept. A message is read and parsed again when it is opened.
- An opened message's attachments are not decoded until Open, Save or the preview asks for one (`Attachment::data`); the card's size is counted without decoding (`decoded_size`: base64 by the rules of mail-parser's tolerant decoder, since its own `decoded_len` decodes a part with one stray byte in a new buffer to measure it; PR #20 review). Images are decoded at open, for their thumbnails (FAIRNESS B11, shared with slint-wasm).
- A part with a Content-ID is decoded at open for a `cid:` (`inline_parts`) when it is an image by type, or when its type says nothing (`application/octet-stream` or none), an HTML `<img>` shows its Content-ID and its bytes sniff as an image this build decodes (`image::guess_format`, PNG, JPEG or GIF): some mailers label inline images that way. Such a generic part is sniffed from its first 16 decoded bytes (`decoded_prefix`), and decoded whole only when they are an image's, so a large PDF shown by an `<img>` stays encoded (`store::tests`, which count the bytes decoded). The prefix is decoded into a fixed 16-byte buffer by the rules of the decoder that decodes the whole part, mail-parser 1.0.2's, and nothing is allocated whatever the input: base64 group by group, with the scanner that counts an attachment's size (`Base64Groups`: symbols, `=` closing a group, every other byte skipped), quoted-printable byte by byte (`qp_prefix`: escapes in either case, soft breaks padded with spaces or tabs, malformed escapes kept, trailing white space held until a line break drops it or a byte keeps it, bare CRs dropped). Before, the prefix came from mail-parser's own decoder given a cut of the encoded part, and that decoder reserves room for all of the bytes it is given: 1 MiB of spaces after the first 12 base64 symbols put most of it in the cut, and a PDF allocated about as much to be found not to be an image (PR #20 review; `tests/open_encoded.rs` now opens such a PDF behind six kinds of 1 MiB run, and fails at 64 KiB). Two properties are tested over 4 000 generated bodies each: for quoted-printable the prefix is the whole decoding's first 16 bytes (soft breaks padded by up to 30, or thousands of, spaces and tabs, hundreds of soft breaks in a row, CRLF and LF, lowercase hex, bare CRs and malformed escapes), and for base64 the groups are the decoder's output and the prefix its first 16 bytes (long runs of spaces, CRLFs, stray bytes and `=`s, and runs of symbol-pad pairs, alone or before an image's signature). A GIF behind 30 `A=` pairs, which decode to nothing, is shown (PR #20 review, CodeRabbit; 77e2e5a cut the base64 after 24 symbols, all of them pairs', and sniffed nothing). A GIF whose first line is `G=` and 20 spaces is shown (PR #20 review; 8e2bde0's own escape counter took `=` and the spaces as decoded bytes, sniffed `G` and padding, and hid it). Any other part with a Content-ID, a PDF say, waits for Open or Save (`tests/attachments.rs`).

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
- **Highlight:** each matched range is a box of `Theme.highlight` (SPEC §3's highlight colour, light and dark) under the line's own plain `Text`, which still elides when the line does not fit (SPEC §2). `marks()` in `app.rs` hands the row each match as the text before it and the run; `MarkBox` in `ui/parts.slint` measures both in the line's font and stops the box where the ellipsis starts. A right-to-left subject is measured from its right edge.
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
  - It has no elision and no per-run size, so the search marks are not StyledText: they are boxes measured under a plain eliding `Text` (Highlight above).
- **ListView needs equal rows.** It virtualises fixed slots, so the archive animation slides the rows below inside their own slots rather than moving the list.
- **The off-screen driver's Ctrl+A.**
  - The harness used to send Ctrl+A as `wtype -M ctrl a -m ctrl`, which is only a modifier-state change.
  - winit's Slint backend reads modifiers from key events. It never saw Control, so it inserted "a".
  - `harness/shots/native.py` and the session now press a real `Control_L` around the key, and Slint's own select-all works in every field. A real keyboard sends the Control key, so the app has no Ctrl+A code of its own.

## The session (SPEC §9, large store)

`LJOS_UI=… LJOS=… APPS=<{"slint": target/release/mail}> ROUNDS=1 MAIL_STORE=$S/review3/corpus-large harness/native/run.sh ljos,slint session`, after the highlight and header changes (report: `$d/smoke-slint/session/round-0/report.md` in the review-3 scratch). The machine's load average was 93–99, so times are slow against an idle machine.
- All steps ran, the composer's too: the harness now presses Control around Ctrl+A, so steps 26–28 select, clear and retype To.
- First frame 1 666 ms. First frame that answers input 1 807 ms. Peak 194 MiB.
- Settled PSS 249 MiB. Idle CPU 0.00 %. 2.1 wakeups a second while idle.
- PageDown ×200: p95 frame interval 66.1 ms.
- Typing "quarterly report": lag 74 ms, up to 141 ms a key, because each key runs a full scan of the 12 000 messages.

## Code measures

`SLINT_LSP=<a wrapper: slint-lsp 1.19.1 reads no stdin from `-`, so `format -` runs as `format /dev/stdin`>` `python3 harness/code-measures.py slint`: 30 407 tokens, 135 992 chars, 30 688 gzip bytes, 10 files (`code-measures.json`; 30 118 / 134 990 / 30 513 before the window filled). slint-lsp 1.19.1 was installed with `cargo install slint-lsp --locked --version 1.19.1`.

## What is missing from SPEC

- Tables keep no layout (see HTML).
- Reduce motion does not follow a system setting: Slint does not expose one.

## DECISIONs

- DECISION: the window fills its host. Slint has no anchors: each pane binds its geometry to `root.width` and `root.height` (`list-w`, `pane-x`, `pane-w` on the window). The sidebar keeps 220 and Settings sits at its bottom; the list keeps 480 and gives way to 360 first below 1280 wide; the message pane, composer and attachment strip take the rest and reach the bottom. `min-width: 924px; min-height: 480px`; the preferred size stays 1280 × 800, where every value is the old pinned one, so the measured runs do not move.
- DECISION: under a 560 px message pane, Reply and Archive close up to their icons and Star and Unread move up, so HTML | Plain keeps its place at the right. The row's date, paperclip and star follow the row's width.
- DECISION: the Settings dialog is centred; the image preview is at most 1024 × 640, 128 px in from the sides and 80 px from the top and bottom.
- DECISION: HTML is sanitised by ammonia and drawn as StyledText blocks. Slint has no HTML view, and an embedded web view would not be Slint.
- DECISION: the Cc field sits in the composer's bottom bar, so the pinned To, Subject and Body boxes stay where SPEC puts them.
- DECISION: the composer fields' placeholders are their labels.
- DECISION: Reduce motion defaults to off, because Slint gives no system setting to follow.
- DECISION: matched text is marked by a highlight-coloured box measured under the line's plain `Text`, not by StyledText, so a marked row elides like any other (SPEC §2, §3); the bold accent is not used, since the highlight colour draws.
- DECISION: search is a scan with no debounce. It is the scan egui and iced run over the same mail core, and its per-key lag is among the lowest measured (FAIRNESS B10); a debounce would change what the search step times.
- DECISION: the native window shows first, with an empty store, and the store is read on a thread and handed over with `slint::invoke_from_event_loop` (FAIRNESS B10), as egui and iced do. It used to be read before the window opened.
- DECISION: the reading pane's header is as tall as its lines (at least 96 px), and the blocked-images bar and the body sit under it, so a two-line subject or a Cc line never draws over the body.
- DECISION: the tests run with `--config 'profile.release.panic="unwind"'`; a plain `cargo test --release` already failed at HEAD (f9cb698) because the release profile aborts on panic and the library is also a cdylib.
- DECISION: the settings dialog and the image preview use the `groupbox` accessible role.
- DECISION: moving the selection does not open a conversation. Enter or a click opens it.
- DECISION: Archive acts only in the Inbox (SPEC §4); elsewhere the button does nothing.
- DECISION: mail-builder runs without its hostname feature, and drafts carry their own Message-ID.
- DECISION: no app-level Ctrl+A handling. Slint's widgets select all when a real Control key event arrives, and the harness fix belongs in `harness/`.
