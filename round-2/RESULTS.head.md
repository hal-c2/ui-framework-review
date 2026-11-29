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
