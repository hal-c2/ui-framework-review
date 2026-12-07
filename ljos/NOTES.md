# Ljós: the mail app (round 3)

SPEC.md's mail reader, written the way a Ljós team would write it today:
- Ljós's own dialect: `.ljos` files (Ljós's API, DIALECT §4.23), `import Ljos.Ui/Core/Controls/Design`.
- TypeScript for the logic (`logic/*.ts`).
- t`` for every string, with `plural()` for counts, and a Japanese catalogue in `i18n/ja.po`.

The same `.ljos` and TS files also build the three web entries (`../ljos-web/`). Only `source/` (where the mail comes from) differs; see "Per entry" below.

- **Ljós:** hal-c2/ljos-ui at `d15df8203` (2026-12-07), main after the `.ljos` rename: the app's components are `.ljos` files and the Rust API has its new names (see "On ljos-ui main" below). The `ljos` CLI is built release from that commit (rustc 1.98.1). MIT. Round 3 measured `cf0ded7e7` (2026-11-29), which has no `--allow-read` and so cannot run the app since it reads with `fetch`; the round-3 re-measure below is on `fc79f7039` (2026-12-01), when the files were still `.qml`.
- **ljos-web:** hal-c2/ljos-web at main `32a68ef6` (2026-12-07, the first main that reads `.ljos` files; before: `04d02307`, round 3: `c8e9f5ec`). MIT.
- **Third-party code in the app:** none. Every line under `ufr/ljos/` is the app's own. The icons are corpus/icons' paths, inlined in `logic/icons.ts`.

## Build and run

There is nothing to build for the app: `ljos run` compiles the `.ljos` files when it loads them (see the next section). The `ljos` binary is built once through capped:

```
cd <ljos-ui clone> && CARGO_TARGET_DIR=$S/shared-target/ljos-ui CAPPED_MIN_FREE_G=90 \
  $S/bin/capped mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ mise run build --release
```

Run it with `MAIL_STORE=<store> [MAIL_DRAFTS_DIR=…] [MAIL_SAVE_DIR=…] LJOS=<ljos> ljos/run.sh [--size 1280x800] [--headless]`.

`run.sh` is `ljos run --allow-read=$MAIL_STORE [--allow-read --allow-write=$MAIL_DRAFTS_DIR] [--allow-read --allow-write=$MAIL_SAVE_DIR] [opts] ljos/Main.ljos -- --store $MAIL_STORE --drafts $MAIL_DRAFTS_DIR --save $MAIL_SAVE_DIR`. The harness's apps JSON entry is therefore:

```
"ljos": {"command": ["env", "LJOS={target:ljos}/release/ljos", "{repo}/ljos/run.sh", "--size", "1280x800"]}
```

It is not `ljos run ljos/Main.ljos`: a script cannot read the environment (G1), and `fetch` reaches only the directories the run grants.

To run the search check: `ljos run --allow-read=<store> --headless ljos/Main.ljos -- --store <store> --search-check 2> log`, then `python3 ljos/check-search.py <small|large> log`. It runs the app's own store and search code (`logic/check.ts`) over every case of `corpus/search-cases.json`.

## How the QML is compiled

All paths are in a hal-c2/ljos-ui checkout at `d15df8203`.

**`ljos run` compiles at load, in memory. Nothing is written.**

- `crates/ljos_cli/src/run.rs:876-899` starts a `ljos-compile` thread while the window opens. `run.rs:902-950` joins it (`compiled()`, `run.rs:476-482`) before the first frame needs the tree.
- `compile()` (`run.rs:458-473`) opens an `OnDemand` source over the directory (`ljos_cli/src/demand.rs:62`). `ljos_compiler/src/compile.rs:47-65` (`compile_file`, with `compile_alone` at `182-278`) takes each `.ljos` (and each `.ts`/`.lts` it imports) to Ljós's IR when it is first needed.
  - TypeScript is type-checked by Ljós's checker, then its types are erased in place (`ljos_compiler/src/script/module.rs:1-10`).
- `source.compile_ahead()` then compiles the scripts to QuickJS bytecode on the same thread (`ljos_js/src/ahead.rs:1-10`), so the hosts read bytecode instead of parsing.
- So the startup of the `ljos` entry includes, in this order:
  - the compile of 29 files and about 4 400 lines, on its own thread while the window is made;
  - first paint (199 ms on the large store, answering at 217 ms): it comes before any mail is read;
  - reading and parsing 12 012 messages, incrementally, eight reads in flight, parsed in turns of at most 30 ms. Meanwhile the list says "Loading mail… n of 12 012". This took 6.9 s headless with `fetch` (8.5 s with round 3's XHR at machine load 37), and 27–32 s in round 3's interleaved first-frame pass (software GL, a window on the sandbox's display, load 10–60). In the 2026-12-07 re-measure, on ljos-ui `d15df8203`, the list was shown and still after a median of 5.0–5.9 s in the three software passes (`results-tables.md`, "list shown and still"). The list fills when the last message is in.

**Ahead of time exists, but only for an app's own Rust program. There is no `ljos compile` and no precompiled bundle `ljos run` can load.**

- A `build.rs` calls `ljos::build::compile_dirs_with_types_to_rust` (`crates/ljos/src/build.rs:277-283`; the module's docs are `build.rs:1-109`). It packs `.ljos` and `.qml` files alike.
- The program then runs `ljos::App::new(..).source(include_qml!("qml.pack")).compiled(include_compiled!("qml.rs")).root("Main").run()` (`crates/ljos/src/app.rs:385`, `435`, `446`, `785`; the macros at `crates/ljos/src/lib.rs:324-355`).
- `qml.pack` is the IR. `qml.rs` is the bindings compiled to Rust. The program links no parser.
- Examples: `examples/aot_spike`, `examples/user-shell`, `crates/ljos_facade_aot`.
- An `ljos-aot` entry would be such a crate (`ufr/ljos-aot/`: Cargo.toml, build.rs, main.rs, `ljos/` as its QML dir), run with the same arguments after `--`. `../ljos-rust/` is the entry that compiles ahead of time, with its logic moved to Rust.
- DECISION (round 3): not built. The lanes file makes it optional, and the drive sat at capped's 90 G floor (exit 75) for most of the round. The startup it would save is the compile thread's share; parsing the mail is the same.

## Stock means, need by need

| Need | How (stock Ljós) | Gap |
|---|---|---|
| Environment | None in the dialect: `run.sh` passes the variables as arguments after `--`, read from `App.arguments` (`Store.ljos` `arg()`) | G1 |
| Directory listing | `FolderListModel` (Ljos.Core) over each store folder, one per folder (`source/Source.ljos`) | G11 |
| Reading files | `fetch` on `file:` URLs from typed TS (`source/files.lts`), in a `Task` (`source/Source.ljos`); the run grants `--allow-read` | — |
| MIME | own TS, `logic/mime.lts`: postal-mime cannot run (no TextDecoder/Blob, no bare npm imports) | G4 |
| HTML | `Text { format: Text.RichText }`, Ljós's stock HTML subset, in a scrolling `Flickable` | G6, G13, G15 |
| Sanitising | own allowlist in TS (`logic/view.lts`) over the tokens `Mail.scan` reads: there is no stock sanitiser | G14 |
| cid: and previews | decoded parts become `data:` URLs (`View.dataUrl`) in rich text and `Image` | G5 (atob/btoa) |
| Remote images | `fetch()` and then a `data:` URL: rich text reads no http image | G6 |
| Draft writing | `fetch` `HEAD` for a free name, then `PUT`, to `file:` (`source/files.lts`); the run grants `--allow-read` and `--allow-write`. Archive stays in memory | G25 |
| List virtualisation | `ListView` with `key: "id"` (only rows in sight exist; keyed so search and archive animate only what changes) | — |
| Japanese | `i18n/ja.po`, `App.language = "ja"`, `plural()`; the system font finds CJK glyphs | G17 |
| Theme, motion | `Colors.dark`, `App.hints.colorScheme`, `Motion.reduced`; Dialog's own exit is replaced | G18 |
| Long work | `later()` to split work into turns: one turn may run 100 ms | G8 |

## MIME (`logic/mime.lts`, own code)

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

Own, `sanitise` in `logic/view.lts` (G14): an allowlist of elements and attributes over the tokenizer `Mail.scan` (the same one that reads the body text).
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

- An index, not a scan. `Mail.add` notes each word of subject, sender and body in per-word buckets (`logic/mail.lts:329-428`). A query takes the candidates of each word (a prefix for the last word, CJK by substring) and scores them as `corpus/search.py` does (`mail.ts:490-585`). It sorts stably, so ties stay newest first.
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
- **The large store's list is empty until every message is read** (a median of 5.0–5.9 s in the 2026-12-07 re-measure's software passes, against 0.26–0.50 s for `ljos-rust` and 0.23–0.51 s for egui), while it loads (see Session). That is this entry's choice: it fills the list when the last message is parsed and indexed. Its idle CPU after start (a median of 19–33 % of a core across the three software passes: 33 % on llvmpipe, 25 % on llvmpipe with 4 threads, 19 % on each toolkit's own software renderer) and its idle wakeups come from that load: ljos bench opens its 10 s idle window 3 s after the window answers (`--settle`, which run.sh keeps at its default), a little over 3 s after start, while the store is still being read and parsed, so the window covers the load's last seconds; the "Loading mail…" line redraws at most every 100 ms. The 300 ms of stillness ljos bench waits for comes after the idle window, before the session's first step. Round 3's 27–32 s came mostly from Ljós (gap G23 of the review's notes): each read's reply reached script only at the start of a frame, which waits for the display. ljos-ui `ce1e69290` ("a finished reply reaches script between frames") changed that before `d15df8203`, which the re-measure ran. The entry reads no more than SPEC asks and the egui and Qt entries read.

## On ljos-ui main

ljos-ui `d15df8203` reads Ljós's own API files as `.ljos` (DIALECT §4.23) and renamed its Rust API. The app moved with it as a port: no new features, no performance work.

- `ljos migrate` (dry run, then `--write`) renamed the components `X.qml` → `X.ljos` (19 files). It kept `source/Source.qml` as `.qml`, since it imports `Qt.labs.folderlistmodel`; that file was renamed by hand to `source/Source.ljos` (the web copy's `../ljos-web/source/Source.ljos` too), because a `.qml` file may not import `Ljos.*` and a `.ljos` file may import `Qt.labs.folderlistmodel`. Run again with the `ljos` from `d15df8203`, `migrate` reports "0 files, 0 lowered, 0 kept".
- `run.sh`, the harness (`harness/native/run.sh`, `slint-close.sh`, `lp/threads.sh`) and `excerpts.json` name `Main.ljos` and the `.ljos` files; every excerpt's line range was checked against the files.
- The dialect: `mail.lts`'s text/plain-or-html pick is a `match`. The other `else if` chains stay `if`, since each tests ranges or several values (see DECISIONs).
- `ljos check`: 30 files, 0 errors, 3 warnings (`Avatar.ljos:20` text-unbounded-dynamic, `MessageList.ljos:123` motion-layout-property, `SettingsDialog.ljos:14` layout-fixed-size).
- Search check (`check-search.py`): 28/28 on the small and on the large store.

## Per entry

- **`ljos`:** this directory. `source/Source.ljos` reads the `.eml` files (FolderListModel + `fetch`).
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

`LJOS=<ljos> PRETTIER=<prettier> python3 harness/code-measures.py ljos --print` (`.ljos` files are formatted with `ljos fmt`): 26 817 tokens, 130 989 chars, 30 450 gzip bytes, 29 files, for the tree as it is on ljos-ui main (`.ljos` files, `.lts` measured as written; prettier 3.10.1, `ljos fmt` from `d15df8203`). Before the move (`.qml`, `ljos fmt` from `fc79f7039`): 26 818 tokens, 130 977 chars, 30 440 gzip bytes; the one-token difference is `mail.lts`'s text/plain-or-html pick, now a `match`. Round 3's tree (XHR and `read.js`) measured 25 892 tokens, 120 936 chars, 28 257 gzip bytes.

## Idioms (round 4 rewrite)

Round 4 rewrote the app into Ljós's own idioms with the behaviour unchanged: TC39 `match`/`is` (Ljós's `.lts` modules and QML scripts), union types for every stringly kind, exhaustive matches with no `default` where the kinds are closed, guards, or-patterns and object patterns. The next round measures all entries together; the numbers in this file (session, scroll, code measures above) stay round 3's. `code-measures.json` was regenerated for the rewrite (`.lts` measured as written, see the last NOTE).

- **NOTE:** files — `logic/{mail,mime,view,compose,saved}.ts` and `source/files.ts` → `.lts`, since `match`/`is` parse only in `.lts`; `tsconfig.json` (`extends ./.ljos/tsconfig.base.json`, which `ljos check` writes) added. `check.ts`, `flags.ts`, `icons.ts`, `base64.ts` keep `.ts`: nothing in them branches on a kind.
- **NOTE:** `MessageList.ljos` keys — an `if/else if` chain on `event.key`/`event.text` ending `else { return }` → one `match (event)` arm a key: `when { key: Key.Return or Key.Enter }`, `when { text: "u" } and if (chosen)`, `default: handled = false`.
- **NOTE:** `MessageList.ljos` `r` — the reply-or-open-then-reply branch inline in the handler → `Store.replyTo(id)`, so the arm is one call.
- **NOTE:** `TopBar.ljos` keys — `if (key === Escape) … else if (key === Down)` → `match (event) { when { key: Key.Escape }: …; when { key: Key.Down }: …; default: handled = false }`.
- **NOTE:** `Composer.ljos`, `Reader.ljos`, `Preview.ljos` — `event.key === Key.Escape` → `event is { key: Key.Escape }`.
- **NOTE:** `FolderRow.ljos`, `EarlierRow.ljos`, `TextButton.ljos`, `AttachmentCard.ljos` — `key === Return || key === Enter || key === Space` → `event is { key: Key.Return or Key.Enter or Key.Space }`.
- **NOTE:** `Sidebar.ljos` — `modelData: string` and an `if` per folder with Drafts as the fall-through → `Mail.Folder` and an exhaustive `match` with no `default`.
- **NOTE:** `Store.ljos` `look` — `property string look` ("light", "dark" or "system" in a comment) → `View.Look`; `dark` is an exhaustive `match (store.look)` instead of `=== "dark" || (=== "system" && …)`.
- **NOTE:** `Store.ljos` notes — `store.note = …; console.log/warn(store.note)` pairs → `say(note)`/`warn(note)`.
- **NOTE:** `Store.ljos` results — `if (r.kind === "lost") { … r.why }` and `r.kind === "read" ? r.raw : ""` → `if (r is { kind: "lost", let why })` and `match (r) { when { kind: "read", let raw }: raw; when { kind: "lost" }: "" }`; the same for the draft (`kept`) and attachment (`saved`/`kept`, `read`/`lost`) answers.
- **NOTE:** `Composer.ljos` `message` — `field: string` with two `if`s → `Compose.AddressProblem` and an exhaustive `match`; the Not-an-address line stays its own function (`notAddress`) so its t`` id (and `ja.po`) is unchanged.
- **NOTE:** `compose.lts` — the check's fields were `string` → `AddressProblem = "" | "required" | "address"`, `LengthProblem = "" | "long"`; `to` from a `let` and `if/else if` → `match (d.to.trim()) { when "": "required"; when if (!allValid(d.to)): "address"; default: "" }`.
- **NOTE:** `view.lts` types — `icon: string` (kinds in a comment) → `Icon`; new `Look`.
- **NOTE:** `view.lts` sanitiser — four `let`s and an `if` ladder per attribute → `match ({ key, element })` for whether an attribute is kept, the image's own attributes in a `Map`, and the source by scheme as `lower is /^https?:/` then `match (lower) { when /^cid:/ …; when /^data:image\// …; default: "" }`.
- **NOTE:** `view.lts` `iconOf` — seven `if … return` → `match ({ type, name })` with or-patterns: `when { type: "application/pdf" } or { name: /\.pdf$/ }: "pdf"`.
- **NOTE:** `view.lts` `rowDate` — `if (form === "today") … if (form === "year") … return` → exhaustive `match (Mail.dateForm(ms))`.
- **NOTE:** `view.lts` `sizeText` — `if (n < 1024)` ladder with the decimal rule written twice → guard arms `when if (n < 1024 * 1024): scaled(n / 1024, "KB")` and one `scaled()`.
- **NOTE:** `view.lts` `typeText` — nested ternary → `match (sub) { when "PLAIN": "TXT"; when "CALENDAR": "ICS"; when /^VND\./: "FILE"; default: sub }`.
- **NOTE:** `mail.lts` `folderOf` — nested ternary → `match (name) { when "Sent" or "Archive" or "Drafts": name; default: "Inbox" }`.
- **NOTE:** `mail.lts` `unescapeHtml` — `startsWith("#x") || startsWith("#X")` / `startsWith("#")` → regex arms `when /^#[xX]/`, `when /^#/`.
- **NOTE:** `mail.lts` `body` — `p.type === … && plain === undefined` → `plain ??= p`.
- **NOTE:** `mail.lts` `dateForm` — `string` and field-by-field compares → `DateForm = "today" | "year" | "older"` and `match (civil(ms)) { when { year: now.year, month: now.month, day: now.day }: "today"; when { year: now.year }: "year"; default: "older" }`.
- **NOTE:** `mail.lts` `avatarColor` — six-way `h < 60 ? … : h < 120 ? …` ternary → `match (Math.floor(h / 60)) { when 0: …; … default: … }`.
- **NOTE:** `mime.lts` — `encoding: string` ("" for 7bit/8bit) → `Encoding = "base64" | "quoted-printable" | "none"` from `encodingOf`; the body's decode is an exhaustive `match (p.encoding)`; charset and the encoded-word `b`/`B` are or-pattern matches.
- **NOTE:** `saved.lts` `fileName` — `last === "" || last === "." || last === ".."` → `when "" or "." or "..": "attachment"`.
- **NOTE:** `source/files.lts` `describe` — `switch (f.kind)` with a `return` per case → `const what = match (f) { when { kind: "status", let status }: …; … }` with no `default`, then one `return`.
- **NOTE:** `source/Source.ljos` — `read`, `createText` and `createBytes` took a `done:` callback; they now return a `Promise` (`Promise<Saved.Reread>`, `Promise<Saved.Saved>`) from `files.lts`'s new `reread` and `save`. `Store.ljos` reads them with `.then(...)`, and `saveAttachment` with `await` inside one async arrow function, so a lost read and a kept save are each one `is` pattern before the next step.
- **NOTE:** `source/files.lts` — the hand-written queue (`queued`, `creating`, `drain()`) that kept creates in order → `createInTurn`, which chains each create onto the promise of the one before (`lastCreate`). The order and the first-free-name rule are as before: two Saves of `workshop-files.zip` wrote `workshop-files.zip` then `workshop-files-2.zip`, byte for byte the same.
- **NOTE:** `../ljos-web/source/Source.ljos` — the page writes no file and reads from memory, so its answers are ready at once; `saved.lts`'s `rereadNow`/`savedNow` wrap them in a promise, so both sources have one shape.
- **NOTE:** kept: `saveAttachment`'s `then: (url) => void` (the card passes it; a promise there would change `AttachmentCard.ljos` for no gain) and `Qt.labs.folderlistmodel`'s `FolderListModel` (Ljós has no other folder listing yet).
- **NOTE:** `../ljos-web/search-check.mjs` — Node cannot load `.lts`, so it compiles `logic/` and `source/` with ljos-web's `qmlc --emit js` into `app/.node/` and loads that (`QMLC` and `LJOS_WEB_DIR` in its environment); before, Node stripped the `.ts` types itself.
- **NOTE:** `../ljos-web/build.sh` copies the app without `.ljos/` and `tsconfig.json` (DECISION below); `../ljos-web/compile/build.mjs` lists `.lts` with `.ts` (before, the in-page compile entry shipped 26 of the 31 sources).
- **NOTE:** `harness/code-measures.py` measures `.lts` as written (no formatter parses `match` yet: prettier 3.10.1 refuses it, `ljos fmt` takes QML only). Tokens compare with the round-3 `.ts`; chars and gzip only roughly, since prettier no longer normalises those files.

Gaps the rewrite found (in ljos-ui and ljos-web; not fixed here):

- **NOTE:** `ljos check` — an object pattern with two `let` bindings (`when { kind: "status", let url, let status }`) makes an exhaustive `match` read as non-exhaustive (`ts-match-exhaustive`). `describe` binds one name an arm and reads `f.url` after the match.
- **NOTE:** `ljos check` — an object literal as a `match` arm's value is not typed from the match's expected type, so `{ kind: "missing", url }` widens `kind` to `string` (`ts-assign-type`). `files.lts` `answered()` keeps its ternary.
- **NOTE:** a QML object's method cannot be `async function` (`Expected '{' but found 'function'`), so the async steps live in `.lts` and the QML methods only return their promises.
- **NOTE:** `Promise` is not in scope as a value in `.lts` (`Promise.resolve(x)` → "not in scope"); `saved.lts` uses `async function rereadNow(r) { return r }` instead.
- **NOTE:** a typed `.then((r): T => …)` callback whose body returns object literals widens their `kind` to `string` (`ts-assign-type`), as the match-arm case above; the answers are built in `files.lts`'s async functions instead.
- **NOTE:** saving the 8 MB PDF attachment fails the same before and after this change: the save's promise job is interrupted by the JS deadline after about 300–600 ms and no file is written (G24). Small attachments save.
- **NOTE:** `plural()` with the count inlined, or a t`` whose placeholder is renamed, changes the message id, so `ja.po` would go stale; every such string kept its placeholder names.
- **NOTE:** ljos-web's Vite build reads the app's `tsconfig.json`, whose `extends` target exists only once `ljos check` has run; and a copied `.ljos/` lands its `.d.lts.ts` files in the manifest. Both are left out of the web copy.
- **NOTE:** round 3's `ljos` (`cf0ded7e7`) has no `--allow-read`, which the app needs since it reads with `fetch` (`files.lts`); the pin line at the top now names `fc79f7039`, the build the re-measure used.
- **NOTE:** the headless web key drive does not move the selection, on origin/main as on this branch, so the keyboard comparison is the native one.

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
- **DECISION:** the web copy of the app leaves out `.ljos/` (generated by `ljos check`) and `tsconfig.json` (its `extends` names that generated file); Vite and the manifest read both.
- **DECISION:** `.lts` is measured as written; no formatter parses `match` yet.
- **DECISION:** code measures format the `.ljos` files with `ljos fmt`, which `harness/code-measures.py` uses for every `.ljos` file. Qt's qmlformat cannot parse Ljós's dialect (typed parameters, t``, `import Ljos.*`).
- **DECISION:** the attachment strip scrolls sideways when its cards are wider than the pane.
- **DECISION:** `source/Source.ljos` is a `.ljos` file although `ljos migrate` kept it as `.qml`: it imports `Ljos.*` beside `Qt.labs.folderlistmodel`, which only a `.ljos` file may do.
- **DECISION:** the `else if` chains in `view.lts` (drop depth), `compose.lts` (UTF-8 ranges), `mime.lts` (decode ranges, address states) and `Source.ljos` (waiting/all read) stay `if`: each tests a range or several values, which `match` on one value does not express.
