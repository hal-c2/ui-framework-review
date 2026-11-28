import { For, createEffect } from "solid-js";
import { state, setLang, lang } from "./state";
import { t } from "./i18n";
import type { Lang, ThemeMode } from "./types";

// A native <dialog>: showModal() gives the scrim, inert page, Escape, focus
// into the dialog and focus back to the opener for free. Motion is WAAPI.
export function SettingsDialog(props: { open: boolean; onClose: () => void }) {
  let dlg!: HTMLDialogElement;
  const dur = 150;
  const frames = () => (state.reduce() ? [{ opacity: 0 }, { opacity: 1 }] : [{ opacity: 0, transform: "scale(0.96)" }, { opacity: 1, transform: "scale(1)" }]);
  const scrim = [{ opacity: 0 }, { opacity: 1 }];

  createEffect(() => props.open, (open) => {
    if (open && !dlg.open) {
      dlg.showModal();
      dlg.animate(frames(), { duration: dur, easing: "ease-out" });
      dlg.animate(scrim, { duration: dur, pseudoElement: "::backdrop" });
    } else if (!open && dlg.open) {
      const a = dlg.animate([...frames()].reverse(), { duration: dur, easing: "ease-in" });
      dlg.animate([...scrim].reverse(), { duration: dur, pseudoElement: "::backdrop", fill: "forwards" });
      a.finished.then(() => dlg.close(), () => dlg.close());
    }
  });

  return (
    <dialog ref={(e) => (dlg = e)} class="settings" aria-labelledby="dlg-title"
      onCancel={(e) => { e.preventDefault(); props.onClose(); }}>
      <h2 id="dlg-title" class="dlg-title">{t("settings")}</h2>
      <div class="dlg-group g-lang" role="radiogroup" aria-label={t("language")}>
        <span class="dlg-label">{t("language")}</span>
        <label class="opt o-en"><input type="radio" name="lang" checked={lang() === "en"} onChange={() => setLang("en")} /> English</label>
        <label class="opt o-ja"><input type="radio" name="lang" checked={lang() === "ja"} onChange={() => setLang("ja")} /> 日本語</label>
      </div>
      <div class="dlg-group g-theme" role="radiogroup" aria-label={t("theme")}>
        <span class="dlg-label">{t("theme")}</span>
        <For each={["light", "dark", "system"] as ThemeMode[]}>
          {(m) => (
            <label class="opt"><input type="radio" name="theme" checked={state.themeMode() === m} onChange={() => state.setThemeMode(m)} /> {t(m)}</label>
          )}
        </For>
      </div>
      <label class="opt o-reduce"><input type="checkbox" checked={state.reduce()} onChange={(e) => state.setReduce(e.currentTarget.checked)} /> {t("reduce")}</label>
      <button class="btn dlg-close" onClick={props.onClose}>{t("close")}</button>
    </dialog>
  );
}
export type { Lang };
