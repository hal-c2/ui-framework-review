// The Settings dialog (SPEC §6): language, theme, reduce motion. A native modal
// <dialog>; focus goes back to the Settings button when it closes.
import { For } from "solid-js";
import { type Lang, lang, setLang, t } from "./i18n.ts";
import { modal } from "./motion.ts";
import { app, type ThemeMode } from "./state.ts";

const LANGS: Array<[Lang, string]> = [
  ["en", "English"],
  ["ja", "日本語"],
];
const THEMES: ThemeMode[] = ["light", "dark", "system"];

export function Settings(props: { open: boolean; onClose: () => void }) {
  let dlg!: HTMLDialogElement;
  modal(() => dlg, () => props.open);
  return (
    <dialog
      ref={(e) => (dlg = e)}
      class="settings"
      aria-labelledby="dlg-title"
      onCancel={(e) => {
        e.preventDefault();
        props.onClose();
      }}
    >
      <h2 id="dlg-title">{t("settings")}</h2>
      <div class="group g-lang" role="radiogroup" aria-labelledby="dlg-lang">
        <span id="dlg-lang" class="group-label">{t("language")}</span>
        <For each={LANGS}>
          {([code, name]) => (
            <label class="opt" lang={code}>
              <input type="radio" name="lang" checked={lang() === code} onChange={() => setLang(code)} />
              {name}
            </label>
          )}
        </For>
      </div>
      <div class="group g-theme" role="radiogroup" aria-labelledby="dlg-theme">
        <span id="dlg-theme" class="group-label">{t("theme")}</span>
        <For each={THEMES}>
          {(mode) => (
            <label class="opt">
              <input type="radio" name="theme" checked={app.themeMode() === mode} onChange={() => app.setThemeMode(mode)} />
              {t(mode)}
            </label>
          )}
        </For>
      </div>
      <label class="opt o-reduce">
        <input type="checkbox" checked={app.reduce()} onChange={(e) => app.setReduce(e.currentTarget.checked)} />
        {t("reduce")}
      </label>
      <button class="btn dlg-close" onClick={props.onClose}>{t("close")}</button>
    </dialog>
  );
}
