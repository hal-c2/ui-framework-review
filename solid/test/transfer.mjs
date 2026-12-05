// Posts a worker slice's bodies the way src/worker.ts does, through a real MessageChannel with
// `transferOf`'s list, and checks what arrives:
//   node test/transfer.mjs
// The message has the three kinds of kept part: an inline image with a Content-ID (an ArrayBuffer
// from postal-mime), a plain attachment, and a calendar attachment, which postal-mime re-encodes
// as a Uint8Array. A view in a transfer list is a DataCloneError, so a regression that hands the
// view over instead of a whole buffer fails here, as it would fail the app's start-up.
import { bodyOf, parse, transferOf } from "../src/mail.ts";

const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==", "base64");
const raw = [
  "From: Ada <ada@example.com>", "To: Ben <ben@example.com>", "Subject: parts", "MIME-Version: 1.0",
  'Content-Type: multipart/mixed; boundary="m"', "",
  "--m", 'Content-Type: multipart/related; boundary="r"', "",
  "--r", "Content-Type: text/html; charset=utf-8", "", '<p>hi <img src="cid:dot@x"></p>',
  "--r", "Content-Type: image/png", "Content-ID: <dot@x>", "Content-Transfer-Encoding: base64", "", png.toString("base64"),
  "--r--",
  "--m", 'Content-Type: text/plain; charset=utf-8; name="notes.txt"', 'Content-Disposition: attachment; filename="notes.txt"', "", "plain notes",
  "--m", 'Content-Type: text/calendar; charset=iso-8859-1; method=REQUEST; name="invite.ics"',
  'Content-Disposition: attachment; filename="invite.ics"', "Content-Transfer-Encoding: quoted-printable", "",
  "BEGIN:VCALENDAR", "SUMMARY:Caf=E9", "END:VCALENDAR",
  "--m--", "",
].join("\r\n");

let failed = 0;
const check = (name, ok, detail = "") => {
  console.log(`${ok ? "ok  " : "FAIL"} ${name}${detail ? `: ${detail}` : ""}`);
  if (!ok) failed++;
};

const parsed = await parse(new TextEncoder().encode(raw));
const ics = parsed.email.attachments.find((a) => a.mimeType === "text/calendar");
check("postal-mime re-encodes the calendar part as a view (the case under test)", ArrayBuffer.isView(ics?.content));

const bodies = [bodyOf(parsed), bodyOf(parsed)];
const transfer = transferOf(bodies);
check("the transfer list holds whole ArrayBuffers only", transfer.every((b) => b instanceof ArrayBuffer && !ArrayBuffer.isView(b)));
check("each buffer is listed once", transfer.length === new Set(transfer).size, `${transfer.length} buffers`);
const sent = bodies[0].parts.map((p) => Buffer.from(new Uint8Array(p.bytes))); // copies, kept after the transfer
// What has to move, read off the parts themselves rather than from `transferOf`, so a list that
// leaves a buffer out (and lets postMessage copy it) fails below.
const expected = bodies.flatMap((b) => b.parts.map((p) => p.bytes));
check("every part's bytes are a whole ArrayBuffer", expected.length > 0 && expected.every((b) => b instanceof ArrayBuffer), `${expected.length} parts`);

const { port1, port2 } = new MessageChannel();
const got = new Promise((r) => port2.once("message", r));
try {
  port1.postMessage({ summaries: [], bodies }, transfer);
  check("postMessage takes the list", true);
} catch (e) {
  check("postMessage takes the list", false, String(e));
}
const done = await Promise.race([got, new Promise((r) => setTimeout(() => r(null), 2000))]);
port1.close();
port2.close();
check("the slice arrives", done != null);
const copied = expected.filter((b) => b.byteLength > 0).length;
check("every part's buffer moved instead of being copied", copied === 0, `${copied} of ${expected.length} copied`);
const parts = done?.bodies?.[0]?.parts ?? [];
const want = { "": png, "notes.txt": Buffer.from("plain notes"), "invite.ics": Buffer.from("BEGIN:VCALENDAR\nSUMMARY:Café\nEND:VCALENDAR\n") /* decoded from Latin-1, re-encoded as UTF-8 */ };
for (const [name, bytes] of Object.entries(want)) {
  const p = parts.find((x) => x.name === name);
  const at = sent.findIndex((_, i) => bodies[0].parts[i].name === name);
  check(`${name || "the cid:dot@x image"} arrives with its bytes`, p != null && Buffer.from(p.bytes).equals(sent[at]) && sent[at].equals(bytes),
    p ? `${p.bytes.byteLength} bytes` : "missing");
}
console.log(failed ? `transfer: ${failed} failed` : "transfer: all passed");
process.exit(failed ? 1 : 0);
