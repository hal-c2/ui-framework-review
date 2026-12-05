# Mail in egui + eframe (native)

This one crate holds two entries:
- `egui`: the native app. Its notes are this file.
- `egui-web`: the web build of the same crate. Its notes, code list and excerpts are in `egui-web/`.

All the code is shared. What differs between the desktop and the browser sits in `src/platform.rs`, behind `cfg(target_arch = "wasm32")`:
- where the store comes from;
- where drafts and saved attachments go;
- the reduced-motion setting;
- remote image URLs.

`src/main.rs` also has a native and a web `main` and font loader.

## Versions and licences

- eframe, egui and egui_extras 0.37.0 (MIT or Apache-2.0).
  - Native eframe features: `accesskit`, `default_fonts`, `wgpu` (wgpu 30.0.2), `wayland`, `x11`, `clipboard`, `links`. winit 0.30.13.
  - egui_extras: `image`, `svg` and `http` loaders.
- `mail-parser` 1.0.2 (Apache-2.0 or MIT) parses MIME.
- `mail-builder` 2.0.1 (Apache-2.0 or MIT) writes drafts. It runs without default features, so it does no hostname lookup.
- `ammonia` 4.2.5 (MIT or Apache-2.0) sanitises HTML.
- `html2text` 0.17.4 (MIT) with its `css` feature lays HTML out as styled lines (its rich renderer).
- `html5ever` 0.40 tokenises HTML for the search text.
- `image` 0.25.10 (PNG, JPEG) decodes images.
- `rust-i18n` 3.1.5 handles strings.
- Also chrono 0.4, serde_json 1 and crc32fast 1.
- The crate is MIT.
- Rust 1.98.1 (`rustc --version` is logged in each build log). The release profile is opt-level 3, thin LTO, stripped.
- The binary is 26.9 MB.

## Build and run

```sh
cd egui
CARGO_TARGET_DIR=$S/fix-targets/review-3/egui CAPPED_MIN_FREE_G=90 $S/bin/capped \
  mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ cargo build --release
MAIL_STORE=$S/review3/corpus-large $S/fix-targets/review-3/egui/release/mail-egui
```

**Environment variables**
- `MAIL_STORE` is the folder of `.eml` folders. The default is the current folder.
- `MAIL_DRAFTS_DIR` is where drafts go. The default is `$MAIL_STORE/Drafts`.
- `MAIL_SAVE_DIR` is where saved attachments go. The default is the current folder.

**Harness entry** (`harness/native/apps.json`): `{"command": ["env", "{target:egui}/release/mail-egui"]}`, native Wayland, no extra environment.

**Tests**
- `cargo test --release` runs the following:
  - `mail::tests::search_cases_small` and `search_cases_large`. The large set reads `$S/review3/corpus-large`.
  - `rich.rs`: `hostile_html_keeps_no_script_and_shows_the_link_text` and `images_keep_their_declared_size`.
  - The RTL grouping test in `views.rs`.

## MIME: mail-parser

**How the store loads**
- `Store::open_dir` lists the `.eml` files of the four folders.
- It parses them on up to 16 threads (`std::thread::scope`) on a thread of its own. Until the store arrives, the first frames show an empty list.
- `parse_one` keeps a summary of each message:
  - sender, recipients, date, threading ids, snippet, attachment flag and flags;
  - the word ids of subject, sender and body in one sorted vocabulary (`Store::build`).
- The raw bytes are not kept natively. A message is read and parsed again (`mail::open`) when it is opened.
- An opened message's attachments are not decoded until Open, Save or the preview asks for one (`Attachment::data`); the size is `decoded_len`, counted without decoding. Images are decoded at open, for their thumbnails (FAIRNESS B11, shared with the web build). An attached message in base64 (a forwarded `.eml`) is one such file: reading the store, `open` and `Attachment::data` parse with `max_encoded_nesting(0)`, so it is not decoded and parsed when the store is indexed or the message holding it opens (`an_encoded_attached_message_is_decoded_on_open_or_save`).

**What mail-parser handled**
- RFC 2047 headers and charsets.
- Quoted-printable and base64.
- multipart/alternative, related and mixed.
- `Content-ID`.
- Attachment names and address lists.

**What we wrote ourselves**
- Threading, from `Message-ID`, `In-Reply-To` and `References` (the first reference is the root).
- `format=flowed` unflowing (`unflow`).
- The HTML part's search text (`html_text`, an html5ever tokenizer sink).

## HTML

**How it is shown**
- egui has no HTML view.
- `mail::sanitize` cleans the part with ammonia. Then `rich::lines` runs html2text's rich renderer in raw mode, with `use_doc_css`, into lines of styled spans plus image lines and gaps.
- `views::html_line` draws each line on a white sheet (SPEC §4), as a `horizontal_wrapped` run of `Label`s and `Hyperlink`s.

**What renders**
- Bold, italic, code and `<pre>` (monospace), and strike-through.
- Links (underlined, `Hyperlink`, opened in a new tab or browser).
- Headings h1–h6, at the sizes of `HEADING`.
- Text colour and background colour per span, from inline CSS and `<font color>` (html2text's `css` feature). `<style>` blocks never reach it: ammonia removes them first.
- `cid:` images, through egui's `bytes://` loader, at their declared size and capped to the sheet's width.
- Remote images after Load images, through egui_extras' http loader. Before that, each one is an empty box of its declared size with its alt text.
- RTL: a line whose first strong character is RTL is placed right to left by hand (`rtl_groups`, `rtl_paragraph`). In plain text a paragraph's direction is its first strong character; a blank line or a change of quote depth starts a new one, so a quote right under an English "wrote:" line takes its own direction.

**What does not render**
- Tables: raw mode gives each cell its own line, in document order, so a two-column layout reads as one column.
- `<style>` blocks. ammonia removes them, so only inline styles apply.
- Web fonts. Text uses the app's Noto faces at the mail's size.
- Block backgrounds, widths, padding, borders, alignment (`text-align`, `<center>`) and font sizes other than headings.
- Bidi inside a line. Links inside an RTL line are drawn but cannot be clicked.

**Sanitiser**
- ammonia's defaults, plus the following:
  - the `cid:` scheme;
  - `style`, `align`, `valign`, `width`, `height`, `bgcolor`, `dir`;
  - `<center>`, and `<font color face size>`;
  - `<title>` dropped with its content.
- `<script>`, `<style>`, forms, frames, `on*` handlers and `javascript:` URLs never reach html2text, which only emits text, links and images anyway.

## The rest

- **i18n:**
  - `rust-i18n` with one `locales/app.yml` (en, ja), compiled in.
  - `rust_i18n::set_locale` switches the language at run time.
  - Dates are formatted for each language in `mail.rs`.
  - Natively the Japanese face is the system's Noto Sans CJK JP. egui has no weights, so CJK text in bold families falls back to regular.
- **Virtualisation:**
  - `ScrollArea::show_rows` lays out only the visible 72 px rows.
  - While a row is archived, `views::list` places the visible window by hand so the rows below can slide up.
- **Search:**
  - A vocabulary index with no debounce. Every edit calls `set_search`, which runs these steps:
    1. It turns each query word into a range of the sorted vocabulary (a prefix range for the last word, substring sets for CJK).
    2. It ranks each conversation of the folder by binary search over each message's word ids.
  - Results: small 28/28 and large 28/28 against `corpus/search.py` (`mail::tests`).
- **Highlight:** matched ranges get the mark colour in the row's `LayoutJob` (`append`). The marked subject and sender still elide (`line_galley`).
- **Icons:**
  - The `corpus/icons` SVGs, through egui_extras' svg loader.
  - They are rasterised white and tinted for each use.
  - File-type icons come from the MIME type and extension (`file_icon`).
- **Motion:**
  - Hand-made from `ctx.input(|i| i.time)` with ease-out, for the following:
    - the archived row (fade, then height 72 → 0 in 200 ms);
    - the composer sliding in;
    - the dialogs and the preview scaling 0.96 → 1;
    - an earlier message expanding.
  - Reduce motion keeps the fades and drops the movement.
  - egui and winit read no reduced-motion setting on Linux, so it defaults to off.
- **Accessibility:**
  - AccessKit roles: List and ListItem for the rows, Dialog for settings and the preview.
  - Labels on the icon buttons.
  - The composer's errors are each field's description, with `Invalid` set.
- **Idle:**
  - 0.004 % CPU while idle: egui repaints only on input or `request_repaint_after`.
  - The caret blinks at 0.6/0.6 s only while a field has focus, a little slower than egui's own 0.5/0.5 s.
- **Theme:** Light, Dark or System, through `egui::ThemePreference`.

## What was hard

- **No HTML view.**
  - html2text is the usual crate, but it renders HTML to text: the layout boxes (tables, alignment, block colours) are gone before egui sees them.
  - Image sizes are lost too. `image_sizes` reads them back from the clean markup.
- **No bidi.** egui shapes a run of one font right to left, but it does not order runs, so RTL paragraphs are placed word by word.
- **No font weights.** "bold" and "semibold" are font families of their own (`main.rs::fonts`). `RichText::strong` only changes the colour.
- **Animating a virtual list.** `show_rows` assumes equal rows, so the archive animation lays out its window itself for 200 ms.
- **Startup.**
  - The first frame came 3.7 s after launch in the session (Ljós: 216 ms). The machine's load average was 52 at the time.
  - The store loads on its own thread. The 3.7 s run was untraced, and later spot checks did not reproduce it. See "Re-measure lane" below.

## The session (SPEC §9, large store)

`harness/native/run.sh ljos,egui session`, ROUNDS=1, on `$S/review3/corpus-large`. Report: `$d/smoke2/session/round-0/report.json`.
- All 36 steps ran, and the draft was saved.
- First frame 3743 ms; it answers input at 3799 ms. Startup CPU 705 ms.
- Settled PSS 311 MiB, peak 460 MiB. Idle CPU 0.004 %, 2.1 wakeups a second.
- PageDown ×200: p95 frame 16.6 ms, settles in 6.6 s.
- Typing "quarterly report": frames of up to 114 ms (p50 82 ms), settling in 1.2 s.
- Step 2 ("open row 0", the click 1058 ms after launch) has no lag, settle or frames. The window had not drawn its first frame yet, so the click landed before the app was up.
- Every other named step settles.

## Re-measure lane (2026-12-04)

Spot checks off-screen on a shared machine, one-minute load 131 to 244; they are not the published numbers. Three sessions with `harness/native/run.sh` (ROUNDS=1, the large store): two with a trace build that logs each pass (`MAIL_EGUI_TRACE`: pass index, discard, `ui` time, input events and egui's repaint causes) and one with each thread's CPU sampled from `/proc`. They are in the lane's `evidence/egui/` (`trace-gpu`, `trace-sw4`, `threads-sw4`). The trace build is not committed.

- **PageDown: two frames a key, recorded as egui's (FAIRNESS B13).** Over the 200 keys the gpu trace has 375 frames, 16.6 ms apart (one each vsync). Every pass is pass 0 and none is discarded, so there is no multipass and no double layout; the `ui` pass takes 1.3 ms at the median (27 ms once, the first time the rows are laid out). The bench's key press and key release mostly land in different frames (128 frames carry a press, 126 a release, 67 both), and every pass with input asks for one more pass (egui 0.37 `context.rs:579`, the cause of 317 of the 375 frames). That is where the second frame per key comes from. The list is drawn with `show_rows`, so only visible rows are laid out. The ~36 ms PageDown lag is about two vsyncs. It was not traced further into eframe's wgpu present. Only the PageDown keys' passes were examined: "open heavy HTML" and "open large attachment" ran in the same sessions, but their passes were not read, so their lags stay unprofiled.
- **CPU on llvmpipe, recorded as the software renderer's (B14).** On the `sw-4` pass the four llvmpipe threads used 16.3 s of the session's 19.4 s of CPU (84 %); the app's own threads used 3.0 s. egui repaints and uploads the whole window each frame, with no damage regions, so each frame is a full 1280 × 800 raster on the CPU. The trace has fewer frames on llvmpipe (387 passes) than on the gpu pass (978), so the cost is the per-frame raster, not extra repaints. `NativeOptions` leaves multisampling at its default of 0 (`src/main.rs:127`).
- **Startup: the published 3.7 s did not come back (B29).** First frame 261, 358 and 502 ms in the three sessions. In the trace build, eframe and wgpu take 213 to 288 ms before our `creation` runs. Fonts take 16 to 20 ms, and the first frame comes about 14 ms later, before the store is read (the store is read on its own thread, `src/platform.rs:17-25`, and done about 470 ms later). The 3.7 s run (load 52) was not traced; a cold disk cache or the machine at that moment are guesses, not findings.
- **Idle frames.** With a text field focused, egui's caret blinks, every 0.6 s here, and each blink is one frame. On the `threads-sw4` run the idle step used no measurable CPU. Which field still had focus at idle was not traced.
- **The session's pace.** In one of the three sessions (`trace-sw4`) the "focus to" click, 80 ms after "reply", missed the To field: the saved draft (`evidence/egui/trace-sw4/drafts/`) kept the reply's To with the typed body. In `threads-sw4` the draft has the typed To; `trace-gpu` wrote no draft. This is one egui run; other entries were not checked here.

## What is missing from SPEC

- Tables keep no layout, block backgrounds are dropped, and alignment is ignored (see HTML).
- Links inside RTL paragraphs cannot be clicked.
- Reduce motion does not follow a system setting: egui does not expose one on Linux.
- There is no CJK bold natively.

## DECISIONs

- DECISION: one crate for `egui` and `egui-web`. The mail core (`mail.rs`) is this entry's own copy: each entry of the review stands alone.
- DECISION: search is a vocabulary index searched on every edit, with no debounce. It answers within a frame, so a debounce would only add latency.
- DECISION: html2text's rich renderer in raw mode is the HTML means (the task's choice). Tables come out one cell per line rather than as padded text columns.
- DECISION: Cc sits in the toolbar band (y 64–96) while composing, as SPEC's composer geometry allows.
- DECISION: reduce motion is off natively (no system setting to read). The web build reads `prefers-reduced-motion`.
- DECISION: the composer's incoming view slides 24 px and fades. The dialogs and the preview scale 0.96 → 1.
- DECISION: Open hands a temporary copy to `xdg-open`, and Save writes into `MAIL_SAVE_DIR`.
- DECISION: no CJK bold natively. egui has no weights, and the system's CJK face is one file.
- DECISION: RTL is placed by hand, and links in RTL lines are not clickable.
- DECISION: the caret blinks at 0.6/0.6 s, the desktop's flash time.
- DECISION: overlays that are fading out are click-through.
- DECISION: the window fills whatever size it is given; egui is immediate mode, so `views::lay` derives each frame's geometry from `content_rect()`. The sidebar keeps 220 px with Settings pinned to its bottom. The list keeps 480 px and gives way to 360 below 1280 wide. The message pane takes the rest, and below 560 px its toolbar keeps only icons. The window opens at 1280 × 800 with a 924 × 480 minimum, and at 1280 × 800 every value is the old pinned one.
- DECISION: an earlier message's body is measured as it is drawn, so a resize that reflows it asks for one more frame whenever the measured height differs from the one the frame used (by more than half a pixel); before the fill, only the first frame did.
- DECISION: the two frames per PageDown key, the llvmpipe CPU and the idle caret frames are recorded, not changed: each pass lays out once and draws only visible rows, and the second frame and the full-window raster are how egui and eframe draw.
