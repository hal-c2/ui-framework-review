// The reply composer (SPEC §5): it replaces the message view; every rule is checked
// as you type and shown under its field, tied to it with aria-describedby.
import { createSignal, Show } from "solid-js";
import { t } from "./i18n.ts";
import { app, type Compose } from "./state.ts";

export function Composer() {
  let el!: HTMLElement;
  const [cc, setCc] = createSignal(false);
  const c = () => app.compose()!;
  const edit = (patch: Partial<Compose>) => app.setCompose({ ...c(), ...patch });
  const err = () => app.errors();

  /** Leaves with the open motion reversed, then does what was asked. */
  function leave(then: () => void) {
    const frames = app.reduce()
      ? [{ opacity: 1 }, { opacity: 0 }]
      : [{ opacity: 1, transform: "none" }, { opacity: 0, transform: "translateY(24px)" }];
    const a = el.animate(frames, { duration: 180, easing: "ease-in", fill: "forwards" });
    a.finished.then(then, then);
  }

  return (
    <section ref={(e) => (el = e)} class="composer" aria-label={t("compose.title")}>
      <div class="to-row">
        <div class={["field", "f-to", { bad: !!err().to }]}>
          <label for="c-to">{t("compose.to")}</label>
          <input
            id="c-to"
            value={c().to}
            onInput={(e) => edit({ to: e.currentTarget.value })}
            aria-invalid={err().to ? "true" : "false"}
            aria-describedby="c-to-err"
            autocomplete="off"
            spellcheck={false}
          />
          <Show when={!cc()}>
            <button class="link-btn" onClick={() => setCc(true)}>{t("compose.cc")}</button>
          </Show>
        </div>
        <Show when={cc()}>
          <div class={["field", "f-cc", { bad: !!err().cc }]}>
            <label for="c-cc">{t("compose.cc")}</label>
            <input
              id="c-cc"
              value={c().cc}
              onInput={(e) => edit({ cc: e.currentTarget.value })}
              aria-invalid={err().cc ? "true" : "false"}
              aria-describedby="c-cc-err"
              autocomplete="off"
              spellcheck={false}
              ref={(e) => queueMicrotask(() => e.focus())}
            />
          </div>
        </Show>
      </div>
      <div class="error-row e-to">
        <span id="c-to-err" class="error" role="status">{err().to ?? ""}</span>
        <span id="c-cc-err" class="error" role="status">{err().cc ?? ""}</span>
      </div>
      <div class={["field", "f-subject", { bad: !!err().subject }]}>
        <label for="c-subject">{t("compose.subject")}</label>
        <input
          id="c-subject"
          value={c().subject}
          onInput={(e) => edit({ subject: e.currentTarget.value })}
          aria-invalid={err().subject ? "true" : "false"}
          aria-describedby="c-subject-err"
          dir="auto"
        />
      </div>
      <div id="c-subject-err" class="error-row e-subject" role="status">{err().subject ?? ""}</div>
      <textarea
        class={["c-body", { bad: !!err().body }]}
        aria-label={t("compose.body")}
        value={c().body}
        onInput={(e) => edit({ body: e.currentTarget.value })}
        aria-invalid={err().body ? "true" : "false"}
        aria-describedby="c-body-err"
        dir="auto"
      />
      <div id="c-body-err" class="error-row e-body" role="status">{err().body ?? ""}</div>
      <div class="c-actions">
        <button class="btn c-discard" onClick={() => leave(() => app.setCompose(null))}>{t("discard")}</button>
        <button class="btn primary c-save" disabled={!app.canSave()} onClick={() => leave(() => app.saveDraft())}>
          {t("save")}
        </button>
      </div>
    </section>
  );
}
