# Ljós: the mail app (round 3)

SPEC.md's mail reader, written the way a Ljós team would write it today:
- Ljós's own dialect: `import Ljos.Ui/Core/Controls/Design`.
- TypeScript for the logic (`logic/*.ts`).
- t`` for every string, with `plural()` for counts, and a Japanese catalogue in `i18n/ja.po`.

The same QML and TS also build the three web entries (`../ljos-web/`). Only `source/` (where the mail comes from) differs; see "Per entry" below.

- **Ljós:** hal-c2/ljos-ui at `cf0ded7e7` (2026-11-29). The `ljos` CLI is built release from that commit (`$S/review3/build-ljos.sh`, rustc 1.98.1). MIT.
- **ljos-web:** hal-c2/ljos-web at `c8e9f5ec` (2026-11-29). MIT.
- **Third-party code in the app:** none. Every line under `ufr/ljos/` is the app's own. The icons are corpus/icons' paths, inlined in `logic/icons.ts`.

## Build and run

There is nothing to build for the app: `ljos run` compiles the QML when it loads it (see the next section). The `ljos` binary is built once through capped:

```
cd $S/review3/ljos-ui && CARGO_TARGET_DIR=$S/fix-targets/review-3/ljos CAPPED_MIN_FREE_G=90 \
  $S/bin/capped mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ mise run build --release
```

Run it with `MAIL_STORE=<store> [MAIL_DRAFTS_DIR=…] [MAIL_SAVE_DIR=…] LJOS=<ljos> ljos/run.sh [--size 1280x800] [--headless]`.

`run.sh` is `ljos run --allow-read=$MAIL_STORE [--allow-read --allow-write=$MAIL_DRAFTS_DIR] [--allow-read --allow-write=$MAIL_SAVE_DIR] [opts] ljos/Main.qml -- --store $MAIL_STORE --drafts $MAIL_DRAFTS_DIR --save $MAIL_SAVE_DIR`. The harness's apps JSON entry is therefore:

```
"ljos": {"command": ["env", "LJOS={target:ljos}/release/ljos", "{repo}/ljos/run.sh", "--size", "1280x800"]}
```

It is not `ljos run ljos/Main.qml`: a script cannot read the environment (G1), and `fetch` reaches only the directories the run grants.

To run the search check: `ljos run --allow-read=<store> --headless ljos/Main.qml -- --store <store> --search-check 2> log`, then `python3 ljos/check-search.py <small|large> log`. It runs the app's own store and search code (`logic/check.ts`) over every case of `corpus/search-cases.json`.

## How the QML is compiled

All paths are in `$S/review3/ljos-ui`.

**`ljos run` compiles at load, in memory. Nothing is written.**

- `crates/ljos_cli/src/run.rs:741-756` starts a `ljos-compile` thread while the window opens. `run.rs:762-805` joins it before the first frame needs the tree.
- `compile()` (`run.rs:404-419`) opens an `OnDemand` source over the directory. `ljos_compiler/src/compile.rs:46-113` takes each `.qml` (and each `.ts` it imports) to Ljós's IR when it is first needed.
  - TypeScript is type-checked by Ljós's checker, then stripped by oxc (`ljos_compiler/src/script/module.rs:1-10`).
- `source.compile_ahead()` then compiles the scripts to QuickJS bytecode on the same thread (`ljos_js/src/ahead.rs:1-10`), so the hosts read bytecode instead of parsing.
- So the startup of the `ljos` entry includes, in this order:
  - the compile of 29 files and about 4 400 lines, on its own thread while the window is made;
  - first paint (199 ms on the large store, answering at 217 ms): it comes before any mail is read;
  - reading and parsing 12 012 messages, incrementally, eight reads in flight, parsed in turns of at most 30 ms. Meanwhile the list says "Loading mail… n of 12 012". This took 6.9 s headless with `fetch` (8.5 s with round 3's XHR at machine load 37), and 27–32 s in round 3's interleaved first-frame pass (software GL, a window on the sandbox's display, load 10–60). The list fills when the last message is in.

**Ahead of time exists, but only for an app's own Rust program. There is no `ljos compile` and no precompiled bundle `ljos run` can load.**

- A `build.rs` calls `ljos::build::compile_dir_with_types` (`crates/ljos/src/build.rs:1-67`).
- The program then runs `ljos::App::new(..).source(include_qml!("qml.pack")).compiled(include_compiled!("qml.rs")).root("Main").run()` (`crates/ljos/src/lib.rs:290-317`).
- `qml.pack` is the IR. `qml.rs` is the bindings compiled to Rust. The program links no parser.
- Examples: `examples/aot_spike`, `examples/user-shell`, `crates/ljos_facade_aot`.
- An `ljos-aot` entry would be such a crate (`ufr/ljos-aot/`: Cargo.toml, build.rs, main.rs, `ljos/` as its QML dir), run with the same arguments after `--`.
- DECISION: not built this round. The lanes file makes it optional, and the drive sat at capped's 90 G floor (exit 75) for most of the round. The startup it would save is the compile thread's share; parsing the mail is the same.

## Stock means, need by need

| Need | How (stock Ljós) | Gap |
|---|---|---|
| Environment | None in the dialect: `run.sh` passes the variables as arguments after `--`, read from `App.arguments` (`Store.qml` `arg()`) | G1 |
| Directory listing | `FolderListModel` (Ljos.Core) over each store folder, one per folder (`source/Source.qml`) | G11 |
| Reading files | `fetch` on `file:` URLs from typed TS (`source/files.ts`), in a `Task` (`source/Source.qml`); the run grants `--allow-read` | — |
| MIME | own TS, `logic/mime.ts`: postal-mime cannot run (no TextDecoder/Blob, no bare npm imports) | G4 |
| HTML | `Text { format: Text.RichText }`, Ljós's stock HTML subset, in a scrolling `Flickable` | G6, G13, G15 |
| Sanitising | own allowlist in TS (`logic/view.ts`) over the tokens `Mail.scan` reads: there is no stock sanitiser | G14 |
| cid: and previews | decoded parts become `data:` URLs (`View.dataUrl`) in rich text and `Image` | G5 (atob/btoa) |
| Remote images | `fetch()` and then a `data:` URL: rich text reads no http image | G6 |
| Draft writing | `fetch` `HEAD` for a free name, then `PUT`, to `file:` (`source/files.ts`); the run grants `--allow-read` and `--allow-write`. Archive stays in memory | G25 |
| List virtualisation | `ListView` with `key: "id"` (only rows in sight exist; keyed so search and archive animate only what changes) | — |
| Japanese | `i18n/ja.po`, `App.language = "ja"`, `plural()`; the system font finds CJK glyphs | G17 |
| Theme, motion | `Colors.dark`, `App.hints.colorScheme`, `Motion.reduced`; Dialog's own exit is replaced | G18 |
| Long work | `later()` to split work into turns: one turn may run 100 ms | G8 |

## MIME (`logic/mime.ts`, own code)

- **Handled:**
  - headers with folding;
  - RFC 2047 encoded words (B and Q, UTF-8 and ISO-8859-1, adjacent words joined);
  - multipart (mixed, alternative, related; nested);
  - quoted-printable and base64;
  - UTF-8 and ISO-8859-1 bodies;
  - `Content-Disposition` `filename` and `Content-Type` `name` (RFC 2047-encoded too);
  - `Content-ID`.
- A part keeps its place in the message's text, so an 8 MB attachment is decoded only when it is shown or saved.
- **Not handled:**
  - charsets other than UTF-8, US-ASCII and Latin-1 (the corpus has no others);
  - format=flowed reflow (shown as sent; none in the corpus);
  - S/MIME;
  - uuencode;
  - RFC 2231 `filename*` (none in the corpus).
- **mbox:** native reads the per-message `.eml` files. The web reads the `.mbox` files with `../ljos-web/source/mbox.ts` (mboxrd `>From` unquoting, LF to CRLF). It gives byte-identical messages on small (303) and large (12 012).

## HTML: what Ljós's rich text showed and could not

Shown (`crates/ljos_text/src/rich/html.rs:1-50`):
- paragraphs, headings, lists, `blockquote`, `pre`, `b/i/u/s`, `font`;
- tables, as tables, with `bgcolor` and `background-color` on the table and cells;
- `color`, `background-color`, `text-decoration`, `font-*` in `style=""`;
- `<style>` rules, on the elements after them that they match;
- links: coloured, and a click opens the address via `App.openUrlExternally` (the sanitiser keeps only http(s)/mailto);
- `img` from `data:` (the newsletter's hero and chart are shown after Load images).

Could not render:
- **Inline CSS:** padding, margin, border, border-radius, width/max-width, display, line-height and CSS text-align are ignored (G15). The newsletter's boxes have no padding or rounded corners, and the two-column block is cramped.
- **Width:** a 600 px table is laid out past the Text's width, so the sheet scrolls sideways (DECISION below).
- **Web fonts:** no `@font-face`. The system font is used.
- **http images:** never fetched by rich text (G6). Load images fetches them and swaps in `data:` URLs.
- **cid:** not resolved by rich text. The sanitiser rewrites `cid:` to the part's `data:` URL first.
- **RTL:** html.rs reads no `dir` attribute, so a right-to-left paragraph would be aligned left. The corpus has no RTL mail, so this was not seen.
- **Elide:** rich text does not elide, so a highlighted row is cut instead (G13).

## Sanitiser

Own, `sanitise` in `logic/view.ts` (G14): an allowlist of elements and attributes over the tokenizer `Mail.scan` (the same one that reads the body text).
- **Dropped with their content:** `script`, `iframe`, `object`, `embed`, `svg`, `math`, form controls, media, `noscript`, `template` and `title`.
- **Dropped, content kept:** `form`, `input`, `link`, `meta`, `base` and any unknown tag.
- **Attributes:** only a list (style, align, width, bgcolor, colspan…) is kept. No `on*`, no `srcset`.
- **Style:** a `style` value or sheet with `url(`, `expression(`, `javascript:`, `@import` or `behavior` is dropped.
- **Links:** only http(s) and mailto `href`s are kept.
- **Images:**
  - `cid:` becomes the part's `data:` URL.
  - `http` images are held back behind the bar until Load images.
- The hostile message renders as inert text (shots `hostile-*`).

## Search

- An index, not a scan. `Mail.add` notes each word of subject, sender and body in per-word buckets (`logic/mail.ts:326-425`). A query takes the candidates of each word (a prefix for the last word, CJK by substring) and scores them as `corpus/search.py` does (`mail.ts:490-585`). It sorts stably, so ties stay newest first.
- No debounce: the list is a binding on the query, and the index answers within a frame on the small store.
- Marks come from `Mail.marks`.
- **Result: small 28/28, large 28/28** (`check-search.py`).

## What was hard

- Working around G1 to read a store.
- Fitting 12 012 messages into 100 ms turns (G8, G24): a read's reply only queues its text; the parse runs in `later()` turns of at most 30 ms, since every promise job of a pump shares one deadline and a job cut off there never settles its Task (G24). The search check runs one case a turn with `later()`.
- Making a newsletter look like anything with the rich text subset (G15).
- The checker's TS subset (G9) shaped the code: interfaces and functions, no classes or generics of our own.

## Missing from SPEC, plainly

- **Archive is not written to disk.** It moves in memory. Save draft writes the RFC 5322 file to MAIL_DRAFTS_DIR and Save writes the attachment to MAIL_SAVE_DIR.
- **The newsletter does not look like the newsletter** (G15): no colours, boxes or widths.
- **Highlighted rows show unhighlighted text when they would elide** (G13).
- **The survey's 4th card is past the window edge** at SPEC's geometry: the attachment strip scrolls sideways to it.
- **The large store's list is empty for its first 27–32 s** in round 3's first-frame pass (6.9 s headless with `fetch`), while it loads (see Session). The cause is in Ljós, not this entry (gap G23 of the review's notes): each read's reply reaches script only at the start of a frame, a reply does not start one, and frames that draw nothing are spaced to the display rate, so about 8 replies arrive per 23 ms. Reading 12 012 files that way takes about 21 s; the MIME parse and the word index take the other 5–7 s. The entry reads no more than SPEC asks and the egui and Qt entries read.

## Per entry

- **`ljos`:** this directory. `source/Source.qml` reads the `.eml` files (FolderListModel + `fetch`).
- **`ljos-web`, `ljos-web-wasm`, `ljos-web-compile`:** every file here except `source/`, `run.sh` and `check-search.py`. `../ljos-web/source/` reads `store/*.mbox` over `fetch` and splits it (`mbox.ts`), and has a TS base64 (G20).
  - Load images fetches `store/remote/<name>`, next to the page.
  - Save and Save draft keep in memory (G19).

## Session (large store, one run)

`LJOS_UI=$S/review3/ljos-ui LJOS=$S/fix-targets/review-3/ljos/release/ljos APPS=<apps.json with ljos-l1> ROUNDS=1 MAIL_STORE=$S/review3/corpus-large harness/native/run.sh ljos-l1 session`, at machine load 30. It ran to the end (step 35). The report is `$d/smoke2/session/round-0/report.{md,json}`.

- First frame 199 ms; answers input 217 ms; CPU to first frame 280 ms; peak 67.5 MiB while starting.
- Settled PSS 133 MiB; after driving 144 MiB.
- Idle CPU 35.2 %, frames while idle 9.4/s: still loading. The "Loading mail…" line redraws at most every 100 ms.
- Driven: median input-to-frame 25.5 ms, p95 93.3 ms.
- Search: typing "quarterly report" lag 88.5 ms, settle 1214 ms. "site survey" lag 69.4 ms, settle 810 ms.
- Archive settle 129 ms.
- **Steps 1–3 fall inside the load.** The store takes about 8.5 s to read. The harness waits at most 5 s for 300 ms of stillness (`QUIET_LIMIT`, `ljos_bench/src/measure.rs:593-595`), so its "wait before driving" is "—". "open row 0" lands on an empty list (no frame), and the PageDowns move nothing until rows exist. From step 4 on, every step has frames.
- Without the loading line, the window was static while loading. The harness then started driving after 300 ms, and steps 1–4 had no frames at all.
- More reads in flight did not help headless (64 reads: 11.5 s against 8.5 s with 8). With a display, the wait between replies is the larger cost (about 21 s of 27 s, measured with `ljos run --mcp=inspect`): see the paragraph above under the entry's shortcomings.

## Code measures

`QMLFORMAT=<a wrapper: exec ljos fmt - < "$1"> PRETTIER=<prettier> python3 harness/code-measures.py ljos --print`: 25 892 tokens, 120 936 chars, 28 257 gzip bytes, 29 files. These are round 3's tree (XHR and `read.js`); `code-measures.json` has not been rerun since `files.ts` replaced it.

## Gaps

Every gap is in `$S/leads/launch/REVIEW-3-LJOS-GAPS.md`, each with where it is in ljos-ui and a repro: G1–G18 and G22–G25 for Ljós (G2 and G3 closed by `fetch` on `file:`), G19–G21 for ljos-web.

## DECISIONs

- **DECISION:** selection and open are separate. Arrows move the selection. Enter or a click opens, as SPEC §3's keys say.
- **DECISION:** own sanitiser (an allowlist), since Ljós has none (G14).
- **DECISION:** in the composer, Cc sits above To, as SPEC §2's coordinates at 1280 × 800 place the fields. The session clicks To at its own y.
- **DECISION:** the reader header grows with long To/Cc lines instead of clipping them.
- **DECISION:** the HTML mail is drawn on its own light sheet in dark mode, as mail clients do. The sender's colours assume white.
- **DECISION:** archive is kept in memory; drafts and saved attachments are written with `fetch` `PUT`.
- **DECISION:** a save never replaces a file: it takes the first free name (`notes.txt`, `notes-2.txt` …), found with `HEAD`, so the drafts and save directories are granted read as well as write. An attachment's name keeps only its last path part.
- **DECISION:** a message that cannot be read is skipped with a warning; only a failed `flags.json` fails the load.
- **DECISION:** icons are corpus/icons' paths drawn with `Shape`/`PathSvg`, since the stock set lacks mail's glyphs (G16).
- **DECISION:** a newsletter wider than the pane scrolls sideways rather than being squeezed. Rich text cannot reflow a fixed-width table (G15).
- **DECISION:** Settings is drawn as a row in the folder column, at SPEC's coordinates.
- **DECISION:** the app fills its window. The root binds to its parent's size (1280 × 800 when it has none, the size the window opens at), and the panes are anchored: the top bar spans the width, the folder column (220) and the list keep their widths, the message pane takes the rest, every pane runs to the bottom, and Settings stays at the bottom of the folder column. At 1280 × 800 every control is where it was, pixel for pixel.
- **DECISION:** below 1280 wide the list gives way first, from 480 to 360; then the message pane shrinks. The layout stops shrinking at 924 × 480 (220 + 360 + 344) and is clipped at the right and bottom below that.
- **DECISION:** under 560 px the message pane's Reply, Archive and Mark unread are icons only, each keeping its accessible name; the text column fills the pane less 20 px on each side.
- **DECISION:** the Settings dialog is centred in the window, wherever the window's size.
- **DECISION:** one app for all four entries. The web builds swap `source/` only.
- **DECISION:** base64 is per platform (`source/base64.ts`): the engine's atob/btoa natively, plain TS on the web (G20).
- **DECISION:** `ljos-aot` is documented, not built (see "How the QML is compiled").
- **DECISION:** loading progress is shown in the list, refreshed at most every 100 ms. The list itself appears once the whole store is read: filling it as messages arrive would run the search over a growing box on every refresh.
- **DECISION:** code measures format the QML with `ljos fmt` (a wrapper given as `QMLFORMAT`). Qt's qmlformat cannot parse Ljós's dialect (typed parameters, t``, `import Ljos.*`).
- **DECISION:** the attachment strip scrolls sideways when its cards are wider than the pane.
