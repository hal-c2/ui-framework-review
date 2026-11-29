// SPEC §7 for the modal layers: a native <dialog> opened with showModal() (scrim,
// inert page, Escape, focus in and back for free), moved with WAAPI. Reduced motion
// keeps the fade and drops the scale.
import { createEffect } from "solid-js";
import { app } from "./state.ts";

const DURATION = 150;

export function modal(dialog: () => HTMLDialogElement, open: () => boolean) {
  const frames = () =>
    app.reduce()
      ? [{ opacity: 0 }, { opacity: 1 }]
      : [{ opacity: 0, transform: "scale(0.96)" }, { opacity: 1, transform: "scale(1)" }];
  const scrim = [{ opacity: 0 }, { opacity: 1 }];
  createEffect(open, (isOpen) => {
    const dlg = dialog();
    if (isOpen && !dlg.open) {
      dlg.showModal();
      dlg.animate(frames(), { duration: DURATION, easing: "ease-out" });
      dlg.animate(scrim, { duration: DURATION, pseudoElement: "::backdrop" });
    } else if (!isOpen && dlg.open) {
      const a = dlg.animate(frames().reverse(), { duration: DURATION, easing: "ease-in", fill: "forwards" });
      const b = dlg.animate([...scrim].reverse(), { duration: DURATION, pseudoElement: "::backdrop", fill: "forwards" });
      const done = () => {
        dlg.close();
        a.cancel();
        b.cancel();
      };
      a.finished.then(done, done);
    }
  });
}
