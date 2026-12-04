// The page's side of the DOMIsland that shows HTML mail (Declare's embedding guide: the page
// that booted the app mounts what it wants into the island's element). It puts a sandboxed
// iframe there, with no allow-scripts, and follows the two values the island provides:
// `doc`, the sanitised document, and `label`, the frame's accessible name. On the canvas
// renderer it also follows `covered`: the island is an overlay above the whole canvas
// (guide/24-renderers.md), so it would sit on top of a Dialog or Menu drawn over it; the
// page hides it while one is shown. The DOM renderer stacks the island under them itself.

/** Set per build by build.sh (esbuild --define): true for `--render=canvas`. */
declare const CANVAS: boolean;

type Island = HTMLElement & { __declareIsland?: { watchProvided(name: string, cb: (v: unknown) => void): void } };

function attach(el: Island) {
  if (el.querySelector("iframe")) return;
  const frame = document.createElement("iframe");
  frame.setAttribute("sandbox", "allow-popups allow-popups-to-escape-sandbox");
  frame.setAttribute("title", "Message body");
  frame.style.cssText = "border:0;width:100%;height:100%;display:block;background:#fff";
  el.append(frame);
  el.__declareIsland?.watchProvided("doc", (v) => {
    frame.srcdoc = typeof v === "string" ? v : "";
  });
  el.__declareIsland?.watchProvided("label", (v) => {
    frame.setAttribute("title", String(v ?? ""));
  });
  // The renderer sets the island's `display` every frame; `visibility` is the page's own.
  if (CANVAS) {
    el.__declareIsland?.watchProvided("covered", (v) => {
      el.style.visibility = v ? "hidden" : "";
    });
  }
}

// The island's element exists once the app's first frame is drawn; wait for it, then stop
// watching the page.
const find = () => document.querySelector<Island>('[data-declare-slot="mail"]');
const now = find();
if (now) attach(now);
else {
  const seen = new MutationObserver(() => {
    const box = find();
    if (box) {
      seen.disconnect();
      attach(box);
    }
  });
  seen.observe(document.documentElement, { childList: true, subtree: true });
}
