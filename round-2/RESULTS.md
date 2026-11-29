# Inbox, round 2: results

One application, the team issue inbox of `SPEC.md`, written for every entry in `ENTRIES-2.json` and
driven by one scripted session (SPEC §9). Native entries ran in four renderer passes and web entries
in three browsers. `RESULTS.json` holds the same numbers as data: every run's value plus the median,
min, max and spread of each metric. The fact sheets in `facts/` cover everything that is not a
measurement.

## How it was measured

- **Who wrote the apps.** AI coding agents wrote every app, one agent per toolkit, all from the
  same SPEC. The comparison's lead wrote the Ljós app, the harness and this file. Code size and
  build effort therefore reflect one agent's choices, not each toolkit's best.
- **The machine.** An AMD Ryzen AI Max+ 395 (32 CPUs, 94 GiB) running Linux 7.2.15, with an
  AMD Radeon 8060S. The machine was **shared**: other projects' builds and test runs used it
  during some passes. Every table gives the load average its runs saw, and passes that ran on a
  loaded machine are marked.
- **Like for like.** Each native pass gives every app the same driver environment, Ljós included
  (`harness/native/like.sh`, `DRIVER_ENV`). The commands in `apps-like*.json` carry only what an
  app needs to find its data and its window system. NVIDIA's EGL vendor and Vulkan driver are
  left out for everyone, because this machine has NVIDIA's user-space drivers but no NVIDIA card.
  The four passes:
  - **GPU**: the machine's GPU (`/dev/dri/renderD128`, Mesa radeonsi / RADV) with every app's
    default renderer on it.
  - **Software, llvmpipe** (`sw-default`): Mesa's llvmpipe for every app at its default of one
    thread per CPU. That is 32 threads here, set explicitly so that Ljós does not cap itself.
    Ljós is told to draw with GL (`LJOS_PAINTER=gl`), like the GL and Vulkan apps.
  - **Software, llvmpipe, 4 threads** (`sw-4`): the same with `LP_NUM_THREADS=4` for everyone.
  - **Software, each toolkit's own** (`sw-own`): each toolkit's own way to draw without a GPU:
    - Ljós: its processor renderer (its default without a GPU);
    - Slint: its software renderer;
    - Iced: tiny-skia;
    - Qt Quick, CXX-Qt and Qt Bridge: Qt Quick's software adaptation.

    egui, gpui, Flutter and Dioxus desktop have no software renderer of their own, so they stay
    on llvmpipe at its default. The variables that pick these renderers are given to every app,
    and each one is read by one toolkit only.
- **Native apps.** Release builds (profiles in `harness/profiles.json`), measured by `ljos bench`
  (commit 33a6bf858). Each app runs as a Wayland client in a headless sway of its own, at
  1280×800 and scale 1.
  - gpui runs as an X11 client of XWayland (`gpui-x11`), because its Wayland backend panicked on
    the bench's virtual keyboard.
  - Each pass runs 8 rounds, one run of each app per round. Each round rotates the order by one,
    so a load that rises or falls lands on every app alike.
  - The session and the wheel run are separate reports.
  - **When the list is shown** is timed apart from the bench, from screen captures
    (`harness/native/shown.py`, 5 runs), because an app may map an empty window and load its
    data afterwards.
- **Qt driven from Rust.** CXX-Qt (KDAB, 0.10.0) and Qt Bridge (`qtbridge` 0.4.1, The Qt Company,
  a Technology Preview) are the same inbox: the Qt Quick entry's QML for the UI, with the app logic
  in Rust through each binding. They were added after the main run.
  - On the GPU, `sw-4` and `sw-own`, they were measured in a **supplementary run** of their own,
    with Ljós and Qt Quick repeated in it as anchors (`results/like-<pass>-qtrust`, 4 rounds).
    Compare them with those anchors in the table after each pass, not with the main run's columns.
  - The `sw-default` rerun includes all ten native apps, so in that pass they are like for like
    with everyone.
- **Lag** runs from an input to the first frame that changed after it. **Settle** runs to the last
  changed frame before 500 ms of stillness, or before the next step. **First frame** runs from
  process start to the compositor mapping the app's drawn window. **PSS** counts shared pages by
  share, and **anon PSS** leaves out file-backed pages, so it is the heap the app made. Memory
  comes from the app's cgroup.
- **Web entries.** Each entry runs in three browsers:
  - `chromium-gpu`: Chromium with ANGLE on EGL, on the GPU;
  - `chromium`: Chromium with SwiftShader, in software;
  - `firefox`: Firefox.

  All are Playwright's own headless builds at a 1280×800 viewport, with production builds served
  gzip from localhost. There are 5 rounds, and each round runs every entry once in each browser
  (`harness/web/like.sh`). Canvas entries (egui-web, iced-web, slint-wasm, Flutter web, qt-wasm,
  declare-canvas) run in Chromium only, and skwasm and qt-wasm run cross-origin isolated.
  - A step's lag runs from its first input event to the first animation frame after the
    document changed.
  - CPU and memory are for the whole browser process tree.
  - A canvas entry's lag step sees a document change only where its framework touches the DOM.
    Its a11y row count is what the browser's accessibility tree exposes.
- **What a number looks like.** Each value is `median (min–max)` over the runs, and every table
  names its run count. Where two ranges overlap heavily, treat the apps as about the same and
  read nothing into the medians.

## Loads, per pass

Load averages, min to max over each pass's runs. A pass is marked **loaded** when its highest
load average went over 15.

| pass | run | load | published |
|---|---|---|---|
| GPU | main, 8 rounds | 3.6–7.9 | yes |
| GPU | CXX-Qt / Qt Bridge supplement, 4 rounds | 10.9–32.7, **loaded** | yes, compared with its own anchors |
| sw-default | first run, 8 rounds | 1.7–43.2, **loaded** | no: kept in RESULTS.json under `earlier_runs` |
| sw-default | rerun (`-r2`), 4 rounds, all 10 native apps | 30.3–157.6, **loaded** | yes, marked loaded |
| sw-4 | main, 8 rounds | 5.5–63.9, **loaded** | yes, marked loaded |
| sw-4 | supplement | 21.6–81.1, **loaded** | yes, compared with its own anchors |
| sw-own | main, 8 rounds | 4.5–13.3 | yes |
| sw-own | supplement | 23.4–51.5, **loaded** | yes, compared with its own anchors |

The two passes whose first run went over 15 were `sw-default` and `sw-4`. The user decided to
rerun `sw-default` only, once, with 4 rounds, and to publish it under the same rule, marked if it
went over 15. Other projects' Python, Playwright and Rust test runs then took the machine's load
to 158, so the rerun is published **marked loaded**. Its first run stays in the data beside it.
`sw-4` was not rerun; its first run is published, marked loaded (43–63 at its peaks). The
software passes' CPU, lag and frame rows are the ones a loaded machine moves most.
Memory, idle CPU and idle wakeups are moved least.

## Measurement faults, left out and counted

- **Session CPU readings that missed the app.** A few session CPU readings came in below the run's
  own startup CPU, or under a fifth of the same app's median in that pass, for full sessions
  (290 clicks, frames counted). They are left out of the medians. The table cell says
  "[n dropped]", and `RESULTS.json` keeps the values under `session_cpu_ms_dropped`.
  - Flutter: all 4 runs of the `sw-default` rerun (19.7–22.0 ms), 1 run of the first
    `sw-default` run (25 ms), and 1 run of `sw-own` (14 ms).
  - Ljós and Qt Quick: `sw-own` round 2 (257 ms and 329 ms, against 4,700–5,600 ms and
    2,000–2,300 ms in every other round).
- **Flutter's search step** timed fewer keys than the others in the software passes: 19 and 40
  of 96. It also settled within tens of ms, where every other app takes about 900–1,400 ms. Its
  typed-key rows there are not comparable.
- **slint-wasm's page errors** (15) are all winit's message "Using exceptions for control flow,
  don't mind me. This isn't actually an error!", so they are harmless.

## Where Ljós loses

These are stated plainly, from the tables below:

- **List shown, every native pass.** Ljós takes 584–1,416 ms from process start until the list
  is shown and still. Qt Quick takes 237–986 ms, Slint 91–1,051 ms and egui 104–770 ms. On the
  GPU, Ljós is at 610 ms against Qt Quick's 320, Slint's 146 and egui's 104. Ljós maps its
  window early (139 ms on the GPU) and fills the list later.
- **Typed-key lag at the tail.** In every pass Ljós's p95 key lag in the search box is
  68–85 ms. Qt Quick's is 24–62 ms (GPU: 74.6 against 25.6).
- **Frames while idle on the GPU.** Ljós draws 12 frames in the final 10 s of idle, against Qt
  Quick's 2 and Slint's 0, at 0 % idle CPU and 0 wakeups/s. This is not yet explained.
- **Memory on the GPU and in `sw-own`.** Ljós's PSS after the session is 218 MiB on the GPU,
  against Slint's 116 and Iced's 93, and 162 MiB in `sw-own`, against Slint's 49 and Iced's 49.
- **Web.** On `chromium-gpu`:
  - ljos-web's first contentful paint is 336 ms, against Solid's 112 and Leptos's 100;
  - its search lag is 68 ms, against Solid's 13;
  - its idle CPU is 3.4 %, against Solid's 0.9.

  In Firefox, ljos-web, ljos-web-compile and ljos-web-wasm have 187, 173 and 200 PageDown frames
  over 50 ms, while Solid, Declare, Yew, Sycamore, Dioxus and Leptos have 0 (median). On
  `chromium-gpu`, ljos-web-wasm has 12 PageDown frames over 50 ms. The three Ljós web entries
  expose 17 rows to the accessibility tree, against 59–76 for the other DOM entries.

# Tables

## Native, GPU

Renderer: the machine's GPU (AMD Radeon 8060S, Mesa radeonsi), each app's default renderer on it. Environment, the same for every app: `__EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json VK_LOADER_DRIVERS_DISABLE=*nvidia* LP_NUM_THREADS=32`.

The cxx-qt, qt-bridge columns come from a later run of their own (see the table after this pass's tables, which puts them beside that run's anchors); read them against those anchors.

### Native, GPU: startup, memory, idle (median (min–max), n = runs)

| | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| runs (session) | 8 | 8 | 4 | 4 | 8 | 8 | 8 | 8 | 8 | 8 |
| first frame, ms | 139 (84–304) | 320 (248–364) | 533 (290–573) | 442 (262–789) | 132 (107–280) | 120 (87–146) | 739 (127–965) | 416 (189–1090) | 345 (278–421) | 155 (110–266) |
| first answering frame, ms | 156 (103–321) | 337 (266–382) | 552 (308–609) | 461 (279–825) | 149 (125–300) | 138 (105–164) | 756 (145–982) | 451 (223–1124) | 375 (295–455) | 180 (128–284) |
| startup CPU, ms | 215 (158–297) | 286 (250–309) | 348 (272–380) | 324 (260–508) | 129 (116–189) | 118 (101–187) | 263 (124–305) | 235 (172–434) | 375 (325–396) | 170 (155–222) |
| peak memory, MiB | 135 (78–260) | 126 (96–172) | 276 (108–335) | 238 (89–345) | 58 (46–198) | 74 (55–100) | 555 (37–634) | 218 (42–891) | 165 (111–264) | 146 (105–314) |
| PSS after start, MiB | 192 (191–194) | 183 (179–185) | 167 (91–177) | 128 (84–184) | 104 (103–105) | 105 (103–105) | 80 (80–80) | 102 (100–102) | 162 (154–167) | 124 (121–124) |
| PSS after session, MiB | 218 (218–221) | 202 (198–203) | 138 (103–185) | 139 (112–177) | 116 (114–118) | 107 (106–108) | 93 (65–93) | 109 (108–112) | 283 (276–290) | 123 (110–124) |
| anon PSS after start, MiB | 91 (91–92) | 88 (87–88) | 87 (86–87) | 82 (81–83) | 41 (41–42) | 51 (50–51) | 28 (27–28) | 36 (35–36) | 83 (73–83) | 57 (57–57) |
| anon PSS after session, MiB | 109 (108–110) | 98 (98–99) | 96 (96–97) | 91 (90–92) | 46 (44–48) | 54 (52–54) | 30 (22–30) | 41 (41–44) | 197 (191–201) | 56 (45–56) |
| idle CPU after start, % | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.01) | 0.00 (0.00–0.01) | 0.01 (0.01–0.01) | 0.19 (0.16–0.23) | 0.01 (0.00–0.01) | 1.93 (1.71–2.11) |
| idle wakeups/s | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 2 (2–2) | 2 (2–2) | 4 (4–4) | 65 (63–68) | 0 (0–0) | 88 (85–92) |
| frames in the final 10 s idle | 12 (11–12) | 2 (2–2) | 2 (2–4) | 4 (2–6) | 0 (0–0) | 2 (2–3) | 2 (1–2) | 13 (12–15) | 22 (21–23) | 15 (14–16) |
| CPU for the whole session, ms | 3873 (3692–4054) | 3056 (2817–3567) | 3635 (3150–4138) | 3839 (3256–4204) | 2343 (2194–2538) | 1309 (1075–1406) | 1050 (932–1109) | 2353 (2155–2430) | 9833 (9371–10241) | 5395 (4841–5459) |
| load average | 4.8 (3.6–5.8) | 4.8 (4.1–5.4) | 17.7 (12.8–26.7) | 13.5 (12.5–32.7) | 5.1 (4.0–7.1) | 5.3 (3.7–6.0) | 4.8 (3.9–6.4) | 4.6 (3.9–7.9) | 4.9 (4.4–6.6) | 4.6 (4.2–6.3) |

### Native, GPU: session steps, lag ms (median (min–max))

| step | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| select row 0 | 46.0 (45.7–48.0) | 49.0 (48.3–49.4) | — | — | 43.0 (2.4–43.4) | — | 1.4 (1.3–1.5) | 11.5 (8.0–20.4) | 26.3 (23.3–36.1) | 2.2 (2.2–2.2) |
| 2000 rows down | 12.6 (12.3–14.7) | 31.6 (8.3–32.5) | 21.7 (0.7–108.3) | 18.2 (3.7–41.0) | 25.7 (1.6–26.2) | 19.3 (18.5–20.0) | 10.0 (9.8–10.2) | 12.7 (2.8–27.9) | 12.4 (0.1–24.8) | 7.3 (1.2–8.3) |
| focus search | 42.1 (41.9–44.1) | 42.1 (41.6–42.8) | 45.1 (41.6–48.5) | 41.9 (21.1–45.5) | 12.5 (3.8–20.3) | 2.3 (2.1–2.5) | 2.2 (2.1–2.4) | 18.3 (18.2–34.2) | 10.6 (2.4–18.6) | 2.2 (2.1–2.3) |
| search | 23.2 (0.1–50.3) | 24.9 (24.3–25.9) | 20.5 (4.6–31.5) | 26.7 (24.4–37.4) | 5.9 (5.0–7.4) | 1.6 (0.9–2.4) | 3.6 (3.0–3.9) | 19.7 (16.9–33.8) | 1.7 (1.2–1.9) | 1.5 (1.2–1.7) |
| first result | 1.9 (1.5–2.1) | 6.0 (2.8–9.9) | 7.6 (3.6–8.7) | 8.0 (2.7–9.1) | 2.5 (2.3–4.0) | 1.8 (1.7–2.1) | 2.2 (1.7–2.8) | 8.5 (5.4–16.6) | 25.5 (1.3–42.8) | 5.8 (5.1–6.8) |
| open it | 96.7 (96.7–96.9) | 6.3 (5.5–14.4) | 9.4 (7.2–20.7) | 12.8 (5.1–17.4) | 3.5 (2.8–5.2) | 19.4 (18.5–19.7) | 1.7 (1.4–2.3) | 102.5 (85.2–102.7) | 18.3 (0.2–31.2) | 9.0 (8.4–10.4) |
| edit tab | 2.2 (2.1–2.5) | 9.1 (0.9–12.4) | 11.6 (7.2–13.1) | 12.1 (4.7–16.1) | 42.7 (42.3–42.9) | 6.5 (4.5–7.2) | 4.4 (3.5–5.9) | 66.2 (56.2–73.1) | 6.9 (1.2–14.7) | 12.0 (11.1–13.2) |
| focus title | 3.1 (1.9–4.7) | 10.0 (1.5–14.1) | 12.8 (9.2–15.0) | 3.6 (0.5–9.5) | 10.8 (10.5–11.1) | 7.3 (5.2–8.7) | 5.0 (3.8–7.2) | 8.7 (2.4–9.2) | 8.5 (1.4–15.6) | 13.1 (11.6–14.3) |
| title cleared | 3.2 (2.0–5.0) | 10.1 (0.9–15.3) | 13.1 (10.4–15.6) | 4.7 (0.7–9.9) | 10.3 (9.8–11.5) | 7.3 (4.3–9.6) | 4.7 (2.9–7.3) | 8.5 (2.9–10.2) | 8.5 (1.8–16.0) | 13.4 (10.5–14.5) |
| title typed | 3.8 (2.4–6.0) | 3.0 (2.6–18.2) | 3.2 (2.3–6.0) | 3.0 (2.9–3.4) | 11.1 (10.1–13.7) | 8.3 (4.6–10.9) | 5.3 (3.3–8.4) | 15.2 (10.4–44.3) | 7.6 (1.1–14.6) | 14.8 (11.1–16.2) |
| focus description | 42.6 (42.0–42.8) | 42.1 (41.9–42.7) | 46.1 (44.4–46.7) | 42.3 (41.9–48.9) | 2.6 (2.2–2.7) | 27.6 (19.2–31.4) | 2.3 (2.2–17.6) | 23.8 (7.6–24.3) | 2.4 (2.1–23.6) | 11.1 (1.4–22.3) |
| description typed | 2.1 (1.9–2.6) | 2.8 (2.5–3.5) | 4.1 (2.9–5.2) | 4.0 (2.9–5.2) | 2.9 (2.3–3.6) | 11.7 (5.6–18.7) | 1.9 (1.8–2.1) | 18.3 (7.9–38.7) | 2.8 (1.2–8.4) | 8.5 (1.8–14.5) |
| save | 2.4 (2.1–17.7) | 2.1 (2.0–2.5) | 4.8 (2.2–6.4) | 2.5 (2.2–7.8) | 2.3 (2.0–2.5) | 26.7 (18.2–32.2) | 2.3 (2.0–2.4) | 23.5 (8.4–25.2) | 2.4 (2.0–18.4) | 3.0 (2.6–3.5) |
| theme | 16.4 (14.6–29.0) | 14.0 (13.4–14.5) | 20.3 (18.6–27.4) | 18.6 (18.1–18.9) | 3.2 (2.5–4.4) | 8.0 (0.3–13.6) | 11.2 (10.5–11.9) | 8.2 (2.2–10.2) | 3.2 (2.7–12.8) | 2.3 (1.6–2.5) |
| settings | 9.6 (0.6–16.2) | 15.1 (14.0–16.0) | 5.2 (3.4–12.6) | 3.8 (3.7–4.1) | 4.0 (2.7–5.4) | 8.6 (1.1–15.1) | 12.1 (11.2–13.1) | 8.6 (3.0–11.7) | 4.5 (3.9–25.9) | 3.2 (2.6–4.6) |
| japanese | 2.3 (0.8–15.7) | 7.9 (0.2–15.9) | 6.8 (4.4–30.3) | 5.2 (5.0–5.4) | 4.9 (3.0–6.8) | 7.3 (0.2–14.2) | 12.7 (11.4–14.3) | 9.6 (3.4–12.9) | 5.5 (4.1–15.2) | 4.4 (3.3–5.9) |
| close settings | 3.2 (1.3–16.0) | 17.2 (16.4–45.9) | 44.0 (2.6–46.9) | 12.4 (2.3–70.7) | 5.9 (3.5–7.5) | 8.3 (1.3–14.8) | 12.7 (3.0–15.1) | 10.1 (3.8–14.3) | 41.6 (20.5–69.0) | 5.4 (3.6–7.5) |
| close issue | 19.6 (0.2–24.0) | 1.5 (0.7–14.3) | 12.6 (9.4–15.8) | 11.3 (5.4–20.9) | — | 9.0 (1.7–15.3) | 12.8 (0.1–16.2) | 10.6 (4.1–17.6) | 5.4 (2.3–21.0) | 6.6 (4.9–9.5) |
| new issue | 3.9 (0.6–8.8) | 2.5 (1.4–14.9) | 11.8 (0.8–14.4) | 6.7 (2.4–9.3) | — | 9.7 (3.4–15.8) | 12.7 (1.3–16.0) | 8.8 (0.0–14.5) | 5.5 (0.1–9.0) | 7.2 (5.3–9.9) |

### Native, GPU: typing, every key's lag pooled over the runs, ms (p50 / p95 / max, n keys)

| step | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| search | 12.3 / 74.6 / 77.3 (96) | 5.4 / 25.6 / 27.1 (96) | 9.5 / 17.8 / 31.5 (48) | 10.9 / 25.0 / 37.4 (48) | 5.6 / 24.4 / 26.0 (96) | 9.2 / 20.0 / 21.5 (96) | 2.5 / 3.7 / 4.3 (96) | 13.2 / 19.9 / 33.8 (96) | 808.1 / 1262.4 / 1368.1 (85) | 6.8 / 21.8 / 25.4 (96) |
| title typed | 1.9 / 2.4 / 6.0 (344) | 2.4 / 3.3 / 18.2 (344) | 2.4 / 3.6 / 6.1 (172) | 2.5 / 3.6 / 8.3 (172) | 2.6 / 10.9 / 16.1 (344) | 12.0 / 19.9 / 22.2 (344) | 1.9 / 2.3 / 8.4 (344) | 12.8 / 20.5 / 50.2 (344) | 17.0 / 26.3 / 38.6 (344) | 6.5 / 15.0 / 22.4 (344) |
| description typed | 2.0 / 2.6 / 3.9 (144) | 2.6 / 3.5 / 15.0 (144) | 2.5 / 5.2 / 25.8 (72) | 2.7 / 5.2 / 9.7 (72) | 2.7 / 3.4 / 4.7 (144) | 13.0 / 20.0 / 21.0 (144) | 1.9 / 2.3 / 2.8 (144) | 14.5 / 32.3 / 44.9 (144) | 17.6 / 26.3 / 36.1 (144) | 6.8 / 25.6 / 30.6 (144) |

### Native, GPU: session steps, settle ms (median (min–max))

| step | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| select row 0 | 46 (46–48) | 49 (48–49) | — | — | 43 (35–43) | — | 43 (43–44) | 19 (8–47) | 35 (24–42) | 34 (34–34) |
| 2000 rows down | 6703 (6698–6711) | 6641 (6629–6659) | 6652 (6638–6675) | 6642 (6615–6647) | 6738 (6734–6747) | 6608 (6601–6615) | 6580 (6570–6583) | 6707 (6697–6715) | 6667 (6660–6677) | 6760 (6724–6779) |
| focus search | 42 (42–44) | 42 (42–43) | 45 (42–49) | 42 (21–46) | 13 (4–20) | 35 (34–35) | 2 (2–2) | 18 (18–34) | 35 (35–35) | 35 (34–35) |
| search | 1409 (1406–1412) | 884 (884–885) | 890 (890–892) | 890 (888–891) | 1383 (1383–1383) | 1382 (1382–1384) | 882 (882–882) | 1195 (1186–1200) | 653 (34–1391) | 887 (886–888) |
| first result | 2 (2–2) | 6 (3–10) | 8 (4–9) | 8 (3–9) | 67 (67–69) | 18 (18–18) | 2 (2–3) | 9 (5–17) | 74 (64–79) | 38 (37–39) |
| open it | 97 (97–97) | 103 (95–107) | 106 (102–107) | 107 (99–110) | 101 (99–102) | 101 (99–101) | 99 (98–100) | 103 (85–103) | 102 (96–109) | 106 (105–108) |
| edit tab | 67 (66–68) | 58 (57–78) | 77 (73–79) | 65 (57–70) | 75 (75–75) | 71 (69–72) | 69 (68–71) | 73 (66–73) | 63 (50–79) | 77 (76–78) |
| focus title | 35 (34–37) | 42 (34–47) | 45 (42–48) | 40 (34–49) | 43 (43–43) | 40 (37–41) | 37 (36–40) | 41 (35–42) | 41 (34–48) | 46 (44–47) |
| title cleared | 52 (50–54) | 42 (33–48) | 32 (27–43) | 37 (33–42) | 75 (74–78) | 40 (36–42) | 40 (36–52) | 26 (19–43) | 71 (65–78) | 78 (63–80) |
| title typed | 3362 (3362–3362) | 3362 (3362–3363) | 3362 (3362–3363) | 3363 (3363–3363) | 3363 (3362–3363) | 3372 (3368–3379) | 3457 (3457–3457) | 3370 (3367–3377) | 3377 (3372–3385) | 3463 (3456–3469) |
| focus description | 43 (42–43) | 42 (42–43) | 46 (44–47) | 42 (42–49) | 3 (2–3) | 44 (35–48) | 2 (2–18) | 24 (8–24) | 35 (34–40) | 41 (34–47) |
| description typed | 1457 (1457–1457) | 1363 (1362–1363) | 1363 (1362–1364) | 1363 (1362–1365) | 1363 (1362–1363) | 1450 (1445–1457) | 1457 (1457–1457) | 1462 (1444–1463) | 1378 (1371–1384) | 1367 (1365–1370) |
| save | 51 (50–52) | 78 (77–78) | 68 (66–75) | 66 (66–66) | 67 (66–68) | 72 (64–78) | 75 (75–76) | 72 (66–74) | 51 (35–77) | 66 (66–66) |
| theme | 73 (65–80) | 79 (78–80) | 69 (67–76) | 67 (67–68) | 68 (67–69) | 73 (65–79) | 76 (75–77) | 73 (67–75) | 68 (62–75) | 67 (67–68) |
| settings | 66 (65–80) | 72 (64–80) | 70 (68–78) | 69 (69–69) | 69 (67–70) | 71 (64–78) | 77 (76–78) | 73 (67–77) | 69 (52–79) | 68 (67–70) |
| japanese | 67 (50–80) | 65 (64–66) | 69 (63–73) | 68 (67–70) | 70 (67–72) | 72 (65–79) | 77 (67–79) | 74 (53–78) | 57 (53–70) | 69 (68–71) |
| close settings | 67 (64–72) | 66 (65–78) | 76 (74–80) | 71 (3–79) | 54 (52–56) | 73 (66–79) | 77 (64–80) | 75 (68–79) | 69 (66–78) | 70 (69–73) |
| close issue | 52 (48–56) | 66 (65–79) | 76 (65–78) | 70 (66–73) | — | 74 (67–80) | 77 (65–80) | 73 (64–78) | 69 (63–73) | 71 (55–74) |
| new issue | 247 (236–249) | 67 (66–80) | 81 (78–109) | 112 (72–137) | — | 83 (74–91) | 67 (63–77) | 260 (245–282) | 440 (437–446) | 285 (282–302) |

### Native, GPU: frames (PageDown ×200 in the session; wheel run separately)

| | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| PageDown: frames | 393 (354–400) | 243 (238–248) | 240 (229–246) | 240 (240–245) | 214 (210–219) | 398 (398–399) | 214 (208–219) | 395 (394–395) | 218 (213–229) | 406 (404–407) |
| PageDown: frame p95, ms | 16.3 (16.3–32.4) | 48.8 (48.5–48.9) | 48.9 (48.5–49.0) | 48.9 (48.8–49.0) | 32.6 (32.3–33.0) | 16.3 (16.2–16.4) | 33.3 (32.9–33.8) | 16.4 (16.3–16.5) | 48.5 (33.3–48.7) | 16.3 (16.3–16.3) |
| PageDown: frame max, ms | 32.4 (32.4–33.4) | 48.9 (48.9–49.6) | 65.2 (48.8–118.6) | 64.8 (50.9–190.4) | 33.5 (32.4–48.7) | 32.6 (32.3–32.8) | 48.7 (48.7–49.0) | 32.5 (32.4–32.6) | 48.8 (48.6–50.8) | 24.9 (16.6–32.5) |
| PageDown: frames > 50 ms | 0 (0–0) | 0 (0–0) | 1 (0–2) | 1 (1–2) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–1) | 0 (0–0) |
| runs (wheel) | 8 | 8 | 4 | 4 | 8 | 8 | 8 | 8 | 8 | 8 |
| wheel: frames | 124 (122–124) | 123 (121–124) | 122 (120–123) | 122 (121–123) | 124 (124–125) | 124 (122–124) | 41 (40–41) | 38 (38–38) | 85 (84–87) | 123 (123–124) |
| wheel: frame p50, ms | 16.3 (16.1–16.3) | 16.3 (16.1–16.3) | 16.3 (16.3–16.3) | 16.3 (16.2–16.3) | 16.2 (16.1–16.3) | 16.3 (16.1–16.3) | 50.1 (50.0–50.1) | 50.1 (50.0–50.2) | 16.3 (16.1–16.3) | 16.3 (16.2–16.3) |
| wheel: frame p95, ms | 16.3 (16.2–16.4) | 16.3 (16.2–16.4) | 16.4 (16.3–16.6) | 16.4 (16.3–16.6) | 16.3 (16.2–16.4) | 16.3 (16.3–16.4) | 50.8 (50.5–51.1) | 51.2 (50.7–51.8) | 32.5 (32.3–32.6) | 16.3 (16.3–16.3) |
| wheel: frame max, ms | 16.8 (16.3–18.3) | 32.5 (32.2–33.0) | 32.6 (32.6–32.7) | 32.5 (18.3–32.6) | 16.4 (16.3–17.8) | 16.5 (16.3–17.3) | 51.4 (50.8–52.7) | 100.8 (100.1–102.2) | 48.3 (32.4–48.5) | 16.7 (16.3–17.0) |
| wheel: input to frame, p95, ms | 15.2 (15.0–15.5) | 15.1 (14.7–15.9) | 15.9 (15.0–15.9) | 15.1 (14.6–15.7) | 15.2 (14.5–15.8) | 15.5 (14.8–15.8) | 10.8 (3.5–11.6) | 22.5 (9.8–39.6) | 19.1 (15.7–28.6) | 15.6 (14.5–16.1) |
| wheel: CPU, ms | 252 (215–287) | 227 (172–274) | 273 (216–314) | 267 (186–315) | 417 (363–465) | 184 (119–199) | 91 (86–99) | 155 (142–171) | 428 (382–459) | 743 (658–787) |

### Native, GPU: list shown (median (min–max), ms from process start)

| | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| runs | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| window mapped, ms | 139 (89–195) | 298 (256–342) | 536 (287–1633) | 453 (252–890) | 146 (133–238) | 104 (80–132) | 139 (121–155) | 199 (180–242) | 284 (238–337) | 151 (98–204) |
| list shown and still, ms | 610 (556–666) | 320 (277–363) | 560 (309–1633) | 481 (275–916) | 146 (133–243) | 104 (80–155) | 139 (121–160) | 199 (180–242) | 284 (238–337) | 349 (231–399) |
| capture interval p50, ms | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) |

### Native, GPU: cxx-qt, qt-bridge beside the anchors of their own run (-qtrust)

cxx-qt, qt-bridge were measured later, in a run of their own with ljos, qtquick repeated as anchors (load 10.9-32.7). Compare them with the anchors here, not with the main run's columns above.

| | ljos | qtquick | cxx-qt | qt-bridge |
|---|---|---|---|---|
| runs (session) | 4 | 4 | 4 | 4 |
| first frame, ms | 422 (247–450) | 763 (367–813) | 533 (290–573) | 442 (262–789) |
| list shown and still, ms | 989 (643–1393) | 598 (448–869) | 560 (309–1633) | 481 (275–916) |
| PSS after session, MiB | 133 (119–145) | 123 (101–157) | 138 (103–185) | 139 (112–177) |
| anon PSS after session, MiB | 111 (111–111) | 97 (97–98) | 96 (96–97) | 91 (90–92) |
| idle CPU after start, % | 0.00 (0.00–0.01) | 0.00 (0.00–0.02) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) |
| CPU for the whole session, ms | 4817 (4645–5407) | 4039 (3638–4199) | 3635 (3150–4138) | 3839 (3256–4204) |
| search, every key p50 / p95 / max | 11.6 / 82.5 / 84.3 (48) | 6.7 / 28.7 / 33.3 (48) | 9.5 / 17.8 / 31.5 (48) | 10.9 / 25.0 / 37.4 (48) |
| PageDown: frame p95, ms | 32.5 (32.5–33.0) | 49.0 (48.9–49.1) | 48.9 (48.5–49.0) | 48.9 (48.8–49.0) |
| load average | 14.5 (10.9–30.1) | 15.6 (13.3–28.8) | 17.7 (12.8–26.7) | 13.5 (12.5–32.7) |

## Native, Software, llvmpipe

Renderer: Mesa llvmpipe for every app, at its default of one thread per CPU (32 here). Environment, the same for every app: `__EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json VK_LOADER_DRIVERS_DISABLE=*nvidia* LJOS_PAINTER=gl LP_NUM_THREADS=32`.

**Measured on a loaded machine: load average 30.3-157.6 over the runs (the other passes ran at about 4-13); other lanes' test runs shared the machine.**

Rerun once (-r2, 4 rounds): the first run shared the machine with other lanes' test runs (load 1.7-43.2); that first run is kept in RESULTS.json under earlier_runs.

### Native, Software, llvmpipe: startup, memory, idle (median (min–max), n = runs)

| | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| runs (session) | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 |
| first frame, ms | 564 (187–1097) | 837 (379–1375) | 1034 (319–1210) | 909 (387–1891) | 808 (269–1526) | 477 (136–1334) | 1540 (1240–2779) | 2464 (1371–6071) | 1097 (881–1323) | 714 (290–828) |
| first answering frame, ms | 616 (250–1174) | 881 (429–1427) | 1083 (357–1295) | 953 (430–1939) | 845 (319–1573) | 521 (153–1386) | 1568 (1259–2816) | 2524 (1408–6155) | — | 732 (308–868) |
| startup CPU, ms | 491 (355–621) | 571 (474–666) | 617 (344–711) | 582 (418–655) | 464 (395–503) | 363 (209–387) | 594 (584–703) | 643 (597–929) | 869 (747–1015) | 404 (269–451) |
| peak memory, MiB | 445 (171–509) | 433 (184–453) | 428 (173–448) | 432 (190–468) | 419 (109–458) | 345 (128–373) | 943 (732–964) | 948 (820–988) | 507 (464–568) | 463 (93–471) |
| PSS after start, MiB | 117 (117–123) | 148 (137–156) | 160 (152–199) | 162 (153–230) | 99 (97–155) | 110 (87–171) | 108 (106–120) | 96 (87–131) | 228 (223–231) | 68 (63–123) |
| PSS after session, MiB | 143 (140–147) | 160 (154–176) | 177 (168–196) | 180 (172–202) | 117 (103–149) | 104 (97–109) | 116 (111–121) | 98 (91–106) | 226 (223–231) | 65 (60–67) |
| anon PSS after start, MiB | 110 (108–111) | 134 (129–139) | 146 (143–147) | 144 (142–147) | 90 (89–90) | 84 (80–85) | 100 (99–102) | 88 (84–92) | 226 (220–229) | 57 (54–69) |
| anon PSS after session, MiB | 135 (131–140) | 146 (143–153) | 156 (154–160) | 160 (154–161) | 100 (98–101) | 85 (82–86) | 103 (96–104) | 87 (82–93) | 224 (220–229) | 54 (49–59) |
| idle CPU after start, % | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.01) | 0.00 (0.00–0.01) | 0.01 (0.01–0.01) | 0.33 (0.33–0.35) | 0.00 (0.00–0.00) | 5.15 (4.98–5.41) |
| idle wakeups/s | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 2 (2–2) | 2 (2–2) | 4 (4–4) | 67 (66–73) | 0 (0–0) | 113 (99–218) |
| frames in the final 10 s idle | 11 (10–11) | 10 (4–12) | 10 (2–14) | 14 (12–15) | 0 (0–2) | 2 (2–13) | 5 (2–9) | 12 (7–16) | 0 (0–0) | 18 (15–19) |
| CPU for the whole session, ms | 7619 (7131–8190) | 10122 (9907–11271) | 10302 (9518–11069) | 10112 (9858–10603) | 12272 (11491–12447) | 25038 (20973–25657) | 11071 (8839–11611) | 14289 (11189–17049) | — [4 dropped] | 7785 (7345–8265) |
| load average | 97.6 (36.8–123.6) | 69.0 (33.3–150.5) | 68.2 (62.1–157.6) | 59.9 (36.9–136.9) | 60.0 (46.8–115.6) | 66.7 (31.2–89.7) | 63.3 (30.3–71.7) | 58.0 (31.6–97.7) | 68.2 (34.1–89.0) | 60.1 (40.2–83.5) |

### Native, Software, llvmpipe: session steps, lag ms (median (min–max))

| step | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| select row 0 | — | — | — | — | — | — | 5.7 (5.4–30.7) | 39.8 (39.8–39.8) | — | 28.7 (9.5–47.8) |
| 2000 rows down | 68.5 (13.1–276.3) | 41.2 (34.5–42.8) | 50.8 (26.6–61.2) | 49.0 (18.3–139.8) | 5.8 (0.8–95.2) | 11.7 (7.5–28.1) | 9.3 (4.5–132.3) | 12.3 (1.2–89.3) | — | 58.8 (4.0–73.7) |
| focus search | — | 25.6 (4.7–46.5) | 25.0 (2.2–47.8) | 21.1 (21.1–21.1) | 21.9 (21.1–35.1) | 2.7 (0.5–22.2) | 9.8 (1.3–18.7) | 20.9 (19.3–35.7) | — | 3.1 (1.8–13.3) |
| search | 4.0 (0.4–11.4) | 38.2 (9.5–96.6) | 26.1 (7.0–70.7) | 74.5 (6.9–1161.0) | 30.5 (23.3–45.8) | 6.9 (2.7–12.4) | 16.9 (8.1–27.5) | 27.6 (21.7–38.3) | — | 10.6 (8.6–16.3) |
| first result | 4.6 (2.1–8.3) | 8.8 (6.7–10.6) | 11.5 (5.5–14.3) | 10.7 (5.0–42.3) | 6.0 (5.2–11.8) | 12.6 (5.8–16.8) | 8.3 (5.2–20.1) | 27.4 (11.3–36.8) | — | 15.7 (9.3–34.2) |
| open it | 96.9 (96.7–97.4) | 27.4 (14.7–40.0) | 12.4 (8.5–35.4) | 22.3 (11.9–97.4) | 8.8 (7.5–16.4) | 14.8 (8.0–18.3) | 10.4 (4.2–16.0) | 106.6 (106.2–109.8) | — | 39.6 (30.7–52.8) |
| edit tab | 2.0 (2.0–2.0) | 6.5 (0.4–13.2) | 10.0 (1.3–16.4) | 13.8 (9.2–19.2) | 49.6 (45.7–66.7) | 9.7 (2.2–16.6) | 14.1 (8.2–36.6) | — | — | 7.6 (3.2–14.2) |
| focus title | 2.8 (2.6–2.9) | 9.6 (2.0–30.9) | 6.6 (1.8–14.8) | 9.0 (1.5–27.5) | 15.6 (3.0–18.1) | 7.3 (2.6–14.8) | 9.8 (1.1–16.1) | 2.7 (0.9–13.1) | — | 9.2 (2.4–12.2) |
| title cleared | 4.3 (4.0–5.2) | 5.2 (0.7–16.0) | 5.2 (0.1–12.2) | 10.7 (2.8–15.1) | 3.9 (0.6–6.1) | 8.4 (0.4–23.6) | 3.8 (1.5–11.1) | 31.0 (15.4–31.5) | — | 4.4 (0.2–8.5) |
| title typed | 3.7 (2.8–4.9) | 5.6 (4.5–18.2) | 7.9 (4.9–14.5) | 7.3 (4.0–16.5) | 6.7 (3.1–8.6) | 32.0 (8.1–45.4) | 9.9 (5.2–14.7) | 31.6 (1.9–53.4) | — | 8.1 (3.6–11.9) |
| focus description | 45.6 (44.5–48.5) | 46.0 (46.0–46.0) | — | 46.3 (45.0–47.7) | 8.1 (5.9–13.2) | 23.0 (20.8–24.8) | 18.8 (18.8–19.0) | 35.6 (10.6–37.0) | — | 11.1 (1.9–16.1) |
| description typed | 4.5 (2.6–31.2) | 6.4 (4.6–7.4) | 10.2 (4.1–14.9) | 11.8 (4.6–39.7) | 7.1 (5.7–11.3) | 13.9 (10.4–28.1) | 11.8 (8.2–13.1) | 29.9 (25.3–35.5) | — | 16.7 (4.1–32.6) |
| save | 18.2 (18.0–18.9) | 10.2 (4.1–14.8) | 11.8 (3.9–13.4) | 10.5 (4.8–21.3) | 3.3 (2.9–3.9) | 18.9 (10.6–21.6) | 18.9 (17.3–18.9) | 20.6 (2.6–31.3) | — | 5.8 (4.7–7.5) |
| theme | 41.2 (19.1–66.6) | 25.2 (0.0–29.0) | 12.4 (1.8–19.4) | 42.9 (16.3–66.5) | 13.3 (5.0–21.6) | 5.7 (3.5–12.5) | 3.9 (2.5–4.4) | 10.5 (3.3–27.3) | — | 3.4 (0.5–24.8) |
| settings | 14.4 (4.1–29.5) | 13.0 (10.4–19.5) | 14.6 (5.3–22.1) | 22.1 (1.8–27.5) | 33.5 (7.0–67.1) | 21.0 (7.6–24.4) | 5.9 (5.0–30.7) | 11.5 (0.4–30.0) | — | 5.0 (2.6–28.1) |
| japanese | 39.9 (4.3–66.5) | 18.6 (14.0–66.5) | 9.0 (7.6–27.2) | 12.1 (5.3–20.6) | 19.3 (8.8–67.2) | 14.1 (7.1–30.5) | 8.1 (7.1–20.2) | — | — | 12.3 (6.8–43.0) |
| close settings | 28.2 (27.7–47.1) | 34.5 (2.6–66.4) | 40.7 (27.8–42.7) | 39.4 (39.4–39.4) | 14.7 (1.5–76.2) | 10.0 (3.9–14.9) | 12.6 (1.0–45.5) | 46.2 (25.7–66.8) | — | 11.5 (0.4–26.0) |
| close issue | 14.2 (12.0–66.4) | 2.7 (2.6–11.4) | 29.9 (11.6–48.2) | — | 19.6 (19.6–19.6) | 7.5 (0.3–13.5) | 11.2 (0.1–28.5) | 11.7 (3.4–30.8) | — | 29.5 (1.7–33.4) |
| new issue | 14.3 (7.8–18.9) | 15.2 (2.6–138.8) | 26.1 (1.0–87.6) | 180.8 (44.7–303.3) | 100.6 (100.6–100.6) | 16.1 (13.1–23.3) | 13.6 (1.0–28.7) | 23.9 (7.5–305.7) | — | 9.9 (2.2–48.2) |

### Native, Software, llvmpipe: typing, every key's lag pooled over the runs, ms (p50 / p95 / max, n keys)

| step | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| search | 12.2 / 84.7 / 106.8 (48) | 9.5 / 61.7 / 96.6 (48) | 15.3 / 28.0 / 70.7 (48) | 19.1 / 1000.9 / 1161.0 (48) | 14.2 / 45.9 / 54.9 (48) | 17.6 / 40.4 / 55.5 (48) | 12.9 / 34.0 / 84.0 (48) | 23.0 / 47.7 / 76.9 (48) | — | 15.1 / 26.9 / 28.9 (48) |
| title typed | 2.8 / 4.3 / 5.1 (129) | 4.4 / 12.2 / 28.9 (172) | 6.2 / 12.5 / 18.8 (172) | 6.2 / 11.3 / 16.5 (172) | 7.5 / 22.7 / 51.2 (172) | 21.0 / 47.4 / 65.4 (172) | 8.7 / 18.9 / 34.0 (129) | 27.8 / 51.3 / 78.3 (172) | — | 10.4 / 16.2 / 24.4 (172) |
| description typed | 2.9 / 4.6 / 31.2 (72) | 5.2 / 14.0 / 21.6 (72) | 7.2 / 14.9 / 28.0 (72) | 5.7 / 11.8 / 39.7 (72) | 8.4 / 13.9 / 21.1 (72) | 19.0 / 32.5 / 49.1 (72) | 8.2 / 16.3 / 39.8 (54) | 32.3 / 50.6 / 73.1 (72) | — | 12.0 / 28.6 / 33.4 (72) |

### Native, Software, llvmpipe: session steps, settle ms (median (min–max))

| step | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| select row 0 | — | — | — | — | — | — | 6 (5–31) | 40 (40–40) | — | 29 (9–48) |
| 2000 rows down | 6709 (6703–6795) | 6644 (6613–6675) | 6645 (6599–6666) | 6648 (6638–6672) | 6740 (6735–6790) | 6604 (6600–6607) | 6591 (6575–6624) | 6729 (6726–6733) | — | 6763 (6761–6782) |
| focus search | — | 26 (5–47) | 25 (2–48) | 21 (21–21) | 22 (21–35) | 35 (22–36) | 19 (18–34) | 21 (19–36) | — | 36 (35–46) |
| search | 1412 (1407–1418) | 886 (886–889) | 893 (892–901) | 894 (890–1210) | 1388 (1386–1403) | 1392 (909–1422) | 1387 (899–1394) | 1206 (1199–1211) | — | 895 (891–895) |
| first result | 5 (2–8) | 9 (7–11) | 12 (5–14) | 11 (5–42) | 72 (71–80) | 29 (22–49) | 8 (5–20) | 27 (11–37) | — | 49 (42–67) |
| open it | 97 (97–97) | 101 (95–108) | 104 (95–111) | 105 (97–110) | 107 (101–108) | 99 (98–107) | 109 (102–120) | 107 (106–110) | — | 103 (98–111) |
| edit tab | 66 (50–66) | 72 (66–79) | 70 (66–78) | 72 (65–78) | 73 (52–80) | 70 (33–78) | 59 (30–74) | — | — | 72 (65–76) |
| focus title | 36 (19–36) | 42 (35–47) | 40 (35–48) | 41 (34–46) | 42 (18–50) | 37 (25–48) | 43 (34–49) | 32 (3–36) | — | 38 (29–44) |
| title cleared | 38 (37–54) | 51 (39–67) | 38 (33–62) | 52 (36–64) | 70 (67–72) | 58 (34–76) | 51 (44–53) | 32 (31–65) | — | 71 (67–75) |
| title typed | 3363 (3363–3363) | 3365 (3364–3365) | 3366 (3364–3368) | 3365 (3365–3367) | 3369 (3367–3375) | 3381 (3379–3383) | 3457 (3457–3471) | 3385 (3382–3389) | — | 3466 (3447–3470) |
| focus description | 46 (45–48) | 46 (46–46) | — | 46 (45–48) | 8 (6–13) | 39 (37–41) | 19 (19–19) | 36 (11–37) | — | 38 (33–48) |
| description typed | 1457 (1457–1457) | 1366 (1365–1367) | 1369 (1364–1369) | 1365 (1364–1369) | 1368 (1367–1371) | 1424 (1386–1460) | 1457 (1457–1457) | 1467 (1403–1473) | — | 1371 (1369–1372) |
| save | 50 (35–66) | 60 (15–73) | 39 (11–67) | 18 (7–66) | 54 (52–70) | 52 (22–77) | 67 (66–68) | 51 (31–75) | — | 37 (6–71) |
| theme | 68 (67–74) | 74 (66–78) | 69 (68–72) | 66 (66–69) | 55 (54–55) | 71 (55–78) | 62 (53–84) | 67 (48–77) | — | 69 (67–75) |
| settings | 58 (52–77) | 72 (64–78) | 71 (70–74) | 68 (61–75) | 62 (44–73) | 74 (70–78) | 67 (55–73) | 65 (39–73) | — | 65 (53–74) |
| japanese | 60 (46–67) | 19 (14–67) | 19 (8–73) | 12 (5–21) | 52 (42–67) | 68 (51–76) | 71 (7–78) | — | — | 69 (43–77) |
| close settings | 77 (76–80) | 71 (66–76) | 57 (44–75) | 56 (56–56) | 65 (51–76) | 72 (48–77) | 72 (64–79) | 63 (59–67) | — | 30 (13–76) |
| close issue | 71 (45–80) | 66 (28–68) | 71 (65–77) | — | 20 (20–20) | 71 (37–80) | 69 (64–78) | 71 (62–80) | — | 50 (29–79) |
| new issue | 245 (242–252) | 258 (112–338) | 201 (80–548) | 509 (243–628) | 296 (296–296) | 82 (79–255) | 176 (68–308) | 281 (276–591) | — | 364 (306–421) |

### Native, Software, llvmpipe: frames (PageDown ×200 in the session; wheel run separately)

| | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| PageDown: frames | 202 (138–219) | 240 (233–242) | 232 (201–239) | 232 (215–245) | 198 (174–208) | 366 (242–400) | 213 (180–218) | 328 (224–394) | 0 (0–0) | 388 (385–392) |
| PageDown: frame p95, ms | 32.7 (32.6–86.7) | 49.3 (49.2–49.4) | 49.4 (49.2–49.6) | 49.5 (49.2–49.7) | 49.3 (49.1–49.8) | 32.6 (16.5–32.7) | 35.2 (34.4–59.8) | 28.3 (16.9–41.7) | — | 16.9 (16.9–16.9) |
| PageDown: frame max, ms | 79.9 (32.9–174.0) | 100.5 (65.9–111.1) | 106.0 (65.6–754.8) | 83.0 (49.7–247.3) | 120.2 (78.2–160.5) | 49.0 (32.8–58.6) | 49.0 (48.8–206.6) | 83.9 (32.9–195.0) | — | 56.9 (17.7–92.3) |
| PageDown: frames > 50 ms | 1 (0–38) | 2 (1–6) | 2 (2–6) | 2 (0–7) | 4 (2–9) | 0 (0–3) | 0 (0–22) | 3 (0–9) | 0 (0–0) | 0 (0–1) |
| runs (wheel) | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 |
| wheel: frames | 115 (109–120) | 119 (115–119) | 120 (116–120) | 120 (119–120) | 110 (87–118) | 116 (64–121) | 40 (40–41) | 37 (36–38) | 52 (0–82) | 116 (106–117) |
| wheel: frame p50, ms | 16.3 (16.3–16.3) | 16.5 (16.5–16.5) | 16.5 (16.5–16.6) | 16.5 (16.4–16.5) | 16.9 (16.8–16.9) | 16.5 (16.5–32.6) | 49.8 (49.7–50.1) | 50.0 (49.6–50.2) | 17.4 (17.3–59.7) | 16.8 (16.7–16.8) |
| wheel: frame p95, ms | 24.4 (16.4–32.4) | 16.6 (16.6–16.6) | 16.6 (16.6–16.6) | 16.6 (16.6–16.6) | 25.3 (17.0–33.1) | 24.6 (16.6–47.2) | 54.5 (52.1–60.6) | 54.9 (53.3–64.3) | 50.4 (34.6–150.4) | 16.9 (16.8–32.9) |
| wheel: frame max, ms | 32.5 (32.3–32.6) | 33.1 (32.8–42.6) | 33.2 (33.0–33.8) | 33.0 (16.8–33.0) | 33.2 (32.7–65.9) | 24.8 (16.7–65.3) | 57.5 (52.2–68.9) | 108.5 (97.2–150.8) | 51.8 (51.4–217.9) | 33.3 (32.9–44.7) |
| wheel: input to frame, p95, ms | 21.2 (15.7–26.1) | 15.9 (15.6–16.1) | 15.9 (15.2–16.5) | 16.1 (15.8–16.2) | 24.4 (9.6–32.6) | 18.0 (16.1–31.8) | 16.0 (14.9–37.8) | 89.3 (59.9–120.2) | 33.2 (32.8–116.4) | 14.3 (11.8–28.4) |
| wheel: CPU, ms | 1138 (1107–1190) | 1531 (1385–1553) | 1547 (1449–1582) | 1525 (1470–1588) | 1766 (1456–1863) | 3381 (1962–3531) | 1233 (1178–1298) | 1029 (979–1089) | 5058 (0–7965) | 1181 (1038–1317) |

### Native, Software, llvmpipe: list shown (median (min–max), ms from process start)

| | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| runs | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| window mapped, ms | 701 (578–1238) | 972 (934–1633) | 1151 (784–1701) | 1071 (679–2292) | 1051 (661–1281) | 721 (424–1603) | 1893 (1380–3018) | 2094 (1217–3162) | 1299 (812–1729) | 653 (326–1183) |
| list shown and still, ms | 1416 (1141–1669) | 986 (947–1701) | 1192 (793–1729) | 1112 (701–2387) | 1051 (670–1311) | 770 (449–1643) | 1893 (1380–3040) | 2117 (1217–3197) | 1359 (837–1822) | 1125 (552–1896) |
| capture interval p50, ms | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–17) |

## Native, Software, llvmpipe, 4 threads

Renderer: Mesa llvmpipe for every app, LP_NUM_THREADS=4. Environment, the same for every app: `__EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json VK_LOADER_DRIVERS_DISABLE=*nvidia* LJOS_PAINTER=gl LP_NUM_THREADS=4`.

**Measured on a loaded machine: load average 5.5-63.9 over the runs (the other passes ran at about 4-13); other lanes' test runs shared the machine.**

The cxx-qt, qt-bridge columns come from a later run of their own (see the table after this pass's tables, which puts them beside that run's anchors); read them against those anchors.

### Native, Software, llvmpipe, 4 threads: startup, memory, idle (median (min–max), n = runs)

| | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| runs (session) | 8 | 8 | 4 | 4 | 8 | 8 | 8 | 8 | 8 | 8 |
| first frame, ms | 361 (146–570) | 437 (403–1017) | 744 (404–786) | 706 (605–873) | 279 (172–444) | 209 (151–456) | 930 (232–1472) | 640 (257–2554) | 690 (328–986) | 370 (243–729) |
| first answering frame, ms | 387 (197–621) | 480 (437–1074) | 784 (455–825) | 750 (640–941) | 297 (189–464) | 228 (168–492) | 948 (249–1509) | 684 (291–2607) | 751 (362–1064) | 396 (261–747) |
| startup CPU, ms | 339 (221–531) | 413 (343–652) | 454 (344–486) | 453 (411–522) | 219 (158–295) | 213 (160–343) | 358 (223–599) | 372 (233–910) | 628 (409–832) | 283 (225–437) |
| peak memory, MiB | 464 (107–507) | 215 (159–491) | 444 (193–457) | 427 (301–484) | 195 (102–410) | 170 (106–374) | 673 (131–1012) | 417 (96–974) | 462 (284–582) | 385 (114–493) |
| PSS after start, MiB | 229 (115–238) | 250 (141–252) | 155 (151–160) | 165 (154–264) | 172 (99–175) | 164 (87–174) | 189 (103–191) | 183 (91–191) | 257 (178–303) | 110 (73–141) |
| PSS after session, MiB | 260 (141–268) | 266 (129–268) | 163 (158–164) | 169 (162–186) | 187 (115–192) | 129 (92–174) | 177 (119–208) | 126 (99–191) | 413 (375–467) | 86 (59–139) |
| anon PSS after start, MiB | 110 (108–110) | 138 (133–139) | 143 (140–144) | 144 (139–146) | 91 (89–92) | 82 (80–84) | 101 (97–105) | 89 (87–95) | 195 (167–197) | 69 (58–72) |
| anon PSS after session, MiB | 135 (119–137) | 150 (115–151) | 152 (148–153) | 157 (152–158) | 101 (90–103) | 82 (80–85) | 106 (69–107) | 91 (82–93) | 347 (324–379) | 63 (45–71) |
| idle CPU after start, % | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.01) | 0.00 (0.00–0.01) | 0.01 (0.00–0.01) | 0.30 (0.17–0.34) | 0.01 (0.01–0.01) | 3.71 (3.28–5.40) |
| idle wakeups/s | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 2 (2–2) | 2 (2–2) | 4 (2–4) | 66 (65–67) | 0 (0–0) | 104 (95–129) |
| frames in the final 10 s idle | 12 (9–13) | 4 (2–13) | 6 (5–12) | 6 (4–11) | 0 (0–0) | 3 (2–3) | 2 (1–2) | 14 (12–14) | 21 (7–22) | 16 (14–19) |
| CPU for the whole session, ms | 6285 (6122–8199) | 9576 (7424–10455) | 9001 (8599–9586) | 8934 (8664–9729) | 7902 (7456–10024) | 18548 (16212–23921) | 7510 (6830–10586) | 10749 (9084–14731) | 37573 (33955–38775) | 6144 (5487–8465) |
| load average | 14.0 (8.2–54.9) | 23.1 (6.8–62.6) | 28.5 (25.0–81.1) | 32.1 (21.6–39.5) | 11.2 (6.2–50.5) | 12.1 (6.3–56.6) | 15.6 (5.6–51.5) | 16.1 (5.9–56.8) | 14.3 (5.5–54.4) | 13.8 (9.8–63.9) |

### Native, Software, llvmpipe, 4 threads: session steps, lag ms (median (min–max))

| step | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| select row 0 | 48.0 (2.0–48.7) | — | — | — | 46.5 (45.3–48.9) | — | 6.0 (4.8–18.6) | 15.6 (10.3–41.8) | 47.9 (47.9–48.0) | 2.9 (0.2–19.4) |
| 2000 rows down | 14.1 (0.5–18.4) | 3.3 (0.2–44.1) | 43.2 (38.1–57.1) | 28.1 (25.6–38.3) | 29.9 (4.1–32.9) | 9.8 (8.1–23.7) | 12.4 (0.1–16.1) | 13.8 (1.7–37.5) | 14.9 (3.0–31.3) | 31.9 (3.1–80.1) |
| focus search | 43.2 (43.2–44.5) | 45.4 (2.4–46.9) | — | — | 19.3 (18.9–40.4) | 2.6 (2.0–3.0) | 18.8 (18.5–18.9) | 19.9 (18.9–35.1) | 27.8 (19.2–39.7) | 2.5 (1.8–7.2) |
| search | 1.9 (0.1–92.1) | 27.8 (12.3–30.1) | 79.5 (75.8–85.4) | 32.9 (0.1–125.7) | 11.9 (11.1–22.2) | 2.2 (1.7–9.1) | 9.6 (7.9–15.2) | 33.7 (17.0–45.8) | 4.9 (2.9–53.3) | 5.6 (0.5–10.7) |
| first result | 2.1 (1.9–7.8) | 9.7 (5.0–17.0) | 10.3 (5.7–13.9) | 12.4 (5.6–28.1) | 6.8 (5.6–11.8) | 8.1 (6.2–17.2) | 7.1 (6.0–12.0) | 15.7 (8.2–29.2) | 2.6 (1.0–38.1) | 8.3 (5.8–15.1) |
| open it | 96.6 (96.4–97.6) | 12.2 (7.1–48.6) | 22.4 (20.0–24.8) | 19.7 (11.7–35.1) | 8.9 (8.1–15.0) | 10.9 (7.8–37.1) | 7.0 (6.4–11.3) | 102.9 (102.5–107.8) | 71.4 (8.5–83.8) | 14.1 (9.1–28.7) |
| edit tab | 2.0 (1.9–2.0) | 3.6 (0.5–12.7) | 8.4 (6.4–11.0) | 10.3 (1.9–16.3) | 46.7 (1.5–49.4) | 13.1 (2.1–21.9) | 11.0 (9.8–15.9) | 73.0 (57.4–74.2) | 14.5 (6.9–31.8) | 10.6 (0.7–15.8) |
| focus title | 2.4 (2.3–3.4) | 5.9 (2.1–14.4) | 19.8 (8.8–31.6) | 1.2 (0.1–8.7) | 15.3 (1.1–19.7) | 7.6 (0.5–14.5) | 11.4 (1.5–14.9) | 10.4 (4.3–25.7) | 14.7 (0.2–19.3) | 11.1 (1.9–15.1) |
| title cleared | 3.8 (2.8–6.1) | 8.0 (4.9–14.6) | 10.7 (0.3–15.2) | 5.5 (2.4–10.6) | 2.9 (1.0–7.1) | 10.7 (2.1–28.8) | 11.8 (0.2–14.1) | 12.3 (3.1–16.1) | 5.8 (2.4–14.3) | 7.1 (0.8–16.1) |
| title typed | 4.0 (2.2–11.0) | 7.1 (5.7–10.8) | 9.2 (5.5–18.2) | 6.8 (6.0–12.6) | 5.9 (2.7–10.2) | 20.6 (14.3–30.8) | 7.1 (6.1–22.0) | 30.2 (11.3–36.0) | 10.4 (2.1–606.5) | 19.0 (1.0–26.7) |
| focus description | 43.3 (43.0–45.7) | 46.2 (45.1–47.3) | 47.3 (45.5–49.1) | 49.5 (49.5–49.5) | 7.7 (6.4–8.7) | 27.5 (19.6–33.7) | 18.6 (14.3–18.8) | 24.8 (24.6–33.2) | 31.9 (7.3–43.8) | 12.0 (1.7–30.9) |
| description typed | 2.3 (1.8–4.5) | 6.5 (5.1–9.0) | 8.0 (6.3–9.0) | 6.9 (6.4–8.4) | 7.3 (6.8–12.2) | 14.8 (8.1–28.1) | 7.8 (6.1–20.0) | 25.5 (20.9–29.0) | 9.1 (0.9–15.6) | 6.2 (0.0–14.2) |
| save | 18.1 (16.2–18.2) | 6.0 (4.7–11.2) | 14.6 (8.0–25.7) | 6.3 (5.7–29.9) | 3.0 (2.3–3.8) | 21.2 (17.3–30.5) | 18.7 (2.5–19.0) | 25.1 (8.5–26.9) | 35.4 (19.1–45.8) | 5.4 (3.4–7.9) |
| theme | 29.4 (17.2–76.4) | 16.3 (0.2–28.7) | 23.2 (10.7–28.1) | 22.9 (18.8–42.0) | 5.8 (3.9–6.9) | 8.8 (2.4–15.9) | 3.7 (2.2–4.2) | 11.0 (9.7–32.2) | 7.3 (1.3–24.1) | 3.2 (2.7–24.9) |
| settings | 4.5 (1.6–31.3) | 3.7 (1.4–14.6) | 12.5 (5.2–13.5) | 8.0 (4.5–12.7) | 8.1 (6.3–10.2) | 11.0 (1.1–21.6) | 5.7 (4.5–6.7) | 13.4 (11.5–32.4) | 9.6 (7.9–15.2) | 6.8 (4.8–30.5) |
| japanese | 4.9 (3.5–15.5) | 4.5 (0.8–8.0) | 41.0 (7.2–76.7) | 6.6 (6.1–77.5) | 10.6 (9.4–32.2) | 7.2 (0.3–15.2) | 6.7 (5.4–8.9) | 30.3 (6.3–77.9) | 13.2 (2.2–26.6) | 9.1 (1.2–12.2) |
| close settings | 6.8 (4.6–32.8) | 37.3 (2.8–66.5) | 12.8 (4.5–78.6) | 13.9 (5.4–66.3) | 12.7 (2.0–15.8) | 8.5 (0.2–18.2) | 8.2 (2.4–30.2) | 13.5 (1.0–30.8) | 66.8 (30.1–67.4) | 13.1 (4.6–37.3) |
| close issue | 21.8 (1.4–26.6) | 6.1 (2.7–28.0) | 15.6 (13.5–18.7) | 14.6 (2.7–17.3) | — | 7.8 (1.8–15.9) | 9.2 (4.0–16.3) | 13.2 (1.1–32.0) | 19.9 (3.6–22.9) | 12.2 (4.2–78.9) |
| new issue | 8.4 (5.3–19.8) | 7.8 (4.3–64.8) | 9.6 (1.9–68.2) | 4.0 (0.2–25.9) | — | 6.2 (1.6–13.1) | 9.5 (2.1–13.7) | 5.8 (1.9–19.1) | 13.5 (6.7–2162.4) | 11.0 (0.4–31.5) |

### Native, Software, llvmpipe, 4 threads: typing, every key's lag pooled over the runs, ms (p50 / p95 / max, n keys)

| step | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| search | 12.3 / 78.6 / 92.1 (96) | 9.9 / 30.0 / 33.8 (96) | 12.8 / 79.1 / 85.4 (48) | 14.0 / 47.8 / 125.7 (48) | 11.5 / 30.3 / 42.1 (96) | 15.2 / 24.8 / 42.3 (96) | 8.2 / 13.1 / 15.2 (96) | 20.8 / 30.6 / 45.8 (96) | 462.6 / 1102.7 / 1182.7 (19) | 10.6 / 22.9 / 25.3 (96) |
| title typed | 2.2 / 4.0 / 11.0 (344) | 6.3 / 9.7 / 16.2 (344) | 5.4 / 9.2 / 20.6 (172) | 5.7 / 10.0 / 13.4 (172) | 7.6 / 12.6 / 26.3 (344) | 17.4 / 25.1 / 34.4 (344) | 7.4 / 12.9 / 23.1 (344) | 21.1 / 33.4 / 46.6 (344) | 31.4 / 46.4 / 606.5 (280) | 8.1 / 16.1 / 30.9 (344) |
| description typed | 2.2 / 3.8 / 4.8 (144) | 6.7 / 10.5 / 20.7 (144) | 5.9 / 12.5 / 27.5 (72) | 5.6 / 13.0 / 21.5 (72) | 7.5 / 10.8 / 17.8 (144) | 16.7 / 25.3 / 29.0 (144) | 7.6 / 15.3 / 33.5 (144) | 24.3 / 36.0 / 54.1 (144) | 32.5 / 49.4 / 53.4 (144) | 10.3 / 29.5 / 32.1 (144) |

### Native, Software, llvmpipe, 4 threads: session steps, settle ms (median (min–max))

| step | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| select row 0 | 48 (34–49) | — | — | — | 46 (45–49) | — | 33 (6–50) | 16 (10–42) | 48 (48–48) | 19 (0–36) |
| 2000 rows down | 6707 (6702–6727) | 6641 (6600–6666) | 6624 (6596–6663) | 6665 (6648–6672) | 6738 (6719–6750) | 6605 (6601–6615) | 6577 (6574–6599) | 6724 (6702–6747) | 6687 (6669–6732) | 6759 (6752–6774) |
| focus search | 43 (43–45) | 45 (2–47) | — | — | 19 (19–40) | 35 (35–36) | 19 (19–19) | 20 (19–35) | 37 (36–40) | 35 (24–36) |
| search | 1411 (1398–1415) | 888 (887–894) | 892 (891–893) | 892 (892–895) | 1388 (1387–1394) | 1388 (1386–1393) | 1137 (887–1389) | 1203 (1191–1211) | 49 (20–1329) | 889 (887–896) |
| first result | 2 (2–8) | 10 (5–17) | 10 (6–14) | 12 (6–28) | 73 (72–79) | 25 (23–34) | 7 (6–12) | 16 (8–29) | 53 (51–77) | 41 (38–48) |
| open it | 97 (96–98) | 98 (95–107) | 104 (102–107) | 105 (96–111) | 108 (95–110) | 107 (98–110) | 105 (104–111) | 103 (103–108) | 108 (101–108) | 105 (95–110) |
| edit tab | 66 (66–66) | 69 (66–78) | 74 (72–77) | 67 (64–72) | 73 (49–80) | 67 (38–78) | 75 (64–79) | 74 (73–74) | 65 (48–73) | 70 (60–79) |
| focus title | 35 (35–36) | 39 (35–47) | 45 (42–48) | 38 (33–50) | 42 (34–49) | 44 (33–50) | 44 (35–48) | 43 (37–48) | 40 (34–49) | 45 (35–48) |
| title cleared | 39 (36–52) | 43 (38–58) | 54 (43–66) | 46 (37–60) | 69 (66–74) | 41 (32–62) | 47 (44–70) | 43 (29–49) | 71 (65–75) | 70 (64–74) |
| title typed | 3362 (3362–3363) | 3366 (3365–3368) | 3365 (3364–3365) | 3366 (3366–3366) | 3368 (3367–3371) | 3379 (3368–3386) | 3457 (3457–3538) | 3375 (3370–3392) | 3387 (801–3400) | 3465 (3456–3470) |
| focus description | 43 (43–46) | 46 (45–47) | 47 (46–49) | 50 (50–50) | 8 (6–9) | 41 (34–47) | 19 (14–19) | 25 (25–33) | 44 (37–49) | 44 (35–49) |
| description typed | 1457 (1456–1457) | 1367 (1365–1369) | 1367 (1366–1376) | 1365 (1365–1374) | 1367 (1366–1371) | 1456 (1450–1463) | 1457 (1381–1457) | 1463 (1372–1463) | 1393 (1385–1412) | 1369 (1366–1373) |
| save | 50 (48–50) | 66 (47–80) | 70 (17–75) | 67 (30–73) | 69 (54–69) | 71 (67–80) | 67 (67–68) | 74 (73–79) | 53 (37–75) | 67 (66–75) |
| theme | 67 (49–76) | 68 (65–78) | 76 (69–77) | 72 (68–76) | 64 (54–73) | 68 (60–79) | 69 (68–70) | 77 (75–82) | 64 (1–78) | 70 (68–79) |
| settings | 69 (67–80) | 68 (64–71) | 74 (63–79) | 74 (70–79) | 73 (43–76) | 71 (64–80) | 70 (56–72) | 49 (46–79) | 65 (60–75) | 72 (56–76) |
| japanese | 53 (44–55) | 69 (1–73) | 72 (14–77) | 70 (58–78) | 75 (44–77) | 70 (64–78) | 66 (7–73) | 72 (62–79) | 47 (43–52) | 76 (68–78) |
| close settings | 70 (66–78) | 67 (3–71) | 54 (5–80) | 48 (14–78) | 62 (48–66) | 72 (51–80) | 65 (51–80) | 71 (64–81) | 67 (63–70) | 63 (21–78) |
| close issue | 54 (43–79) | 71 (28–75) | 67 (15–79) | 67 (64–68) | — | 70 (65–77) | 73 (66–79) | 66 (50–78) | 70 (65–73) | 71 (64–79) |
| new issue | 256 (239–267) | 104 (73–263) | 133 (117–265) | 126 (103–224) | — | 85 (76–89) | 73 (63–79) | 269 (263–303) | 474 (469–2493) | 302 (277–375) |

### Native, Software, llvmpipe, 4 threads: frames (PageDown ×200 in the session; wheel run separately)

| | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| PageDown: frames | 248 (196–332) | 242 (233–246) | 235 (223–244) | 236 (230–239) | 208 (202–215) | 398 (387–399) | 211 (204–213) | 394 (315–395) | 216 (188–226) | 395 (386–398) |
| PageDown: frame p95, ms | 32.6 (32.4–40.2) | 48.9 (33.2–50.0) | 49.6 (49.3–49.7) | 49.5 (49.3–49.6) | 33.5 (33.2–49.9) | 16.5 (16.4–16.6) | 34.1 (33.6–35.2) | 16.9 (16.6–33.0) | 50.1 (49.4–66.8) | 16.8 (16.7–16.9) |
| PageDown: frame max, ms | 32.8 (32.6–61.6) | 65.8 (49.3–126.5) | 107.5 (65.4–154.1) | 75.2 (51.4–85.0) | 41.8 (33.4–65.8) | 33.0 (32.8–33.2) | 48.8 (35.7–51.3) | 32.8 (32.7–49.0) | 67.4 (50.4–123.8) | 17.0 (16.8–33.4) |
| PageDown: frames > 50 ms | 0 (0–4) | 2 (0–12) | 6 (2–9) | 3 (1–6) | 0 (0–4) | 0 (0–0) | 0 (0–1) | 0 (0–0) | 18 (5–43) | 0 (0–0) |
| runs (wheel) | 8 | 8 | 4 | 4 | 8 | 8 | 8 | 8 | 8 | 8 |
| wheel: frames | 124 (123–125) | 122 (121–123) | 120 (118–122) | 120 (118–123) | 122 (121–122) | 124 (123–124) | 41 (41–41) | 38 (38–38) | 82 (0–84) | 121 (119–122) |
| wheel: frame p50, ms | 16.2 (16.2–16.2) | 16.4 (16.3–16.4) | 16.4 (16.4–16.6) | 16.4 (16.4–16.5) | 16.5 (16.4–16.7) | 16.3 (16.3–16.3) | 50.1 (49.8–50.2) | 49.9 (49.8–50.3) | 17.1 (16.8–17.1) | 16.5 (16.4–16.6) |
| wheel: frame p95, ms | 16.3 (16.3–16.4) | 16.5 (16.4–16.5) | 16.5 (16.5–16.7) | 16.5 (16.5–16.6) | 16.7 (16.6–16.9) | 16.4 (16.3–16.4) | 51.0 (50.9–51.3) | 51.5 (51.0–65.2) | 34.0 (33.6–34.2) | 16.7 (16.5–16.8) |
| wheel: frame max, ms | 16.5 (16.4–16.8) | 32.8 (32.7–32.9) | 32.8 (32.7–33.2) | 32.9 (16.7–33.3) | 16.8 (16.6–17.0) | 16.6 (16.4–16.8) | 51.4 (51.2–53.0) | 100.3 (99.1–100.9) | 34.4 (33.9–51.0) | 16.8 (16.6–16.9) |
| wheel: input to frame, p95, ms | 15.2 (14.9–15.5) | 15.1 (14.8–15.7) | 15.8 (15.7–18.2) | 15.7 (15.0–16.0) | 15.3 (14.6–16.0) | 15.0 (14.8–15.6) | 11.6 (10.8–11.9) | 25.3 (14.6–30.9) | 31.8 (15.3–33.2) | 15.5 (13.8–16.0) |
| wheel: CPU, ms | 805 (745–832) | 1033 (986–1070) | 1156 (1092–1443) | 1190 (1063–1390) | 1183 (1086–1365) | 2223 (1997–2324) | 765 (673–777) | 611 (589–636) | 5309 (0–5454) | 931 (780–965) |

### Native, Software, llvmpipe, 4 threads: list shown (median (min–max), ms from process start)

| | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| runs | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| window mapped, ms | 127 (108–282) | 311 (277–470) | 679 (540–806) | 723 (612–735) | 161 (136–469) | 133 (117–210) | 243 (177–968) | 244 (214–289) | 369 (321–428) | 158 (122–287) |
| list shown and still, ms | 584 (552–705) | 333 (298–477) | 688 (578–815) | 742 (619–756) | 167 (143–475) | 154 (140–235) | 243 (177–968) | 244 (214–289) | 386 (338–449) | 322 (288–484) |
| capture interval p50, ms | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) |

### Native, Software, llvmpipe, 4 threads: cxx-qt, qt-bridge beside the anchors of their own run (-qtrust)

cxx-qt, qt-bridge were measured later, in a run of their own with ljos, qtquick repeated as anchors (load 21.6-81.1). Compare them with the anchors here, not with the main run's columns above.

| | ljos | qtquick | cxx-qt | qt-bridge |
|---|---|---|---|---|
| runs (session) | 4 | 4 | 4 | 4 |
| first frame, ms | 598 (197–836) | 875 (379–1252) | 744 (404–786) | 706 (605–873) |
| list shown and still, ms | 963 (913–1758) | 697 (583–871) | 688 (578–815) | 742 (619–756) |
| PSS after session, MiB | 141 (137–145) | 160 (157–167) | 163 (158–164) | 169 (162–186) |
| anon PSS after session, MiB | 134 (130–135) | 146 (141–148) | 152 (148–153) | 157 (152–158) |
| idle CPU after start, % | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) |
| CPU for the whole session, ms | 6805 (6527–7326) | 9181 (8794–9671) | 9001 (8599–9586) | 8934 (8664–9729) |
| search, every key p50 / p95 / max | 13.7 / 91.6 / 106.6 (48) | 10.9 / 40.3 / 43.2 (48) | 12.8 / 79.1 / 85.4 (48) | 14.0 / 47.8 / 125.7 (48) |
| PageDown: frame p95, ms | 33.0 (32.6–35.3) | 49.4 (49.4–49.5) | 49.6 (49.3–49.7) | 49.5 (49.3–49.6) |
| load average | 33.3 (25.4–40.2) | 33.9 (31.5–61.7) | 28.5 (25.0–81.1) | 32.1 (21.6–39.5) |

## Native, Software, each toolkit's own

Renderer: each toolkit's own CPU renderer where it has one (Ljós's, Slint's software renderer, Iced's tiny-skia, Qt Quick's software adaptation); the others on llvmpipe at its default. Environment, the same for every app: `__EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json VK_LOADER_DRIVERS_DISABLE=*nvidia* LP_NUM_THREADS=32 SLINT_BACKEND=winit-software ICED_BACKEND=tiny-skia QT_QUICK_BACKEND=software`.

The cxx-qt, qt-bridge columns come from a later run of their own (see the table after this pass's tables, which puts them beside that run's anchors); read them against those anchors.

### Native, Software, each toolkit's own: startup, memory, idle (median (min–max), n = runs)

| | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| runs (session) | 8 | 8 | 4 | 4 | 8 | 8 | 8 | 8 | 8 | 8 |
| first frame, ms | 219 (76–339) | 263 (206–470) | 425 (180–886) | 406 (229–1078) | 126 (75–252) | 189 (134–292) | 673 (71–798) | 270 (225–750) | 377 (349–764) | 258 (111–412) |
| first answering frame, ms | 237 (93–357) | 281 (227–488) | 454 (197–904) | 425 (246–1118) | 143 (92–269) | 207 (151–309) | 691 (88–816) | 306 (283–803) | 417 (385–817) | 276 (128–431) |
| startup CPU, ms | 190 (134–311) | 222 (200–359) | 253 (185–288) | 250 (195–324) | 101 (67–161) | 207 (176–254) | 212 (72–265) | 261 (233–380) | 557 (505–936) | 229 (163–310) |
| peak memory, MiB | 221 (72–303) | 107 (77–185) | 201 (77–232) | 173 (97–200) | 81 (30–179) | 181 (109–316) | 572 (31–589) | 149 (90–476) | 316 (274–435) | 303 (126–407) |
| PSS after start, MiB | 138 (82–144) | 112 (91–117) | 78 (65–118) | 105 (70–114) | 42 (40–46) | 173 (92–180) | 36 (36–37) | 185 (175–192) | 298 (281–324) | 137 (120–144) |
| PSS after session, MiB | 162 (134–172) | 123 (91–130) | 78 (62–97) | 73 (61–96) | 49 (47–53) | 174 (97–180) | 49 (38–49) | 184 (133–196) | 461 (323–490) | 137 (76–143) |
| anon PSS after start, MiB | 78 (78–80) | 58 (58–58) | 59 (58–59) | 54 (54–54) | 19 (19–19) | 85 (85–85) | 18 (18–19) | 91 (79–96) | 196 (188–232) | 70 (67–73) |
| anon PSS after session, MiB | 98 (78–101) | 65 (58–66) | 59 (55–59) | 54 (53–55) | 20 (19–20) | 86 (84–86) | 19 (17–19) | 94 (70–99) | 358 (232–377) | 69 (61–72) |
| idle CPU after start, % | 0.00 (0.00–0.17) | 0.00 (0.00–0.05) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.79) | 0.01 (0.01–0.01) | 0.20 (0.18–0.27) | 0.01 (0.00–0.01) | 3.35 (2.98–3.70) |
| idle wakeups/s | 0 (0–50) | 0 (0–9) | 0 (0–0) | 0 (0–0) | 2 (2–2) | 2 (2–83) | 4 (4–4) | 66 (65–67) | 0 (0–0) | 101 (87–118) |
| frames in the final 10 s idle | 12 (11–135) | 1 (0–117) | 2 (2–5) | 3 (3–4) | 0 (0–0) | 3 (2–3) | 2 (1–6) | 14 (13–14) | 19 (0–22) | 15 (14–17) |
| CPU for the whole session, ms | 5054 (4685–5579) [1 dropped] | 2234 (1985–2309) [1 dropped] | 2765 (2543–2919) | 2915 (2758–3529) | 1463 (1366–1576) | 26324 (25304–26943) | 8352 (8290–8667) | 14294 (13719–15730) | 48739 (43624–49326) [1 dropped] | 5542 (5000–7300) |
| load average | 7.1 (4.8–12.8) | 6.8 (5.6–11.7) | 36.3 (28.3–51.5) | 36.8 (26.1–42.2) | 7.0 (4.5–11.5) | 6.8 (4.5–8.5) | 7.4 (4.9–12.0) | 6.5 (6.0–11.8) | 7.1 (5.1–12.4) | 8.5 (5.1–13.3) |

### Native, Software, each toolkit's own: session steps, lag ms (median (min–max))

| step | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| select row 0 | 47.6 (1.9–49.4) | 44.7 (44.0–49.5) | — | 45.7 (45.7–45.7) | 42.8 (42.4–44.7) | 2.6 (2.6–2.6) | 0.7 (0.7–1.0) | 16.0 (8.5–23.3) | 42.0 (13.0–43.8) | 2.7 (2.7–2.7) |
| 2000 rows down | 14.3 (0.8–30.9) | 11.1 (0.2–30.9) | 24.6 (15.3–31.0) | 27.5 (6.4–86.7) | 25.8 (25.4–27.8) | 21.7 (2.1–23.4) | 13.3 (1.6–29.4) | 5.7 (0.1–18.4) | 14.6 (5.6–28.8) | 9.5 (2.4–12.8) |
| focus search | 43.4 (41.6–44.5) | 41.0 (40.7–43.7) | 46.2 (44.8–47.6) | 43.8 (42.9–44.7) | 18.5 (2.3–18.6) | 2.6 (2.3–2.8) | — | 19.1 (18.9–35.3) | 19.1 (3.1–22.6) | 2.5 (2.2–2.7) |
| search | 43.0 (0.1–53.4) | 23.7 (23.4–26.5) | 28.1 (26.3–30.4) | 26.5 (9.2–45.8) | 5.2 (4.4–5.5) | 2.2 (1.9–9.5) | 15.2 (11.0–20.2) | 27.3 (19.1–35.2) | 4.4 (2.7–7.0) | 2.5 (2.1–10.0) |
| first result | 1.9 (1.1–20.6) | 1.1 (0.9–15.5) | 6.0 (1.2–23.0) | 4.4 (1.2–7.3) | 2.7 (2.6–4.3) | 4.3 (3.9–8.4) | 47.7 (46.0–50.5) | 13.6 (8.6–21.3) | 26.8 (0.4–38.7) | 6.8 (5.7–11.5) |
| open it | 96.6 (5.9–96.6) | 3.6 (3.4–6.2) | 16.1 (4.0–26.7) | 9.4 (7.5–13.7) | 3.8 (3.4–5.6) | 5.8 (5.3–10.8) | 44.2 (42.5–48.0) | 102.9 (102.7–105.3) | 14.3 (13.1–61.4) | 10.8 (9.1–37.2) |
| edit tab | 2.0 (1.9–9.7) | 5.9 (5.5–10.1) | 4.4 (1.5–12.5) | 11.6 (9.5–16.1) | 44.0 (43.7–44.3) | 10.1 (8.5–13.8) | 14.4 (2.3–15.9) | 73.4 (58.9–78.4) | 3.7 (0.8–40.5) | 13.9 (1.7–16.3) |
| focus title | 2.4 (1.6–11.3) | 6.4 (5.7–11.5) | 5.1 (2.9–13.4) | 10.5 (0.6–13.0) | 12.8 (12.6–13.0) | 11.4 (0.3–15.8) | 3.0 (0.9–15.7) | 9.9 (2.4–14.8) | 19.4 (5.1–32.8) | 3.9 (0.4–15.6) |
| title cleared | 2.1 (1.2–12.2) | 6.0 (5.5–12.6) | 4.9 (3.4–13.2) | 10.2 (0.7–13.5) | 13.1 (12.2–13.3) | 11.6 (0.9–12.7) | 2.3 (0.1–16.3) | 11.2 (0.6–13.3) | 10.7 (4.5–69.1) | 2.9 (1.1–10.8) |
| title typed | 2.9 (2.1–13.8) | 6.4 (4.0–8.6) | 4.0 (1.7–6.8) | 1.4 (1.3–2.4) | 13.7 (12.6–14.1) | 14.5 (11.3–21.8) | 8.0 (7.8–9.5) | 15.9 (7.8–29.5) | 13.3 (0.6–51.7) | 20.2 (4.5–23.4) |
| focus description | 42.4 (41.8–44.8) | 41.4 (41.2–44.3) | 41.2 (41.1–41.3) | 41.9 (41.4–42.4) | 1.3 (1.2–1.5) | 23.9 (17.9–32.4) | 18.6 (18.5–18.8) | 24.5 (9.2–25.6) | 4.9 (3.2–27.6) | 10.2 (0.7–33.3) |
| description typed | 1.8 (1.5–17.4) | 1.3 (1.1–28.4) | 2.8 (1.5–12.5) | 2.3 (1.0–9.2) | 1.6 (1.4–1.8) | 13.7 (6.9–22.6) | 4.3 (3.8–5.0) | 26.2 (10.1–28.7) | 9.5 (6.5–16.7) | 12.2 (2.5–19.5) |
| save | 18.1 (2.0–18.2) | 2.0 (2.0–4.9) | 2.1 (2.0–3.4) | 3.5 (2.0–9.9) | 2.0 (1.9–2.0) | 29.3 (16.5–32.2) | 18.7 (18.5–18.9) | 24.6 (23.7–25.1) | 19.3 (3.2–36.1) | 3.8 (3.5–8.7) |
| theme | 14.6 (1.7–25.4) | 11.6 (1.4–12.5) | 14.0 (1.5–21.9) | 18.5 (1.7–30.5) | 2.6 (2.2–3.0) | 10.0 (0.6–15.8) | 3.5 (2.9–3.9) | 9.5 (8.4–10.5) | 6.5 (5.3–14.2) | 2.8 (0.3–3.0) |
| settings | 9.4 (1.2–15.8) | 12.7 (3.1–13.7) | 5.5 (2.2–10.4) | 3.5 (3.3–14.7) | 3.8 (3.3–4.6) | 4.2 (0.2–17.2) | 41.1 (4.9–42.9) | 11.9 (10.8–15.4) | 10.0 (0.7–27.3) | 5.2 (2.1–5.8) |
| japanese | 7.7 (1.1–14.9) | 14.0 (4.8–15.1) | 6.8 (3.7–11.9) | 4.4 (0.7–5.1) | 4.8 (4.2–6.2) | 3.0 (2.0–9.7) | 25.8 (10.2–27.6) | 14.1 (12.4–41.4) | 13.8 (4.0–16.3) | 7.6 (6.1–8.3) |
| close settings | 14.3 (1.7–22.4) | 15.1 (0.7–22.4) | 47.7 (25.8–75.6) | 41.5 (33.2–50.5) | 6.2 (5.3–8.1) | 5.1 (3.7–11.3) | 26.3 (0.8–66.4) | 4.0 (0.2–15.5) | 45.1 (33.5–67.0) | 10.5 (8.1–27.0) |
| close issue | 15.8 (0.1–22.1) | 7.7 (0.5–16.3) | 7.6 (1.9–14.8) | 4.9 (1.9–13.5) | — | 6.4 (5.5–13.3) | 6.7 (0.2–12.9) | 3.6 (1.4–15.8) | 10.7 (1.1–31.3) | 12.6 (9.4–39.4) |
| new issue | 4.1 (0.0–14.4) | 2.0 (0.5–9.6) | 9.4 (0.1–13.9) | 8.4 (3.9–14.7) | — | 8.3 (7.2–15.0) | 13.5 (1.6–83.9) | 5.6 (0.8–12.1) | 14.6 (2.3–1599.2) | 12.6 (6.2–15.5) |

### Native, Software, each toolkit's own: typing, every key's lag pooled over the runs, ms (p50 / p95 / max, n keys)

| step | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| search | 9.8 / 67.8 / 83.3 (96) | 6.4 / 23.6 / 26.5 (96) | 9.2 / 28.5 / 44.8 (48) | 10.5 / 25.4 / 45.8 (48) | 4.0 / 5.4 / 5.9 (96) | 11.8 / 21.3 / 23.2 (96) | 17.4 / 79.1 / 84.0 (96) | 16.6 / 27.8 / 35.2 (96) | 803.1 / 1259.5 / 1284.1 (40) | 8.5 / 19.7 / 28.8 (96) |
| title typed | 1.4 / 17.7 / 32.5 (344) | 1.0 / 897.0 / 2257.0 (344) | 1.1 / 1.8 / 6.8 (172) | 1.0 / 1.6 / 4.5 (172) | 1.7 / 13.5 / 15.4 (344) | 14.4 / 21.5 / 42.4 (344) | 5.1 / 7.0 / 9.5 (344) | 16.6 / 27.3 / 37.6 (344) | 23.9 / 34.1 / 51.7 (261) | 7.1 / 15.7 / 23.4 (344) |
| description typed | 1.7 / 17.4 / 27.0 (144) | 1.3 / 17.2 / 30.2 (144) | 1.1 / 8.9 / 14.3 (72) | 1.0 / 5.0 / 14.7 (72) | 1.5 / 2.0 / 2.2 (144) | 13.0 / 21.1 / 24.6 (144) | 4.1 / 5.0 / 5.7 (144) | 19.8 / 31.9 / 40.3 (144) | 25.3 / 36.8 / 48.5 (126) | 8.3 / 28.6 / 32.9 (144) |

### Native, Software, each toolkit's own: session steps, settle ms (median (min–max))

| step | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| select row 0 | 48 (34–49) | 45 (44–50) | — | 46 (46–46) | 43 (42–45) | 35 (35–35) | 46 (1–47) | 16 (8–23) | 43 (31–46) | 36 (36–36) |
| 2000 rows down | 6717 (6627–6726) | 6629 (6618–6645) | 6654 (6643–6660) | 6627 (6614–6633) | 6736 (6734–6750) | 6609 (6601–6615) | 6671 (6652–6731) | 6715 (6708–6722) | 6673 (6667–6684) | 6762 (6748–6780) |
| focus search | 43 (42–44) | 41 (41–44) | 46 (45–48) | 44 (43–45) | 19 (2–19) | 35 (35–37) | — | 19 (19–35) | 37 (36–40) | 35 (35–36) |
| search | 1408 (1404–1448) | 883 (883–1129) | 889 (888–892) | 889 (889–890) | 1381 (1381–1383) | 1385 (1384–1389) | 1391 (891–1393) | 1196 (1187–1206) | 39 (3–1435) | 888 (887–890) |
| first result | 2 (1–53) | 1 (1–16) | 6 (1–23) | 4 (1–7) | 68 (67–69) | 21 (20–25) | 48 (46–51) | 14 (9–21) | 76 (50–78) | 39 (38–44) |
| open it | 97 (96–104) | 100 (100–104) | 99 (97–107) | 106 (104–111) | 101 (101–103) | 104 (103–109) | 109 (97–110) | 103 (103–105) | 97 (95–106) | 108 (80–110) |
| edit tab | 66 (66–75) | 70 (70–76) | 69 (66–77) | 74 (64–77) | 77 (76–77) | 75 (63–79) | 66 (64–80) | 73 (73–78) | 59 (40–70) | 67 (64–79) |
| focus title | 35 (34–44) | 39 (38–44) | 38 (35–46) | 44 (43–49) | 45 (45–46) | 44 (33–49) | 36 (34–48) | 43 (35–48) | 39 (33–41) | 37 (33–48) |
| title cleared | 50 (45–51) | 54 (29–57) | 52 (29–55) | 44 (42–49) | 78 (77–78) | 44 (34–46) | 51 (49–55) | 32 (29–51) | 74 (64–80) | 69 (68–79) |
| title typed | 3362 (3361–3391) | 3361 (3361–3457) | 3361 (3361–3361) | 3361 (3361–3362) | 3362 (3362–3362) | 3375 (3368–3381) | 3457 (3457–3457) | 3376 (3371–3383) | 3379 (208–3392) | 3464 (3455–3475) |
| focus description | 42 (42–45) | 41 (41–44) | 41 (41–41) | 42 (41–42) | 1 (1–2) | 40 (34–49) | 19 (19–19) | 24 (9–26) | 37 (22–45) | 42 (33–48) |
| description typed | 1457 (1379–1457) | 1361 (1361–1378) | 1361 (1361–1361) | 1361 (1361–1361) | 1362 (1361–1362) | 1453 (1451–1458) | 1457 (1457–1457) | 1463 (1462–1463) | 1386 (1376–1389) | 1367 (1367–1368) |
| save | 50 (50–50) | 75 (49–76) | 58 (2–70) | 66 (51–78) | 66 (66–67) | 74 (65–79) | 67 (67–67) | 73 (72–74) | 54 (53–77) | 66 (9–67) |
| theme | 73 (65–79) | 77 (67–78) | 69 (66–74) | 67 (67–79) | 67 (67–68) | 67 (64–80) | 69 (52–70) | 75 (74–77) | 58 (6–74) | 69 (66–69) |
| settings | 71 (65–79) | 78 (68–79) | 70 (52–76) | 68 (63–69) | 69 (68–70) | 67 (65–73) | 74 (56–75) | 77 (46–78) | 77 (51–80) | 71 (70–72) |
| japanese | 74 (50–79) | 75 (46–79) | 49 (42–54) | 54 (50–55) | 70 (69–72) | 69 (67–75) | 74 (26–79) | 68 (63–79) | 65 (48–72) | 74 (72–75) |
| close settings | 71 (64–80) | 71 (64–80) | 77 (66–92) | 69 (66–77) | 55 (54–57) | 70 (69–77) | 70 (64–77) | 67 (65–80) | 67 (47–78) | 74 (67–77) |
| close issue | 51 (48–78) | 66 (64–73) | 68 (64–78) | 71 (68–78) | — | 72 (71–79) | 77 (50–79) | 69 (65–75) | 71 (49–78) | 76 (70–79) |
| new issue | 250 (243–1455) | 52 (49–75) | 81 (79–120) | 94 (85–105) | — | 90 (77–92) | 74 (64–465) | 269 (252–274) | 466 (447–1848) | 293 (274–325) |

### Native, Software, each toolkit's own: frames (PageDown ×200 in the session; wheel run separately)

| | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| PageDown: frames | 386 (243–405) | 248 (234–252) | 248 (246–254) | 252 (248–253) | 214 (208–218) | 398 (396–401) | 70 (68–71) | 394 (393–395) | 214 (0–224) | 399 (394–400) |
| PageDown: frame p95, ms | 24.4 (16.4–49.0) | 32.3 (32.2–49.0) | 32.3 (32.3–32.4) | 32.4 (32.3–32.8) | 32.8 (32.7–32.9) | 16.5 (16.5–16.6) | 112.3 (107.5–124.2) | 16.8 (16.7–16.9) | 50.2 (49.7–51.0) | 16.6 (16.6–16.9) |
| PageDown: frame max, ms | 32.6 (32.4–49.2) | 32.4 (32.3–49.9) | 34.0 (32.4–48.4) | 48.4 (48.3–48.4) | 33.0 (32.9–49.1) | 32.8 (32.7–33.0) | 119.6 (117.3–148.9) | 32.7 (32.6–32.9) | 66.0 (65.7–75.3) | 16.8 (16.8–33.0) |
| PageDown: frames > 50 ms | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 68 (66–69) | 0 (0–0) | 11 (0–53) | 0 (0–0) |
| runs (wheel) | 8 | 8 | 4 | 4 | 8 | 8 | 8 | 8 | 8 | 8 |
| wheel: frames | 124 (124–125) | 123 (121–124) | 120 (119–122) | 120 (119–121) | 124 (121–125) | 123 (122–124) | 22 (21–23) | 38 (38–38) | 84 (82–86) | 121 (120–122) |
| wheel: frame p50, ms | 16.2 (16.1–16.3) | 16.2 (16.2–16.2) | 16.2 (16.2–16.3) | 16.2 (16.2–16.3) | 16.2 (16.1–16.2) | 16.4 (16.3–16.4) | 95.6 (93.5–100.0) | 50.1 (50.0–50.3) | 17.0 (16.9–17.1) | 16.5 (16.4–16.6) |
| wheel: frame p95, ms | 16.2 (16.2–16.3) | 16.3 (16.2–16.3) | 16.3 (16.3–16.3) | 16.3 (16.3–16.3) | 16.3 (16.2–16.3) | 16.5 (16.3–16.5) | 103.6 (98.2–108.8) | 51.8 (50.8–65.1) | 33.9 (33.7–34.2) | 16.6 (16.5–17.0) |
| wheel: frame max, ms | 16.3 (16.2–16.8) | 32.2 (16.4–36.3) | 34.9 (32.2–42.8) | 32.5 (32.3–36.2) | 16.3 (16.2–16.3) | 16.6 (16.5–18.1) | 107.4 (99.0–121.6) | 100.2 (98.2–101.6) | 34.4 (34.0–50.8) | 16.8 (16.5–17.0) |
| wheel: input to frame, p95, ms | 15.2 (14.7–15.6) | 15.2 (14.9–15.7) | 15.4 (14.8–16.0) | 15.8 (15.1–15.9) | 15.7 (14.9–16.0) | 15.1 (14.7–15.7) | 88.9 (80.5–98.8) | 23.7 (11.5–33.0) | 24.9 (21.7–29.6) | 15.7 (13.6–16.4) |
| wheel: CPU, ms | 504 (470–645) | 286 (260–325) | 333 (283–362) | 331 (298–371) | 200 (180–252) | 3357 (3196–3703) | 1978 (1955–2000) | 957 (886–997) | 7253 (7162–7544) | 929 (810–1051) |

### Native, Software, each toolkit's own: list shown (median (min–max), ms from process start)

| | ljos | qtquick | cxx-qt | qt-bridge | slint | egui | iced | gpui-x11 | flutter | dioxus-desktop |
|---|---|---|---|---|---|---|---|---|---|---|
| runs | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| window mapped, ms | 112 (87–241) | 237 (194–255) | 363 (340–475) | 403 (229–531) | 86 (72–119) | 148 (113–202) | 97 (88–952) | 266 (219–524) | 390 (349–434) | 189 (116–223) |
| list shown and still, ms | 611 (602–741) | 237 (194–258) | 363 (340–475) | 403 (235–536) | 91 (72–119) | 170 (139–202) | 101 (88–952) | 266 (219–524) | 411 (372–453) | 380 (283–435) |
| capture interval p50, ms | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) |

### Native, Software, each toolkit's own: cxx-qt, qt-bridge beside the anchors of their own run (-qtrust)

cxx-qt, qt-bridge were measured later, in a run of their own with ljos, qtquick repeated as anchors (load 23.4-51.5). Compare them with the anchors here, not with the main run's columns above.

| | ljos | qtquick | cxx-qt | qt-bridge |
|---|---|---|---|---|
| runs (session) | 4 | 4 | 4 | 4 |
| first frame, ms | 365 (245–656) | 485 (256–639) | 425 (180–886) | 406 (229–1078) |
| list shown and still, ms | 794 (676–892) | 397 (339–439) | 363 (340–475) | 403 (235–536) |
| PSS after session, MiB | 118 (105–130) | 65 (63–83) | 78 (62–97) | 73 (61–96) |
| anon PSS after session, MiB | 97 (94–101) | 58 (56–60) | 59 (55–59) | 54 (53–55) |
| idle CPU after start, % | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) |
| CPU for the whole session, ms | 5259 (5212–5821) | 2747 (2558–2845) | 2765 (2543–2919) | 2915 (2758–3529) |
| search, every key p50 / p95 / max | 10.4 / 65.9 / 86.4 (48) | 6.6 / 31.0 / 103.5 (48) | 9.2 / 28.5 / 44.8 (48) | 10.5 / 25.4 / 45.8 (48) |
| PageDown: frame p95, ms | 32.5 (32.4–32.6) | 32.3 (32.3–32.4) | 32.3 (32.3–32.4) | 32.4 (32.3–32.8) |
| load average | 38.8 (32.4–41.4) | 31.1 (23.4–39.8) | 36.3 (28.3–51.5) | 36.8 (26.1–42.2) |

### Web, chromium-gpu 159.0.8154.6: startup, memory, idle (median (min–max))

Chromium headless shell on the GPU (ANGLE on EGL, radeonsi). WebGL renderer seen: ANGLE (AMD, AMD Radeon 8060S Graphics (radeonsi strix_halo ACO), OpenGL ES 3.2).

| | ljos-web | solid | declare | yew | sycamore | dioxus | leptos | declare-canvas | egui-web | flutter-web-canvaskit | flutter-web-skwasm | iced-web | ljos-web-compile | ljos-web-wasm | qt-wasm | slint-wasm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| runs | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| first contentful paint, ms | 336 (320–360) | 112 (100–124) | 232 (220–260) | 96 (96–108) | 96 (92–124) | 124 (116–132) | 100 (92–108) | 244 (228–264) | 244 (220–260) | 856 (724–864) | 628 (592–855) | 312 (272–316) | 552 (492–600) | 312 (308–364) | 1132 (1116–1196) | 616 (580–660) |
| first answering frame, ms | 515 (480–539) | 194 (180–208) | 337 (310–370) | 180 (172–211) | 181 (175–214) | 197 (173–207) | 163 (155–172) | 194 (179–218) | 251 (225–264) | 857 (736–867) | 634 (603–856) | 313 (276–332) | 742 (664–827) | 539 (537–618) | 1161 (1144–1224) | 622 (559–659) |
| startup transfer (gzip, fixture included), KiB | 828 (828–828) | 658 (658–658) | 815 (815–815) | 835 (835–835) | 835 (835–835) | 962 (962–962) | 868 (868–868) | 840 (840–840) | 2560 (2560–2560) | 4275 (4275–4275) | 3845 (3845–3845) | 3787 (3787–3787) | 2234 (2234–2234) | 864 (864–864) | 10496 (10496–10496) | 3912 (3912–3912) |
| idle CPU, whole browser, % | 3.36 (3.23–4.11) | 0.87 (0.62–1.23) | 4.59 (4.23–4.72) | 0.37 (0.37–0.62) | 0.25 (0.25–0.50) | 0.37 (0.37–0.50) | 0.37 (0.25–0.62) | 2.98 (2.73–3.10) | 3.23 (2.61–3.35) | 2.37 (0.00–3.55) | 1.74 (1.62–1.98) | 0.25 (0.12–0.37) | 0.75 (0.00–2.98) | 0.00 (0.00–0.12) | 0.74 (0.62–0.74) | 0.25 (0.12–0.50) |
| PSS after session, whole browser, MiB | 338 (270–430) | 311 (161–316) | 446 (444–448) | 318 (207–320) | 322 (314–329) | 325 (313–328) | 321 (197–323) | 457 (338–462) | 316 (187–333) | 470 (371–677) | 393 (333–489) | 289 (227–345) | 667 (345–673) | 563 (413–573) | 394 (325–431) | 313 (216–352) |
| PageDown: frame p95, ms | 16.8 (16.8–16.8) | 16.7 (16.7–16.8) | 16.8 (16.7–16.8) | 16.7 (16.7–16.8) | 16.8 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) | 33.3 (33.3–33.4) | 16.7 (16.7–16.7) | 16.8 (16.7–16.8) | 16.8 (16.7–33.3) | 50.0 (49.9–50.0) | 16.8 (16.7–16.8) | 16.7 (16.7–16.8) |
| PageDown: frames > 50 ms | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 1 (1–2) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 12 (8–28) | 0 (0–0) | 0 (0–0) |
| wheel: frame p95, ms | 16.7 (16.7–16.8) | 33.4 (33.3–33.4) | 16.7 (16.7–16.8) | 33.4 (33.3–33.4) | 33.4 (33.3–33.4) | 33.4 (33.3–33.4) | 33.4 (33.3–33.4) | 16.8 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.7) | 16.8 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) |
| wheel: frame max, ms | 16.8 (16.8–16.8) | 33.4 (33.4–33.4) | 16.8 (16.8–16.8) | 33.4 (33.4–33.5) | 33.4 (33.4–33.5) | 33.4 (33.4–33.5) | 33.4 (33.4–33.4) | 16.8 (16.8–16.8) | 16.8 (16.8–16.8) | 16.8 (16.8–16.8) | 16.7 (16.7–16.7) | 16.8 (16.8–16.8) | 16.8 (16.8–16.8) | 16.8 (16.8–16.8) | 16.8 (16.8–16.8) | 16.8 (16.8–16.8) |
| wheel: px per notch | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | — | — | — | — | — | 100 (100–100) | 100 (100–100) | — | — |
| a11y rows exposed | 17 (17–17) | 61 (61–61) | 23 (23–23) | 76 (76–76) | 76 (76–76) | 59 (59–59) | 64 (64–64) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 17 (17–17) | 17 (17–17) | 0 (0–0) | 0 (0–0) |
| page errors | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 15 |

### Web, chromium-gpu: session steps, lag ms (median (min–max))

| step | ljos-web | solid | declare | yew | sycamore | dioxus | leptos | declare-canvas | egui-web | flutter-web-canvaskit | flutter-web-skwasm | iced-web | ljos-web-compile | ljos-web-wasm | qt-wasm | slint-wasm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| select row 0 | 17.1 (16.0–18.7) | 9.3 (7.7–15.8) | 15.3 (11.1–19.9) | 10.8 (7.5–16.7) | 9.9 (7.3–15.5) | 7.3 (5.9–16.7) | 6.5 (5.0–13.4) | 22.0 (19.2–32.5) | 26.3 (21.5–30.5) | 73.0 (61.7–84.1) | 57.6 (50.5–67.6) | 21.4 (16.7–32.7) | 15.9 (12.7–20.9) | 20.6 (17.6–21.0) | 31.1 (27.7–36.5) | 25.9 (17.0–32.3) |
| 2000 rows down | 12.2 (8.9–16.9) | 6.7 (4.9–14.3) | 13.9 (8.2–15.0) | 7.5 (3.1–15.8) | 4.2 (3.2–13.3) | 7.8 (2.8–14.0) | 10.0 (1.0–13.1) | 22.6 (18.1–31.1) | 22.8 (16.9–33.0) | 7.1 (4.2–10.9) | 10.9 (7.2–18.7) | 26.1 (21.6–31.7) | 12.7 (10.7–19.8) | 12.5 (11.8–14.1) | 29.1 (18.8–30.5) | 26.7 (17.9–32.4) |
| focus search | 7.7 (5.9–16.3) | — | 12.6 (4.5–15.8) | — | — | — | — | 25.5 (17.5–28.5) | 23.7 (16.7–29.8) | 51.3 (36.9–79.4) | 45.1 (36.3–64.6) | 32.0 (27.7–32.3) | 15.6 (3.2–16.7) | 11.0 (4.3–16.0) | 26.7 (20.3–31.7) | 29.6 (18.0–39.9) |
| search | 68.3 (60.1–76.7) | 13.2 (8.7–19.7) | 34.6 (32.8–44.3) | 10.9 (7.6–12.8) | 11.1 (9.3–15.7) | 6.9 (4.2–16.2) | 8.7 (5.9–13.8) | 38.4 (29.7–42.7) | 25.0 (18.1–31.4) | 57.7 (57.0–76.0) | 1705.5 (1667.8–1921.0) | 26.5 (24.1–28.4) | 60.5 (49.0–70.6) | 128.6 (114.8–157.9) | 20.4 (18.5–29.9) | 37.5 (33.4–49.7) |
| first result | 12.6 (1.3–15.7) | 6.6 (2.1–14.2) | 12.7 (7.9–15.0) | 10.8 (4.5–17.3) | 14.3 (7.2–21.8) | 12.3 (4.0–15.8) | 6.9 (4.1–14.0) | 20.9 (18.1–30.4) | 22.9 (20.3–27.9) | 43.5 (26.0–47.8) | 47.8 (34.1–48.9) | 17.7 (16.7–21.5) | 3.6 (1.8–5.7) | 8.2 (1.7–14.4) | 20.2 (16.7–30.6) | 44.5 (39.5–48.6) |
| open it | — | — | 4.2 (1.8–11.9) | — | — | 7.2 (5.9–12.6) | 5.1 (1.6–13.4) | 5.8 (2.5–9.2) | 17.4 (16.9–24.9) | 59.6 (55.0–74.3) | 60.5 (58.9–63.9) | 28.9 (28.2–33.0) | — | — | 28.3 (22.7–31.9) | 24.9 (19.2–28.1) |
| edit tab | 10.5 (9.4–15.5) | 13.9 (9.8–15.4) | 13.9 (8.5–17.9) | 6.6 (5.0–16.1) | 9.1 (3.1–15.6) | 6.5 (4.8–7.6) | 9.0 (6.1–15.4) | 2.2 (0.8–3.9) | 27.3 (19.8–32.2) | 71.6 (69.0–86.5) | 58.0 (55.2–60.8) | 25.7 (24.8–29.8) | 12.2 (10.1–15.6) | 11.6 (8.2–15.5) | 19.3 (16.7–24.5) | 21.9 (17.5–29.0) |
| focus title | 10.4 (9.5–16.4) | — | 11.1 (3.6–14.5) | — | — | — | — | 10.7 (6.2–14.6) | 26.9 (18.2–29.4) | 11.0 (9.8–24.7) | 21.7 (19.0–22.9) | 20.2 (17.7–24.6) | 3.5 (2.5–16.2) | 8.5 (3.6–14.4) | 28.2 (17.3–32.9) | 25.6 (16.5–31.7) |
| title cleared | 3.8 (2.2–15.7) | 6.8 (5.1–16.7) | 7.0 (5.5–15.1) | 3.8 (2.2–15.1) | 11.1 (2.2–15.5) | 4.4 (3.7–7.3) | 11.2 (1.6–16.2) | 24.1 (18.8–32.3) | 20.6 (19.0–27.8) | 28.1 (27.0–40.3) | 45.7 (41.9–47.7) | 29.0 (25.1–31.6) | 8.5 (4.1–16.7) | 7.6 (4.2–17.2) | 23.0 (18.8–27.5) | 41.8 (38.9–49.2) |
| title typed | 9.9 (9.6–16.0) | 7.5 (1.2–13.1) | 2.7 (2.1–8.7) | 14.6 (10.4–16.5) | 11.3 (1.2–16.3) | 10.7 (2.7–15.6) | 12.2 (6.8–16.7) | 24.9 (19.6–32.4) | 23.4 (16.9–32.3) | 24.7 (20.0–31.3) | 38.8 (36.9–44.1) | 25.9 (22.1–26.9) | 9.8 (3.5–16.7) | 10.4 (2.0–16.4) | 21.9 (17.3–31.8) | 36.2 (11.8–39.8) |
| focus description | 7.7 (5.8–16.4) | — | 10.3 (3.5–15.9) | — | — | — | — | 22.2 (20.2–31.7) | 28.5 (21.4–31.9) | 30.1 (16.7–63.6) | 38.6 (33.7–42.4) | 27.5 (19.6–29.5) | 12.5 (5.3–13.7) | 11.9 (6.8–16.6) | 27.8 (20.3–40.5) | 42.0 (34.7–47.3) |
| description typed | 7.6 (3.6–15.3) | 10.0 (1.0–16.2) | 3.4 (1.7–10.2) | 10.9 (8.1–14.1) | 4.1 (1.1–12.4) | 5.6 (2.4–16.5) | 11.8 (4.1–16.3) | 21.3 (9.2–23.9) | 18.0 (4.1–20.4) | 20.4 (17.2–26.2) | 42.7 (35.4–48.3) | 19.4 (17.6–31.0) | 6.3 (2.0–16.2) | 15.9 (5.6–16.0) | 19.9 (8.3–29.6) | 39.1 (34.5–47.2) |
| save | 55.5 (48.5–78.5) | 16.4 (13.0–35.3) | 18.0 (16.4–25.0) | 13.4 (5.1–14.9) | 12.4 (10.8–14.4) | 14.0 (5.3–14.7) | 11.7 (5.9–16.8) | 29.5 (22.2–39.3) | 21.7 (17.0–26.5) | 76.1 (70.1–106.1) | 66.5 (62.0–70.9) | 29.6 (21.8–32.0) | 47.0 (39.8–56.9) | 107.3 (99.1–133.1) | 23.1 (6.9–28.4) | 21.8 (17.1–32.9) |
| theme | 23.6 (21.9–44.4) | 6.6 (2.3–13.7) | 19.1 (14.0–22.3) | 6.4 (5.1–12.7) | 9.1 (2.8–15.4) | 6.0 (5.1–16.4) | 6.0 (2.8–13.4) | 6.3 (2.8–13.0) | 48.2 (35.3–61.2) | 8.5 (0.9–82.8) | 68.3 (54.5–75.7) | 23.9 (17.8–28.5) | 24.5 (20.5–30.5) | 32.5 (27.7–35.5) | 30.4 (20.8–32.7) | 27.8 (19.2–46.4) |
| settings | 10.5 (7.7–16.5) | 9.1 (5.1–13.8) | 13.6 (12.8–14.6) | 14.9 (7.4–16.8) | 9.5 (5.6–11.6) | 4.0 (2.8–16.1) | 10.0 (3.1–15.6) | 11.1 (1.4–12.4) | 26.8 (22.3–31.7) | 7.2 (0.3–16.4) | 4.9 (1.1–12.3) | 21.7 (18.8–30.9) | 7.7 (5.9–15.9) | 14.1 (11.8–15.8) | 38.9 (20.8–56.3) | 27.0 (20.4–32.9) |
| japanese | 26.5 (21.8–35.9) | 18.2 (13.0–39.6) | 51.5 (33.1–66.6) | 29.1 (12.6–36.9) | 17.4 (16.3–22.1) | 30.3 (27.2–36.7) | 14.4 (10.7–31.1) | 8.3 (3.6–12.2) | 25.4 (19.9–31.6) | 12.0 (10.4–21.1) | 7.9 (1.8–14.5) | 27.6 (18.9–32.3) | 19.3 (18.0–23.1) | 31.4 (22.6–34.5) | 34.2 (18.3–40.8) | 22.6 (17.1–30.0) |
| close settings | 14.4 (8.1–14.9) | 157.8 (154.8–186.5) | — | 9.2 (3.6–14.9) | 9.5 (2.9–15.9) | 12.7 (9.9–14.8) | 11.7 (9.7–16.3) | — | 22.0 (17.6–31.7) | 23.4 (0.9–28.8) | 9.1 (4.2–48.9) | 25.3 (20.0–32.3) | 7.7 (3.5–14.2) | 9.3 (8.0–16.2) | 37.1 (34.8–42.0) | 25.7 (16.8–32.3) |
| close issue | 52.2 (43.0–58.1) | 14.6 (11.9–17.8) | 13.0 (6.9–15.8) | 7.3 (6.3–12.9) | 14.1 (12.8–16.9) | 7.6 (7.3–9.6) | 8.3 (6.5–10.7) | 25.2 (18.8–33.3) | 27.3 (16.8–31.0) | — | — | 26.0 (17.9–33.2) | 41.9 (40.1–53.2) | 111.9 (89.3–120.0) | 21.2 (17.2–32.1) | 26.5 (22.0–30.5) |
| new issue | 64.1 (55.2–70.7) | 14.9 (12.9–16.8) | 7.5 (2.5–10.4) | 12.1 (8.2–15.1) | 13.4 (11.8–16.7) | 12.7 (9.4–15.9) | 14.4 (10.7–18.0) | 21.3 (17.4–31.9) | 26.8 (23.0–29.8) | 65.0 (58.7–91.5) | 56.5 (51.8–62.8) | 27.6 (20.7–29.0) | 45.6 (40.5–56.6) | 105.0 (93.5–111.3) | 26.4 (22.4–29.8) | 6.8 (2.1–10.8) |

A typed step's web lag is its first key's; the web session does not time every key.

### Web, chromium 159.0.8154.6: startup, memory, idle (median (min–max))

Chromium headless shell, its default software path (SwiftShader). WebGL renderer seen: ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver).

| | ljos-web | solid | declare | yew | sycamore | dioxus | leptos | declare-canvas | egui-web | flutter-web-canvaskit | flutter-web-skwasm | iced-web | ljos-web-compile | ljos-web-wasm | qt-wasm | slint-wasm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| runs | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| first contentful paint, ms | 272 (260–292) | 76 (64–124) | 208 (172–336) | 80 (64–156) | 76 (56–104) | 76 (68–96) | 72 (68–88) | 208 (196–288) | 280 (232–364) | 872 (812–1120) | 706 (689–751) | 284 (276–396) | 444 (388–668) | 280 (240–332) | 1252 (1236–1360) | 696 (684–708) |
| first answering frame, ms | 297 (284–305) | 182 (140–238) | 392 (342–614) | 194 (173–309) | 186 (150–222) | 180 (160–231) | 162 (148–165) | 46 (24–292) | 277 (15–370) | 872 (819–1119) | 706 (683–758) | 47 (31–398) | 463 (415–690) | 300 (265–352) | 1237 (18–1358) | 44 (31–683) |
| startup transfer (gzip, fixture included), KiB | 828 (828–828) | 658 (658–658) | 815 (815–815) | 835 (835–835) | 835 (835–835) | 962 (962–962) | 868 (868–868) | 840 (840–840) | 2560 (2560–2560) | 4275 (4275–4275) | 3845 (3845–3845) | 3787 (3787–3787) | 2234 (2234–2234) | 864 (864–864) | 10496 (1289–10496) | 3912 (3912–3912) |
| idle CPU, whole browser, % | 3.36 (3.23–3.97) | 0.87 (0.74–1.49) | 4.59 (3.94–5.19) | 0.62 (0.37–0.99) | 0.37 (0.37–0.50) | 0.50 (0.37–0.74) | 0.50 (0.37–0.99) | 3.35 (2.98–4.07) | 3.23 (2.24–4.19) | 2.86 (2.11–3.35) | 1.61 (1.49–1.62) | 0.25 (0.12–0.50) | 0.12 (0.00–3.82) | 0.25 (0.00–2.61) | 0.62 (0.12–0.75) | 0.25 (0.00–0.37) |
| PSS after session, whole browser, MiB | 368 (296–375) | 251 (139–258) | 396 (261–407) | 234 (127–269) | 264 (212–269) | 269 (159–271) | 262 (153–272) | 300 (258–430) | 336 (265–437) | 506 (437–595) | 530 (394–560) | 287 (205–420) | 616 (253–622) | 420 (381–487) | 412 (354–544) | 342 (288–405) |
| PageDown: frame p95, ms | 16.8 (16.8–33.3) | 16.8 (16.7–16.8) | 16.8 (16.7–16.8) | 16.8 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) | 16.8 (16.7–16.8) | 16.8 (16.7–16.8) | 16.7 (16.7–16.8) | 33.4 (33.4–50.0) | 16.7 (16.7–16.7) | 33.4 (33.4–50.0) | 16.8 (16.7–33.4) | 33.4 (33.4–50.0) | 16.8 (16.7–16.8) | 16.8 (16.7–16.8) |
| PageDown: frames > 50 ms | 0 (0–6) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 4 (1–16) | 0 (0–0) | 4 (2–6) | 0 (0–4) | 6 (2–13) | 0 (0–0) | 0 (0–0) |
| wheel: frame p95, ms | 16.7 (16.7–16.8) | 33.4 (33.4–33.4) | 16.8 (16.7–16.8) | 33.4 (33.3–33.4) | 33.4 (33.3–33.4) | 33.4 (33.4–33.4) | 33.4 (33.3–33.4) | 16.8 (16.7–16.8) | 16.7 (16.7–16.8) | 16.8 (16.7–16.8) | 16.7 (16.7–16.7) | 16.8 (16.7–33.3) | 16.7 (16.7–16.8) | 16.8 (16.7–16.8) | 16.8 (16.7–16.8) | 16.8 (16.7–16.8) |
| wheel: frame max, ms | 16.8 (16.8–16.8) | 33.4 (33.4–33.5) | 16.8 (16.8–16.8) | 33.4 (33.4–33.4) | 33.4 (33.4–33.5) | 33.4 (33.4–33.4) | 33.4 (33.4–33.4) | 16.8 (16.8–16.8) | 16.8 (16.8–16.8) | 16.8 (16.8–16.8) | 16.7 (16.7–16.7) | 33.4 (16.8–33.4) | 16.8 (16.8–33.4) | 16.8 (16.8–16.8) | 16.8 (16.8–16.8) | 16.8 (16.8–16.8) |
| wheel: px per notch | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | — | — | — | — | — | 100 (100–100) | 100 (100–100) | — | — |
| a11y rows exposed | 17 (17–17) | 61 (61–61) | 23 (23–23) | 76 (76–76) | 76 (76–76) | 59 (59–59) | 64 (64–64) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 17 (17–17) | 17 (17–17) | 0 (0–0) | 0 (0–0) |
| page errors | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 15 |

### Web, chromium: session steps, lag ms (median (min–max))

| step | ljos-web | solid | declare | yew | sycamore | dioxus | leptos | declare-canvas | egui-web | flutter-web-canvaskit | flutter-web-skwasm | iced-web | ljos-web-compile | ljos-web-wasm | qt-wasm | slint-wasm |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| select row 0 | 18.5 (15.2–27.5) | 10.7 (5.9–14.9) | 15.9 (13.1–29.0) | 10.1 (8.1–14.6) | 12.1 (5.8–13.9) | 6.5 (5.6–7.4) | 6.1 (5.5–10.6) | 38.4 (37.8–49.1) | 28.3 (21.3–29.3) | 92.9 (76.3–99.2) | 68.3 (56.2–79.1) | 54.1 (39.9–54.6) | 16.0 (12.5–20.9) | 17.7 (15.7–22.2) | 29.3 (27.4–48.8) | 31.6 (26.1–34.4) |
| 2000 rows down | 12.4 (10.6–17.0) | 9.8 (5.7–17.2) | 12.1 (11.5–13.0) | 5.2 (4.4–10.5) | 12.7 (4.4–16.3) | 14.4 (10.7–14.6) | 13.3 (9.5–16.5) | 42.4 (37.4–47.1) | 27.1 (17.9–34.2) | 5.1 (3.7–19.0) | 13.0 (7.5–20.0) | 48.1 (34.9–51.9) | 9.8 (8.1–15.1) | 12.0 (9.2–15.4) | 24.0 (20.0–28.7) | 21.1 (19.1–33.0) |
| focus search | 8.5 (2.0–12.4) | — | 15.4 (11.9–21.0) | — | — | — | — | 45.4 (36.7–49.3) | 37.2 (27.6–47.0) | 66.7 (51.8–81.6) | 49.0 (44.6–67.7) | 66.3 (50.4–82.7) | 10.2 (7.0–15.3) | 5.6 (2.8–16.1) | 24.1 (21.7–45.1) | 38.2 (23.8–45.3) |
| search | 62.4 (60.1–89.2) | 10.3 (8.5–24.9) | 47.0 (35.2–54.1) | 11.4 (8.1–16.5) | 12.2 (9.3–16.3) | 8.1 (5.0–15.8) | 5.9 (5.6–13.6) | 47.8 (42.5–52.6) | 39.9 (21.6–44.9) | 69.8 (59.9–76.8) | 1655.9 (1608.3–1724.8) | 62.4 (59.9–63.8) | 60.3 (54.9–95.2) | 117.3 (103.8–142.1) | 34.8 (30.5–38.4) | 60.6 (58.5–63.6) |
| first result | 5.0 (2.9–10.7) | 8.3 (2.2–12.2) | 10.6 (9.8–17.2) | 8.7 (4.7–13.3) | 11.3 (7.7–20.4) | 10.7 (3.4–14.7) | 14.1 (5.5–14.9) | 42.1 (40.2–48.6) | 29.0 (24.8–49.6) | 36.9 (33.7–48.2) | 40.8 (36.4–48.1) | 56.9 (52.9–70.7) | 8.9 (2.4–12.6) | 6.4 (1.5–12.2) | 22.0 (19.5–30.2) | 47.8 (35.5–64.8) |
| open it | — | — | 6.2 (1.4–9.8) | — | — | 6.7 (5.0–12.2) | 7.7 (2.8–14.4) | 16.0 (5.6–16.4) | 23.5 (20.5–43.9) | 105.9 (88.1–107.7) | 73.6 (71.0–86.4) | 54.9 (50.7–66.4) | — | — | 26.2 (17.2–31.2) | 27.4 (23.1–32.5) |
| edit tab | 12.1 (10.8–13.3) | 8.4 (3.5–16.1) | 14.1 (11.9–19.5) | 12.5 (4.2–16.6) | 10.7 (6.4–16.7) | 5.3 (4.8–13.7) | 6.9 (5.6–14.8) | 8.2 (5.4–16.5) | 20.8 (18.9–31.4) | 102.7 (101.3–119.7) | 70.7 (67.7–82.9) | 60.0 (50.8–64.9) | 11.2 (7.3–34.4) | 11.9 (8.6–15.9) | 24.1 (18.3–37.7) | 63.1 (54.1–85.7) |
| focus title | 12.5 (3.3–16.1) | — | 11.1 (2.8–15.5) | — | — | — | — | 10.7 (1.0–15.2) | 31.0 (18.4–47.1) | 4.7 (0.8–39.4) | 16.8 (14.4–46.1) | 8.8 (3.1–49.7) | 7.8 (2.6–10.9) | 5.3 (2.8–12.1) | 29.5 (23.1–35.3) | 23.9 (16.8–31.0) |
| title cleared | 7.2 (4.3–15.9) | 13.1 (4.6–16.7) | 9.1 (3.0–14.8) | 12.9 (3.9–16.2) | 12.3 (2.0–16.5) | 5.6 (3.5–7.4) | 6.0 (3.7–15.4) | 40.7 (36.0–49.5) | 23.8 (18.6–33.7) | 41.2 (36.8–49.1) | 40.7 (37.7–52.2) | 61.6 (53.1–66.5) | 10.4 (1.9–16.5) | 12.3 (2.8–13.0) | 22.6 (17.2–28.1) | 55.8 (52.3–63.6) |
| title typed | 10.5 (2.5–16.8) | 9.3 (5.5–16.1) | 2.8 (1.7–14.7) | 4.7 (1.6–16.0) | 10.3 (6.0–16.8) | 14.3 (13.3–16.8) | 10.9 (1.8–14.7) | 41.4 (35.2–49.0) | 29.2 (21.2–48.2) | 34.8 (25.6–41.4) | 41.9 (33.3–49.4) | 61.5 (51.7–65.6) | 10.5 (4.9–19.9) | 7.2 (5.2–12.8) | 19.0 (17.2–25.0) | 51.2 (4.1–59.0) |
| focus description | 8.1 (6.8–14.6) | — | 7.8 (4.9–10.2) | — | — | — | — | 40.1 (36.8–48.3) | 22.2 (18.1–40.4) | 36.4 (34.5–54.9) | 44.6 (33.7–49.5) | 59.8 (54.0–64.9) | 11.4 (2.8–29.5) | 5.6 (2.4–8.7) | 30.2 (24.5–44.7) | 42.9 (40.4–44.1) |
| description typed | 11.8 (2.3–13.9) | 5.3 (1.7–13.7) | 4.4 (1.7–13.7) | 12.2 (8.2–17.3) | 4.9 (1.1–11.3) | 7.3 (6.3–9.8) | 9.1 (1.0–16.0) | 33.9 (27.1–40.9) | 23.0 (0.6–36.4) | 37.6 (35.2–49.0) | 36.1 (33.4–40.3) | 58.1 (51.7–64.4) | 7.9 (1.5–15.0) | 8.3 (2.9–13.2) | 18.4 (17.7–30.8) | 51.9 (50.0–52.9) |
| save | 73.0 (40.3–91.0) | 21.5 (13.4–47.8) | 22.9 (18.9–47.0) | 15.6 (10.6–37.5) | 13.7 (11.7–24.5) | 5.7 (5.4–34.0) | 8.6 (7.0–37.6) | 48.4 (34.9–62.6) | 20.6 (17.5–35.5) | 88.0 (73.6–126.3) | 56.4 (50.5–81.0) | 58.1 (54.1–63.7) | 39.3 (38.6–132.4) | 93.8 (93.0–141.6) | 27.1 (18.8–41.4) | 22.7 (17.9–32.6) |
| theme | 25.6 (19.6–26.7) | 8.5 (5.5–15.2) | 20.1 (17.9–49.4) | 6.4 (5.2–14.6) | 10.5 (5.2–15.3) | 10.7 (4.3–15.3) | 9.6 (2.9–15.0) | 5.6 (1.4–11.9) | 66.2 (65.3–78.0) | 4.9 (0.6–8.8) | 76.0 (70.2–97.7) | 4.7 (3.6–9.3) | 21.4 (20.2–35.6) | 29.1 (25.5–33.2) | 29.2 (20.6–35.7) | 45.6 (36.8–48.4) |
| settings | 11.6 (7.0–15.8) | 5.3 (4.2–13.0) | 17.2 (13.8–31.9) | 20.9 (6.6–24.5) | 11.7 (5.2–18.4) | 5.9 (4.8–15.8) | 11.5 (3.2–16.7) | 5.7 (2.5–9.1) | 27.9 (23.6–28.6) | 5.5 (1.2–13.3) | 2.4 (0.3–6.4) | 54.8 (50.0–72.7) | 5.6 (0.5–15.0) | 10.9 (8.7–13.8) | 53.2 (22.6–98.1) | 62.7 (16.3–76.2) |
| japanese | 31.2 (20.4–32.5) | 22.0 (15.2–37.6) | 57.3 (53.7–71.6) | 34.6 (16.4–55.3) | 23.1 (15.1–45.2) | 23.3 (20.3–56.6) | 16.0 (12.7–45.1) | 7.3 (3.2–9.9) | 24.1 (21.4–34.8) | 2.9 (1.0–16.0) | 12.8 (1.0–15.9) | 3.6 (1.0–62.8) | 19.9 (17.2–48.6) | 27.5 (22.8–37.1) | 48.0 (39.1–49.4) | 38.5 (35.5–49.2) |
| close settings | 6.8 (3.1–14.6) | 169.5 (154.2–181.0) | — | 7.2 (3.7–12.5) | 5.8 (3.1–12.4) | 5.6 (4.6–10.1) | 6.3 (3.0–14.8) | — | 28.8 (17.7–46.0) | 30.4 (1.4–31.7) | 9.8 (1.4–47.5) | 60.1 (53.3–63.2) | 5.6 (3.2–9.5) | 4.4 (4.0–14.5) | 36.1 (0.6–47.0) | 46.5 (17.0–47.6) |
| close issue | 45.1 (44.0–66.1) | 15.8 (13.9–19.9) | 10.4 (2.9–11.7) | 15.5 (8.2–16.0) | 14.1 (13.3–18.0) | 10.5 (6.2–17.0) | 13.5 (7.5–14.2) | 37.3 (34.9–45.1) | 29.3 (23.9–33.0) | — | — | 50.8 (9.8–61.2) | 43.0 (38.1–106.0) | 106.0 (90.3–121.8) | 30.5 (20.4–33.0) | 26.9 (25.2–31.5) |
| new issue | 63.7 (51.8–128.7) | 15.2 (12.4–23.4) | 7.1 (3.1–14.1) | 10.9 (8.3–21.1) | 14.6 (11.3–14.9) | 11.5 (9.0–16.7) | 15.0 (11.8–33.9) | 46.4 (35.9–47.3) | 33.7 (19.4–63.3) | 75.1 (70.5–99.8) | 65.5 (50.8–70.7) | 9.0 (7.7–12.1) | 42.9 (39.3–81.7) | 94.3 (84.6–113.6) | 38.0 (26.3–40.6) | 3.7 (3.1–5.2) |

A typed step's web lag is its first key's; the web session does not time every key.

### Web, firefox 159.0: startup, memory, idle (median (min–max))

Firefox headless, its default (WebRender; WebGL renderer string masked). WebGL renderer seen: Radeon R9 200 Series, or similar.

| | ljos-web | solid | declare | yew | sycamore | dioxus | leptos | ljos-web-compile | ljos-web-wasm |
|---|---|---|---|---|---|---|---|---|---|
| runs | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| first contentful paint, ms | 420 (399–750) | 193 (155–252) | 338 (305–370) | 206 (144–231) | 179 (147–338) | 183 (156–225) | 188 (160–217) | 576 (477–1185) | 466 (433–789) |
| first answering frame, ms | 809 (773–1294) | 304 (220–463) | 609 (559–685) | 286 (226–333) | 263 (216–489) | 254 (235–342) | 282 (221–318) | 884 (744–1848) | 811 (745–959) |
| startup transfer (gzip, fixture included), KiB | 828 (828–828) | 658 (658–658) | 815 (815–815) | 835 (835–835) | 835 (835–835) | 974 (974–974) | 868 (868–868) | 2232 (2232–2232) | 864 (864–864) |
| idle CPU, whole browser, % | 3.10 (2.98–3.72) | 0.62 (0.50–0.99) | 0.50 (0.25–0.99) | 0.37 (0.37–1.12) | 0.37 (0.25–0.75) | 0.25 (0.25–0.37) | 0.62 (0.37–0.87) | 3.22 (2.99–4.69) | 4.34 (0.62–5.21) |
| PSS after session, whole browser, MiB | 629 (621–653) | 526 (339–532) | 479 (410–648) | 525 (315–541) | 548 (400–564) | 546 (529–551) | 353 (332–548) | 685 (442–694) | 703 (601–728) |
| PageDown: frame p95, ms | 83.4 (66.4–100.5) | 17.1 (17.1–17.2) | 33.2 (17.1–34.2) | 17.1 (17.1–17.1) | 17.1 (17.1–17.1) | 17.1 (17.1–17.1) | 17.1 (17.1–17.1) | 83.3 (66.4–134.0) | 116.7 (116.6–200.1) |
| PageDown: frames > 50 ms | 187 (132–193) | 0 (0–2) | 0 (0–26) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 173 (139–202) | 200 (199–212) |
| wheel: frame p95, ms | 17.1 (17.1–17.1) | 17.1 (17.1–17.1) | 17.1 (17.1–17.2) | 17.1 (17.1–17.1) | 17.1 (17.1–17.1) | 17.1 (17.1–17.1) | 17.1 (17.1–17.1) | 17.1 (17.1–17.1) | 17.1 (17.1–33.3) |
| wheel: frame max, ms | 17.3 (17.1–17.4) | 17.1 (17.1–17.2) | 17.2 (17.1–17.5) | 17.1 (17.1–17.2) | 17.2 (17.1–17.3) | 17.1 (17.1–17.2) | 17.2 (17.1–17.5) | 17.2 (17.1–34.1) | 33.1 (17.1–66.4) |
| wheel: px per notch | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) |
| a11y rows exposed | 17 (17–17) | 61 (61–61) | 24 (24–24) | 76 (76–76) | 76 (76–76) | 59 (59–59) | 64 (64–64) | 17 (17–17) | 17 (17–17) |
| page errors | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

### Web, firefox: session steps, lag ms (median (min–max))

| step | ljos-web | solid | declare | yew | sycamore | dioxus | leptos | ljos-web-compile | ljos-web-wasm |
|---|---|---|---|---|---|---|---|---|---|
| select row 0 | 16.0 (15.0–28.0) | 15.0 (12.0–17.0) | 0.0 (0.0–27.0) | 14.0 (10.0–43.0) | 11.0 (8.0–16.0) | 9.0 (6.0–25.0) | 10.0 (8.0–12.0) | 14.0 (0.0–17.0) | 17.0 (16.0–29.0) |
| 2000 rows down | 14.0 (12.0–17.0) | 14.0 (4.0–15.0) | 13.0 (9.0–14.0) | 15.0 (13.0–18.0) | 4.0 (3.0–15.0) | 1.0 (1.0–17.0) | 4.0 (1.0–13.0) | 15.0 (11.0–24.0) | 14.0 (11.0–20.0) |
| focus search | 15.0 (6.0–59.0) | — | 13.0 (0.0–19.0) | — | — | — | — | 57.0 (16.0–68.0) | 20.0 (14.0–37.0) |
| search | 129.0 (109.0–141.0) | 23.0 (17.0–26.0) | 59.0 (54.0–88.0) | 10.0 (9.0–15.0) | 14.0 (13.0–20.0) | 10.0 (9.0–12.0) | 10.0 (10.0–23.0) | 130.0 (103.0–301.0) | 235.0 (188.0–519.0) |
| first result | 6.0 (5.0–20.0) | 9.0 (3.0–16.0) | 12.0 (8.0–20.0) | 18.0 (8.0–21.0) | 17.0 (10.0–24.0) | 8.0 (5.0–14.0) | 11.0 (7.0–12.0) | 18.0 (7.0–57.0) | 8.0 (4.0–21.0) |
| open it | — | — | 9.0 (3.0–10.0) | — | — | 11.0 (1.0–16.0) | 4.0 (2.0–7.0) | — | — |
| edit tab | 33.0 (0.0–52.0) | 16.0 (4.0–22.0) | 17.0 (0.0–26.0) | 4.0 (3.0–11.0) | 4.0 (3.0–9.0) | 7.0 (5.0–8.0) | 6.0 (6.0–14.0) | 15.0 (0.0–54.0) | 0.0 (0.0–19.0) |
| focus title | 14.0 (7.0–15.0) | — | 14.0 (0.0–15.0) | — | — | — | — | 15.0 (13.0–54.0) | 16.0 (14.0–37.0) |
| title cleared | 3.0 (2.0–7.0) | 2.0 (1.0–11.0) | 2.0 (0.0–5.0) | 4.0 (1.0–5.0) | 2.0 (2.0–6.0) | 6.0 (3.0–7.0) | 2.0 (2.0–7.0) | 2.0 (2.0–4.0) | 3.0 (2.0–5.0) |
| title typed | 3.0 (1.0–3.0) | 2.0 (1.0–3.0) | 4.0 (2.0–6.0) | 3.0 (2.0–7.0) | 1.0 (1.0–4.0) | 4.0 (3.0–4.0) | 2.0 (2.0–6.0) | 3.0 (2.0–8.0) | 3.0 (2.0–6.0) |
| focus description | 15.0 (14.0–16.0) | — | 15.0 (15.0–16.0) | — | — | — | — | 16.0 (15.0–17.0) | 16.0 (16.0–17.0) |
| description typed | 2.0 (1.0–3.0) | 2.0 (1.0–4.0) | 3.0 (2.0–6.0) | 3.0 (1.0–4.0) | 2.0 (1.0–4.0) | 4.0 (3.0–6.0) | 3.0 (1.0–5.0) | 3.0 (3.0–7.0) | 2.0 (2.0–6.0) |
| save | 0.0 (0.0–106.0) | 19.0 (16.0–52.0) | 22.0 (16.0–32.0) | 5.0 (5.0–22.0) | 16.0 (14.0–22.0) | 6.0 (6.0–10.0) | 9.0 (6.0–17.0) | 0.0 (0.0–162.0) | 0.0 (0.0–166.0) |
| theme | 0.0 (0.0–41.0) | 2.0 (1.0–4.0) | 29.0 (0.0–41.0) | 3.0 (2.0–4.0) | 2.0 (1.0–4.0) | 3.0 (2.0–4.0) | 2.0 (2.0–5.0) | 0.0 (0.0–42.0) | 40.0 (0.0–42.0) |
| settings | 13.0 (0.0–15.0) | 5.0 (4.0–15.0) | 0.0 (0.0–23.0) | 7.0 (4.0–18.0) | 5.0 (4.0–21.0) | 5.0 (4.0–12.0) | 6.0 (4.0–17.0) | 0.0 (0.0–26.0) | 0.0 (0.0–30.0) |
| japanese | 33.0 (33.0–42.0) | 6.0 (4.0–8.0) | 57.0 (0.0–66.0) | 7.0 (5.0–9.0) | 18.0 (16.0–40.0) | 4.0 (2.0–5.0) | 6.0 (3.0–10.0) | 26.0 (23.0–45.0) | 40.0 (32.0–79.0) |
| close settings | 0.0 (0.0–15.0) | 169.0 (168.0–180.0) | — | 6.0 (5.0–9.0) | 5.0 (3.0–15.0) | 4.0 (3.0–5.0) | 6.0 (4.0–11.0) | 0.0 (0.0–14.0) | 15.0 (0.0–17.0) |
| close issue | 0.0 (0.0–100.0) | 17.0 (16.0–24.0) | 14.0 (0.0–15.0) | 8.0 (5.0–10.0) | 18.0 (16.0–25.0) | 7.0 (5.0–8.0) | 10.0 (7.0–16.0) | 0.0 (0.0–126.0) | 134.0 (0.0–272.0) |
| new issue | 106.0 (0.0–171.0) | 18.0 (17.0–40.0) | 0.0 (0.0–15.0) | 10.0 (10.0–17.0) | 18.0 (16.0–21.0) | 10.0 (9.0–16.0) | 19.0 (14.0–33.0) | 0.0 (0.0–0.0) | 113.0 (0.0–172.0) |

A typed step's web lag is its first key's; the web session does not time every key.
