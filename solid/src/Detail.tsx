import { For, Match, Show, Switch, createEffect, createMemo, createSignal, onSettled } from "solid-js";
import { state, relative, NOW } from "./state";
import { t, lang } from "./i18n";
import { nf, df, weekLabel } from "./format";
import type { Issue, Tab } from "./types";

const TABS: Tab[] = ["conversation", "edit", "insights"];

export function Detail() {
  let prev: Tab = "conversation";
  // direction a panel slides in from: the side of its tab relative to the last one
  const dx = createMemo(() => {
    const from = TABS.indexOf(prev), to = TABS.indexOf(state.tab());
    prev = state.tab();
    return state.reduce() ? 0 : to >= from ? 24 : -24;
  });
  const onTabKey = (e: KeyboardEvent) => {
    const i = TABS.indexOf(state.tab());
    const n = e.key === "ArrowRight" ? i + 1 : e.key === "ArrowLeft" ? i - 1 : -1;
    if (n < 0 || n > 2) return;
    state.setTab(TABS[n]);
    (e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>("[role=tab]")[n]?.focus();
  };
  return (
    <section class="detail" aria-label={t(`tab.${state.tab()}`)}>
      <div class="tabs" role="tablist" onKeyDown={onTabKey}>
        <For each={TABS}>
          {(id) => (
            <button
              role="tab" id={`tab-${id}`} aria-selected={state.tab() === id ? "true" : "false"} aria-controls="panel"
              tabindex={state.tab() === id ? 0 : -1} class={["tab", { active: state.tab() === id }]}
              onClick={() => state.setTab(id)}
            >{t(`tab.${id}`)}</button>
          )}
        </For>
      </div>
      <div id="panel" role="tabpanel" aria-labelledby={`tab-${state.tab()}`} class="panel" style={{ "--dx": `${dx()}px` }}>
        <Show when={state.selected()} fallback={<div class="placeholder">{t("select")}</div>}>
          {(issue) => (
            <Switch>
              <Match when={state.tab() === "conversation"}><Conversation issue={issue()} /></Match>
              <Match when={state.tab() === "edit"}><EditForm issue={issue()} /></Match>
              <Match when={state.tab() === "insights"}><Insights /></Match>
            </Switch>
          )}
        </Show>
        <Show when={!state.selected() && state.tab() === "insights"}><Insights /></Show>
      </div>
    </section>
  );
}

function Conversation(props: { issue: Issue }) {
  let content!: HTMLDivElement;
  // selecting another record fades the content in (kept under reduced motion)
  createEffect(() => props.issue.id, () => { content.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 120 }); }, { defer: true });
  const paragraphs = createMemo(() => props.issue.body.split("\n\n"));
  return (
    <div class="conv" ref={(e) => (content = e)}>
      <div class="actions">
        <button class="btn" onClick={() => state.toggleStatus(props.issue.id)}>
          {t(props.issue.status === "open" ? "action.close" : "action.reopen")}
        </button>
      </div>
      <h2 class="conv-title">{props.issue.title}</h2>
      <div class="byline">
        <img class="avatar big" src={`data/${props.issue.avatar}`} width="48" height="48" alt="" />
        <div>
          <div><strong>{props.issue.author}</strong> <span class="muted">· {props.issue.key}</span></div>
          <div class="muted">{df().format(props.issue.cMs)} · {relative(props.issue.cMs, t as any)}</div>
        </div>
      </div>
      <div class="facts">
        <span class={`pill ${props.issue.status}`}>{t(`status.${props.issue.status}`)}</span>
        <span class="muted">{t("field.assignee")}: {props.issue.assignee || t("nobody")}</span>
        <For each={props.issue.tags}>{(tag) => <span class="chip">{tag}</span>}</For>
      </div>
      <div class="body">
        <For each={paragraphs()} keyed={false}>{(p) => <p>{p()}</p>}</For>
      </div>
    </div>
  );
}

const TAG = /^[a-z0-9-]+$/;

function EditForm(props: { issue: Issue }) {
  const start = props.issue;
  const [title, setTitle] = createSignal(start.title);
  const [tags, setTags] = createSignal(start.tags.join(" "));
  const [priority, setPriority] = createSignal(start.priority);
  const [assignee, setAssignee] = createSignal(start.assignee);
  const [body, setBody] = createSignal(start.body);

  const words = createMemo(() => tags().split(/\s+/).filter(Boolean));
  const titleErr = createMemo(() => (title().trim() === "" ? "err.title.required" : title().length > 120 ? "err.title.long" : null));
  const tagsErr = createMemo(() => (words().some((w) => !TAG.test(w)) ? "err.tags.bad" : words().length > 6 ? "err.tags.many" : null));
  const bodyErr = createMemo(() => (body().length > 10_000 ? "err.body.long" : null));
  const valid = () => !titleErr() && !tagsErr() && !bodyErr();

  const save = () => valid() && state.save(props.issue.id, { title: title().trim(), tags: words(), priority: priority(), assignee: assignee(), body: body() });

  return (
    <form class="form" onSubmit={(e) => { e.preventDefault(); save(); }} novalidate>
      <label class="lbl" for="f-title">{t("field.title")}</label>
      <input id="f-title" class="input f-title" value={title()} aria-invalid={titleErr() ? "true" : "false"} aria-describedby="e-title"
        onInput={(e) => setTitle(e.currentTarget.value)} />
      <div class="err e-title" id="e-title">
        <span>{titleErr() ? t(titleErr() as any) : ""}</span>
        <Show when={title().length > 100}><span class="counter">{title().length}/120</span></Show>
      </div>
      <label class="lbl" for="f-tags">{t("field.tags")}</label>
      <input id="f-tags" class="input f-tags" value={tags()} aria-invalid={tagsErr() ? "true" : "false"} aria-describedby="e-tags" autocapitalize="off" spellcheck={false}
        onInput={(e) => setTags(e.currentTarget.value)} />
      <div class="err e-tags" id="e-tags">{tagsErr() ? t(tagsErr() as any) : ""}</div>
      <textarea id="f-body" class="input f-body" aria-label={t("field.body")} placeholder={t("field.body")} value={body()}
        aria-invalid={bodyErr() ? "true" : "false"} aria-describedby="e-body" onInput={(e) => setBody(e.currentTarget.value)} />
      <div class="err e-body" id="e-body">{bodyErr() ? t(bodyErr() as any) : ""}</div>
      <label class="lbl l-prio" for="f-prio">{t("field.priority")}</label>
      <select id="f-prio" class="input f-prio" onChange={(e) => setPriority(Number(e.currentTarget.value))}>
        <For each={[0, 1, 2, 3]}>{(p) => <option value={p} selected={priority() === p}>{t(`priority.${p}` as any)}</option>}</For>
      </select>
      <label class="lbl l-assn" for="f-assn">{t("field.assignee")}</label>
      <select id="f-assn" class="input f-assn" onChange={(e) => setAssignee(e.currentTarget.value)}>
        <option value="" selected={assignee() === ""}>{t("nobody")}</option>
        <For each={state.people()}>{(p) => <option value={p} selected={assignee() === p}>{p}</option>}</For>
      </select>
      <button type="button" class="btn cancel" onClick={() => state.setTab("conversation")}>{t("cancel")}</button>
      <button type="submit" class="btn primary save" disabled={!valid()}>{t("save")}</button>
    </form>
  );
}

// Issues created per ISO week (from Monday, UTC) for the twelve weeks ending with NOW's.
function niceMax(max: number) {
  if (max <= 1) return 1;
  const p = 10 ** Math.floor(Math.log10(max));
  for (const m of [1, 2, 5, 10]) if (m * p >= max) return m * p;
  return 10 * p;
}
const WEEK = 7 * 86_400_000;
const lastMonday = (() => { const d = new Date(NOW); const dow = (d.getUTCDay() + 6) % 7; return Date.UTC(d.getUTCFullYear(), d.getUTCMonth(), d.getUTCDate() - dow); })();

function Insights() {
  const stats = createMemo(() => {
    const rows = state.visible();
    const first = lastMonday - 11 * WEEK;
    const weeks = new Array<number>(12).fill(0);
    const byStatus = { open: 0, closed: 0 };
    const byPrio = [0, 0, 0, 0];
    for (const r of rows) {
      const w = Math.floor((r.cMs - first) / WEEK);
      if (w >= 0 && w < 12) weeks[w]++;
      byStatus[r.status]++;
      byPrio[r.priority]++;
    }
    return { weeks, byStatus, byPrio, top: niceMax(Math.max(...weeks)) };
  });
  const W = 540, H = 250, L = 8, B = 28, T = 24, bw = (W - L) / 12;
  const y = (v: number) => T + (H - T - B) * (1 - v / stats().top);
  return (
    <div class="insights">
      <h3 class="chart-title">{t("chart.title")}</h3>
      <svg viewBox={`0 0 ${W} ${H}`} width={W} height={H} role="img" aria-label={t("chart.title")}>
        <For each={[0, 0.5, 1]} keyed={false}>{(f) => <line class="grid" x1={L} x2={W} y1={y(stats().top * f())} y2={y(stats().top * f())} />}</For>
        <For each={stats().weeks} keyed={false}>
          {(n, i) => (
            <g>
              <rect class="bar" x={L + i * bw + 6} width={bw - 12} y={y(n())} height={H - B - y(n())} rx="2" />
              <text class="val" x={L + i * bw + bw / 2} y={y(n()) - 5} text-anchor="middle">{nf().format(n())}</text>
              <text class="wk" x={L + i * bw + bw / 2} y={H - 8} text-anchor="middle">{weekLabel(lastMonday + (i - 11) * WEEK)}</text>
            </g>
          )}
        </For>
        <line class="axis" x1={L} x2={W} y1={H - B} y2={H - B} />
        <text class="wk" x={L} y={12}>{nf().format(stats().top)}</text>
      </svg>
      <p class="counts"><strong>{t("chart.status")}:</strong> {t("status.open")} {nf().format(stats().byStatus.open)} · {t("status.closed")} {nf().format(stats().byStatus.closed)}</p>
      <p class="counts"><strong>{t("chart.priority")}:</strong>{" "}
        {[0, 1, 2, 3].map((p) => `${t(`priority.${p}` as any)} ${nf().format(stats().byPrio[p])}`).join(" · ")}
      </p>
    </div>
  );
}
