// HTML mail for the sandboxed frame: DOMPurify first, then the images. `cid:` images
// come from the message's own parts; remote ones stay blocked (an empty box of their
// declared size) until Load images, which rewrites them to the store's image proxy.
import DOMPurify from "dompurify";

const REMOTE = /^https?:\/\/localhost:8737\/remote\/(.+)$/;

interface Pass {
  cid: Map<string, string>;
  load: boolean;
  blocked: number;
}
let pass: Pass | undefined;

function placeholder(img: Element): string {
  const w = Number(img.getAttribute("width")) || 32;
  const h = Number(img.getAttribute("height")) || 32;
  return `data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}"/>`)}`;
}

DOMPurify.addHook("afterSanitizeAttributes", (node) => {
  if (!pass) return;
  if (node.nodeName === "A" && node.hasAttribute("href")) {
    // a link opens a new tab, only on a click (the frame runs no script)
    node.setAttribute("target", "_blank");
    node.setAttribute("rel", "noopener noreferrer");
  }
  const style = node.getAttribute("style");
  if (style && /url\s*\(/i.test(style)) node.setAttribute("style", style.replace(/url\s*\([^)]*\)/gi, "none"));
  if (node.nodeName !== "IMG") return;
  const src = node.getAttribute("src") ?? "";
  if (src.toLowerCase().startsWith("cid:")) {
    const url = pass.cid.get(src.slice(4).replace(/^<|>$/g, ""));
    if (url) node.setAttribute("src", url);
    else node.removeAttribute("src");
    return;
  }
  if (src.startsWith("data:")) return;
  const remote = REMOTE.exec(src);
  if (pass.load && remote) {
    node.setAttribute("src", new URL(`store/remote/${remote[1]}`, document.baseURI).href);
    return;
  }
  pass.blocked++;
  node.setAttribute("src", placeholder(node));
  node.setAttribute("data-blocked", "");
  node.removeAttribute("srcset");
});

const FRAME_CSS = `img[data-blocked]{outline:1px dashed #b8bec8;outline-offset:-1px;background:#f3f4f6}`;

/** The sanitised document for `srcdoc`, and how many remote images it still blocks. */
export function frameDocument(html: string, cid: Map<string, string>, load: boolean) {
  pass = { cid, load, blocked: 0 };
  const doc = DOMPurify.sanitize(html, {
    WHOLE_DOCUMENT: true,
    FORBID_TAGS: ["form", "input", "button", "select", "textarea", "iframe", "frame", "object", "embed", "base", "meta", "link"],
    FORBID_ATTR: ["srcset", "action", "formaction"],
  });
  const blocked = pass.blocked;
  pass = undefined;
  // the frame's own policy too: nothing loads but its own parts and, after Load images, the proxy
  const images = load ? ` ${new URL("store/remote/", document.baseURI).href}` : "";
  const csp = `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; img-src data: blob:${images}">`;
  const head = `<meta charset="utf-8">${csp}<base target="_blank"><style>${FRAME_CSS}</style>`;
  return { doc: doc.replace(/<head>/i, `<head>${head}`), blocked };
}
