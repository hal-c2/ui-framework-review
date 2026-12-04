// The open message: its body as the worker pass kept it (HTML, text, parts), the
// object URLs made from its parts, and the view's own switches (HTML or Plain,
// Load images). Opening parses nothing.
import { createEffect, createMemo, createRoot, createSignal } from "solid-js";
import type { Body } from "./mail.ts";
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
  body: Body;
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
    const urls: string[] = [];
    const url = (bytes: ArrayBuffer, type: string) => {
      const u = URL.createObjectURL(new Blob([bytes], { type }));
      urls.push(u);
      return u;
    };
    const body = app.body(msg);
    const cid = new Map<string, string>();
    const attachments: Part[] = [];
    for (const p of body.parts) {
      if (p.cid) cid.set(p.cid, url(p.bytes, p.type));
      if (p.attachment) {
        attachments.push({ name: p.name, type: p.type, size: p.bytes.byteLength, bytes: p.bytes, url: url(p.bytes, p.type) });
      }
    }
    setCurrent({ msg, body, attachments, cid });
    return () => {
      for (const u of urls) URL.revokeObjectURL(u);
    };
  });

  const frame = createMemo(() => {
    const c = current();
    if (!c?.body.hasHtml) return undefined;
    return frameDocument(c.body.html, c.cid, loadImages());
  });

  return { current, view, setView, loadImages, setLoadImages, frame };
});
