export interface Issue {
  id: number; key: string; title: string; author: string; assignee: string; avatar: string;
  status: "open" | "closed"; priority: number; tags: string[]; starred: boolean; comments: number;
  created: string; updated: string; body: string;
  // derived once at load: lowercase search text and epoch milliseconds
  hay: string; cMs: number; uMs: number;
}
export type Lang = "en" | "ja";
export type ThemeMode = "light" | "dark" | "system";
export type SortKey = "updated" | "created" | "priority" | "title";
export type Tab = "conversation" | "edit" | "insights";
