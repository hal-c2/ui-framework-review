# gpui mail fills its window

Pictures for the change that lets the `gpui` mail app grow and shrink with its
window, as the Ljós entry does (`proof/ljos-fill/`). Not published: `bin/site.py`
copies only `screenshots/<entry>/`. Taken off-screen in a headless sway sandbox (llvmpipe, 1x) with `harness/shots`, as an X11 client of its XWayland (`harness/native/x11.sh`).

- `<shot>-1024x700-<light|dark>.png`, `<shot>-1920x1200-<light|dark>.png`: the first
  conversation open (`inbox`), the Settings dialog (`settings`) and the reply composer
  (`composer`, icon-only toolbar at 1024).
- `inbox-1280x800-before-light.png`, `inbox-1280x800-after-light.png`: the measured size,
  before and after the change.

`render` reads `window.viewport_size()` each frame: the list keeps 480 and gives way to 360 below 1280 wide, the message pane takes the rest, Settings sits on the sidebar's bottom, and the list's virtual rows take the list's width and height. The 1024 and 1920 shots are driven from the keyboard (`Tab Tab Return` for the theme, then the list, Settings and `r` for the composer): after sway resizes the X11 window, XWayland stops delivering gpui's button presses, while hover and keys still arrive. The build before the fill loses them the same way. Every 1280 shot is pixel for pixel the same.

At 1280 x 800, each shot against the build before the change, taken with the same
steps. `IDENTICAL` is pixel for pixel; `NOISE max n` differs by at most n of 255
levels on any channel (up to 8 counts as noise):

| shot | 1280 x 800, before vs after |
|---|---|
| `composer-error-dark` | IDENTICAL |
| `composer-error-light` | IDENTICAL |
| `hostile-dark` | IDENTICAL |
| `hostile-light` | IDENTICAL |
| `inbox-dark` | IDENTICAL |
| `inbox-light` | IDENTICAL |
| `newsletter-dark` | IDENTICAL |
| `newsletter-images-dark` | IDENTICAL |
| `newsletter-images-light` | IDENTICAL |
| `newsletter-light` | IDENTICAL |
| `settings-ja-dark` | IDENTICAL |
| `settings-ja-light` | IDENTICAL |
| `survey-dark` | IDENTICAL |
| `survey-light` | IDENTICAL |
