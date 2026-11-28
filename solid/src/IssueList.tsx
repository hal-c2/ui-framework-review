import { For, Show, createEffect, createMemo, onSettled } from "solid-js";
import { state, relative } from "./state";
import { t } from "./i18n";
import { nf } from "./format";
import { createVirtualizer } from "./virtual";
import type { Issue } from "./types";

const ROW = 64;

export function IssueList() {
  let scroller: HTMLDivElement | undefined;
  const { visible, selIndex, selectedId } = state;
  const v = createVirtualizer({ count: () => visible().length, scroller: () => scroller ?? null, size: ROW, overscan: 6 });
  const retireAt = createMemo(() => {
    const id = state.retiring();
    return id == null ? -1 : visible().findIndex((i) => i.id === id);
  });

  // Keep the selection in view when it changes by any means (keys, new, save).
  createEffect(selIndex, (i) => { if (i >= 0) v.scrollToIndex(i); }, { defer: true });

  // A new query, sort or folder starts at the top; otherwise the old offset leaves a gap.
  createEffect(() => [state.query(), state.sort(), state.filter()], () => { if (scroller) scroller.scrollTop = 0; }, { defer: true });

  const move = (to: (cur: number, n: number) => number) => {
    const list = visible();
    if (!list.length) return;
    const n = Math.max(0, Math.min(list.length - 1, to(selIndex(), list.length)));
    state.select(list[n].id);
    v.scrollToIndex(n);
  };
  const onKeyDown = (e: KeyboardEvent) => {
    const keys: Record<string, (c: number, n: number) => number> = {
      ArrowDown: (c) => c + 1, ArrowUp: (c, n) => (c < 0 ? n - 1 : c - 1),
      PageDown: (c) => c + 10, PageUp: (c) => c - 10,
      Home: () => 0, End: (_c, n) => n - 1,
    };
    const f = keys[e.key];
    if (!f) return;
    e.preventDefault();
    move(f);
  };

  const rows = createMemo(() => {
    const list = visible();
    return v.items().flatMap((vi) => (list[vi.index] ? [{ issue: list[vi.index], index: vi.index }] : []));
  });

  return (
    <section class="list" aria-label={t("list")}>
      <div class="list-head">
        <span>{t(visible().length === 1 ? "count.one" : "count.other", { n: nf().format(visible().length) })}</span>
        <span class="muted">{t(`sort.${state.sort()}`)}</span>
      </div>
      <div
        class="scroller" ref={(el) => (scroller = el)} tabindex="0" role="listbox"
        aria-label={t("list")} onKeyDown={onKeyDown}
        aria-activedescendant={selIndex() >= 0 ? `opt-${selectedId()}` : undefined}
      >
        <div class={["inner", { sliding: state.sliding() && !state.reduce() }]} style={{ height: `${v.total()}px` }}>
          <For each={rows()} keyed={(r) => r.issue.id}>
            {(item) => <Row item={item} count={visible().length} retireAt={retireAt()} />}
          </For>
        </div>
        <Show when={visible().length === 0}>
          <div class="empty">{t("empty")}</div>
        </Show>
      </div>
    </section>
  );
}

function Row(props: { item: () => { issue: Issue; index: number }; count: number; retireAt: number }) {
  let el!: HTMLDivElement;
  const issue = () => props.item().issue;
  const index = () => props.item().index;
  const leaving = () => state.retiring() === issue().id;
  // while a row leaves, the rows after it slide up into its place
  const y = () => (index() - (props.retireAt >= 0 && index() > props.retireAt && !state.reduce() ? 1 : 0)) * ROW;
  const dur = 200;

  onSettled(() => {
    if (state.inserted() === issue().id) {
      const frames: Keyframe[] = state.reduce()
        ? [{ opacity: 0 }, { opacity: 1 }]
        : [{ opacity: 0, height: "0px" }, { opacity: 1, height: `${ROW}px` }];
      el.animate(frames, { duration: dur, easing: "ease-out" });
    }
  });
  createEffect(leaving, (on) => {
    if (!on) return;
    const frames: Keyframe[] = state.reduce()
      ? [{ opacity: 1 }, { opacity: 0 }]
      : [{ opacity: 1, height: `${ROW}px` }, { opacity: 0, height: "0px" }];
    el.animate(frames, { duration: dur, easing: "ease-out", fill: "forwards" });
  });

  return (
    <div
      ref={(e) => (el = e)} role="option" id={`opt-${issue().id}`} class={["row", { selected: state.selectedId() === issue().id }]}
      aria-selected={state.selectedId() === issue().id ? "true" : "false"} aria-posinset={index() + 1} aria-setsize={props.count}
      aria-label={issue().title} style={{ transform: `translateY(${y()}px)` }}
      onClick={() => { state.select(issue().id); (el.parentElement?.parentElement as HTMLElement).focus({ preventScroll: true }); }}
    >
      <img class="avatar" src={`data/${issue().avatar}`} width="32" height="32" alt="" loading="lazy" decoding="async" />
      <div class="rowmain">
        <div class="rowtitle">
          <span class="title">{issue().title}</span>
          <span class={`prio p${issue().priority}`} title={t(`priority.${issue().priority}` as any)} role="img" aria-label={t(`priority.${issue().priority}` as any)} />
          <Show when={issue().starred}><span class="star" role="img" aria-label={t("starredMark")}>★</span></Show>
        </div>
        <div class="rowsub">
          <span class="meta">{issue().key} · {issue().author} · {relative(issue().cMs, t as any)}</span>
          <span class="chips">
            <For each={issue().tags.slice(0, 3)}>{(tag) => <span class="chip">{tag}</span>}</For>
          </span>
          <span class="count" aria-label={`${issue().comments} ${t("comments")}`}>{issue().comments}</span>
        </div>
      </div>
    </div>
  );
}
