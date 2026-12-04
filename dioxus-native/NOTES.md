# Mail in Dioxus native (Blitz): partial

The `dioxus` entry's code, built with `--features native`; this directory holds only the launch command
(`apps.json`) and these notes. **Partial**: it builds, starts and runs the whole session. In round 3 its window
showed only white in the off-screen sandbox. In the re-measure lane (2026-12-04, below) it draws the app's
frame (sidebar, search field, list header with the count, reading pane toolbar) but no rows of the
conversation list. The steps that open, show or act on a row **could not be measured**. The theme, settings,
japanese and close settings steps use controls outside the list, and their outcomes are **unverified** (below).
None of the step numbers say anything about Blitz.

## Versions, licences

- dioxus-native 0.7.10 (MIT OR Apache-2.0).
- Blitz: blitz-dom 0.2.4 and blitz-shell 0.2.3 (MIT OR Apache-2.0); Stylo for CSS, Taffy for layout.
- Drawing and windowing: Vello 0.6.0 on wgpu 26.0.1, winit 0.30.13. Rust 1.98.1.
- mail-parser, mail-builder, ammonia and dioxus-i18n as the web entry; **one shared stylesheet, dioxus/assets/mail.css**.

## Build and run

```sh
# from dioxus/; [profile.blitz] = [profile.native] (opt 3, thin LTO, strip) in a directory of its own
CAPPED_MIN_FREE_G=90 $S/bin/capped mise exec -- bash -c 'export PATH="$HOME/.cargo/bin:$PATH"; rustc --version; exec "$@"' _ \
  env CARGO_TARGET_DIR=$S/fix-targets/review-3/dioxus-native cargo build --profile blitz --features native
MAIL_STORE=<store dir> MAIL_DRAFTS_DIR=<dir> $S/fix-targets/review-3/dioxus-native/blitz/mail-dioxus
```

The build took 1 min 56 s and the binary is 33 677 208 B. `apps.json` names it `{target:dioxus-native}/blitz/mail-dioxus` (TARGETS=$S/fix-targets/review-3, apps.py).

## What happens (the exact error)

There is no error message.
- Round 2's crash, a panic at blitz-dom 0.2.4 `stylo.rs:78` "invalid key", is gone: static keys were
  removed from the rsx.
- The session on the large store (`$S/tmp/r3-L4.ZWVW/native/smoke/session/round-0/report.md`) runs to its end
  and reports Ok.
- Startup: first frame 4 375 ms, answering input at 4 444 ms, 540 MiB peak, settled PSS 533 MiB.
- Steps: 0 frames on every one.
- Idle: 0 % CPU, 2.3 wakeups/s.
- Driven: **92 % CPU**, so the app does handle the input and draws, but no drawn frame reaches the compositor
  with anything on it.
- The screenshot driver got seven blank white pictures in light, then stopped with "the theme toggle did not bring it to dark".
- On the small store, a 30 s probe gives the same white window. Its log has only Mesa's
  `MESA-EGL: warning: failed to get driver name for fd -1` and "you can probably enable DRI3".
- A thread dump of the idle process shows every thread parked in futex_wait or ep_poll: the event loop,
  32 llvmpipe threads, 32 tokio workers, async-io and the disk thread. So the process is idle, not deadlocked.

The likely cause is Vello's wgpu compute pipeline on the sandbox's software GL (llvmpipe through EGL without
DRI3), which gives a surface it can't present into. It is not that alone: the lead ran the same screenshot
driver in a sandbox given the machine's GPU render node (`LJOS_CUA_GPU=/dev/dri/renderD128`,
`harness/native/apps-like-gpu.json`, 2026-11-29 16:35), and the window was just as white (4 KB pictures). So the white window is not the software renderer's; why it stays white was
not chased further.

## Re-measure lane (2026-12-04): the frame draws, the list rows do not

Spot checks in the headless sway sandbox on software GL (sw-4), not the published numbers; each gives its
load (`cat /proc/loadavg`). No real compositor session was used: the brief allows only the off-screen
sandbox, never the user's screen, so nothing here was checked on a normal desktop. Evidence under
`$S/fix-targets/ufr-remeasure/rustnative/evidence/blitz/`: each directory has pictures at 5, 12 and 20 s, the
sway tree, the app's log and the load.

- **A stock Blitz example draws in the same sandbox.** Blitz's own `examples/inline.rs` (v0.2.0 tag) on the
  entry's released stack (dioxus 0.7.10 `native`, blitz-dom 0.2.4, Vello 0.6 on wgpu 26): `hello-sw/`, load 199.
- **Blitz main (56fe76f18, 0.3.0-beta.6, Dioxus 0.8 alphas):** the `counter` example with the CPU renderer
  (`--features cpu-softbuffer`) draws (`main-counter-cpu/`, load 142). `inline` and `counter` on the GPU
  renderer stop at start with `RequestAdapterError(NotFound …)`: the sandbox has no wgpu adapter for Vello's
  compute path on main (`main-inline/`, `main-counter-gpu/`). So the entry itself was not tried on main, which
  would also need the Dioxus 0.8 alphas.
- **The entry, as built from this branch** (large store `entry-sw/`, load 193; small store `entry-small/`,
  load 166): the window is no longer white. It draws the sidebar with its counts, the search field, the theme
  button, "6,099 conversations" and "Newest first", the reading pane's toolbar and "Select a conversation".
  The list below the header stays empty. Why round 3 saw only white was not found; it did not come back.
- **The session replay** (large store, `evidence/dioxus-native/sess-sw4/` beside `evidence/blitz/`, load 183, one run):
  every step ran its inputs. The steps on controls outside the list were not checked: no picture was taken,
  the theme step changed no frame, and settings, japanese and close settings each changed one or two frames
  whose content nobody saw. So whether the dark theme, the settings sheet or the Japanese strings appeared
  is unknown, and those steps' numbers are unverified, not measurements.
- **A cut-down repro fails the same way on Blitz 0.2** (`blitz-hello/src/bin/list*.rs` in the lane's folder, on the
  entry's stack):
  - `list-repro/` (load 163): the entry's own list CSS (`.list` absolute with `overflow-y: auto;
    overflow-x: hidden`, a `position: relative` sizer of the full height, rows `position: absolute` placed
    with `transform: translateY`) paints no rows. Rows placed with `top` instead, or in normal flow inside
    the same box, paint none either. With `overflow: visible` the rows paint, but all at y = 0: the
    `translateY` is not applied.
  - `list2-repro/` (load 93): plain rows in normal flow inside an `overflow-y: auto`, `overflow: hidden` or
    `overflow-y: scroll` box do paint, positioned absolutely or relatively, so overflow boxes as such work.
  - `list3-repro/` (load 107; again at 138, `list3-repro-2/`, the same pictures): six columns, each one rule
    away from a column list2 paints (20 rows instead of 8, `overflow-x: hidden`, a relative sizer with or
    without its height, no border or background, list.rs's column exactly). None of them paints a row.
    The result is the same on every run of a page (list2 again at load 126, `list2-repro-2/`), but which rule
    of the page decides it was not found.
- **Blitz main paints the repro's columns.** The same columns (list.rs's translateY list, its `overflow: visible`
  variant and its normal-flow column, and list3's six) built as a local example on Blitz main 56fe76f18 with
  the CPU renderer (`main-listcheck/`, load 114): every row of those columns is drawn, and `translateY` places
  each one. The entry itself was not run on main (above), so whether main draws its list is not known.

So the rows go missing on Blitz 0.2, where the repro's pages fail too: in some it paints nothing inside
`overflow` boxes, and it ignores `transform: translateY` on absolutely placed rows. The repro did not
identify which rule of a page causes it, and only the repro's columns, not the entry, were tried on main.
The entry writes its list the way the web and desktop renderers draw it, from one shared stylesheet, and no
rule could be named that a native-only change would avoid. Whether the steps can be measured on a newer
Blitz (0.3 with Dioxus 0.8) needs the entry run there.

## Means (what the code does here)

- The same MIME, search, i18n, virtualisation and icons as the web entry.
- HTML: Blitz has no iframe, so the sanitised message goes into the page (`dangerous_inner_html` in a
  `.sheet.native` div) rather than a `srcdoc` iframe.
  - The ammonia output has no scripts, and Blitz runs no JavaScript in any case.
  - The message's `<style>` is not scoped, so its rules can reach the app's own elements.
  - Tables, inline CSS, background colours, RTL and cid: (data URLs) are within what Blitz claims to render.
  - Web fonts: none, since there is no CSP and no network font loader.
  - None of this could be seen: a message opens from a list row, and the rows are not drawn (above).
- Focus goes through `onmounted` handles, as `document::eval` does nothing here.

## Missing from SPEC

Everything after the list: its rows are not drawn (above), so no message opens and the steps that need a
row cannot be measured. The steps on other controls (theme, settings, language) ran but are unverified, and
there are no screenshots or dark theme check. The frame around the list is drawn.

## DECISIONs

- DECISION: blitz-dom 0.2.4 is the newest stable release (dioxus-native 0.7.10 pins it). The 0.3 betas need the
  0.8 alphas of Dioxus, which the brief's "current release" excludes.
- DECISION: time-boxed, per the brief. The entry is kept as partial, with the symptoms above.
- DECISION (re-measure lane): the row steps are recorded as "could not be measured" and the steps on other
  controls as "unverified" until Blitz paints the list.
  A real compositor session was not used, as the brief allows only the off-screen sandbox.
- DECISION: the message HTML is inlined, not in an iframe, since Blitz has none.
- DECISION: no source of its own: the `dioxus` entry's code; excerpts.json points at `dioxus/…` and code.json at `../dioxus/…`.
- DECISION: the shared stylesheet now fills the window and the window has a 924 × 480 minimum, as for the other Dioxus renderers. Blitz sends no resize event, so the list keeps the height it last measured on a scroll; nothing of this can be seen while the list is not drawn, so there are no fill pictures for this entry.
