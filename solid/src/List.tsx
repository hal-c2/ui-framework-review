// The conversation list, virtualised with @solid-primitives/virtual: only the rows
// in view plus a small overscan exist in the DOM.
import { createVirtualList } from "@solid-primitives/virtual";
import { type Accessor, createEffect, createSignal, For, onCleanup, Show } from "solid-js";
import { avatarColour, initials, number, rowDate } from "./format.ts";
import { Icon } from "./Icon.tsx";
import { lang, t } from "./i18n.ts";
import { type Conversation, marks } from "./search.ts";
import { app } from "./state.ts";
import { direction, stripPrefix } from "./text.ts";

const ROW = 72;
/** The list's height in the 1280 x 800 window, until the list is measured. */
const HEIGHT = 712;
export const rowId = (i: number) => `row-${i}`;

function Marked(props: { text: string }) {
  const parts = () => {
    const q = app.queryWords();
    const out: Array<{ text: string; mark: boolean }> = [];
    let at = 0;
    for (const [a, b] of q.length ? marks(props.text, q) : []) {
      if (a > at) out.push({ text: props.text.slice(at, a), mark: false });
      out.push({ text: props.text.slice(a, b), mark: true });
      at = b;
    }
    out.push({ text: props.text.slice(at), mark: false });
    return out;
  };
  return <For each={parts()}>{(p) => (p.mark ? <mark>{p.text}</mark> : p.text)}</For>;
}

function Row(props: { row: Accessor<Conversation>; index: number; total: number }) {
  const m = () => props.row().newest;
  const sender = () => m().from.name || m().from.address;
  const subject = () => stripPrefix(m().subject);
  const unread = () => props.row().here.some((x) => !x.seen);
  const starred = () => props.row().here.some((x) => x.flagged);
  const attached = () => props.row().thread.some((x) => x.attachments.length > 0);
  const count = () => props.row().thread.length;
  const label = () =>
    [sender(), subject(), rowDate(m().date, lang()), unread() && t("unread"), starred() && t("starred"),
      attached() && t("attachmentMark"), count() > 1 && t("messages", { n: count() })]
      .filter(Boolean)
      .join(", ");
  return (
    <div
      id={rowId(props.index)}
      role="option"
      class={["row", { unread: unread(), selected: app.selectedId() === props.row().id, leaving: app.leaving() === props.row().id }]}
      aria-selected={app.selectedId() === props.row().id ? "true" : "false"}
      aria-posinset={props.index + 1}
      aria-setsize={props.total}
      aria-label={label()}
      onClick={() => app.open(props.row().id)}
      onAnimationEnd={() => app.leaving() === props.row().id && app.archived(props.row().id)}
    >
      <span class="avatar" style={{ "background-color": avatarColour(m().from.address) }}>
        {initials(m().from.name, m().from.address)}
      </span>
      <span class="line1">
        <span class="sender" dir={direction(sender())}><Marked text={sender()} /></span>
        <Show when={count() > 1}><span class="count">({number(count(), lang())})</span></Show>
        <span class="date">{rowDate(m().date, lang())}</span>
      </span>
      <span class="line2">
        <span class="subject" dir={direction(subject())}><Marked text={subject()} /></span>
        <Show when={attached()}><Icon name="paperclip" class="clip" /></Show>
        <Show when={starred()}><Icon name="star-filled" class="star" /></Show>
      </span>
      <span class="line3" dir={direction(m().snippet)}>{m().snippet}</span>
    </div>
  );
}

export function List(props: { ref: (el: HTMLDivElement) => void }) {
  let scroller!: HTMLDivElement;
  // The list fills the window, so the virtual list renders as many rows as its height shows.
  const [height, setHeight] = createSignal(HEIGHT);
  const resize = new ResizeObserver(() => setHeight(scroller.clientHeight || HEIGHT));
  onCleanup(() => resize.disconnect());
  const [virtual, onScroll, { scrollToIndex }] = createVirtualList({
    items: app.rows,
    rootHeight: height,
    rowHeight: ROW,
    overscanCount: 3,
  });

  // A new search or folder starts at the top. When the list shrinks the browser clamps
  // scrollTop without telling the virtual list, whose offset would then point past the end.
  createEffect(
    () => [app.queryWords(), app.folder()] as const,
    () => {
      if (scroller) scroller.scrollTop = 0;
      scrollToIndex(0, scroller);
    },
  );

  /** Moves the selection and keeps its row in view (PageUp/PageDown move exactly 10). */
  function move(to: number) {
    const rows = app.rows();
    if (!rows.length) return;
    const i = Math.max(0, Math.min(rows.length - 1, to));
    app.setSelectedId(rows[i].id);
    const top = i * ROW;
    if (top < scroller.scrollTop) scroller.scrollTop = top;
    else if (top + ROW > scroller.scrollTop + height()) scroller.scrollTop = top + ROW - height();
  }

  function onKeyDown(e: KeyboardEvent) {
    const i = app.selectedIndex();
    const sel = app.selectedId();
    const keys: Record<string, () => void> = {
      ArrowDown: () => move(i + 1),
      ArrowUp: () => move(i < 0 ? 0 : i - 1),
      PageDown: () => move(i + 10),
      PageUp: () => move(i - 10),
      Home: () => move(0),
      End: () => move(app.rows().length - 1),
      Enter: () => sel && app.open(sel),
      u: () => sel && app.toggleRead(sel),
      s: () => sel && app.toggleStar(sel),
      e: () => sel && app.archive(sel),
      r: () => sel && app.reply(sel),
    };
    const run = !e.ctrlKey && !e.altKey && !e.metaKey && keys[e.key];
    if (!run) return;
    e.preventDefault();
    run();
  }

  return (
    <>
      <div class="list-header">
        <span>{t(app.rows().length === 1 ? "count.one" : "count.other", { n: number(app.rows().length, lang()) })}</span>
        <span class="order">{app.queryWords().length ? t("order.relevance") : t("order.newest")}</span>
      </div>
      <div
        ref={(el) => {
          scroller = el;
          resize.observe(el);
          props.ref(el);
        }}
        class="list"
        role="listbox"
        tabindex="0"
        aria-label={t("conversations")}
        aria-activedescendant={app.selectedIndex() >= virtual().firstIndex && app.selectedIndex() <= (virtual().lastIndex ?? -1) ? rowId(app.selectedIndex()) : undefined}
        onScroll={onScroll}
        onKeyDown={onKeyDown}
        onFocus={() => app.selectedIndex() < 0 && app.rows().length && move(0)}
      >
        <div style={{ position: "relative", height: `${virtual().containerHeight}px` }}>
          <div class="viewer" style={{ top: `${virtual().viewerTop}px` }}>
            <For each={virtual().visibleItems} keyed={false}>
              {(row, i) => <Row row={row} index={virtual().firstIndex + i} total={app.rows().length} />}
            </For>
          </div>
        </div>
        <Show when={app.ready() && !app.rows().length}>
          <div class="empty">{t("empty")}</div>
        </Show>
      </div>
    </>
  );
}
