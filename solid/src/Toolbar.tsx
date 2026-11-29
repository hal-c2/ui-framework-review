// The message pane's toolbar (y 56–100). It acts on the open conversation and is
// disabled while nothing is open or the composer is up.
import { Icon } from "./Icon.tsx";
import { t } from "./i18n.ts";
import { opened } from "./opened.ts";
import { app } from "./state.ts";

export function Toolbar() {
  const id = () => app.openId();
  const off = () => !id() || app.compose() !== null;
  const starred = () => (id() ? app.inFolder(id()!).some((m) => m.flagged) : false);
  const unread = () => (id() ? app.inFolder(id()!).some((m) => !m.seen) : false);
  const plainOnly = () => !opened.current()?.parsed.hasHtml;
  return (
    <div class="toolbar" role="toolbar" aria-label={t("app.title")}>
      <button class="btn tb-reply" disabled={off()} onClick={() => app.reply(id()!)}>
        <Icon name="reply" />{t("action.reply")}
      </button>
      <button class="btn tb-archive" disabled={off() || app.folder() !== "Inbox"} onClick={() => app.archive(id()!)}>
        <Icon name="archive" />{t("action.archive")}
      </button>
      <button
        class={["btn", "icon-btn", "tb-star", { on: starred() }]}
        disabled={off()}
        aria-label={starred() ? t("action.unstar") : t("action.star")}
        title={starred() ? t("action.unstar") : t("action.star")}
        aria-pressed={starred() ? "true" : "false"}
        onClick={() => app.toggleStar(id()!)}
      >
        <Icon name={starred() ? "star-filled" : "star"} />
      </button>
      <button
        class="btn icon-btn tb-unread"
        disabled={off()}
        aria-label={unread() ? t("action.read") : t("action.unread")}
        title={unread() ? t("action.read") : t("action.unread")}
        onClick={() => app.toggleRead(id()!)}
      >
        <Icon name="mail" />
      </button>
      <div class="segmented" role="group" aria-label={`${t("view.html")} / ${t("view.plain")}`}>
        <button
          class={["seg", { on: opened.view() === "html" }]}
          disabled={off() || plainOnly()}
          aria-pressed={opened.view() === "html" ? "true" : "false"}
          onClick={() => opened.setView("html")}
        >
          {t("view.html")}
        </button>
        <button
          class={["seg", { on: opened.view() === "plain" }]}
          disabled={off() || plainOnly()}
          aria-pressed={opened.view() === "plain" ? "true" : "false"}
          onClick={() => opened.setView("plain")}
        >
          {t("view.plain")}
        </button>
      </div>
    </div>
  );
}
