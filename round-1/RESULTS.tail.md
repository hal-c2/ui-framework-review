## Code, size and build

**Code lines** were counted by the lead with `cloc`, code lines only, over each app's own source:
no fixture, no translation catalogues, no build configuration, no generated files.
They are one agent's app each, so they say how much code that agent wrote, not the least the toolkit needs.

| app | code lines | of which |
|---|---|---|
| Ljós (native) | 1686 | QML 1345, TypeScript 341 |
| Ljós (ljos-web) | 1712 | the same app, with ljos-web's entry and build files |
| Qt Quick | 1316 | QML 758, C++ 558 |
| Slint | 1819 | Rust and `.slint` (icons' SVG left out) |
| egui | 1373 | Rust |
| Iced | 1483 | Rust |
| gpui | 1547 | Rust |
| Flutter | 1531 | Dart in `lib/` |
| Solid | 798 | TypeScript 661, CSS 125, HTML 12 |
| Declare | 577 | `.declare` 397, TypeScript 180 |
| Yew | 1407 | Rust 1174, CSS 221, HTML 12 |
| Sycamore | 1369 | Rust, CSS, HTML |
| Dioxus | 1025 | Rust 878, CSS 147 |
| Leptos | 1063 | Rust, CSS, HTML |

**What ships, native.** Measured by the lead on the release builds measured above.

| app | stripped size | note |
|---|---|---|
| Ljós | **139 MB** (182 MB unstripped) | the whole `ljos` CLI: runtime, QML and TypeScript compiler, MCP server, bench and the rest. No runtime-only build exists yet, so this is what an app ships today. The app's QML and TypeScript are compiled when it starts, inside the first frame's time. |
| Qt Quick | 1.07 MB app + 39.0 MB of Qt libraries it links | the libraries are shared with every Qt app on a system that has them |
| Slint | 22.6 MB | one static binary |
| egui | 22.4 MB | one static binary |
| Iced | 20.5 MB | one static binary |
| gpui | 44.7 MB | one static binary |
| Flutter | 24.8 MB bundle | 6.3 MB app AOT code, 17.4 MB engine, 23 KB launcher |

**What ships, web.** The startup transfer row in the web tables: gzip, with the 7.1 MB
fixture (about 620–640 KB gzip) and the avatars, so most of it is the same for everyone. The code
alone, `gzip -9` over each production build's HTML, CSS, JavaScript and wasm (lead's count, KB =
1000 bytes): Solid 37 KB, Declare 192 KB, Yew 215 KB, Sycamore 216 KB, ljos-web 216 KB (with a
5 KB Japanese chunk loaded on the switch), Leptos 249 KB, Dioxus 340 KB (its build directory holds
two builds' hashed files; only the ones `index.html` loads are counted).

**Build times** are the implementers' own, from their NOTES.md, on the same shared, loaded
machine, through a build queue (`capped`) that runs one build at a time machine-wide. Most
"wall" times are mostly waiting in that queue. **They do not compare**, and are given only as the
implementers recorded them.

| app | clean | incremental | NOTES.md says |
|---|---|---|---|
| Ljós | the `ljos` CLI, release, 1 m 46 s with dependencies cached (lead's build log) | none: the app is not built, `ljos run` compiles it at start | — |
| Qt Quick | 33 s wall | 8 s (a QML file), 6 s (a C++ file) | load 40–50, cache state unknown |
| Slint | not measured | 26.8 s compile, 140 s wall | |
| egui | 44 s (dependencies only) | 25.5 s cargo, 73 s wall | load 55–60, sccache warm |
| Iced | not timed | 19.7 s cargo, 88 s wall | load 35–40, sccache warm |
| gpui | ≈ 424 s, queue included | ≈ 107 s | |
| Flutter | not measured clean | 1 m 46 s wall, 26 s user | |
| Solid | 3 m 27 s wall | 2 m 35 s wall | queue-dominated; Vite itself reports 205–293 ms |
| Declare | ~14 s wall | 2.0 s wall | |
| Yew | 2 m 43 s wall (20 s user) | 11.7 s wall | load ~30 |
| Sycamore | 21.7 s wall (21 s user) | 12.9 s wall | load 17–33 |
| Dioxus | 215 s, dependencies cached | 11.3 s client build, 59 s wall | |
| Leptos | 116 s, dependencies cached | 21–26 s | |
| ljos-web | `qmlc` 23.0 s; site 11.9 s, inside the queue | 17.3 s, a full Vite production build | |

## Failures and what was left out

- **gpui on Wayland.** gpui's Wayland backend panicked when the bench's virtual keyboard sent
  its first key, in 2 of 2 runs. The panic is deterministic. gpui was therefore measured as an X11
  client of the sandbox's XWayland (`harness/native/x11.sh`), which is a different path from every other native app's. Its idle
  wakeups (66/s) may belong to that path. A toolkit that crashes on a virtual keyboard is a
  finding in its own right.
- **Declare** is a web toolkit here (it compiles to DOM), so it is measured in the web tables only.
- **Declare's settings dialog cannot be closed by the session.** After the switch to Japanese its
  Close button is drawn partly outside the dialog, so the SPEC's click misses it and the dialog stays
  up for the last two steps (see "Web steps whose numbers do not compare"). It is the app's bug,
  found by the session; the app was not changed after measuring.
- **Slint's settings dialog cannot be closed by the session either.** The app puts its Close button
  at x 740–820, not centred on the SPEC's 820, so the SPEC's click lands on the button's right edge and
  misses. The dialog stays up for "close issue" and "new issue", which change nothing (see "Steps
  whose numbers do not compare"). It is the app's bug, confirmed by `harness/native/slint-close.sh`;
  the app was not changed after measuring.
- **Accessibility was not measured.** The web tables count the rows a screen reader's tree
  exposes for the list. For native apps, what each fact sheet says its implementer saw over AT-SPI
  is all there is; nothing here checks it. For the Ljós inbox, nobody checked.
- **The SPEC's counts are stale.** SPEC §9 says 221 open results for the search and §1 says
  7 051 open issues. Every app gives 133 and 7 017 on the pinned fixture, which is the fixture's
  truth. It is not a toolkit's failing.
- **Pixels per wheel notch** were not measured natively, only in the browsers.
- **Time to write** is in each fact sheet as its implementer recorded it. All the implementers were
  agents, some were queued behind builds, and some recorded nothing, so it is not tabled.
- **Every run that started finished.** All 98 native runs (7 apps × 7 rounds × 2 reports) and every web
  run in the tables ended `ok`. The page-error rows count errors the pages logged.
