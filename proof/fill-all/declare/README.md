# Declare (DOM) mail fills its window

Pictures for the change that lets the `declare` mail app grow and shrink with its
window, as the Ljós entry does (`proof/ljos-fill/`). Not published: `bin/site.py`
copies only `screenshots/<entry>/`. Taken off-screen in headless Chromium (Playwright, 1x).

- `<shot>-1024x700-<light|dark>.png`, `<shot>-1920x1200-<light|dark>.png`: the first
  conversation open (`inbox`), the Settings dialog (`settings`) and the reply composer
  (`composer`, icon-only toolbar at 1024).
- `composer-cc-1024x700-<light|dark>.png`: the composer with Cc shown at 1024: a pane
  under 560 has no room for Cc beside To, so Cc takes its own full-width row above the
  buttons and the message ends above it.
- `inbox-1280x800-before-light.png`, `inbox-1280x800-after-light.png`: the measured size,
  before and after the change.

The text noise is anti-aliasing in the sandboxed HTML frame. The `composer` difference is the
labels of Cc, Discard and Save draft drawn 1 px lower; their boxes, and every other element,
are where they were. The change does not touch those buttons, the shift lands in one theme or the
other from run to run (in an earlier run of the default plan it was `composer-error-light`, with the
dark one identical), and `declare-canvas`, the same `mail.declare` on the canvas renderer, is
identical in every shot: it is the DOM build's button-label placement racing the page settling,
not geometry.

At 1280 x 800, each shot against the build before the change, taken with the same
steps. `IDENTICAL` is pixel for pixel; `NOISE max n` differs by at most n of 255
levels on any channel (up to 8 counts as noise):

| shot | 1280 x 800, before vs after |
|---|---|
| `composer-dark` | DIFF max 208, 692 px over 8 in (1066, 125, 1248, 773) |
| `composer-light` | NOISE max 2 |
| `inbox-dark` | NOISE max 3 |
| `inbox-light` | NOISE max 1 |
| `settings-dark` | NOISE max 2 |
| `settings-light` | IDENTICAL |
