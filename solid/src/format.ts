import { createMemo } from "solid-js";
import { lang } from "./i18n";

const loc = () => (lang() === "ja" ? "ja-JP" : "en-US");
export const nf = createMemo(() => new Intl.NumberFormat(loc()));
export const df = createMemo(() => new Intl.DateTimeFormat(loc(), { dateStyle: "medium", timeZone: "UTC" }));
export const weekLabel = (ms: number) => {
  const d = new Date(ms);
  return lang() === "ja" ? `${d.getUTCMonth() + 1}月${d.getUTCDate()}日` : `${d.getUTCMonth() + 1}/${d.getUTCDate()}`;
};
