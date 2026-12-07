// The web entries' search check. A page has no command line (ljos-web's
// App.arguments is always empty), so the page's own modules run here in
// Node instead, on the store the page fetches: source/mbox.ts splits the
// folders' mboxes as Source.ljos does, logic/mail.lts indexes and searches,
// logic/check.ts prints each case, the web's source/base64.ts decodes.
// Node strips TypeScript's types but has no `match` or `is`, so the
// modules are first compiled to JavaScript by the qmlc the build uses,
// into app/.node/, as the page's are.
//
//   ljos-web/build.sh app                    # puts app/ together
//   LJOS_WEB_DIR=… QMLC=… node ljos-web/search-check.mjs ljos-web/app <store> > log
//   python3 ljos/check-search.py small|large log
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [app, store] = process.argv.slice(2);
if (!app || !store) throw new Error("usage: search-check.mjs <app dir> <store dir>");
const { QMLC, LJOS_WEB_DIR } = process.env;
if (!QMLC || !LJOS_WEB_DIR) throw new Error("set QMLC and LJOS_WEB_DIR as for build.sh");

// What `match` and `is` lower to: the runtime's own module.
const sugar = pathToFileURL(resolve(LJOS_WEB_DIR, "packages/runtime/compiler/sugar.js")).href;
const out = resolve(app, ".node");
for (const dir of ["logic", "source"]) {
  const from = resolve(app, dir);
  const to = join(out, dir);
  mkdirSync(to, { recursive: true });
  const files = readdirSync(from).filter((f) => /\.l?ts$/.test(f)).map((f) => join(from, f));
  execFileSync(QMLC, ["--emit", "js", "--out-dir", to, "--root", resolve(app), ...files], { stdio: ["ignore", "ignore", "inherit"] });
  // qmlc keeps each import as written; Node needs the files it wrote.
  for (const f of readdirSync(to)) {
    const path = join(to, f);
    const js = readFileSync(path, "utf8")
      .replace(/(from |import )"((?:\.\.?\/)[^"]*\.l?ts)"/g, '$1"$2.js"')
      .replaceAll('"ljos-web/compiler/sugar"', JSON.stringify(sugar));
    writeFileSync(path, js);
  }
}
const load = (path) => import(pathToFileURL(join(out, `${path}.js`)).href);
const Mbox = await load("source/mbox.ts");
const Flags = await load("logic/flags.ts");
const Mail = await load("logic/mail.lts");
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
