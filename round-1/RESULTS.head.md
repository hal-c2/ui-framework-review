# Inbox: results

One application, the team issue inbox of `SPEC.md`, written in 14 toolkits and driven by one
scripted session (SPEC §9). This file has the measurements. `RESULTS.json` has the same numbers
as data: every run's value, and the median, min, max and spread of each metric. Each app's
`NOTES.md` covers everything that is not a measurement.

## How it was measured

- **Who wrote the apps.** Every app was written by an AI coding agent, one agent per toolkit,
  from the same SPEC. The Ljós app was written by the comparison's lead, who also wrote the
  harness and this file. So "time to write" is agent time, and the code size reflects one agent's
  choices, not the toolkit's best.
- **The machine.** An AMD Ryzen AI Max+ 395 (32 CPUs, 94 GiB), Linux 7.2.15. It was **shared
  and loaded**: other work was building on it throughout. Load averages were 0.8–30 during the
  main native runs, 1.0–5.0 during the GPU runs, and 6.6–90 during the first runs with the
  machine as configured. Each table gives the load average its runs saw.
- **Native apps.** Release builds, measured by `ljos bench` (commit 33a6bf858) in a headless
  sway of their own, as Wayland clients, at 1280×800, scale 1.
  - **The main tables run without a GPU.** sway draws with pixman, and the apps get Mesa's
    llvmpipe (software GL and Vulkan), the same for every app. **The same run was repeated with the
    machine's GPU** (an AMD Radeon 8060S, through Mesa's radeonsi and RADV) passed into the sandbox,
    under "Native, on the machine's GPU". Checked by reading each process's DRM file descriptors:
    on the GPU every app drew on it (GPU engine time and 37–223 MiB of video memory each), and
    without it none did.
  - **The same drivers for everyone.** This machine has NVIDIA's user-space drivers installed and
    no NVIDIA card. The EGL and Vulkan loaders load them into every process that draws anyway, and
    starting NVIDIA's Vulkan driver costs seconds: egui, Iced and gpui start a Vulkan instance, and
    took about 1–4.5 s to a first frame with it (medians; one run 13.6 s). Ljós leaves NVIDIA's drivers out of itself when no
    NVIDIA kernel driver is loaded (`crates/ljos_shell/src/drivers.rs` in ljos-ui); the others do not. So that
    the machine's quirk is not counted against them, **every app in the main and GPU tables is
    started with the environment Ljós gives itself**: `__EGL_VENDOR_LIBRARY_FILENAMES` naming only
    Mesa's EGL vendor, and `VK_LOADER_DRIVERS_DISABLE=*nvidia*` (`harness/native/fair.sh`,
    `apps-fair.json`). The same runs with the machine as configured are under "Native, with the
    machine's NVIDIA drivers loaded".
  - **One difference is left in.** Without a GPU, Ljós caps Mesa's software rasteriser at four
    threads (`LP_NUM_THREADS`) unless the user chose; the others get llvmpipe's default, a thread
    per core up to Mesa's own limit. That is what each toolkit does on a machine without a GPU, so it stays, and
    it shows in the CPU and wakeup rows of the main tables. On the GPU it plays no part.
  - **When the list is shown** was timed apart from the bench, by screen captures (`harness/native/shown.py`),
    because an app may map an empty window and load its data afterwards.
  - **Rotation.** Seven rounds, one run of each app per round. Each round is one `ljos bench`
    call with the order rotated by one, so each app takes every place in the order once and a
    load that rises or falls during a round lands on all of them alike. Round 0 warms up first.
  - The session (SPEC §9) and the wheel run are separate reports. Each has 7 runs per app.
  - **Lag** is from an input to the first frame that changed after it. **Settle** is to the
    last changed frame before 500 ms of stillness (or before the next step).
  - **First frame** is process start to the compositor mapping the app's drawn window. **First
    answering frame** is to the first frame the app draws in answer to the compositor after that
    (a resize asked for at the map), which is when a click would first be answered. It does not wait
    for the data: an app that maps an empty window and loads afterwards gets a good number here.
  - Memory comes from the app's cgroup. **PSS** counts shared pages by share. **Anon PSS**
    leaves out file-backed pages (mapped libraries and the binary), so it is the heap the app made.
    Both are taken after the start, before the first step, and again after step 18.
  - **gpui ran as an X11 client** of the sandbox's XWayland (column `gpui-x11`). Under sway,
    its Wayland backend panicked when the bench's virtual keyboard sent its first key, in 2 of
    2 tries. See Failures.
- **Web apps.** Production builds, served gzip from localhost by `harness/web/server.mjs`, and
  driven by `harness/web/session.mjs` through Playwright in Playwright's own headless Chromium
  and Firefox builds, at a 1280×800 viewport. Five runs per framework and browser, one framework at a
  time. A step's lag runs from its first input event's timestamp to the first animation frame
  after the document changed. A change is a DOM mutation, an `input` event or a `scroll` event.
  So a step that changes only CSS state, a focus ring for example, has no lag on the web (`—`),
  while natively it has one, because there any changed pixel counts. First answering frame is
  navigation start to the first frame after a probe click on row 0 changed the document; the
  probe is clicked every 50 ms from the first paint. CPU and memory are for the **whole browser
  process tree**, read from /proc over the last 8 s of the idle step, so they include the browser's
  own cost, which is the same for every framework. Transfer is every response's body and headers.
- **What a number looks like.** `median (min–max)` over the runs. Every table names its run count.
  Where two ranges overlap heavily, the apps are about the same; read nothing into the medians.

## Reproduce

```sh
# from this repository's root, after building every app (README.md); LJOS_UI is a checkout of
# hal-c2/ljos-ui and LJOS its `ljos` binary
export LJOS_UI=<ljos-ui checkout> LJOS=<ljos-ui target>/release/ljos
# native, every app with Ljós's driver environment: 7 rounds of the session and of the wheel
# run without a GPU, then on the GPU (any render node), each followed by the list-shown probe
harness/native/fair.sh
# one pass by hand (APPS=apps.json / apps-gpu.json for the machine as configured)
APPS=harness/native/apps-fair.json OUT=results/native-fair \
  harness/native/run.sh ljos,qtquick,slint,egui,iced,gpui-x11,flutter
LJOS_CUA_HOME=harness/native/cua APPS=harness/native/apps-fair.json \
  python3 harness/native/shown.py ljos,qtquick,slint,egui,iced,gpui-x11,flutter
# web: 5 runs of each framework in Chromium and Firefox
harness/web/run.sh                          # or: run.sh solid,leptos chromium
# the tables and RESULTS.json, then this file from them and the RESULTS.*.md parts
python3 harness/aggregate.py
python3 harness/assemble.py
```

The native apps' commands are in `harness/native/apps-fair.json` (`apps-gpu-fair.json` on the GPU;
`apps.json` and `apps-gpu.json` without the driver environment), and each app's own build command
is in its `NOTES.md`. The raw reports are in `results/native-fair/{session,scroll}/round-N/report.json`,
`results/native-gpu-fair/` and `results/web/<framework>.<browser>.json`; the list-shown probe's in
`results/native-shown-fair.json` and `results/native-shown-gpu-fair.json`, with the last capture of
each app's first run in `results/shown-fair-caps/` and `results/shown-gpu-fair-caps/`. The runs with
the machine as configured are in `results/native/`, `results/native-gpu/` and
`results/native-shown{,-gpu}.json`. The harness writes `results/` (git-ignored); the raw reports of
the runs above are not in this repository, but every run's value is in `RESULTS.json`.
