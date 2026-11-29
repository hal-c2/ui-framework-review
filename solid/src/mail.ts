// Messages as postal-mime reads them, reduced to what the list, search and
// threads need (SPEC §1, §3, §4). The full message is parsed again on open.
import PostalMime, { type Email } from "postal-mime";
import { htmlText, snippet, words } from "./text.ts";

export const FOLDERS = ["Inbox", "Sent", "Archive", "Drafts"] as const;
export type Folder = (typeof FOLDERS)[number];

export interface Addr {
  name: string;
  address: string;
}

export interface AttachmentInfo {
  name: string;
  type: string;
  size: number;
}

/** One message as the list and search see it; structured-clonable, so a worker can build it. */
export interface Summary {
  /** where the message was read: its folder in the store and its number there */
  home: Folder;
  file: string;
  mid: string;
  /** the conversation: first References id, else In-Reply-To, else its own Message-ID */
  root: string;
  references: string[];
  subject: string;
  from: Addr;
  date: number;
  snippet: string;
  attachments: AttachmentInfo[];
  /** search words per field, each list without repeats */
  subjectWords: string[];
  senderWords: string[];
  bodyWords: string[];
}

export interface Parsed {
  email: Email;
  hasHtml: boolean;
  text: string;
}

const unique = (ws: string[]) => [...new Set(ws)];

function header(email: Email, key: string): string {
  return email.headers.find((h) => h.key === key)?.value.trim() ?? "";
}

/** Parse one message. postal-mime fills `text` from the HTML (and `html` from the
 * text) when a part is missing, so which parts the message really has is read
 * from the parser's own record of the text types it met. */
export async function parse(raw: Uint8Array): Promise<Parsed> {
  const parser = new PostalMime({ attachmentEncoding: "arraybuffer" });
  const email = await parser.parse(raw);
  const met = (parser as unknown as { textTypes: Set<string> }).textTypes;
  const hasPlain = met.has("plain");
  const hasHtml = met.has("html");
  const text = hasPlain ? (email.text ?? "") : hasHtml ? htmlText(email.html ?? "") : "";
  return { email, hasHtml, text };
}

export function isAttachment(a: Email["attachments"][number]): boolean {
  return a.disposition === "attachment";
}

export function summarise(home: Folder, file: string, { email, text }: Parsed): Summary {
  const mid = email.messageId?.trim() || header(email, "message-id");
  const refs = header(email, "references").split(/\s+/).filter(Boolean);
  const irt = header(email, "in-reply-to");
  const from = { name: email.from?.name ?? "", address: email.from?.address ?? "" };
  return {
    home,
    file,
    mid,
    root: refs[0] ?? (irt || mid),
    references: refs.length ? refs : irt ? [irt] : [],
    subject: email.subject ?? "",
    from,
    date: email.date ? Date.parse(email.date) : 0,
    snippet: snippet(text),
    attachments: email.attachments.filter(isAttachment).map((a) => ({
      name: a.filename ?? "",
      type: a.mimeType,
      size: (a.content as ArrayBuffer).byteLength,
    })),
    subjectWords: unique(words(email.subject ?? "")),
    senderWords: unique(words(`${from.name} ${from.address}`)),
    bodyWords: unique(words(text)),
  };
}
