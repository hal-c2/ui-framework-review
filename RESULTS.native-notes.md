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
