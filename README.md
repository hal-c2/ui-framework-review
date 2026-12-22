# UI framework review: one mail reader in every toolkit

This repository holds one application written once in each of many UI toolkits from one spec,
the scripts that drove and measured every one of them through the same session on the same
machine, and the site that shows the results. [`SPEC.md`](SPEC.md) is what every app had to do.
[`ENTRIES-3.json`](ENTRIES-3.json) has each entry's facts, taken from its `NOTES.md`, and
`RESULTS.json` has every number. The site is built from these by `bin/site.py`.

The application is a mail reader over real `.eml` files: folders, a threaded list of 12 000
messages, HTML mail and plain text, inline and remote images, attachments, search as you type, a
settings dialog with a theme and a locale, and a reply composer that refuses bad input. Mail
stresses a toolkit where it is weakest: parsing MIME, showing someone else's HTML safely, mixing
scripts and directions (Icelandic, Japanese, Arabic, emoji), and keeping a long list smooth. Each
entry shows HTML mail its framework's own stock way, so different rendering is the point, and
the site's rendering page puts the same messages from every entry side by side.

Every app was written by an AI coding agent, one agent per toolkit, from the public
documentation and published examples of its framework (SPEC §11). Each is one agent's take on
the toolkit, not the best app the toolkit can make.

This is the third round. Rounds 1 and 2 compared an issue tracker; their write-up is kept in
[`round-2/`](round-2) and `round-1/`.

## The entries

Each directory holds one entry's source and its `NOTES.md`: the versions, how to build and run
it, its MIME library and what that library handled and did not, how it shows HTML and what it
could not render, its sanitiser, and what was hard. `ENTRIES-3.json` lists them all.

| kind | entries |
|---|---|
| native | `ljos`, `qt` (Qt Quick, measured twice: `qtquick` and `qtquick-jit`), `cxx-qt`, `qt-bridge`, `slint`, `egui`, `iced`, `gpui` (measured as `gpui-x11`), `flutter`, `dioxus-desktop`, `dioxus-native` |
| web | `ljos-web` (three entries: `ljos-web`, `ljos-web-wasm`, `ljos-web-compile`), `qt-wasm`, `slint-wasm`, `egui-web`, `iced-web`, `flutter-web-canvaskit`, `flutter-web-skwasm`, `solid`, `declare`, `declare-canvas`, `leptos`, `dioxus`, `sycamore`, `yew` |

## How each part runs

Run everything from the repository root.

**The corpus.** `corpus/generate.py` writes the mail store. It is seeded and uses only the
standard library, so every run writes the same bytes on every machine; `corpus/HASHES` pins them.
The small store is what the site serves and the pictures show; every measurement ran on the
large one.

```sh
python3 corpus/generate.py store/large --set large            # write the store
python3 corpus/generate.py corpus/small --set small --check   # only say whether it matches
python3 corpus/serve-remote.py store/large                    # the remote images, on localhost:8737
python3 corpus/search.py store/large "<query>"                # the reference ranking (SPEC §3)
```

**The builds.** Each entry's `NOTES.md`, under its build heading, says how it was built and run,
and with which versions. The measured web builds are kept in `builds/<entry>/` (see
`builds/README.md`).

**The native runs.** `ljos bench` drives every native app, Ljós or not, in a headless sway
sandbox started by a Ljós checkout's `scripts/cua-sandbox.sh`. `harness/env.sh` names what is
needed: `LJOS_UI`, a checkout of [hal-c2/ljos-ui](https://github.com/hal-c2/ljos-ui), and `LJOS`,
the `ljos` binary built from it.

```sh
RESULTS=results/r3 harness/native/like2.sh [runtimes] [passes]   # session, scroll and shown, every pass
python3 harness/native/shown.py [--runs 5] [--out shown.json] <runtime,runtime…>   # shown on its own
```

`like2.sh` runs four passes, each giving every app the same driver environment: `sw-default`
(Mesa's llvmpipe at its own default thread count), `sw-4` (llvmpipe at four threads), `sw-own`
(each toolkit's own software renderer where it has one, llvmpipe for the rest) and `gpu` (the
machine's GPU, every app's default renderer on it). Each pass also runs `harness/native/shown.py`,
which times what a person waits for: from process start to the list's rows complete and still on
screen. An app may map an empty window and load its records afterwards, so this is not the same
as the first frame.

**The web runs.** In `harness/web`, run `npm ci` and `npx playwright install chromium firefox`.
Then `harness/web/like.sh [entries] [rounds]` runs every entry in Chromium on the GPU, Chromium in
software and Firefox, interleaved round by round, on the builds in `builds/<entry>/`, served with
gzip by `harness/web/server.mjs` with the large store beside each page.

**The results.** `python3 harness/aggregate3.py [results dir] [out dir]` turns the runs' reports
into `RESULTS.json` and `results-tables.md`. Only runs whose outcome is Ok count; the others are
listed under `failed` with their reason.

```sh
EARLIER_RESULTS=<RESULTS.json> EARLIER_WHY="…" python3 harness/aggregate3.py [results dir] [out dir]   # keep that file's run of each native pass measured again
FROM_RESULTS=RESULTS.json python3 harness/aggregate3.py [results dir]   # the tables alone, from a RESULTS.json already written
python3 harness/test_aggregate3.py   # the script's own test: what a pass measured again keeps
```

**The pictures.** Both scripts drive the apps through `harness/shots/plan.json`, the session's own
clicks and keys, and take seven pictures per entry in the light theme and the dark, at
1280 × 800 on the small store.

```sh
harness/shots/native.py [entry,entry…]                 # the native entries, off-screen
python3 bin/site.py _site && node harness/shots/web.mjs _site [entry,entry…]   # the web entries, from the site
```

**The code measures.** `harness/code-measures.py <entry-dir>` reads `<entry-dir>/code.json` (the
hand-written source, nothing generated or vendored) and writes `<entry-dir>/code-measures.json`.

**The site.** `bin/site.py` assembles the site into one directory, as GitHub Pages serves it:

```sh
python3 bin/site.py _site [--results RESULTS.json] [--screenshots screenshots]
node harness/web/server.mjs _site 8931                 # then open http://127.0.0.1:8931/
node harness/shots/site.mjs _site [--narrow]           # check every page and every Run link
```

`site/data/entries.json` is made by `bin/site.py` from `ENTRIES-3.json` and what it finds on disk
(pictures, served builds, code measures), never kept by hand. `site/site.json` adds the few
things only the site needs.

## How the QML entries are compiled

SPEC §10 asks for each QML entry to be measured with its QML compiled the way its release build
compiles it, and for both ways where both exist.

- **Qt Quick** is measured both ways, as two entries. `qtquick` compiles its QML ahead of time with
  `qmlcachegen`. `qtquick-jit` is built with `qmlcachegen` off and run with
  `QML_DISABLE_DISK_CACHE=1`, so its QML is compiled when it loads, with no cache from an earlier
  run.
- **Ljós** compiles at load. `ljos run` compiles the QML and TypeScript to Ljós's IR in memory
  when the app loads, and the scripts go on to QuickJS bytecode. Ljós's ahead-of-time route is
  only for an app's own Rust program; this entry does not use it.
- **CXX-Qt** compiles ahead of time with `qmlcachegen`. **Qt Bridge** compiles at run time: its
  API has no `qmlcachegen` step.

Ljós runs existing QML as a way in; its own dialect adds typed TypeScript, and the Ljós entry is
written in that dialect.

## What is measured, and why

- **Opening the folder cold.** The first frame, the first frame that answers input, and the list
  shown and still. The last is what a person waits for.
- **The session.** For every step of `harness/session.json`: the lag, from the input to the first
  changed frame, and the settle, to the last changed frame before 500 ms of stillness. Search has
  every key's lag.
- **Scrolling.** Frame intervals while the list moves, and the long frames.
- **Heavy HTML and a large attachment.** These are the newsletter and the survey, opened as steps
  of the session.
- **Memory and idle CPU.** Peak memory for the native apps. For the browsers, PSS and idle CPU
  over the whole browser process tree.
- **The load each run saw.** The machine was shared, so every native pass gives its load average,
  and a pass over 15 is marked loaded. Runs of different entries are interleaved round by round,
  so a slow stretch lands on every entry alike.
- **Spread.** Each number is a median with its lowest and highest run. The spread is
  (max − min) / median, which says how far apart the runs landed; it is not a confidence interval.
- **Code.** Four measures, none of which rewards dense formatting. Each is taken on a copy with
  comments stripped, after the language's standard formatter:
  - tokens, from the language's lexer, with comments and whitespace not counted;
  - characters of the formatted copy;
  - gzip bytes of the formatted copies;
  - files.

  Lines of code are not used, since they measure formatting as much as code.

## What this does not show

- **One machine.** Everything ran on one machine: an AMD Ryzen AI Max+ 395 (32 CPUs, 94 GiB) with
  its integrated Radeon 8060S, on Linux 7.2.15. Your numbers will differ, so compare entries
  against each other, not against these figures.
- **One agent per toolkit.** Each app is one agent's take on its toolkit. A team that knows the
  toolkit well might write a faster or smaller one.
- **Missing parts.** Where an app misses part of the spec, its `NOTES.md` and its page on the site
  say what. A step an app cannot do is listed as a failed run, not timed.
- **Rendering.** Showing HTML differently is the point, so the rendering page shows the messages
  without ranking them.
- **Not in `RESULTS.json`.** SPEC §10 also names binary size, build times and the web JS heap.
  These are not in `RESULTS.json`.
- **Store sizes.** The site's web builds run on the small store, so that a visitor's download stays
  small. The measurements used the large store.

## License

MIT (see `LICENSE`). The toolkits themselves are under their own licenses.
