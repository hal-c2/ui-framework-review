// The open message, parsed in full: its HTML, text and attachments, the object URLs
// made from its parts, and the view's own switches (HTML or Plain, Load images).
import { createEffect, createMemo, createRoot, createSignal } from "solid-js";
import { isAttachment, type Parsed, parse } from "./mail.ts";
import { frameDocument } from "./sanitise.ts";
import type { Msg } from "./search.ts";
import { app } from "./state.ts";

export interface Part {
  name: string;
  type: string;
  size: number;
  bytes: ArrayBuffer;
  url: string;
}

export interface Open {
  msg: Msg;
  parsed: Parsed;
  attachments: Part[];
  cid: Map<string, string>;
}

export const opened = createRoot(() => {
  const [current, setCurrent] = createSignal<Open | null>(null);
  const [view, setView] = createSignal<"html" | "plain">("html");
  const [loadImages, setLoadImages] = createSignal(false);

  createEffect(app.shown, (msg) => {
    setView("html");
    setLoadImages(false);
    if (!msg) {
      setCurrent(null);
      return;
    }
    let live = true;
    const urls: string[] = [];
    const url = (bytes: ArrayBuffer, type: string) => {
      const u = URL.createObjectURL(new Blob([bytes], { type }));
      urls.push(u);
      return u;
    };
    parse(app.raw(msg)).then((parsed) => {
      if (!live) return;
      const cid = new Map<string, string>();
      const attachments: Part[] = [];
      for (const a of parsed.email.attachments) {
        const bytes = a.content as ArrayBuffer;
        if (a.contentId) cid.set(a.contentId.replace(/^<|>$/g, ""), url(bytes, a.mimeType));
        if (isAttachment(a)) {
          attachments.push({ name: a.filename ?? "", type: a.mimeType, size: bytes.byteLength, bytes, url: url(bytes, a.mimeType) });
        }
      }
      setCurrent({ msg, parsed, attachments, cid });
    });
    return () => {
      live = false;
      for (const u of urls) URL.revokeObjectURL(u);
    };
  });

  const frame = createMemo(() => {
    const c = current();
    if (!c?.parsed.hasHtml) return undefined;
    return frameDocument(c.parsed.email.html ?? "", c.cid, loadImages());
  });

  return { current, view, setView, loadImages, setLoadImages, frame };
});
