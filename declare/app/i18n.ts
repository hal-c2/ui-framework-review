// The UI's two languages as a plain catalogue (SPEC §6): Declare has no i18n of its own.
// Mail content is never translated.

const en = {
  app: { title: "Mail" },
  folder: { Inbox: "Inbox", Sent: "Sent", Archive: "Archive", Drafts: "Drafts" },
  search: { placeholder: "Search mail" },
  count: { one: "1 conversation", other: "{{ n }} conversations" },
  order: { newest: "Newest first", relevance: "Best match" },
  empty: "No conversations match",
  select: "Select a conversation",
  action: { reply: "Reply", archive: "Archive", star: "Star", unstar: "Unstar", unread: "Mark unread", read: "Mark read" },
  view: { html: "HTML", plain: "Plain" },
  remote: { blocked: "Remote images are blocked", load: "Load images" },
  header: { from: "From", to: "To", cc: "Cc" },
  more: "+ {{ n }} more",
  attachment: { open: "Open", save: "Save", attachments: "Attachments", preview: "Image preview" },
  compose: { to: "To", cc: "Cc", subject: "Subject", body: "Message", wrote: "On {{ date }}, {{ name }} wrote:", title: "Reply" },
  save: "Save draft",
  discard: "Discard",
  err: {
    to: { required: "Add a recipient", invalid: "Not an email address: {{ entry }}" },
    subject: { long: "At most 200 characters" },
    body: { long: "At most 100 000 characters" },
  },
  settings: "Settings",
  language: "Language",
  theme: "Theme",
  light: "Light",
  dark: "Dark",
  system: "System",
  reduce: "Reduce motion",
  close: "Close",
  toggleTheme: { dark: "Switch to dark theme", light: "Switch to light theme" },
  folders: "Folders",
  conversations: "Conversations",
  unread: "unread",
  starred: "starred",
  attachmentMark: "has attachments",
  messages: "{{ n }} messages",
  earlier: "Earlier messages",
  body: "Message body",
  english: "English",
  japanese: "日本語",
};

type Dict = typeof en;

const ja: Dict = {
  app: { title: "メール" },
  folder: { Inbox: "受信トレイ", Sent: "送信済み", Archive: "アーカイブ", Drafts: "下書き" },
  search: { placeholder: "メールを検索" },
  count: { one: "{{ n }} 件の会話", other: "{{ n }} 件の会話" },
  order: { newest: "新しい順", relevance: "関連度順" },
  empty: "一致する会話はありません",
  select: "会話を選択してください",
  action: { reply: "返信", archive: "アーカイブ", star: "スター", unstar: "スターを外す", unread: "未読にする", read: "既読にする" },
  view: { html: "HTML", plain: "テキスト" },
  remote: { blocked: "リモート画像はブロックされています", load: "画像を表示" },
  header: { from: "差出人", to: "宛先", cc: "Cc" },
  more: "他 {{ n }} 件",
  attachment: { open: "開く", save: "保存", attachments: "添付ファイル", preview: "画像のプレビュー" },
  compose: { to: "宛先", cc: "Cc", subject: "件名", body: "本文", wrote: "{{ date }}、{{ name }} さんが書きました:", title: "返信" },
  save: "下書きを保存",
  discard: "破棄",
  err: {
    to: { required: "宛先を入力してください", invalid: "メールアドレスではありません: {{ entry }}" },
    subject: { long: "200 文字以内で入力してください" },
    body: { long: "100,000 文字以内で入力してください" },
  },
  settings: "設定",
  language: "言語",
  theme: "テーマ",
  light: "ライト",
  dark: "ダーク",
  system: "システム",
  reduce: "動きを減らす",
  close: "閉じる",
  toggleTheme: { dark: "ダークテーマに切り替え", light: "ライトテーマに切り替え" },
  folders: "フォルダ",
  conversations: "会話",
  unread: "未読",
  starred: "スター付き",
  attachmentMark: "添付ファイルあり",
  messages: "{{ n }} 件のメッセージ",
  earlier: "以前のメッセージ",
  body: "本文",
  english: "English",
  japanese: "日本語",
};

export type Lang = "en" | "ja";

function flatten(d: object, prefix = "", out: Record<string, string> = {}): Record<string, string> {
  for (const [k, v] of Object.entries(d)) {
    if (typeof v === "string") out[prefix + k] = v;
    else flatten(v, `${prefix}${k}.`, out);
  }
  return out;
}

const dicts: Record<string, Record<string, string>> = { en: flatten(en), ja: flatten(ja) };

/** The text for `key` in `lang`, with `{{ name }}` filled from `args`. */
export function tr(lang: string, key: string, args: Record<string, string | number> = {}): string {
  const text = dicts[lang]?.[key] ?? dicts.en[key] ?? key;
  return text.replace(/\{\{ (\w+) \}\}/g, (_, name: string) => String(args[name] ?? ""));
}
