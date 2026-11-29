// The window (SPEC §2): top bar, folders, the conversation list and the message pane,
// every region at its pinned place.
import { createEffect, createSignal, For, Show } from "solid-js";
import { Composer } from "./Composer.tsx";
import { number } from "./format.ts";
import { Icon } from "./Icon.tsx";
import { lang, t } from "./i18n.ts";
import { List } from "./List.tsx";
import { MessageView } from "./MessageView.tsx";
import { Settings } from "./Settings.tsx";
import { app } from "./state.ts";
import { Toolbar } from "./Toolbar.tsx";

const FOLDER_ICON = { Inbox: "inbox", Sent: "sent", Archive: "archive", Drafts: "drafts" } as const;

export function App() {
  let list!: HTMLDivElement;
  let settingsButton!: HTMLButtonElement;
  const [settings, setSettings] = createSignal(false);

  createEffect(
    () => [app.theme(), lang(), app.reduce(), t("app.title")] as const,
    ([theme, l, reduce, title]) => {
      const root = document.documentElement;
      root.dataset.theme = theme;
      root.lang = l;
      root.classList.toggle("reduce", reduce);
      document.title = title;
    },
  );

  function onSearchKey(e: KeyboardEvent) {
    if (e.key === "ArrowDown" && app.rows().length) {
      e.preventDefault();
      app.setSelectedId(app.rows()[0].id);
      list.scrollTop = 0;
      list.focus();
    } else if (e.key === "Escape") {
      e.preventDefault();
      app.setQuery("");
    }
  }

  return (
    <div class="window">
      <header class="topbar">
        <span class="app-title">{t("app.title")}</span>
        <label class="search">
          <Icon name="search" />
          <input
            type="search"
            placeholder={t("search.placeholder")}
            aria-label={t("search.placeholder")}
            value={app.query()}
            onInput={(e) => app.setQuery(e.currentTarget.value)}
            onKeyDown={onSearchKey}
            spellcheck={false}
          />
        </label>
        <button
          class="btn icon-btn theme-toggle"
          aria-label={app.theme() === "dark" ? t("toggleTheme.light") : t("toggleTheme.dark")}
          title={app.theme() === "dark" ? t("toggleTheme.light") : t("toggleTheme.dark")}
          onClick={() => app.setThemeMode(app.theme() === "dark" ? "light" : "dark")}
        >
          <Icon name={app.theme() === "dark" ? "sun" : "moon"} />
        </button>
      </header>

      <nav class="folders" aria-label={t("folders")}>
        <For each={app.folders}>
          {(f) => (
            <button
              class={["folder", { active: app.folder() === f }]}
              aria-current={app.folder() === f ? "true" : undefined}
              onClick={() => app.setFolder(f)}
            >
              <Icon name={FOLDER_ICON[f]} />
              <span class="folder-name">{t(`folder.${f}`)}</span>
              <Show when={app.counts()[f] > 0}>
                <span class="folder-count">{number(app.counts()[f], lang())}</span>
              </Show>
            </button>
          )}
        </For>
        <button ref={(e) => (settingsButton = e)} class="btn settings-btn" onClick={() => setSettings(true)}>
          <Icon name="settings" />{t("settings")}
        </button>
      </nav>

      <main class="list-pane">
        <List ref={(e) => (list = e)} />
      </main>

      <section
        class="pane"
        onKeyDown={(e) => {
          if (e.key === "Escape" && !app.compose() && !e.defaultPrevented && !(e.target as Element).closest("dialog")) {
            e.preventDefault();
            list.focus();
          }
        }}
      >
        <Toolbar />
        <Show
          when={app.compose()}
          fallback={
            <Show when={app.openId()} fallback={<div class="placeholder">{t("select")}</div>}>
              <MessageView />
            </Show>
          }
        >
          <Composer />
        </Show>
      </section>

      <Settings
        open={settings()}
        onClose={() => {
          setSettings(false);
          settingsButton.focus();
        }}
      />
    </div>
  );
}
