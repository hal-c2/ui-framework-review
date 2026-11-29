// The web entries' search check. A page has no command line (ljos-web's
// App.arguments is always empty), so the page's own modules run here in
// Node instead, on the store the page fetches: source/mbox.ts splits the
// folders' mboxes as Source.qml does, logic/mail.ts indexes and searches,
// logic/check.ts prints each case, the web's source/base64.ts decodes.
//
//   ljos-web/build.sh app                    # puts app/ together
//   node ljos-web/search-check.mjs ljos-web/app <store> > log
//   python3 ljos/check-search.py small|large log
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [app, store] = process.argv.slice(2);
if (!app || !store) throw new Error("usage: search-check.mjs <app dir> <store dir>");
const load = (path) => import(pathToFileURL(resolve(app, path)).href);
const Mbox = await load("source/mbox.ts");
const Flags = await load("logic/flags.ts");
const Mail = await load("logic/mail.ts");
const Check = await load("logic/check.ts");

const read = (name) => readFileSync(resolve(store, name), "utf8");
const flags = Flags.parse(read("flags.json"));
const box = Mail.box();
for (const folder of ["Inbox", "Sent", "Archive", "Drafts"]) {
  const messages = Mbox.split(read(`${folder}.mbox`));
  messages.forEach((raw, i) => {
    const file = Mbox.fileName(folder, i);
    Mail.add(box, Mail.folderOf(folder), file, raw, Flags.of(flags, file), false);
  });
}
for (let i = 0; i < Check.count; i += 1) Check.run(box, i);
