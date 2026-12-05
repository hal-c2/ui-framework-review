# Inbox in Flutter

The SPEC mail client in Flutter: one project, three entries. `flutter` is the Linux desktop build (GTK
embedder, Impeller, release AOT); `flutter-web-canvaskit` and `flutter-web-skwasm` are the same source built
for the web twice (see their own NOTES.md). Everything below holds for all three unless it says native or web.

- **Framework**: Flutter 3.50.1 (stable, framework ae9b586f34, engine 4d35714800), Dart 3.14.0. Licence BSD-3-Clause.
  Widgets from `material_ui` 1.11.1 (the Material library as a package). Package name `mail`.
- **MIME**: enough_mail 3.0.0 (`MimeMessage.parseFromData`), MPL-2.0. The headers are parsed at start-up
  (`parseHead`, the bytes up to the first blank line); the body is parsed the first time a row, the pane or the
  search index asks (`parseBody`). It handled everything the corpus has: UTF-8 and ISO-8859-1 bodies,
  quoted-printable and base64, RFC 2047 encoded words in subjects, names and file names, multipart/alternative,
  mixed and related. format=flowed is not in the corpus and enough_mail does not reflow it (untested). It reads
  no mbox: the web's mboxrd split and `>From ` unescaping are `lib/mail/mbox.dart`, written here.
- **HTML**: native flutter_widget_from_html_core 0.17.4 (MIT); web a sandboxed `<iframe srcdoc>` through
  `HtmlElementView`. Both show the output of the same sanitiser.
- **Sanitiser**: `lib/mail/sanitize.dart`, written here on the `html` 0.15.7 parser (BSD-3-Clause), the parser
  Dart's sanitisers build on. An allow-list of elements and attributes; `script`, `iframe`, `form`, `object`,
  `embed`, `svg`, `link`, `meta`, `base` and the rest of `_dropped` go with their content; unknown elements go and
  keep their text; `href` only `http(s):` and `mailto:` (with `target=_blank rel="noopener noreferrer"`);
  `<img src>` only remote, `cid:` or `data:image/`; inline `style` and `<style>` keep their CSS but lose every
  declaration that fetches (`url(`, `@import`, `expression(`, `behavior:`, `-moz-binding`, `javascript:`) and
  `position`. Remote images become empty boxes of their declared size until Load images.
- **Other packages**: intl 0.20.3, flutter_localizations, url_launcher 6.3.3 (native links), web 1.1.2,
  flutter_lints 6.0.0. All BSD-3-Clause.
- **Build** (from `flutter/`, with `PATH=$S/sdk/flutter/bin:$PATH PUB_CACHE=$S/sdk/pub-cache`):
  - native: `CAPPED_MIN_FREE_G=90 $S/bin/capped flutter build linux --release` →
    `build/linux/x64/release/bundle/mail`;
  - tests: `CAPPED_MIN_FREE_G=90 $S/bin/capped env MAIL_LARGE_STORE=$S/review3/corpus-large flutter test`;
  - web: see `../flutter-web-canvaskit/NOTES.md` and `../flutter-web-skwasm/NOTES.md`.
- **Run** (native): `MAIL_STORE=<store dir> MAIL_DRAFTS_DIR=<dir> MAIL_SAVE_DIR=<dir> GDK_BACKEND=wayland
  GDK_SCALE=1 {repo}/flutter/build/linux/x64/release/bundle/mail`. The window opens at 1280 × 800
  (`linux/runner/my_application.cc`).

## Session

`harness/native/run.sh flutter session` (`ljos bench --gesture session --load 2`, ROUNDS=1) on the large store,
release bundle, 1280 × 800 at GDK_SCALE=1, in the off-screen sway sandbox. The machine was shared: load average
about 85 during the run. Report: `report.md` / `report.json` of that run (paths in the lane report).

- First frame 1527 ms; first answering frame 2205 ms; peak RSS 283 MiB.
- Idle (10 s step): CPU 0.011 %, 0 wakeups. PSS settled 261 MiB, idle 260 MiB, while loaded 439 MiB.
- The load span drew 161 changed frames, p50 71 ms, p95 238 ms (on a machine at load 85).
- Steps with lag and settle: 2 PageDown ×200 (lag 316, settle 6758 ms, 57 frames > 50 ms), 4, 5 search
  (lag 42, settle 1262), 9, 10, 13, 14 (settle 1368), 17, 18, 20, 21, 22, 24, 25 (settle 704), 30, 31, 32, 34.
  Steps 1, 7, 8, 11, 12, 16, 23, 33 and 26–29 report no lag; see Unmet.
- Re-check after the attachment card change (`harness/native/run.sh ljos,flutter smoke`, load 89): first frame
  1431 ms, first answering frame 2162 ms, peak 353 MiB (cgroup), settled PSS 268 MiB, idle CPU 0.02 %.
- Search agreement (`flutter test`, `test/search_test.dart`, `test/mbox_test.dart`): small eml 28/28, small mbox
  28/28, large eml 28/28, large mbox 28/28.

### Re-check after the store reading change (UFR-REMEASURE, 2026-12-04)

Spot checks, not the published numbers: the machine was shared and loaded far beyond its 32 cores, so every
number below gives the one-minute load of its own run. `harness/native/run.sh` with ROUNDS=3 (session) and
ROUNDS=1 (scroll), the rounds' order rotated, release bundles, the large store, off-screen sway. `sync` is this
entry as committed; `async` the same loader with dart:io's asynchronous reads inside the isolates; `base` the
entry before (every body parsed at start in up to 16 isolates); `stock` is `async` with a plain
`ListView.builder` (no `itemExtentBuilder`); `seg4` is `async` with the bodies cut into one segment per isolate.

| Session (n6), per round | sync | async | base |
|---|---|---|---|
| load | 182 / 182 / 179 | 213 / 208 / 170 | 227 / 180 / 171 |
| first frame (ms) | 1590 / 1943 / 1479 | 1498 / 5833 / 2962 | 1899 / 3147 / 3158 |
| first answering frame (ms) | 1781 / 2106 / 1887 | 1642 / — / 3117 | 2760 / 3284 / 4142 |
| peak memory (MiB, cgroup) | 223 / 482 / 407 | 225 / 510 / 385 | 401 / 745 / 543 |
| idle CPU (% of a core) | 7.50 / 5.38 / 12.1 | 27.9 / 0.00 / 35.5 | 0.02 / 0.01 / 0.02 |
| idle wakeups (/s) | 142 / 136 / 225 | 1474 / 0 / 1425 | 0 / 0 / 0 |

- `async` round 1 found no answering frame and drove nothing (CPU while driven about 0); it is kept as a failed
  run, and so is `seg4` round 1 of the run before (n5, load 165), which failed the same way.
- n5 (ROUNDS=3, load 140–232): `async` idle CPU 11.6 / 21.4 / 22.7 %, `stock` 5.7 / 19.8 / 22.3 %, `seg4`
  14.2 / failed / 26.9 %, `base` 0.02 % in each round.
- Scroll (n7, one round, load 157–224): 95th percentile frame interval while driven `sync` 75.4 ms, `stock`
  183 ms, `base` 257 ms; input-to-frame p95 62.6 / 131 / 214 ms. Idle CPU before the scroll 14.7 / 30.1 / 0.02 %.
- After the review fixes on #25 (start-up bodies capped at one batch, the base64 size counted to the first
  `=`): `sync`, one session round (`harness/native/run.sh` session, ROUNDS=1; load 130.3 before, 124.6 at the
  round's start, 121.5 after). First frame 1182 ms, first answering frame 1285 ms, peak 217 MiB (cgroup),
  idle CPU 0.01 %, 0 wakeups; search lag 79.5 ms, settle 1308 ms. A spot check, not the published number.
- The harness's idle window is the 10 s after the window has drawn nothing new for 300 ms, before it drives
  anything. `base` parsed every body before its first answering frame; the entry now shows the list first and
  reads the other bodies after, so the window catches the end of that work (the reading isolates' threads end
  inside it: 90 threads when settled, 80 after). Untouched, `sync` uses no CPU from 5 s after start, even at load
  234–270 (the process's CPU per second from /proc, the app started and left alone, one run). With asynchronous reads inside the isolates each read was a round
  trip to dart:io's threads and back; at these loads that kept the isolates going through most of the window
  (DartWorker 7 400–13 900 wakeups in its 10 s, n5 and n6, against 275–1 053 with synchronous reads).

## Means

- **HTML, native** (fwfh core turns the sanitised DOM into widgets, a sliver of the message's scroll view, on a
  white sheet in both themes):
  - Renders: tables (`colspan`, `rowspan`, `border`, `cellpadding`), the inline CSS fwfh knows (colours,
    `background-color`, fonts, sizes, margins, padding, borders, `text-align`, `width`/`height`, `display`),
    `<center>`, `<font>`, `cid:` images (as `data:` URIs of their parts), `dir="rtl"`, links (url_launcher opens
    them in the system browser).
  - Can't render: `<style>` blocks (fwfh core ignores them, so class-based layouts come out unstyled), web fonts,
    CSS background images (the sanitiser strips `url()` anyway), floats and positioning, `bgcolor` on rows where
    fwfh does not map it, media queries.
- **HTML, web** (the browser's own DOM: `<iframe sandbox="allow-popups allow-popups-to-escape-sandbox"
  referrerpolicy="no-referrer">` with no allow-scripts or allow-same-origin; CSP
  `default-src 'none'; img-src data:; style-src 'unsafe-inline'`; `<base target="_blank">`):
  - Renders: tables, inline CSS, `<style>`, `bgcolor` and CSS background colours, `<center>`, `<font>`, `cid:`
    images (`data:` URIs), RTL, links (a new tab).
  - Can't render: web fonts (CSP), external stylesheets (`<link>` is dropped), CSS `url()` backgrounds (stripped),
    scripts and forms. The frame is the pane's height and scrolls itself: without scripts the parent can't
    measure the document.
- **Remote images**: blocked by default; the bar above the body says how many and offers Load images. Natively
  fwfh then fetches the URL in the mail (the harness serves those off-screen); on the web the page fetches
  `store/remote/<name>` (SPEC §1's proxy) and hands the frame `data:` URIs, since a sandboxed frame without
  allow-same-origin can't reach the page's origin in an isolated (skwasm) page.
- **Attachments**: a horizontal strip of 160 × 72 cards; images show a 48 px preview (`Image.memory` with
  `cacheWidth`) and open the preview overlay; others offer Open and Save. A card reads name (middle-elided only
  when it does not fit), short type (JPEG, PDF, ICS…) and size, so the type and size never clip (SPEC §4); the
  full MIME type is in the card's semantics label. The size is counted from the encoded part without decoding
  it (`_decodedSize` in `lib/mail/parse.dart`): base64 gives three bytes per four digits, counted up to the
  first `=`, where enough_mail's decoder ends the data even when more digits follow (`TQ==AAAA` is one byte),
  and zero when a tail of two or three digits has its last digit's unused bits set (`TR==`): dart:convert
  rejects the whole data then and enough_mail gives no bytes; 7bit, 8bit and binary are the body's length;
  quoted-printable is decoded to be measured.
  `test/attachment_size_test.dart` checks the count against the decoded length. Natively Save writes to
  `MAIL_SAVE_DIR`, Open writes a temporary copy and opens it with url_launcher (the desktop's handler); on the
  web Save is a download and Open a blob URL in a new tab.
- **Virtualisation**: `ListView.builder` with an `itemExtentBuilder` (72 px rows; the archived row shrinks to 0
  over 200 ms). Only the rows in view are built. Keyboard on the list: arrows, Page Up/Down, Home/End, Enter.
- **Search**: an index. Each message keeps the ids of its words (subject, sender, body) in a shared vocabulary;
  a query word matches the ids whose word it is, or whose word it begins (the last word), or contains (Japanese);
  ranking as SPEC §3. Subject and sender words go in as each head is read; the bodies go in after the first
  frame. Natively a few isolates (half the cores, at most four) each read a batch of 512 bodies, parse them and
  put their words in a vocabulary of the batch's own (a segment). The batches are handed out in the list's
  order: each Inbox row's newest message, then the rest of its conversation newest first, row by row
  (`listOrder`). Each batch goes into the index as soon as its isolate is done, so a later batch can show its
  paperclips before a slower earlier one; the order is the order of dispatch. Before the list shows,
  only the bodies the Inbox's first 64 rows show are read, and never more than one batch (512): each row's
  newest message (its snippet) first, then the rest of each row's conversation (its paperclip), newest first,
  in every folder. A conversation longer than that has the rest of its bodies read after the first frame, at
  the head of the queue (`firstBodies` in `lib/mail/load_io.dart`; `test/first_bodies_test.dart` reads one
  Inbox conversation of 1 300 messages). A row's paperclip counts only the bodies already read, so drawing a
  row reads none for it: a conversation whose attachment is in a body not read yet shows its paperclip after
  the first frame, when the reading behind the list gets there (`Store.attachmentsFound`, after each batch;
  on the web after each 8 ms slice). `test/background_bodies_test.dart` checks both. A body a row's snippet or
  the pane read before the index got there counts too, since its row may have been drawn before that read
  (`test/web_paperclip_test.dart`: the attachment in an older message and in the row's newest). A query matches each
  segment's vocabulary. On the web the bodies go into one vocabulary 8 ms at a time between frames. A query typed before the index is complete answers as soon
  as it is. No debounce: every key answers.
- **Store reading** (native, `lib/mail/load_io.dart`): the folders are listed with `Directory.list`, then the
  headers (each file read to its first blank line) and the bodies are read in `Isolate.run` workers that the UI
  isolate awaits, so the UI isolate reads no store file at start. A row whose body is not read yet (below the
  Inbox's first 64 rows, in another folder, an earlier message's line in the pane) shows an empty snippet line
  and asks for the body (`Store.request`) instead of reading it: the rows one frame builds go to one isolate of
  their own, the store takes that batch into the index and announces it (`Store.bodiesRead`), and the rows draw
  again with their snippets. No body is read twice: the batches for the index leave out what an isolate has
  read or is reading for a row, and the other way round (`_Reader` in `lib/mail/load_io.dart`;
  `test/row_snippets_test.dart`). A file gone since its headers were read (deleted meanwhile) fails alone, not
  its batch: the other bodies come in, a row asks for it again the next time it is drawn, and the reading
  after the first frame takes it into the index with no text, so search still becomes ready. That reading
  may start while a row's batch holds the file: it leaves the batch's messages out, waits for the batch, then
  takes in what the batch let go (`test/missing_file_test.dart`; DECISION below). Opening a message reads that one file on the UI isolate
  (DECISION below).
  The web fetches the store with `fetch` and `await` (`lib/app/platform_web.dart`).
- **i18n**: `flutter gen-l10n` from `lib/l10n/app_en.arb` and `app_ja.arb` (plurals and placeholders in ICU
  form, the strings as SPEC's table), class `Strings`. Numbers, dates and sizes through intl.
- **Fonts**: every style names Noto Sans with Noto Sans CJK JP, Noto Sans Arabic and Noto Color Emoji as
  fallbacks. Natively fontconfig finds the system files. On the web the build carries subsets of those files
  (`web/fonts/`, about 850 KB), cut by `tool/fonts.mjs` and `tool/emoji.mjs` to the characters
  `tool/corpus_chars.py` finds in the corpus and the strings, plus whole Latin, Arabic and kana blocks.
- **Icons**: Material Icons (the font Flutter ships, tree-shaken in release builds).
- **Dialogs**: Settings and the image preview are `showGeneralDialog` routes (modal, a scrim, scale 0.96 → 1 and
  fade over 150 ms, fade only with reduced motion); the composer slides 24 px up and fades in 180 ms.

## Hard / easy

- Easy: one Stack with every region at SPEC §2's pixels; gen-l10n's plurals; `itemExtentBuilder` gives a
  virtualised list with a shrinking row for free; enough_mail parses every corpus message.
- Hard: enough_mail parses a whole message at once, so start-up reads only the headers (cut at the first blank
  line) and the bodies follow. A full parse of the large store before the first row took long enough that
  `open row 0` in the session clicked into an empty list. fwfh core ignores `<style>` and colours links from the
  old Material theme, which `material_ui` no longer provides, so the sheet wraps it in a legacy `Theme`. The web
  canvas sees no system fonts, so CJK, Arabic and emoji need bundled subsets.

## DECISIONs

- DECISION: the UI starts in English (SPEC §6 names no default); Japanese is chosen in Settings.
- DECISION: Cc sits in the toolbar's band (y 60–96), which the composer hides; SPEC §2 pins To, Subject and the
  body and leaves Cc unplaced.
- DECISION: a sanitiser written here, not `sanitize_html`, which drops every `style` attribute and so every
  newsletter's layout.
- DECISION: the HTML sheet stays white in dark mode (mail is written for white), framed by the theme's border.
- DECISION: search indexes at start-up, after the first frame, and does not debounce; a query typed before the
  index is complete waits for it.
- DECISION: natively the store is read in at most four `Isolate.run` workers (half the cores), not up to 16:
  the isolates share the app's heap, and 16 holding their share of 12 000 parsed bodies at once put the peak at
  400–890 MiB in the runs above. The rows' isolate (below) can run beside them, so at most five isolates read
  bodies at once. Each worker hands back a finished segment of the index, so the UI isolate only
  stores references. On the web there are no isolates and the bodies are parsed 8 ms at a time between frames.
- DECISION: inside the isolates the files are read with dart:io's synchronous calls (`readSync`,
  `readAsBytesSync`), while the UI isolate awaits `Isolate.run`. An isolate there has nothing else to do, and
  the asynchronous calls kept the isolates busy into the harness's idle window on a loaded machine (Session,
  re-check). dart:io's asynchronous API is still what the UI isolate uses (the directory listing, `flags.json`).
- DECISION: opening a message reads its one file with `readAsBytesSync` on the UI isolate: it is a single small
  read, and the pane needs it in the frame that opens it.
- DECISION: natively a row whose body is not read yet shows an empty snippet line until an isolate has read it,
  rather than reading the file on the UI isolate as it is drawn (review of #25: scrolling past the first 64
  rows or opening Sent while the index was still reading put one synchronous read per row in the frame, and
  the index then read the same files again). The line keeps its place, so the row's height and its
  semantics label (sender, subject, states; the snippet is not in it) do not change; SPEC §2 says what the
  snippet holds, not by which frame. The rows' isolate is one more beside the index's (at most five at once);
  it holds only the bodies of the rows a frame asked for. On the web the bytes are in memory and a row's
  snippet still parses its body as it is drawn.
- DECISION: natively a message whose file can no longer be read when its body is (gone since its headers were
  read) goes into the search index with no text and no attachment, as a message without a text part reads,
  so search becomes ready and its row shows an empty snippet line; the other messages of its batch come in as
  usual. A row's request lets it go rather than settle it, so the row asks again when it is next drawn (the
  file may be back); the reading after the first frame settles it. Before, the store had no answer for that
  case: the isolate's exception failed its whole batch, a row's request left the rows asked after it waiting,
  and search never became ready (review of #25). Opening such a message still fails in the pane, as before:
  the pane reads the file the user chose.
- DECISION: the list keeps `ListView.builder` with `itemExtentBuilder`. A plain `ListView.builder` (`stock`
  above) scrolled no better. Frame interval p95 while scrolling, `stock` against the entry: 183 ms against
  75.4 ms (n7, load 157–224); in two earlier one-round runs against `async`, 101.6 ms against 107.1 ms (load
  106–118, within noise) and 123.8 ms against 40.9 ms (load 107–120). It also loses the shrinking archived row.
- DECISION: the bodies are still read after the list shows, although the harness's idle window then includes the
  end of that work (Session, re-check): showing rows from the first batch is what the review asked of this entry,
  and the window answers 1–2 s sooner than when every body was parsed first (n6).
- DECISION: `dart analyze` ran outside capped: it writes no build output.
- DECISION: a row's paperclip may appear after the first frame (natively and on the web). Reading every body
  of a long conversation to draw its row put hundreds of synchronous reads in the first frame (788 for one
  conversation of 1 300 messages). SPEC §2 says which rows carry the mark, not by which frame.
- DECISION: an attachment card names its type by a short label from the MIME type (`typeLabel`: JPEG, PNG, PDF,
  ICS, ZIP, else the subtype upper-cased) rather than the MIME type itself: `image/jpeg · 50.3 KB` does not fit
  a 160 px card beside a long name, and SPEC's rule is that nothing is cut off. The full MIME type is spoken.
- DECISION: the window fills whatever size it is given (all three entries). The shell's Stack reads
  `MediaQuery.sizeOf` and places each region against the window's edges: the sidebar keeps 220 with Settings 16
  above its bottom, the list is `listWidth` = clamp(width − 800, 360, 480), and the message pane takes the rest.
  Below 1140 wide (a pane under 560) the toolbar packs its icons 40 apart, clear of the HTML/Plain toggle. Under
  924 × 480 the layout keeps that size inside an `OverflowBox` and the window clips it; natively the GTK runner
  sets that as the window's minimum (`gtk_window_set_geometry_hints`). At 1280 × 800 every region is where it was
  pinned. The edited lines keep the file's own formatting (it predates `dart format -l 120`, which would reflow
  untouched lines too); the Stack is only indented one level deeper.

## Unmet / discrepancies

- Session steps 26–29 (focus body, Ctrl+Home, body typed, save draft) show no changed frame in the bench: the
  window shows nothing new from about 14.4 s (partway through "to typed") until the theme click at 18.6 s, which
  ends a 4333 ms gap. The Ljós entry has the same gap in the same harness (an earlier smoke run: 6119 ms,
  also ending at the theme click), and driving the same clicks and keys by hand in the sandbox draws each of
  them (focus ring, caret at the start, the typed line, the saved draft). It looks like the harness's capture,
  not the app; not settled here.
- Steps 1, 7, 8, 11, 12, 16, 23 and 33 report no lag: the session sends a step 80 ms after the one before, and
  at load 85 this run's frames took p50 71 ms, so their change lands in the next step's slot. At a lower load
  (the smoke run) 7, 8, 11, 12, 16, 23 and 33 settled. Step 1 (open row 0) showed no change of its own in the
  re-check's runs (load 170–227) except once for `base`; its change landed in step 2's slot (step 2's lag
  366–525 ms for `sync`).
- The HTML sheet stays white in dark mode (DECISION above).

## Source reading

Flutter, enough_mail and fwfh behaviour came from their documentation, API docs and the compiler. No Qt or Slint
source.
