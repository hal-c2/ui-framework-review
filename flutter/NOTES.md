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
  full MIME type is in the card's semantics label. Natively Save writes to
  `MAIL_SAVE_DIR`, Open writes a temporary copy and opens it with url_launcher (the desktop's handler); on the
  web Save is a download and Open a blob URL in a new tab.
- **Virtualisation**: `ListView.builder` with an `itemExtentBuilder` (72 px rows; the archived row shrinks to 0
  over 200 ms). Only the rows in view are built. Keyboard on the list: arrows, Page Up/Down, Home/End, Enter.
- **Search**: an index. Each message keeps the ids of its words (subject, sender, body) in a shared vocabulary;
  a query word matches the ids whose word it is, or whose word it begins (the last word), or contains (Japanese);
  ranking as SPEC §3. Subject and sender words go in as each head is read; the bodies go in after the first
  frame, 8 ms at a time between frames (natively the bodies are parsed in up to 16 isolates first). A query typed
  before the index is complete answers as soon as it is. No debounce: every key answers.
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
- DECISION: natively the bodies are parsed in up to 16 isolates (`Isolate.run`), then indexed on the UI isolate
  8 ms at a time; on the web there are no isolates and the bodies are parsed in the same slices.
- DECISION: `dart analyze` ran outside capped: it writes no build output.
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
  (the smoke run) 7, 8, 11, 12, 16, 23 and 33 settled. Step 1 (open row 0) answers in no run: the click lands
  while the bodies are still being indexed for search.
- The HTML sheet stays white in dark mode (DECISION above).

## Source reading

Flutter, enough_mail and fwfh behaviour came from their documentation, API docs and the compiler. No Qt or Slint
source.
