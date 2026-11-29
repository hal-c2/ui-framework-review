// The open conversation: header, the remote-images bar, earlier messages as one-line
// rows, the newest message's body (HTML in a sandboxed frame, or plain text), and the
// attachment strip with its image preview.
import { createSignal, For, Show } from "solid-js";
import { longDate, rowDate, size } from "./format.ts";
import { fileIcon, Icon } from "./Icon.tsx";
import { lang, t } from "./i18n.ts";
import { type Addr, parse } from "./mail.ts";
import { modal } from "./motion.ts";
import { opened, type Part } from "./opened.ts";
import type { Msg } from "./search.ts";
import { app } from "./state.ts";

const named = (a: Addr) => a.name || a.address;

/** Names until the line is full, then "+ n more". */
function Names(props: { list: Addr[] }) {
  const shown = () => {
    let width = 0;
    const out: string[] = [];
    for (const a of props.list) {
      width += named(a).length + 2;
      if (out.length && width > 64) break;
      out.push(named(a));
    }
    return out;
  };
  return (
    <>
      <For each={shown()}>{(n, i) => <>{i() ? ", " : ""}<bdi>{n}</bdi></>}</For>
      <Show when={props.list.length > shown().length}>
        {" "}<span class="more">{t("more", { n: props.list.length - shown().length })}</span>
      </Show>
    </>
  );
}

const URL_RE = /(https?:\/\/[^\s<>"]+)/g;

/** Plain text: wraps at the pane's width; quoted lines muted with a bar per level. */
export function PlainText(props: { text: string }) {
  const lines = () =>
    props.text.split("\n").map((line) => {
      const q = /^((?:>\s?)*)/.exec(line)![1];
      return { level: (q.match(/>/g) ?? []).length, text: line.slice(q.length) };
    });
  return (
    <div class="plain">
      <For each={lines()}>
        {(l) => (
          <div class="pline" dir="auto" data-level={l.level || undefined} style={{ "--level": l.level }}>
            <For each={l.text.split(URL_RE)}>
              {(piece, i) => (i() % 2 ? <a href={piece} target="_blank" rel="noopener noreferrer">{piece}</a> : piece)}
            </For>
          </div>
        )}
      </For>
    </div>
  );
}

function Earlier(props: { msg: Msg }) {
  const [open, setOpen] = createSignal(false);
  const [text, setText] = createSignal<string | null>(null);
  const toggle = () => {
    if (text() === null) parse(app.raw(props.msg)).then((p) => setText(p.text));
    setOpen(!open());
  };
  return (
    <div class="earlier">
      <button class="earlier-row" aria-expanded={open() ? "true" : "false"} onClick={toggle}>
        <bdi class="e-sender">{named(props.msg.from)}</bdi>
        <span class="e-date">{rowDate(props.msg.date, lang())}</span>
        <span class="e-snippet" dir="auto">{props.msg.snippet}</span>
      </button>
      <Show when={open() && text() !== null}>
        <div class="grow">
          <div><PlainText text={text()!} /></div>
        </div>
      </Show>
    </div>
  );
}

function Preview(props: { part: Part | null; onClose: () => void }) {
  let dlg!: HTMLDialogElement;
  modal(() => dlg, () => props.part !== null);
  return (
    <dialog
      ref={(e) => (dlg = e)}
      class="preview"
      aria-label={props.part ? `${t("attachment.preview")}: ${props.part.name}` : t("attachment.preview")}
      onCancel={(e) => {
        e.preventDefault();
        props.onClose();
      }}
      onClick={props.onClose}
    >
      <Show when={props.part}>{(p) => <img src={p().url} alt={p().name} />}</Show>
    </dialog>
  );
}

function Card(props: { part: Part; index: number; onPreview: (p: Part) => void }) {
  const image = () => props.part.type.startsWith("image/");
  const menu = `att-menu-${props.index}`;
  const content = (
    <>
      <Show when={image()} fallback={<span class="card-icon"><Icon name={fileIcon(props.part.type)} /></span>}>
        <img class="thumb" src={props.part.url} alt="" />
      </Show>
      <span class="card-text">
        <span class="card-name" title={props.part.name}>
          <span class="name-start">{props.part.name.slice(0, -8)}</span>
          <span class="name-end">{props.part.name.slice(-8)}</span>
        </span>
        <span class="card-meta">{props.part.type.split("/")[1]?.toUpperCase()} · {size(props.part.size, lang())}</span>
      </span>
    </>
  );
  return (
    <Show
      when={image()}
      fallback={
        <>
          <button class="card" style={{ "anchor-name": `--${menu}` }} {...{ popovertarget: menu }}>{content}</button>
          <div id={menu} popover="auto" class="card-menu" style={{ "position-anchor": `--${menu}` }}>
            <a class="btn" href={props.part.url} target="_blank" rel="noopener">{t("attachment.open")}</a>
            <a class="btn" href={props.part.url} download={props.part.name}>{t("attachment.save")}</a>
          </div>
        </>
      }
    >
      <button class="card" onClick={() => props.onPreview(props.part)}>{content}</button>
    </Show>
  );
}

export function MessageView() {
  const [preview, setPreview] = createSignal<Part | null>(null);
  const earlier = () => app.thread().filter((m) => m !== opened.current()?.msg);
  const blocked = () => (opened.frame()?.blocked ?? 0) > 0 && opened.view() === "html";
  const atts = () => opened.current()?.attachments ?? [];
  return (
    <Show when={opened.current()} keyed>
      {(c) => (
        <section
          class={["message", { "has-bar": blocked(), "has-atts": atts().length > 0 }]}
          tabindex="-1"
          aria-label={c.msg.subject}
        >
          <header class="msg-header">
            <h1 class="subject" dir="auto">{c.msg.subject}</h1>
            <div class="from-line">
              <span class="from">
                <Show when={c.msg.from.name} fallback={c.msg.from.address}>
                  <bdi>{c.msg.from.name}</bdi> &lt;{c.msg.from.address}&gt;
                </Show>
              </span>
              <span class="when">{longDate(c.msg.date, lang())}</span>
            </div>
            <Show when={c.parsed.email.to?.length}>
              <div class="to-line">{t("header.to")}: <Names list={c.parsed.email.to as Addr[]} /></div>
            </Show>
            <Show when={c.parsed.email.cc?.length}>
              <div class="to-line">{t("header.cc")}: <Names list={c.parsed.email.cc as Addr[]} /></div>
            </Show>
          </header>
          <Show when={blocked()}>
            <div class="remote-bar" role="status">
              <span>{t("remote.blocked")}</span>
              <button class="btn" onClick={() => opened.setLoadImages(true)}>{t("remote.load")}</button>
            </div>
          </Show>
          <div class="msg-body">
            <Show when={earlier().length}>
              <div class="earlier-list" aria-label={t("earlier")}>
                <For each={earlier()}>{(m) => <Earlier msg={m} />}</For>
              </div>
            </Show>
            <div class="current">
              <Show when={opened.view() === "html" && opened.frame()} fallback={<PlainText text={c.parsed.text} />}>
                {(f) => (
                  <iframe class="sheet" title={t("body")} sandbox="allow-popups allow-popups-to-escape-sandbox" srcdoc={f().doc} />
                )}
              </Show>
            </div>
          </div>
          <Show when={atts().length}>
            <div class="strip" role="group" aria-label={t("attachment.attachments")}>
              <For each={atts()}>{(p, i) => <Card part={p} index={i()} onPreview={setPreview} />}</For>
            </div>
          </Show>
          <Preview part={preview()} onClose={() => setPreview(null)} />
        </section>
      )}
    </Show>
  );
}
