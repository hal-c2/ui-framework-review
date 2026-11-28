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

## Native

### Native: startup, memory, idle (median (min–max), n = runs)

| | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| runs (session) | 7 | 7 | 7 | 7 | 7 | 7 | 7 |
| first frame, ms | 140 (78–241) | 349 (277–503) | 183 (162–223) | 133 (113–156) | 741 (200–1537) | 319 (193–932) | 367 (274–420) |
| first answering frame, ms | 157 (95–259) | 386 (311–538) | 200 (179–241) | 150 (131–173) | 758 (218–1573) | 355 (227–968) | 402 (309–455) |
| startup CPU, ms | 152 (130–219) | 349 (333–788) | 244 (230–557) | 180 (164–185) | 558 (240–762) | 300 (225–442) | 534 (517–595) |
| peak memory, MiB | 163 (71–266) | 213 (162–386) | 130 (107–163) | 134 (112–172) | 674 (146–880) | 136 (97–793) | 330 (255–395) |
| PSS after start, MiB | 142 (140–146) | 255 (251–260) | 178 (175–178) | 179 (175–179) | 190 (188–190) | 187 (181–190) | 295 (291–304) |
| PSS after session, MiB | 169 (165–173) | 273 (269–277) | 193 (185–199) | 176 (164–179) | 208 (134–208) | 192 (186–195) | 481 (454–531) |
| anon PSS after start, MiB | 78 (78–80) | 140 (139–140) | 92 (92–92) | 85 (84–85) | 102 (100–102) | 91 (86–95) | 189 (186–198) |
| anon PSS after session, MiB | 97 (95–101) | 152 (151–152) | 101 (98–103) | 86 (86–86) | 107 (52–107) | 94 (89–98) | 369 (344–419) |
| idle CPU after start, % | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.01) | 0.00 (0.00–0.01) | 0.01 (0.01–0.01) | 0.23 (0.12–0.33) | 0.00 (0.00–0.01) |
| idle wakeups/s | 0 (0–0) | 0 (0–0) | 2 (2–2) | 2 (2–2) | 4 (4–4) | 66 (64–67) | 0 (0–0) |
| frames in the final 10 s idle | 12 (12–13) | 2 (2–2) | 0 (0–0) | 3 (2–3) | 1 (1–2) | 14 (13–14) | 22 (20–23) |
| CPU for the whole session, ms | 4619 (4254–5012) | 10524 (10334–10848) | 13101 (11853–14241) | 27528 (25785–29405) | 11291 (10965–12214) | 14917 (13787–15949) | 48962 (48233–50755) |
| load average | 6.0 (1.6–22.0) | 4.3 (2.0–11.8) | 3.7 (2.3–8.6) | 4.4 (1.7–9.6) | 6.5 (1.3–24.8) | 7.1 (0.8–29.1) | 6.9 (1.0–30.3) |

### Native: session steps, lag ms (median (min–max))

| step | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| select row 0 | 46.5 (2.0–48.5) | 47.6 (47.2–49.1) | 45.5 (2.8–47.0) | 2.6 (2.6–2.6) | 3.4 (3.0–18.6) | 19.4 (10.5–25.4) | 39.0 (7.2–46.2) |
| 2000 rows down | 12.9 (0.6–15.1) | 30.8 (0.4–32.4) | 29.1 (2.6–30.8) | 22.0 (2.0–23.1) | 12.7 (1.5–13.5) | 10.8 (3.6–12.3) | 15.1 (0.2–25.3) |
| focus search | 43.6 (41.9–49.1) | 43.4 (43.2–44.4) | 19.0 (18.8–19.7) | 2.5 (2.3–2.9) | 18.6 (18.5–19.0) | 18.9 (18.6–35.5) | 19.0 (3.2–19.7) |
| search | 42.3 (36.9–49.0) | 11.2 (9.8–26.2) | 12.5 (10.1–30.1) | 2.2 (1.6–2.6) | 5.6 (4.8–6.7) | 20.2 (17.8–35.5) | 3.6 (2.6–4.1) |
| first result | 1.1 (1.0–1.5) | 3.6 (3.5–10.9) | 5.6 (4.9–9.5) | 4.0 (3.8–11.9) | 4.6 (4.2–8.6) | 14.5 (7.0–23.2) | 22.3 (15.9–31.7) |
| open it | 96.6 (96.5–96.8) | 6.3 (5.9–6.7) | 8.1 (6.5–12.8) | 5.9 (4.6–14.6) | 4.1 (3.7–5.8) | 102.6 (102.4–103.9) | 5.4 (1.2–31.7) |
| edit tab | 1.9 (1.6–2.0) | 10.5 (9.4–11.1) | 45.6 (2.2–47.8) | 8.6 (1.7–11.7) | 8.0 (7.5–10.4) | 66.6 (56.8–73.9) | 8.7 (5.0–15.0) |
| focus title | 2.3 (2.2–2.7) | 12.1 (10.7–12.8) | 14.8 (0.5–15.9) | 10.1 (1.7–13.8) | 9.6 (8.7–12.3) | 9.8 (3.0–26.8) | 11.4 (1.5–17.9) |
| title cleared | 1.9 (1.4–2.0) | 13.2 (11.6–13.9) | 2.8 (0.8–16.5) | 12.7 (8.1–20.5) | 10.7 (9.1–13.5) | 11.9 (4.8–13.6) | 13.9 (2.7–16.2) |
| title typed | 2.4 (1.8–2.6) | 4.2 (3.6–4.6) | 3.7 (1.9–12.1) | 14.5 (9.0–22.7) | 4.4 (3.9–11.0) | 22.6 (9.7–34.3) | 3.2 (1.2–9.9) |
| focus description | 42.1 (41.8–42.3) | 44.1 (43.5–44.4) | 5.5 (5.0–8.2) | 24.0 (17.5–29.5) | 18.6 (18.5–19.0) | 24.8 (24.4–25.6) | 8.2 (3.0–29.8) |
| description typed | 1.6 (1.4–1.9) | 4.2 (3.7–5.0) | 5.6 (5.1–9.7) | 13.9 (7.8–20.8) | 4.3 (3.8–5.4) | 26.1 (8.3–44.2) | 11.5 (0.7–15.1) |
| save | 2.0 (2.0–2.0) | 3.8 (3.6–4.2) | 3.1 (2.8–3.7) | 23.5 (17.0–30.2) | 18.6 (18.5–18.8) | 24.4 (8.3–24.9) | 19.2 (3.0–20.3) |
| theme | 12.6 (8.5–22.7) | 15.2 (14.1–15.9) | 5.6 (5.0–7.4) | 9.0 (2.0–15.5) | 3.8 (3.3–3.9) | 9.4 (2.9–26.3) | 6.4 (5.5–12.0) |
| settings | 9.9 (0.1–14.3) | 0.7 (0.2–16.2) | 8.1 (7.1–17.7) | 6.0 (0.4–11.5) | 5.3 (4.5–6.1) | 12.0 (5.3–13.2) | 10.4 (8.7–26.2) |
| japanese | 11.4 (1.3–16.1) | 1.8 (1.5–15.6) | 10.4 (4.2–16.0) | 8.5 (1.7–13.1) | 7.1 (5.8–7.8) | 13.2 (0.3–32.6) | 13.8 (1.6–14.6) |
| close settings | 8.6 (0.7–15.5) | 18.3 (2.9–34.0) | 12.6 (9.7–25.4) | 10.4 (3.1–14.2) | 8.7 (2.6–9.5) | 2.4 (0.6–15.5) | 31.2 (21.9–55.0) |
| close issue | 12.8 (0.1–25.0) | 4.3 (1.5–5.7) | — | 12.2 (4.2–15.7) | 10.4 (4.1–11.6) | 4.6 (1.3–15.7) | 8.6 (0.6–15.2) |
| new issue | 3.4 (0.2–13.2) | 5.9 (4.1–7.5) | — | 6.1 (0.9–15.4) | 12.0 (5.4–13.6) | 6.6 (1.1–14.7) | 6.9 (1.1–14.0) |

### Native: typing, every key's lag pooled over the runs, ms (p50 / p95 / max, n keys)

| step | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| search | 11.1 / 66.0 / 72.7 (84) | 6.7 / 26.0 / 27.5 (84) | 11.0 / 32.6 / 35.0 (84) | 11.0 / 21.2 / 22.0 (84) | 4.9 / 6.1 / 6.7 (84) | 17.4 / 25.8 / 35.5 (84) | 764.3 / 1190.2 / 1305.6 (84) |
| title typed | 1.3 / 1.7 / 3.8 (301) | 3.8 / 4.3 / 5.0 (301) | 5.9 / 9.4 / 18.5 (301) | 13.9 / 21.2 / 35.7 (301) | 4.1 / 5.5 / 11.8 (301) | 16.6 / 33.7 / 43.0 (301) | 21.3 / 29.4 / 33.7 (301) |
| description typed | 1.5 / 2.0 / 2.1 (126) | 4.1 / 6.1 / 17.0 (126) | 5.8 / 9.0 / 10.6 (126) | 13.7 / 21.8 / 29.4 (126) | 4.2 / 5.6 / 8.8 (126) | 19.4 / 36.6 / 45.4 (126) | 21.6 / 29.5 / 41.0 (126) |

### Native: session steps, settle ms (median (min–max))

| step | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| select row 0 | 46 (34–49) | 48 (47–49) | 46 (36–47) | 35 (35–35) | 46 (12–46) | 19 (11–25) | 41 (32–46) |
| 2000 rows down | 6723 (6716–6728) | 6637 (6619–6645) | 6740 (6734–6748) | 6611 (6604–6615) | 6572 (6572–6581) | 6715 (6712–6724) | 6673 (6659–6684) |
| focus search | 44 (42–49) | 43 (43–44) | 19 (19–20) | 35 (35–36) | 19 (18–19) | 19 (19–36) | 37 (36–37) |
| search | 1407 (1403–1413) | 886 (885–886) | 1389 (1385–1391) | 1384 (888–1390) | 1384 (884–1384) | 1196 (1189–1201) | 1294 (37–1401) |
| first result | 1 (1–1) | 4 (4–11) | 72 (70–76) | 20 (20–28) | 5 (4–9) | 14 (7–23) | 69 (65–79) |
| open it | 97 (96–97) | 105 (103–105) | 107 (96–108) | 103 (97–106) | 102 (102–105) | 103 (102–104) | 102 (99–109) |
| edit tab | 66 (66–66) | 76 (74–77) | 79 (64–80) | 74 (35–77) | 73 (73–76) | 73 (67–75) | 65 (42–75) |
| focus title | 35 (34–35) | 45 (43–46) | 47 (17–49) | 43 (35–47) | 42 (41–45) | 43 (36–44) | 44 (35–49) |
| title cleared | 50 (50–51) | 46 (45–47) | 67 (66–75) | 45 (41–53) | 43 (42–46) | 29 (27–47) | 67 (64–73) |
| title typed | 3361 (3361–3362) | 3364 (3364–3364) | 3366 (3365–3370) | 3380 (3369–3391) | 3457 (3457–3457) | 3374 (3368–3383) | 3381 (3378–3390) |
| focus description | 42 (42–42) | 44 (44–44) | 6 (5–8) | 40 (34–46) | 19 (18–19) | 25 (24–26) | 41 (36–47) |
| description typed | 1457 (1456–1457) | 1364 (1364–1365) | 1367 (1365–1369) | 1455 (1447–1461) | 1457 (1457–1457) | 1462 (1462–1463) | 1381 (1378–1390) |
| save | 50 (50–50) | 79 (78–79) | 69 (53–71) | 73 (66–79) | 67 (67–68) | 73 (67–74) | 54 (52–75) |
| theme | 74 (64–78) | 65 (64–80) | 71 (55–74) | 70 (64–75) | 69 (68–70) | 76 (69–77) | 72 (56–74) |
| settings | 75 (65–80) | 66 (65–80) | 74 (51–79) | 72 (66–77) | 71 (70–72) | 77 (62–80) | 77 (49–78) |
| japanese | 73 (48–80) | 67 (65–68) | 76 (49–80) | 74 (67–78) | 72 (67–73) | 67 (64–79) | 48 (47–65) |
| close settings | 67 (64–77) | 68 (67–69) | 60 (46–75) | 76 (68–80) | 74 (52–75) | 69 (65–80) | 72 (56–78) |
| close issue | 51 (48–77) | 70 (67–71) | — | 70 (65–79) | 76 (69–77) | 70 (65–78) | 70 (64–77) |
| new issue | 261 (253–264) | 71 (69–73) | — | 83 (80–92) | 75 (63–78) | 272 (264–279) | 459 (451–465) |

### Native: frames (PageDown ×200 in the session; wheel run separately)

| | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| PageDown: frames | 405 (386–407) | 241 (238–247) | 205 (201–209) | 398 (396–401) | 206 (204–211) | 395 (389–395) | 212 (210–223) |
| PageDown: frame p95, ms | 16.4 (16.3–16.5) | 49.1 (48.6–49.2) | 33.3 (33.2–49.5) | 16.5 (16.4–16.7) | 33.9 (33.6–34.3) | 16.7 (16.6–17.0) | 49.7 (33.9–51.3) |
| PageDown: frame max, ms | 32.4 (16.5–32.5) | 49.3 (49.2–49.4) | 33.7 (33.3–49.8) | 32.9 (32.6–33.0) | 48.9 (48.5–49.0) | 32.7 (32.6–33.6) | 50.9 (50.1–67.5) |
| PageDown: frames > 50 ms | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 5 (2–31) |
| runs (wheel) | 7 | 7 | 7 | 7 | 7 | 7 | 7 |
| wheel: frames | 124 (123–125) | 123 (122–123) | 122 (122–123) | 123 (123–124) | 41 (41–41) | 38 (38–38) | 85 (0–86) |
| wheel: frame p50, ms | 16.2 (16.1–16.2) | 16.3 (16.2–16.4) | 16.5 (16.4–16.5) | 16.3 (16.3–16.4) | 50.1 (50.0–50.1) | 50.1 (49.9–50.2) | 16.8 (16.7–16.9) |
| wheel: frame p95, ms | 16.3 (16.2–16.6) | 16.5 (16.4–16.6) | 16.7 (16.5–16.8) | 16.4 (16.4–16.6) | 50.8 (50.5–51.0) | 51.2 (50.9–51.4) | 33.6 (33.5–34.0) |
| wheel: frame max, ms | 16.7 (16.3–16.8) | 32.6 (32.4–32.8) | 16.8 (16.6–17.1) | 16.6 (16.5–16.8) | 51.1 (51.0–52.8) | 100.5 (99.9–100.9) | 33.7 (33.6–49.5) |
| wheel: input to frame, p95, ms | 15.2 (14.7–15.7) | 15.1 (14.9–15.3) | 14.9 (14.4–15.6) | 15.0 (14.9–15.8) | 11.6 (10.2–11.8) | 22.3 (15.7–25.7) | 24.4 (14.7–30.1) |
| wheel: CPU, ms | 478 (420–539) | 1556 (1395–1613) | 1937 (1779–1963) | 3750 (3269–3795) | 1284 (1178–1364) | 1039 (946–1076) | 7399 (0–7491) |

### Reading the native tables

- **Startup without a GPU.** With the same drivers for everyone, egui (133 ms) and Ljós (140 ms)
  map their window first, then Slint (183 ms). gpui, Qt Quick and Flutter take 319–367 ms.
  **Iced's start is bimodal.** In 7 of its 14 runs (session and wheel reports together) it mapped in
  168–305 ms with a peak of 123–237 MiB. In the other 7 it took 729–1537 ms and peaked at
  670–880 MiB. The slow runs came at low load as well as high. gpui did the same in 2 of its 14
  runs (804 and 932 ms, peaks 667 and 793 MiB). The cause is not established. The list-shown probe
  below saw no slow Iced start in its 5 runs.
- **First frame is not "data shown".** Ljós maps its window, then reads the 10 000 records a
  thousand per script turn and shows the list when the last is in (`bench/inbox/Main.qml:33–46`).
  Most of the others read the file before they open the window (Slint `src/main.rs:413`, Iced
  `src/main.rs:180`, egui `src/main.rs:129`, gpui `src/main.rs:1374`), and Flutter parses it in an
  isolate (`lib/model.dart:99`). So the first-frame row compares an empty Ljós window with the
  others' full ones. The "list shown" table below times the list itself, and there Ljós is last.
- **Memory.** Anon PSS is the fairest row: it leaves out the mapped libraries, which Qt and
  Flutter share with other processes on a real desktop. After start, Ljós is lowest (78 MiB), then
  egui (85), gpui (91) and Slint (92). After the session, egui is lowest (86 MiB), then gpui (94),
  Ljós (97) and Slint (101). Ljós grows 19 MiB over the session and egui 1 MiB. Flutter is highest
  and grows the most (189 → 369 MiB). Qt Quick holds 140–152 MiB. Ljós also has the lowest
  whole PSS, libraries included (142 MiB after start, against 178–295 MiB). **The order changes
  on the GPU: there Ljós uses the most memory after start** (see "Native, on the machine's GPU").
- **Idle.** Every app but gpui idles at about 0 % CPU after start. gpui, as an X11 client, wakes
  66 times a second and uses 0.23 %. "Frames in the final 10 s" counts what is drawn while
  nothing happens after the last step, which is mostly a text cursor blinking in the new issue's
  field: Flutter draws 22, gpui 14, Ljós 12, egui 3, Qt 2, Iced 1 and Slint 0 (Slint's "new issue"
  step changed nothing; see below).
- **Session CPU.** Ljós used the least CPU over the whole session (4619 ms), then Qt (10524 ms),
  Iced (11291 ms), Slint (13101 ms) and gpui (14917 ms). egui used 27528 ms: it is immediate mode,
  so it runs its whole UI code again for every frame it draws. Flutter used the most (48962 ms).
  Part of Ljós's lead here is the one difference left in (see "How it was measured"): its software
  rasteriser runs four threads, where the others' may run many more, and more threads can cost
  more CPU for the same pictures. **On the GPU the lead is gone**: there Ljós is second-heaviest
  (see "Native, on the machine's GPU"). So read this row as mostly the cost of software rendering.
- **Typing in the search field.** Every key filters the 10 000 records.
  - Ljós does it in script (TypeScript on QuickJS, `bench/inbox/logic/inbox.ts:172`) on every key.
    The first two keys, which match the most records, are answered in 37–73 ms in every run; later
    keys in 0–31 ms. Pooled over every key of every run, p95 is 66.0 ms, against egui's 21.2 ms,
    Qt's 26.0 ms and Iced's 6.1 ms. **This is Ljós's slowest step in this comparison.**
  - Flutter answered the first key in 3–4 ms, then drew **no frame between the second key and the
    last one**. Keys 2–12 were all answered by one frame 0.33–0.51 s after the last key, so the
    pooled lag (p50 764 ms) is the time each key waited for that frame. The app refilters and
    rebuilds the list from scratch on every key (`lib/store.dart:133–151`). Flutter's NOTES.md
    describes a 150 ms debounce, which is not in the code (the `Timer` is declared and cancelled but
    never set; the fact sheet notes this). Whether the stall is the app's or Flutter's is not
    established.
- **Typing in the edit form.** Ljós answers each key fastest (title: p50 1.3 ms, p95 1.7 ms), then
  Qt (3.8 / 4.3), Iced (4.1 / 5.5) and Slint (5.9 / 9.4). egui, gpui and Flutter sit at
  14–21 ms p50, about one frame.
- **PageDown ×200.** Ljós (16.4 ms), egui (16.5 ms) and gpui (16.7 ms) hold a frame p95 of about
  one 60 Hz frame while scrolling and draw about 400 frames. Slint (33.3 ms) and Iced (33.9 ms)
  draw about one frame per key, at the keys' 33 ms spacing. Qt (49.1 ms) and Flutter (49.7 ms) are
  slowest; Flutter is the only one with frames over 50 ms (median 5 per run, 2–31).
- **The wheel.** Ljós, Qt, Slint and egui animate each notch and hold about 16.5 ms p95 (about
  123 frames for 20 notches). **Iced and gpui do not animate a notch:** they draw one or two
  frames per notch, so their ~50 ms frame interval is the notches' 50 ms spacing, not jank. Flutter
  draws about 85 frames at 33.6 ms p95. One Flutter wheel run drew no frame at all (min 0). Ljós
  used the least CPU for the wheel run (478 ms, against 1039–7399 ms). Pixels per notch were not
  measured natively.

### Steps whose numbers do not compare

- **"open it"** (Down, then Return): in Ljós, Return sets the detail pane's tab to the one it
  already shows (`bench/inbox/IssueList.qml:88`), so nothing changes. The 97 ms is an unrelated later
  frame. gpui's 103 ms is the same artefact. Read neither as a lag.
- **"close issue" and "new issue" in Slint** changed nothing on screen in all 7 runs (`—`), because
  **Slint's settings dialog stayed open.** The Slint app puts the dialog's Close button at x 740–820
  (`slint/ui/main.slint:966–973`), centred at 780, where the SPEC puts the centre at 820. The SPEC's
  click (0.6406 × 1280 = 819.97) lands on the button's right edge and does not press it. The modal
  layer then swallows the next two clicks. A probe (`harness/native/slint-close.sh`) repeated the
  three dialog steps with the screen captured. At the SPEC's x, the dialog stayed up and "new issue"
  changed nothing. At x 816, the dialog faded out (settle 219 ms) and "new issue" was answered in
  3.1 ms. The picture is `results/slint-close/slint-close.png`. It is the app's layout bug, like
  Declare's on the web, not Slint's. So Slint's "close settings" lag (12.6 ms) is the button's
  pressed look, not the dialog closing. Its after-session memory and final-idle frames are taken
  without the new issue the others made.
- **A focus click's lag** ("focus search", "focus title", "focus description") is the frame that
  shows the focus ring or the cursor. Some toolkits draw it at once and some on the next cursor
  blink, so these rows say little.
- **Settle of a typed step** is the length of the typing (12 keys at 80 ms) plus the last answer, so
  it is the same everywhere except where an app stalls. Flutter's search settle is short in one run
  (37 ms) because that step drew only two or three frames.

### When the list is shown

"First frame" above is when the window maps, not when the inbox is on screen. This table times what a
person waits for. `harness/native/shown.py` starts each app in the same sandbox, with the same
environment `ljos bench` gives it (the driver environment included). It captures the list's region
of the window (the count header and the rows, x 230–600, y 60–760) with `grim` about every 16 ms
for 12 s. **List shown** is the first capture from which every later capture is the same as the
last: the list complete and still. Five rounds, the order rotated each round, so n = 5 here, not 7.
The probe's own captures cost CPU on the same machine, the same for every app. The last capture of
each app's first run is kept, and each shows the full list.

- **Ljós shows its list last.** Its window maps first of all (77 ms, 68–113), and its list is
  complete and still at 579 ms (547–611), 468–515 ms after the map in every run. In between, 14
  captures differ as the 10 000 records arrive a thousand per script turn. Every other app shows
  its list within 0–21 ms of the moment its window maps, in every run.
- **The others, shown:** egui 119 ms (109–137), Slint 151 ms (140–157), Iced 172 ms (164–190),
  gpui 195 ms (188–210), Qt Quick 309 ms (289–420), Flutter 313 ms (299–333). The ranges of Ljós
  and the rest do not overlap.
- **On the GPU** (the second table) the order is the same. Ljós's list is shown at 565 ms (552–654),
  453–485 ms after its window maps. The rest show theirs at 98–287 ms, within 0–22 ms of mapping:
  egui 98, Slint 120, Iced 134, gpui 205, Qt Quick 245, Flutter 287.
- So the "first frame" row's 140 ms for Ljós is an empty window. Read this table for startup.
  Where Ljós's half second goes (reading the file, parsing JSON in script, building 10 000 records,
  or yielding between turns) was not measured here.

#### Native, pixman/llvmpipe: list shown (median (min–max), ms from process start)

| | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| runs | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| window mapped, ms | 77 (68–113) | 287 (268–399) | 151 (140–152) | 109 (99–117) | 167 (159–184) | 195 (188–210) | 294 (280–312) |
| list shown and still, ms | 579 (547–611) | 309 (289–420) | 151 (140–157) | 119 (109–137) | 172 (164–190) | 195 (188–210) | 313 (299–333) |
| capture interval p50, ms | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) |

#### Native, /dev/dri/renderD128: list shown (median (min–max), ms from process start)

| | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| runs | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| window mapped, ms | 96 (80–180) | 225 (216–334) | 115 (100–195) | 92 (68–136) | 134 (108–711) | 205 (176–220) | 287 (223–368) |
| list shown and still, ms | 565 (552–654) | 245 (237–354) | 120 (101–202) | 98 (88–157) | 134 (108–711) | 205 (176–220) | 287 (223–368) |
| capture interval p50, ms | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) | 16 (16–16) |

## Native, on the machine's GPU

The same seven rounds of the session and of the wheel run, with the machine's GPU (AMD Radeon
8060S, Mesa radeonsi and RADV) passed into the sandbox and the same driver environment for every
app. The machine was quieter for these runs (load averages 1.0–5.0). Without a GPU, much of what
an app costs is Mesa's software rasteriser drawing its pixels. Here the GPU draws them, so these
tables show more of each toolkit's own cost. Ljós's four-thread cap on the software rasteriser
plays no part here.

### Reading the GPU tables

- **Startup.** egui maps first (76 ms), then Ljós (94 ms), Slint (122 ms) and Iced (129 ms),
  then gpui (187 ms), Flutter (250 ms) and Qt Quick (256 ms). Iced's slow starts are rarer here:
  3 of its 14 runs (session and wheel) took 552–657 ms with peaks of 529–602 MiB, the rest
  108–230 ms. gpui had one (524 ms, peak 427 MiB). As without a GPU, Ljós's window is empty when
  it maps, and **Ljós shows its list last** (565 ms, 552–654, against 98–287 ms for the rest; see
  the second list-shown table above).
- **Memory: Ljós uses the most after start.** Anon PSS after start: Iced 28 MiB, gpui 36, Slint 41,
  egui 51, Flutter 82, Qt Quick 87, **Ljós 91**. After the session, Ljós (109 MiB) is below only
  Flutter (197 MiB), and above Qt Quick (98). Whole PSS after start is also highest for Ljós
  (196 MiB, against 83–189 MiB). From the runs without a GPU to these, the others' anon memory
  after start fell by 34–107 MiB, and Ljós's rose by 13 MiB. Where
  Ljós's memory on the GPU goes was not measured.
- **CPU: Ljós is second-heaviest over the session.** Whole-session CPU: Iced 995 ms, egui 1072,
  Slint 1903, gpui 2017, Qt Quick 2312, **Ljós 3573**, Flutter 8466. Ljós's lead without a GPU
  (4619 ms against 10–49 s) does not hold once the GPU draws: here Ljós spends 3.6× Iced's CPU.
  So that lead came mostly from the others' software rendering. For the wheel run alone Ljós is in
  the middle (179 ms, against 89 for Iced and 379 for Slint). Where Ljós's session CPU goes was not
  measured; its search, which filters 10 000 records in script on every key, and its loading of the
  records in script are candidates.
- **Idle** is unchanged: about 0 % for all but gpui (0.25 %, 65 wakeups a second, as an X11
  client).
- **Search** stays Ljós's slowest step: pooled per-key p95 69.1 ms, against 19.9–24.8 ms for egui,
  gpui, Slint and Qt Quick, and 3.5 ms for Iced. Flutter shows the same one-frame stall as without
  a GPU (p50 734 ms).
- **Typing in the edit form.** Ljós and Iced are fastest (title p50 1.9 ms, p95 2.5 ms), then Qt
  Quick (2.2 / 2.9) and Slint (2.5 / 11.0). egui, gpui and Flutter sit at 12–17 ms p50.
- **PageDown ×200.** As without a GPU: Ljós, egui and gpui hold 16.3 ms p95 at about 400 frames;
  Slint (32.3 ms) and Iced (33.2 ms) draw one frame per key; Qt Quick and Flutter 48.3 ms. No app
  had a frame over 50 ms here, Flutter included.
- **The wheel.** As without a GPU. Ljós, Qt Quick, Slint and egui animate each notch at about
  16.3 ms p95. Iced and gpui draw a frame or two per notch. Flutter draws 86 frames at 32.4 ms p95,
  and every Flutter wheel run drew frames this time.
- **"select row 0" in egui** changed nothing on screen in all 7 GPU runs (`—`, no frame drawn),
  where it was answered in 2.6 ms in all 7 runs without a GPU. The egui implementer saw clicks
  need a pointer move first under X11. The cause here is *(unverified)*.
- Slint's "close issue" and "new issue" are `—` for the reason given above: its settings dialog
  stays open.

### Native, GPU: startup, memory, idle (median (min–max), n = runs)

| | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| runs (session) | 7 | 7 | 7 | 7 | 7 | 7 | 7 |
| first frame, ms | 94 (86–104) | 256 (233–440) | 122 (101–239) | 76 (75–118) | 129 (117–657) | 187 (173–209) | 250 (215–282) |
| first answering frame, ms | 112 (103–128) | 273 (250–459) | 139 (119–256) | 93 (92–136) | 147 (134–675) | 221 (207–243) | 267 (247–315) |
| startup CPU, ms | 170 (153–190) | 253 (232–357) | 120 (110–180) | 100 (93–120) | 127 (121–234) | 173 (167–183) | 293 (273–321) |
| peak memory, MiB | 84 (75–99) | 109 (96–204) | 63 (46–197) | 56 (53–106) | 36 (33–602) | 42 (41–79) | 103 (99–141) |
| PSS after start, MiB | 196 (194–197) | 189 (187–190) | 109 (109–110) | 110 (109–110) | 83 (83–84) | 104 (104–105) | 169 (168–170) |
| PSS after session, MiB | 223 (220–225) | 207 (205–208) | 121 (120–123) | 113 (111–113) | 96 (96–98) | 112 (111–112) | 290 (285–292) |
| anon PSS after start, MiB | 91 (91–91) | 87 (87–89) | 41 (41–42) | 51 (50–52) | 28 (28–29) | 36 (35–36) | 82 (81–83) |
| anon PSS after session, MiB | 109 (109–110) | 98 (97–99) | 46 (45–48) | 54 (52–54) | 30 (29–31) | 41 (41–41) | 197 (192–199) |
| idle CPU after start, % | 0.00 (0.00–0.00) | 0.00 (0.00–0.00) | 0.00 (0.00–0.01) | 0.01 (0.00–0.01) | 0.01 (0.01–0.01) | 0.25 (0.13–0.27) | 0.01 (0.00–0.01) |
| idle wakeups/s | 0 (0–0) | 0 (0–0) | 2 (2–2) | 2 (2–2) | 4 (4–4) | 65 (64–66) | 0 (0–0) |
| frames in the final 10 s idle | 12 (11–12) | 1 (1–1) | 0 (0–0) | 3 (2–3) | 1 (1–2) | 13 (12–13) | 22 (21–23) |
| CPU for the whole session, ms | 3573 (3083–3795) | 2312 (2221–2858) | 1903 (1854–2241) | 1072 (930–1282) | 995 (860–1032) | 2017 (1840–2730) | 8466 (8210–9920) |
| load average | 2.5 (1.1–3.9) | 2.2 (1.0–4.6) | 2.9 (1.1–4.0) | 2.3 (1.0–3.2) | 2.3 (1.5–5.0) | 2.1 (1.4–4.0) | 2.1 (1.4–3.5) |

### Native, GPU: session steps, lag ms (median (min–max))

| step | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| select row 0 | 46.4 (45.6–48.7) | 48.4 (48.1–49.6) | 42.8 (2.5–44.4) | — | 1.5 (1.2–3.0) | 13.9 (6.8–21.5) | 28.5 (2.2–42.2) |
| 2000 rows down | 13.0 (12.1–15.4) | 31.0 (2.1–32.1) | 25.5 (1.3–27.1) | 18.8 (18.4–19.1) | 10.1 (9.5–10.3) | 8.2 (1.4–30.3) | 11.1 (4.8–18.5) |
| focus search | 41.8 (41.5–42.5) | 42.1 (41.6–42.3) | 11.6 (3.6–14.0) | 2.1 (2.0–2.5) | 2.4 (2.1–2.5) | 18.4 (18.0–36.2) | 2.1 (2.0–2.5) |
| search | 45.4 (38.5–50.8) | 24.4 (8.7–24.9) | 5.9 (4.5–6.6) | 1.2 (1.0–2.0) | 3.3 (3.1–3.6) | 18.4 (17.4–19.3) | 0.9 (0.7–1.7) |
| first result | 2.0 (1.5–2.8) | 3.4 (2.6–8.8) | 2.8 (2.5–3.2) | 1.9 (1.7–2.2) | 2.2 (2.0–2.5) | 14.0 (9.0–19.5) | 22.0 (10.3–27.5) |
| open it | 96.7 (96.6–96.9) | 5.4 (4.9–6.7) | 3.5 (2.8–4.0) | 19.0 (18.3–19.7) | 1.8 (1.7–3.1) | 102.4 (102.2–102.6) | 26.8 (22.3–28.0) |
| edit tab | 2.2 (2.0–2.3) | 7.6 (7.2–9.0) | 43.0 (42.7–43.5) | 5.1 (4.4–6.8) | 4.9 (4.5–5.5) | 57.0 (56.1–72.1) | 13.0 (8.0–14.2) |
| focus title | 2.8 (2.5–3.2) | 8.3 (7.4–9.9) | 11.2 (11.0–11.9) | 5.7 (5.1–8.1) | 5.7 (5.2–6.3) | 8.2 (2.0–9.2) | 13.7 (8.2–14.6) |
| title cleared | 2.1 (1.2–3.4) | 8.0 (6.3–9.2) | 10.5 (10.0–11.6) | 5.5 (4.1–8.5) | 5.8 (4.1–6.9) | 7.9 (1.2–9.2) | 12.9 (7.1–14.1) |
| title typed | 3.0 (1.4–4.3) | 2.9 (2.6–17.9) | 11.0 (10.4–12.7) | 5.9 (4.5–9.9) | 6.5 (5.0–8.0) | 20.4 (7.2–25.9) | 13.3 (7.6–14.6) |
| focus description | 42.9 (42.0–43.1) | 42.4 (42.1–43.2) | 2.4 (1.6–2.9) | 19.6 (17.7–31.1) | 2.3 (2.2–2.4) | 24.0 (7.9–24.3) | 2.2 (2.1–21.9) |
| description typed | 2.1 (1.5–2.5) | 3.4 (2.6–4.0) | 2.6 (2.5–3.2) | 17.3 (4.6–19.0) | 2.1 (1.9–2.3) | 23.3 (7.9–25.3) | 2.3 (1.1–5.1) |
| save | 2.2 (2.1–18.9) | 2.2 (2.1–2.5) | 2.1 (2.0–2.5) | 30.3 (17.8–32.2) | 2.2 (2.1–2.4) | 23.9 (7.7–24.5) | 2.3 (2.0–18.2) |
| theme | 13.3 (7.1–17.6) | 13.7 (12.9–14.9) | 2.6 (2.4–3.3) | 13.6 (0.5–16.0) | 11.7 (11.0–12.2) | 8.5 (3.4–9.2) | 3.2 (2.5–7.9) |
| settings | 8.5 (2.3–14.7) | 14.2 (13.3–15.7) | 3.1 (2.6–3.8) | 3.7 (0.5–15.0) | 12.6 (12.0–13.2) | 9.6 (4.7–25.4) | 3.9 (2.9–20.5) |
| japanese | 9.0 (2.9–15.5) | 14.7 (0.1–14.8) | 3.4 (3.0–4.7) | 4.7 (0.8–16.0) | 13.6 (12.4–14.0) | 9.9 (5.2–11.7) | 4.6 (3.6–8.8) |
| close settings | 9.0 (0.2–16.1) | 15.0 (14.0–16.6) | 4.0 (3.4–5.4) | 3.4 (1.0–15.6) | 14.8 (12.8–15.3) | 10.6 (5.8–12.4) | 32.0 (19.5–45.6) |
| close issue | 9.7 (0.7–25.8) | 15.3 (0.2–15.9) | — | 4.3 (1.3–15.9) | 15.6 (0.2–15.9) | 11.8 (9.5–29.5) | 4.1 (0.5–13.9) |
| new issue | 4.6 (1.1–10.1) | 14.5 (0.2–16.0) | — | 3.5 (0.0–16.0) | 0.5 (0.3–13.6) | 11.8 (7.0–14.4) | 4.7 (0.8–14.3) |

### Native, GPU: typing, every key's lag pooled over the runs, ms (p50 / p95 / max, n keys)

| step | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| search | 9.8 / 69.1 / 77.3 (84) | 5.1 / 24.8 / 25.7 (84) | 5.4 / 22.7 / 23.9 (84) | 8.6 / 19.9 / 21.0 (84) | 2.7 / 3.5 / 3.7 (84) | 13.4 / 20.1 / 21.6 (84) | 733.7 / 1166.6 / 1283.1 (84) |
| title typed | 1.9 / 2.5 / 4.3 (301) | 2.2 / 2.9 / 17.9 (301) | 2.5 / 11.0 / 14.7 (301) | 12.0 / 19.5 / 20.9 (301) | 1.9 / 2.5 / 8.0 (301) | 13.9 / 25.6 / 43.3 (301) | 17.3 / 26.3 / 33.5 (301) |
| description typed | 2.1 / 2.5 / 2.8 (126) | 2.7 / 3.7 / 15.1 (126) | 2.5 / 3.1 / 4.1 (126) | 10.3 / 19.7 / 20.8 (126) | 2.1 / 2.5 / 2.9 (126) | 15.5 / 29.5 / 44.4 (126) | 17.6 / 26.1 / 35.8 (126) |

### Native, GPU: session steps, settle ms (median (min–max))

| step | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| select row 0 | 46 (46–49) | 48 (48–50) | 43 (35–44) | — | 43 (43–44) | 21 (7–48) | 36 (29–42) |
| 2000 rows down | 6701 (6698–6709) | 6626 (6603–6639) | 6741 (6736–6747) | 6608 (6601–6612) | 6580 (6575–6585) | 6707 (6700–6718) | 6663 (6657–6672) |
| focus search | 42 (41–43) | 42 (42–42) | 12 (4–14) | 34 (34–35) | 2 (2–3) | 18 (18–36) | 34 (34–35) |
| search | 1407 (1403–1409) | 884 (884–885) | 1383 (1382–1383) | 1382 (1382–1384) | 882 (882–1382) | 1191 (1186–1196) | 1293 (1221–1412) |
| first result | 2 (1–3) | 3 (3–9) | 67 (67–68) | 18 (18–18) | 2 (2–3) | 14 (9–20) | 75 (70–76) |
| open it | 97 (97–97) | 102 (101–103) | 100 (99–101) | 100 (99–101) | 99 (99–100) | 102 (102–103) | 107 (103–109) |
| edit tab | 67 (66–67) | 56 (55–58) | 75 (75–76) | 70 (69–72) | 70 (69–70) | 72 (66–73) | 78 (56–79) |
| focus title | 35 (35–36) | 40 (40–42) | 43 (43–44) | 38 (37–41) | 38 (37–39) | 41 (34–41) | 46 (40–47) |
| title cleared | 51 (49–52) | 40 (38–41) | 75 (74–77) | 38 (36–41) | 38 (36–39) | 25 (17–41) | 77 (72–79) |
| title typed | 3362 (3362–3363) | 3362 (3362–3363) | 3363 (3362–3363) | 3376 (3372–3381) | 3457 (3457–3457) | 3376 (3370–3381) | 3375 (3371–3378) |
| focus description | 43 (42–43) | 42 (42–43) | 2 (2–3) | 36 (34–47) | 2 (2–2) | 24 (8–24) | 35 (34–38) |
| description typed | 1457 (1457–1457) | 1363 (1362–1363) | 1363 (1362–1363) | 1454 (1451–1456) | 1457 (1457–1457) | 1462 (1462–1463) | 1375 (1370–1378) |
| save | 51 (50–51) | 77 (77–78) | 66 (66–67) | 77 (64–80) | 75 (75–76) | 72 (67–73) | 51 (50–72) |
| theme | 72 (66–79) | 78 (77–80) | 67 (67–68) | 67 (64–79) | 76 (76–77) | 73 (69–75) | 68 (67–72) |
| settings | 73 (67–79) | 79 (64–79) | 67 (67–69) | 69 (65–80) | 77 (76–78) | 74 (69–75) | 68 (53–73) |
| japanese | 73 (48–80) | 63 (62–79) | 68 (67–69) | 67 (65–80) | 79 (77–79) | 74 (70–76) | 53 (52–57) |
| close settings | 68 (65–74) | 79 (64–80) | 52 (52–54) | 68 (65–80) | 79 (64–80) | 75 (70–77) | 68 (49–78) |
| close issue | 52 (49–74) | 78 (64–80) | — | 67 (64–80) | 65 (64–78) | 76 (71–78) | 69 (65–78) |
| new issue | 244 (236–247) | 64 (63–65) | — | 84 (80–89) | 65 (62–78) | 255 (249–272) | 443 (435–456) |

### Native, GPU: frames (PageDown ×200 in the session; wheel run separately)

| | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| PageDown: frames | 405 (389–409) | 242 (238–245) | 216 (211–218) | 399 (399–400) | 214 (210–229) | 395 (394–395) | 211 (209–219) |
| PageDown: frame p95, ms | 16.3 (16.1–16.4) | 48.3 (48.3–48.7) | 32.3 (32.2–32.5) | 16.3 (16.3–16.4) | 33.2 (33.0–33.8) | 16.3 (16.2–16.5) | 48.3 (48.2–48.3) |
| PageDown: frame max, ms | 32.2 (16.3–32.5) | 48.8 (48.5–49.4) | 32.6 (32.3–32.8) | 32.5 (32.3–32.7) | 48.7 (48.4–48.8) | 32.4 (32.3–32.6) | 48.7 (48.3–48.8) |
| PageDown: frames > 50 ms | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) |
| runs (wheel) | 7 | 7 | 7 | 7 | 7 | 7 | 7 |
| wheel: frames | 124 (124–125) | 124 (122–124) | 125 (123–125) | 123 (123–125) | 41 (41–41) | 38 (38–38) | 86 (84–87) |
| wheel: frame p50, ms | 16.1 (16.1–16.2) | 16.2 (16.1–16.2) | 16.1 (16.1–16.2) | 16.2 (16.1–16.3) | 50.1 (49.9–50.3) | 50.1 (50.0–50.1) | 16.2 (16.1–16.3) |
| wheel: frame p95, ms | 16.2 (16.1–16.3) | 16.3 (16.2–16.3) | 16.3 (16.2–16.3) | 16.4 (16.2–16.5) | 50.8 (50.4–51.5) | 51.4 (50.6–64.9) | 32.4 (32.3–32.6) |
| wheel: frame max, ms | 16.3 (16.2–16.7) | 32.3 (32.2–32.5) | 16.4 (16.3–16.4) | 16.4 (16.3–17.0) | 51.1 (50.9–52.0) | 100.2 (99.6–100.9) | 48.4 (32.5–48.4) |
| wheel: input to frame, p95, ms | 15.2 (14.9–15.8) | 15.1 (14.7–15.8) | 14.9 (14.7–15.7) | 15.5 (14.8–15.9) | 10.9 (10.5–11.2) | 20.9 (7.3–27.9) | 17.2 (15.8–25.5) |
| wheel: CPU, ms | 179 (154–237) | 209 (170–229) | 379 (297–403) | 143 (125–178) | 89 (82–93) | 147 (125–154) | 364 (330–449) |

## Native, with the machine's NVIDIA drivers loaded

These are the first runs, made with the machine as configured: NVIDIA's user-space EGL vendor
and Vulkan driver installed with no NVIDIA card, and loaded by every app except Ljós, which
leaves them out of itself. Every other number in this file comes from the later runs with the same
driver environment for all. They are kept because they show what an app built with these
toolkits meets on such a machine. Users of hybrid-graphics laptops and of distributions that
install NVIDIA's packages by default can have this setup.

**These runs are not a clean comparison with the fair ones.** They were made at a much higher
load (load averages 6.6–90 without a GPU and 1.0–41 on the GPU, against 0.8–30 and 1.0–5.0
for the fair runs). Ljós's environment was the same in both sets, so its column is the control.
Between the two sets, its first frame moved by +47 ms without a GPU and +154 ms on the GPU, and
its list shown by +125 ms without a GPU and −1 ms on it. A difference of that size between the two sets says nothing about
drivers.

- **egui, Iced and gpui lose seconds to NVIDIA's Vulkan driver.** egui's and Iced's first frames
  are 3.0–4.5 s here (medians, both sets), against 76–741 ms in the fair runs. gpui's are about
  1 s against 187–319 ms. Single runs reached 13.6 s (Iced on the GPU). That is far beyond what
  load explains, and the cause was checked directly. In the GPU sandbox, egui and Iced with only
  NVIDIA's Vulkan driver left out (its EGL vendor still loaded) showed their list in 94–138 ms
  (3 runs each, `results/native-shown-gpu-nonvidia.json`), where as configured they took 2.9 s.
  These three start a Vulkan instance (wgpu for egui and Iced; gpui's own renderer), and the
  Vulkan loader loads every installed driver for it.
- **Qt Quick, Slint and Flutter start later too, by less, and here drivers and load are not
  separated.**
  Without a GPU they were 430–750 ms later than in the fair runs, against Ljós's 47 ms. On the GPU
  they were 167–225 ms later, against Ljós's 154 ms, which is about the same as the control.
- **Every app that loads NVIDIA's drivers holds more memory.** Memory depends far less on load,
  and Ljós's anon PSS did not move between the sets (+1 MiB, 0 MiB). The others' anon PSS after
  start was 6–9 MiB higher as configured (Flutter 17 MiB without a GPU). That is the price of the
  extra drivers in each process.
- **What it means for the comparison.** On a machine set up like this one, a Ljós app does not
  pay for NVIDIA's drivers. An egui, Iced or gpui app takes seconds unless the
  user or the app leaves NVIDIA's Vulkan driver out. Doing so is one environment variable
  (`VK_LOADER_DRIVERS_DISABLE=*nvidia*`), but none of the other toolkits sets it. Ljós sets it, and leaves
  NVIDIA's EGL vendor out, itself when no NVIDIA kernel driver is loaded and the user has not chosen
  drivers (`crates/ljos_shell/src/drivers.rs`).

### Native, as configured (NVIDIA's drivers loaded by all but Ljós): startup (median (min–max))

| | ljos | qtquick | slint | egui | iced | gpui-x11 | flutter |
|---|---|---|---|---|---|---|---|
| llvmpipe: runs (session) | 7 | 7 | 7 | 7 | 7 | 7 | 7 |
| llvmpipe: first frame, ms | 187 (95–309) | 1099 (723–1536) | 821 (546–1239) | 3480 (3276–4066) | 4490 (3383–5056) | 1064 (908–2349) | 798 (729–1296) |
| llvmpipe: anon PSS after start, MiB | 79 (72–81) | 149 (144–150) | 101 (69–101) | 92 (43–92) | 111 (110–111) | 99 (95–102) | 206 (197–210) |
| llvmpipe: PSS after start, MiB | 141 (130–143) | 289 (276–294) | 210 (151–215) | 212 (130–214) | 229 (227–230) | 223 (204–229) | 335 (327–341) |
| llvmpipe: list shown and still, ms (n = 5) | 704 (559–798) | 748 (631–1152) | 589 (566–1033) | 3501 (3338–3893) | 3977 (3340–4961) | 984 (909–1831) | 796 (605–1299) |
| gpu: runs (session) | 7 | 7 | 7 | 7 | 7 | 7 | 7 |
| gpu: first frame, ms | 248 (87–444) | 481 (289–1173) | 289 (145–865) | 3022 (2855–6233) | 3909 (2950–13571) | 953 (904–3435) | 444 (270–1501) |
| gpu: anon PSS after start, MiB | 91 (91–91) | 93 (93–94) | 48 (47–48) | 57 (56–58) | 34 (34–36) | 42 (42–43) | 89 (79–91) |
| gpu: PSS after start, MiB | 196 (165–200) | 221 (163–222) | 145 (93–147) | 145 (100–148) | 118 (81–120) | 141 (101–142) | 202 (163–207) |
| gpu: list shown and still, ms (n = 5) | 564 (544–630) | 294 (247–309) | 128 (104–266) | 2928 (2872–3025) | 2931 (2911–3457) | 888 (864–1366) | 233 (220–381) |

## Web

### Web, chromium 159.0.8154.6: startup, memory, idle (median (min–max))

| | ljos-web | solid | declare | yew | sycamore | dioxus | leptos |
|---|---|---|---|---|---|---|---|
| runs | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| first contentful paint, ms | 276 (244–452) | 76 (64–88) | 184 (172–256) | 72 (60–96) | 76 (64–84) | 92 (76–140) | 64 (56–92) |
| first answering frame, ms | 470 (303–787) | 153 (132–190) | 349 (334–463) | 185 (162–216) | 188 (183–213) | 221 (200–326) | 153 (129–185) |
| startup transfer (gzip, fixture included), KiB | 828 (828–828) | 658 (658–658) | 815 (815–815) | 835 (835–835) | 835 (835–835) | 962 (962–962) | 868 (868–868) |
| idle CPU, whole browser, % | 3.23 (2.99–4.22) | 0.75 (0.62–0.99) | 4.48 (3.72–4.98) | 0.37 (0.37–0.50) | 0.62 (0.50–1.24) | 0.62 (0.37–0.74) | 0.37 (0.25–0.62) |
| PSS after session, whole browser, MiB | 294 (283–353) | 254 (245–257) | 396 (386–397) | 258 (213–259) | 217 (91–251) | 257 (207–262) | 257 (247–261) |
| PageDown: frame p95, ms | 16.8 (16.8–33.4) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) | 16.7 (16.7–16.8) |
| PageDown: frames > 50 ms | 0 (0–14) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) | 0 (0–0) |
| wheel: frame p95, ms | 16.8 (16.7–16.8) | 33.4 (33.3–33.4) | 16.7 (16.7–16.8) | 33.4 (33.3–33.4) | 33.4 (33.4–33.4) | 33.4 (33.4–33.4) | 33.4 (33.3–33.4) |
| wheel: frame max, ms | 16.8 (16.8–16.8) | 33.4 (33.4–33.4) | 16.8 (16.8–16.8) | 33.4 (33.4–33.4) | 33.4 (33.4–33.4) | 33.4 (33.4–50.0) | 33.4 (33.4–33.4) |
| wheel: px per notch | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) |
| a11y rows exposed | 17 (17–17) | 61 (61–61) | 23 (23–23) | 76 (76–76) | 76 (76–76) | 59 (59–59) | 64 (64–64) |
| page errors | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

### Web, chromium: session steps, lag ms (median (min–max))

| step | ljos-web | solid | declare | yew | sycamore | dioxus | leptos |
|---|---|---|---|---|---|---|---|
| select row 0 | 19.7 (16.9–26.7) | 9.9 (7.5–12.2) | 17.0 (14.8–19.2) | 11.8 (8.9–14.3) | 12.0 (5.9–16.5) | 13.1 (6.3–15.6) | 6.9 (5.4–12.8) |
| 2000 rows down | 13.3 (10.6–17.7) | 15.0 (10.5–16.8) | 12.0 (8.8–16.8) | 15.5 (3.4–17.1) | 4.2 (3.4–11.2) | 4.6 (2.8–8.7) | 9.8 (2.1–12.3) |
| focus search | 10.5 (4.1–15.9) | — | 9.3 (8.2–10.9) | — | — | — | — |
| search | 73.5 (62.8–109.9) | 14.0 (7.6–17.7) | 39.7 (37.8–52.3) | 11.6 (8.9–34.8) | 13.3 (10.9–14.1) | 11.0 (5.9–15.0) | 11.1 (8.5–15.8) |
| first result | 3.9 (1.3–16.4) | 6.3 (1.9–16.2) | 12.1 (5.8–16.6) | 9.8 (4.6–20.9) | 12.7 (7.9–16.5) | 6.0 (4.1–12.1) | 10.8 (6.3–16.7) |
| open it | — | — | 6.4 (1.3–8.9) | — | — | 12.9 (6.0–14.8) | 9.3 (2.3–16.8) |
| edit tab | 14.4 (10.5–16.7) | 5.9 (3.9–11.9) | 13.0 (10.1–13.4) | 13.8 (4.3–15.1) | 12.4 (4.6–15.6) | 8.9 (5.5–9.7) | 13.1 (5.9–14.2) |
| focus title | 5.1 (3.7–14.5) | — | 5.3 (4.6–13.4) | — | — | — | — |
| title cleared | 6.7 (2.3–16.1) | 6.9 (2.7–15.7) | 11.1 (3.1–11.8) | 5.3 (2.2–16.7) | 5.9 (2.8–13.9) | 9.3 (4.6–16.5) | 14.1 (4.8–15.7) |
| title typed | 9.8 (4.3–16.3) | 11.7 (3.2–15.5) | 7.0 (5.7–16.2) | 12.8 (4.8–16.7) | 7.6 (1.2–15.1) | 6.0 (3.5–13.0) | 8.1 (1.3–11.6) |
| focus description | 7.7 (5.1–15.3) | — | 9.8 (4.2–12.9) | — | — | — | — |
| description typed | 12.8 (9.7–15.9) | 7.8 (2.3–14.0) | 16.7 (5.1–17.3) | 12.1 (2.1–16.7) | 5.9 (1.6–15.6) | 8.1 (4.7–15.7) | 12.4 (4.0–16.7) |
| save | 54.4 (47.8–75.2) | 15.2 (15.1–15.5) | 23.8 (18.5–30.5) | 6.0 (5.3–14.9) | 14.8 (13.1–24.6) | 8.1 (6.8–17.0) | 9.5 (6.9–15.0) |
| theme | 26.7 (22.1–33.0) | 7.3 (2.1–15.9) | 20.3 (15.8–27.7) | 10.5 (5.2–14.9) | 7.2 (4.4–15.4) | 9.8 (5.8–15.7) | 10.2 (2.7–13.8) |
| settings | 9.5 (6.7–20.3) | 10.7 (5.2–14.5) | 15.8 (12.8–20.1) | 10.0 (6.6–15.8) | 14.1 (12.5–15.1) | 8.2 (4.2–17.5) | 7.7 (4.8–12.4) |
| japanese | 30.7 (19.4–50.2) | 17.9 (9.8–19.1) | 51.8 (0.4–74.6) | 22.7 (15.4–33.1) | 37.3 (34.7–45.9) | 52.6 (28.7–82.1) | 17.2 (11.4–25.4) |
| close settings | 12.5 (6.0–15.8) | 172.3 (162.3–177.6) | — | 6.3 (4.4–16.2) | 6.5 (4.6–10.8) | 13.0 (6.3–15.5) | 9.4 (3.2–16.7) |
| close issue | 54.9 (44.2–75.9) | 13.2 (9.8–16.3) | 7.8 (3.5–14.7) | 9.6 (7.5–11.3) | 19.7 (18.5–23.1) | 11.7 (8.7–16.2) | 9.3 (7.9–14.2) |
| new issue | 63.7 (52.3–95.0) | 14.5 (11.5–18.4) | 9.6 (2.3–14.9) | 14.1 (8.1–15.4) | 18.9 (16.4–22.7) | 14.0 (10.5–16.4) | 14.1 (12.0–16.3) |

A typed step's web lag is its first key's; the web session does not time every key.

### Web, firefox 159.0: startup, memory, idle (median (min–max))

| | ljos-web | solid | declare | yew | sycamore | dioxus | leptos |
|---|---|---|---|---|---|---|---|
| runs | 5 | 5 | 5 | 5 | 5 | 5 | 5 |
| first contentful paint, ms | 407 (384–537) | 262 (188–326) | 301 (283–1142) | 181 (156–200) | 248 (162–278) | 333 (206–650) | 139 (132–181) |
| first answering frame, ms | 775 (748–911) | 389 (308–457) | 555 (491–2449) | 273 (240–299) | 374 (273–425) | 560 (289–978) | 227 (204–261) |
| startup transfer (gzip, fixture included), KiB | 827 (827–827) | 658 (658–658) | 815 (815–815) | 835 (835–835) | 835 (835–835) | 974 (974–974) | 868 (868–868) |
| idle CPU, whole browser, % | 3.35 (3.23–3.48) | 0.50 (0.37–0.74) | 0.37 (0.37–0.62) | 0.37 (0.37–0.62) | 0.50 (0.25–0.98) | 0.62 (0.37–1.11) | 0.50 (0.25–0.62) |
| PSS after session, whole browser, MiB | 635 (635–639) | 516 (320–519) | 548 (547–573) | 527 (522–528) | 533 (305–545) | 407 (269–544) | 541 (512–547) |
| PageDown: frame p95, ms | 83.5 (83.4–99.6) | 17.1 (17.1–17.1) | 17.1 (17.1–50.7) | 17.1 (17.1–17.1) | 17.1 (17.1–17.4) | 17.3 (17.1–17.4) | 17.1 (17.1–17.1) |
| PageDown: frames > 50 ms | 196 (175–203) | 0 (0–0) | 0 (0–51) | 0 (0–0) | 0 (0–1) | 0 (0–1) | 0 (0–0) |
| wheel: frame p95, ms | 17.1 (17.1–17.1) | 17.1 (17.1–17.3) | 17.1 (17.1–17.1) | 17.1 (17.1–17.3) | 17.1 (17.1–17.3) | 17.1 (17.1–50.2) | 17.1 (17.1–17.1) |
| wheel: frame max, ms | 17.2 (17.1–17.3) | 17.6 (17.1–17.6) | 17.1 (17.1–17.2) | 17.3 (17.1–17.5) | 17.5 (17.1–50.6) | 17.3 (17.2–122.0) | 17.2 (17.1–17.2) |
| wheel: px per notch | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) | 100 (100–100) |
| a11y rows exposed | 17 (17–17) | 61 (61–61) | 24 (24–24) | 76 (76–76) | 76 (76–76) | 59 (59–59) | 64 (64–64) |
| page errors | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

### Web, firefox: session steps, lag ms (median (min–max))

| step | ljos-web | solid | declare | yew | sycamore | dioxus | leptos |
|---|---|---|---|---|---|---|---|
| select row 0 | 16.0 (15.0–27.0) | 15.0 (14.0–22.0) | 0.0 (0.0–61.0) | 14.0 (11.0–16.0) | 10.0 (9.0–16.0) | 13.0 (8.0–44.0) | 9.0 (7.0–15.0) |
| 2000 rows down | 13.0 (10.0–20.0) | 14.0 (5.0–14.0) | 11.0 (10.0–17.0) | 15.0 (4.0–17.0) | 3.0 (2.0–5.0) | 11.0 (3.0–16.0) | 3.0 (0.0–15.0) |
| focus search | 15.0 (14.0–56.0) | — | 13.0 (0.0–15.0) | — | — | — | — |
| search | 133.0 (115.0–161.0) | 22.0 (19.0–31.0) | 63.0 (53.0–64.0) | 10.0 (8.0–10.0) | 21.0 (16.0–23.0) | 14.0 (11.0–17.0) | 10.0 (8.0–12.0) |
| first result | 38.0 (1.0–47.0) | 4.0 (3.0–10.0) | 12.0 (10.0–13.0) | 15.0 (11.0–16.0) | 16.0 (13.0–22.0) | 17.0 (9.0–20.0) | 15.0 (7.0–19.0) |
| open it | — | — | 10.0 (7.0–11.0) | — | — | 2.0 (1.0–12.0) | 5.0 (3.0–7.0) |
| edit tab | 15.0 (10.0–215.0) | 5.0 (4.0–8.0) | 0.0 (0.0–35.0) | 4.0 (3.0–7.0) | 6.0 (4.0–7.0) | 16.0 (9.0–24.0) | 5.0 (5.0–6.0) |
| focus title | 16.0 (15.0–16.0) | — | 13.0 (0.0–17.0) | — | — | — | — |
| title cleared | 3.0 (2.0–4.0) | 3.0 (3.0–5.0) | 3.0 (0.0–3.0) | 3.0 (2.0–6.0) | 2.0 (2.0–3.0) | 6.0 (5.0–27.0) | 4.0 (3.0–6.0) |
| title typed | 2.0 (2.0–6.0) | 2.0 (2.0–6.0) | 3.0 (3.0–7.0) | 2.0 (1.0–5.0) | 2.0 (1.0–3.0) | 6.0 (5.0–6.0) | 2.0 (1.0–2.0) |
| focus description | 15.0 (14.0–16.0) | — | 16.0 (16.0–16.0) | — | — | — | — |
| description typed | 3.0 (1.0–4.0) | 1.0 (0.0–2.0) | 2.0 (2.0–4.0) | 2.0 (2.0–5.0) | 2.0 (1.0–5.0) | 4.0 (3.0–5.0) | 2.0 (1.0–4.0) |
| save | 0.0 (0.0–96.0) | 26.0 (17.0–72.0) | 21.0 (19.0–23.0) | 5.0 (4.0–7.0) | 19.0 (17.0–39.0) | 15.0 (9.0–16.0) | 8.0 (6.0–8.0) |
| theme | 30.0 (0.0–39.0) | 3.0 (2.0–13.0) | 0.0 (0.0–34.0) | 3.0 (1.0–3.0) | 3.0 (2.0–16.0) | 6.0 (3.0–11.0) | 3.0 (2.0–3.0) |
| settings | 0.0 (0.0–14.0) | 6.0 (4.0–44.0) | 16.0 (0.0–20.0) | 7.0 (6.0–8.0) | 8.0 (5.0–17.0) | 14.0 (8.0–46.0) | 6.0 (4.0–6.0) |
| japanese | 31.0 (23.0–41.0) | 7.0 (4.0–8.0) | 38.0 (0.0–42.0) | 6.0 (4.0–8.0) | 31.0 (20.0–55.0) | 7.0 (4.0–11.0) | 5.0 (4.0–6.0) |
| close settings | 0.0 (0.0–15.0) | 153.0 (151.0–169.0) | — | 6.0 (4.0–8.0) | 7.0 (5.0–26.0) | 7.0 (6.0–19.0) | 5.0 (4.0–5.0) |
| close issue | 102.0 (0.0–128.0) | 17.0 (15.0–26.0) | 0.0 (0.0–15.0) | 7.0 (6.0–9.0) | 22.0 (20.0–34.0) | 11.0 (8.0–22.0) | 9.0 (8.0–10.0) |
| new issue | 0.0 (0.0–0.0) | 21.0 (16.0–31.0) | 0.0 (0.0–15.0) | 10.0 (9.0–14.0) | 27.0 (19.0–37.0) | 21.0 (15.0–28.0) | 16.0 (11.0–17.0) |

A typed step's web lag is its first key's; the web session does not time every key.

### Reading the web tables

- **Startup.** ljos-web is the slowest to its first contentful paint and first answering frame in both browsers:
  Chromium 276 ms and 470 ms, Firefox 407 ms and 775 ms. The fastest are Leptos, Yew, Solid and
  Sycamore, at 64–76 ms to first paint in Chromium. ljos-web compiles nothing at start: `qmlc`
  compiles each QML file to a Solid component at build time, and this build uses no wasm
  (`ljos-web/NOTES.md`). So the time is its runtime's JavaScript (627 KB, 214 KB gzip) loading and
  building the first view; where it goes is not established here.
- **Idle.** ljos-web uses about 3.3 % of a CPU while idle in both browsers (Chromium 3.23 %, Firefox
  3.35 %), against 0.37–0.75 % for the rest except Declare. Something in ljos-web keeps running when
  nothing happens; it is not identified here. Declare idles at 4.48 % in Chromium but 0.37 % in
  Firefox; the cause is not identified either.
- **Memory** is the whole browser's, so the browser's own share is in every column. Firefox's
  process tree is about twice Chromium's for the same page. ljos-web is highest in Firefox (635 MiB);
  Declare is highest in Chromium (396 MiB).
- **PageDown in Firefox.** ljos-web drops frames while scrolling 2000 rows by PageDown in Firefox:
  frame p95 83.5 ms with a median of 196 frames over 50 ms per run, where every other framework
  holds about 17 ms. In Chromium it holds 16.8 ms like the rest (one run of five had 14 long frames).
  This is ljos-web's worst result here.
- **The wheel.** Every page scrolls 100 px per notch. In Chromium, ljos-web and Declare draw a frame
  every 16.8 ms while the wheel scrolls, the others every 33.4 ms: Chromium's own wheel scrolling,
  not jank. In Firefox all hold about 17.1 ms.
- **Search.** ljos-web filters the 10 000 records in script on every key, like Ljós natively, and
  its first key is answered in 73.5 ms in Chromium and 133 ms in Firefox, against 10–22 ms for
  Yew, Sycamore, Dioxus, Leptos and Solid. Declare is between, at 39.7 ms and 63 ms.
- **Other slow steps.** ljos-web takes 54.4 ms to save an edit, 54.9 ms to close an issue and 63.7 ms
  to create one in Chromium, where the rest take 6–24 ms.
- **Accessibility.** The "a11y rows exposed" row counts the list rows that the browser's
  accessibility tree exposes. ljos-web exposes 17, Declare 23–24, Dioxus 59, Solid 61, Leptos 64, Yew
  and Sycamore 76. A virtualised list exposes only the rows it has made, so the count reflects how
  many rows each keeps in the document as much as how it labels them. It is not a screen-reader test.

### Web steps whose numbers do not compare

- **Solid's "close settings"** (172.3 ms Chromium, 153 ms Firefox) is not slow. Solid fades the
  dialog out over 150 ms with the Web Animations API before it closes it
  (`solid/src/SettingsDialog.tsx:19–22`). An animation is not a DOM change, so the lag counts the
  fade as waiting.
- **Declare's "close settings"** is `—`: the click changed nothing. Declare draws its dialog's
  Close button partly outside the dialog (about x 860–946, y 521–561 at 1280×800, after the switch
  to Japanese), and the SPEC's click at (820, 548) lands on the dialog's own background. The
  dialog stays open, so **Declare's later steps ("close issue", "new issue") ran with the settings
  dialog still up**, and their numbers do not compare. The picture is from
  `harness/web/probe-declare.mjs`.
- **Firefox's 0.0 ms lags** (ljos-web "save", "settings", "close settings", "new issue"; Declare "theme",
  "close issue", "new issue") are artefacts. A change stamped in the same millisecond as its input
  cannot be the painted answer. Firefox's timestamps here are whole milliseconds, and its frames may
  run straight after an input, so a small change made at once (a pressed state, say) can be taken
  for the answer. The cause is not established. Read the Chromium column for those steps.
- **`—`** in a session row means no DOM change followed the input: a step that changes only CSS
  state (a focus ring) or a click that did nothing.
- **A typed step's web lag is its first key's.** The web session does not time every key, so there
  is no pooled per-key table for the web.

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
