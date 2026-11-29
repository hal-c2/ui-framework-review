// A saved reply as an RFC 5322 message: UTF-8, quoted-printable body, encoded words
// for a non-ASCII subject (SPEC §5).
import { ME, NOW } from "./format.ts";

export interface DraftInput {
  to: string;
  cc: string;
  subject: string;
  body: string;
  inReplyTo: string;
  references: string[];
  seq: number;
}

const enc = new TextEncoder();
const hex = (b: number) => `=${b.toString(16).toUpperCase().padStart(2, "0")}`;

export function quotedPrintable(text: string): string {
  return text
    .split(/\r?\n/)
    .map((line) => {
      const bytes = enc.encode(line);
      let out = "";
      let width = 0;
      bytes.forEach((b, i) => {
        const last = i === bytes.length - 1;
        const plain = (b >= 33 && b <= 126 && b !== 61) || ((b === 32 || b === 9) && !last);
        const piece = plain ? String.fromCharCode(b) : hex(b);
        if (width + piece.length > 75) {
          out += "=\r\n";
          width = 0;
        }
        out += piece;
        width += piece.length;
      });
      return out;
    })
    .join("\r\n");
}

function headerText(value: string): string {
  if (/^[\x20-\x7e]*$/.test(value)) return value;
  const b64 = btoa(String.fromCharCode(...enc.encode(value)));
  return `=?UTF-8?B?${b64}?=`;
}

export function draftMessage(d: DraftInput): string {
  const date = new Date(NOW).toUTCString().replace("GMT", "+0000");
  const headers = [
    `From: ${ME.name} <${ME.address}>`,
    `To: ${headerText(d.to)}`,
    ...(d.cc.trim() ? [`Cc: ${headerText(d.cc)}`] : []),
    `Subject: ${headerText(d.subject)}`,
    `Date: ${date}`,
    `Message-ID: <draft-${d.seq}.${NOW.toString(36)}@mail.example.com>`,
    `In-Reply-To: ${d.inReplyTo}`,
    `References: ${[...d.references, d.inReplyTo].join(" ")}`,
    "MIME-Version: 1.0",
    "Content-Type: text/plain; charset=utf-8",
    "Content-Transfer-Encoding: quoted-printable",
  ];
  return `${headers.join("\r\n")}\r\n\r\n${quotedPrintable(d.body)}\r\n`;
}

const ADDRESS = /^[^\s@<>,]+@[^\s@<>,]+\.[^\s@<>,]+$/;

/** Each comma-separated entry is `name <local@domain>` or `local@domain`; the first that is not. */
export function badAddress(list: string): string | undefined {
  for (const raw of list.split(",")) {
    const entry = raw.trim();
    if (!entry) continue;
    const named = /^(.*)<([^<>]*)>$/.exec(entry);
    if (!ADDRESS.test(named ? named[2].trim() : entry)) return entry;
  }
  return undefined;
}

export const hasAddress = (list: string) => list.split(",").some((e) => e.trim());
