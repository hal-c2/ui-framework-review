import { For, createEffect, createSignal, onSettled } from "solid-js";
import { state } from "./state";
import { t, lang } from "./i18n";
import { nf } from "./format";
import { IssueList } from "./IssueList";
import { Detail } from "./Detail";
import { SettingsDialog } from "./SettingsDialog";
import type { SortKey } from "./types";
import type { FilterKey } from "./state";

const SORTS: SortKey[] = ["updated", "created", "priority", "title"];

export function App() {
  const [settingsOpen, setSettingsOpen] = createSignal(false);
  let search!: HTMLInputElement;

  createEffect(() => [state.theme(), lang(), state.reduce()] as const, ([theme, l, reduce]) => {
    const root = document.documentElement;
    root.dataset.theme = theme;
    root.lang = l === "ja" ? "ja" : "en";
    root.classList.toggle("reduce", reduce);
  });

  const nav = (key: FilterKey, label: () => string) => (
    <button class={["nav", { active: state.filter() === key }]} aria-current={state.filter() === key ? "true" : undefined}
      onClick={() => state.setFilter(key)}>{label()}</button>
  );

  return (
    <div class="app">
      <header class="top">
        <h1 class="brand">{t("app.title")}</h1>
        <input
          ref={(e) => (search = e)} class="input search" type="search" placeholder={t("search.placeholder")}
          aria-label={t("search.placeholder")} value={state.query()}
          onInput={(e) => state.setQuery(e.currentTarget.value)}
          onKeyDown={(e) => {
            if (e.key === "Escape") { state.setQuery(""); search.value = ""; }
            if (e.key === "ArrowDown") {
              e.preventDefault();
              const list = state.visible();
              const i = state.selIndex();
              const n = list[i >= 0 ? Math.min(i + 1, list.length - 1) : 0];
              if (n) state.select(n.id);
              document.querySelector<HTMLElement>(".scroller")?.focus();
            }
          }}
        />
        <select class="input sort" aria-label={t("sort.label")} onChange={(e) => state.setSort(e.currentTarget.value as SortKey)}>
          <For each={SORTS}>{(s) => <option value={s} selected={state.sort() === s}>{t(`sort.${s}`)}</option>}</For>
        </select>
        <button class="btn primary newbtn" onClick={() => state.newIssue()}>{t("new")}</button>
        <button class="iconbtn theme" aria-label={t("toggleTheme")} title={t("toggleTheme")}
          onClick={() => state.setThemeMode(state.theme() === "dark" ? "light" : "dark")}>◐</button>
      </header>
      <nav class="side" aria-label={t("app.title")}>
        <div class="navlist">
          {nav("inbox", () => t("nav.inbox"))}
          {nav("assigned", () => t("nav.assigned"))}
          {nav("starred", () => t("nav.starred"))}
          {nav("closed", () => t("nav.closed"))}
          <div class="navhead">{t("nav.labels")}</div>
          <For each={state.tags()}>{(tag) => nav(`tag:${tag}`, () => tag)}</For>
        </div>
        <button class="btn settingsbtn" onClick={() => setSettingsOpen(true)}>⚙ {t("settings")}</button>
      </nav>
      <IssueList />
      <Detail />
      <SettingsDialog open={settingsOpen()} onClose={() => setSettingsOpen(false)} />
    </div>
  );
}
