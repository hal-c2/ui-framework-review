// A plain dictionary per language, run through @solid-primitives/i18n's
// flatten + translator + template resolver. No ICU: plurals are two keys.
import { createMemo, createSignal } from "solid-js";
import * as i18n from "@solid-primitives/i18n";
import type { Lang } from "./types";

const en = {
  app: { title: "Inbox" },
  nav: { inbox: "Inbox", assigned: "Assigned to me", starred: "Starred", closed: "Closed", labels: "Labels" },
  search: { placeholder: "Search issues" },
  sort: { label: "Sort", updated: "Updated", created: "Created", priority: "Priority", title: "Title" },
  new: "New issue",
  count: { one: "{{n}} issue", other: "{{n}} issues" },
  empty: "No issues match",
  select: "Select an issue",
  tab: { conversation: "Conversation", edit: "Edit", insights: "Insights" },
  status: { open: "Open", closed: "Closed" },
  action: { close: "Close issue", reopen: "Reopen" },
  field: { title: "Title", tags: "Tags", priority: "Priority", assignee: "Assignee", body: "Description" },
  priority: { 0: "Urgent", 1: "High", 2: "Normal", 3: "Low" },
  nobody: "Nobody",
  save: "Save",
  cancel: "Cancel",
  err: {
    title: { required: "Title is required", long: "At most 120 characters" },
    tags: { bad: "Tags are lowercase words", many: "At most 6 tags" },
    body: { long: "At most 10 000 characters" },
  },
  settings: "Settings",
  language: "Language",
  theme: "Theme",
  light: "Light",
  dark: "Dark",
  system: "System",
  reduce: "Reduce motion",
  close: "Close",
  toggleTheme: "Toggle theme",
  chart: { title: "Created per week", status: "By status", priority: "By priority" },
  ago: { days: "{{n}} days ago", day: "1 day ago", hours: "{{n}} hours ago", hour: "1 hour ago", now: "just now" },
  by: "by",
  comments: "comments",
  starredMark: "Starred",
  list: "Issues",
};
const ja: typeof en = {
  app: { title: "受信トレイ" },
  nav: { inbox: "受信トレイ", assigned: "自分の担当", starred: "スター付き", closed: "クローズ済み", labels: "ラベル" },
  search: { placeholder: "課題を検索" },
  sort: { label: "並べ替え", updated: "更新日", created: "作成日", priority: "優先度", title: "タイトル" },
  new: "新しい課題",
  count: { one: "{{n}} 件", other: "{{n}} 件" },
  empty: "一致する課題はありません",
  select: "課題を選択してください",
  tab: { conversation: "会話", edit: "編集", insights: "分析" },
  status: { open: "オープン", closed: "クローズ" },
  action: { close: "課題をクローズ", reopen: "再オープン" },
  field: { title: "タイトル", tags: "タグ", priority: "優先度", assignee: "担当者", body: "説明" },
  priority: { 0: "緊急", 1: "高", 2: "中", 3: "低" },
  nobody: "未割り当て",
  save: "保存",
  cancel: "キャンセル",
  err: {
    title: { required: "タイトルは必須です", long: "120 文字以内で入力してください" },
    tags: { bad: "タグは半角小文字の単語にしてください", many: "タグは 6 個までです" },
    body: { long: "10,000 文字以内で入力してください" },
  },
  settings: "設定",
  language: "言語",
  theme: "テーマ",
  light: "ライト",
  dark: "ダーク",
  system: "システム",
  reduce: "動きを減らす",
  close: "閉じる",
  toggleTheme: "テーマを切り替える",
  chart: { title: "週ごとの作成数", status: "ステータス別", priority: "優先度別" },
  ago: { days: "{{n}} 日前", day: "1 日前", hours: "{{n}} 時間前", hour: "1 時間前", now: "たった今" },
  by: "作成者",
  comments: "コメント",
  starredMark: "スター付き",
  list: "課題",
};

const dicts = { en: i18n.flatten(en), ja: i18n.flatten(ja) };
export const [lang, setLang] = createSignal<Lang>("en");
const dict = createMemo(() => dicts[lang()]);
export const t = i18n.translator(dict, i18n.resolveTemplate);
export type Key = Parameters<typeof t>[0];
