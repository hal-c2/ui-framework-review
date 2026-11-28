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
