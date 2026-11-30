# Mail in Dioxus native (Blitz): partial

The `dioxus` entry's code, built with `--features native`; this directory holds only the launch command
(`apps.json`) and these notes. **Partial**: it builds, starts and runs the whole session, but in the
off-screen sandbox its window never shows anything but white, so there is no screenshot and no step that changes a frame.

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

## Means (what the code does here)

- The same MIME, search, i18n, virtualisation and icons as the web entry.
- HTML: Blitz has no iframe, so the sanitised message goes into the page (`dangerous_inner_html` in a
  `.sheet.native` div) rather than a `srcdoc` iframe.
  - The ammonia output has no scripts, and Blitz runs no JavaScript in any case.
  - The message's `<style>` is not scoped, so its rules can reach the app's own elements.
  - Tables, inline CSS, background colours, RTL and cid: (data URLs) are within what Blitz claims to render.
  - Web fonts: none, since there is no CSP and no network font loader.
  - None of this could be seen, because of the white window.
- Focus goes through `onmounted` handles, as `document::eval` does nothing here.

## Missing from SPEC

Everything visible: no screenshot, no frame-changing step, no dark theme check.

## DECISIONs

- DECISION: blitz-dom 0.2.4 is the newest stable release (dioxus-native 0.7.10 pins it). The 0.3 betas need the
  0.8 alphas of Dioxus, which the brief's "current release" excludes.
- DECISION: time-boxed, per the brief. The entry is kept as partial, with the symptoms above.
- DECISION: the message HTML is inlined, not in an iframe, since Blitz has none.
- DECISION: no source of its own: the `dioxus` entry's code; excerpts.json points at `dioxus/…` and code.json at `../dioxus/…`.
- DECISION: the shared stylesheet now fills the window and the window has a 924 × 480 minimum, as for the other Dioxus renderers. Blitz sends no resize event, so the list keeps the height it last measured on a scroll; nothing of this can be seen while the window stays white, so there are no fill pictures for this entry.
