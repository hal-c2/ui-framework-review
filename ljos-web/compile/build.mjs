// Builds ljos-web-compile: host/ (a page that compiles the mail app in the
// browser with ljos-web's wasm compiler) built by the clone's Vite into
// <out>/, and the app's sources copied to <out>/src/ for the page to fetch,
// with src/files.json listing them.
//
//   LJOS_WEB_DIR=<clone> QMLC=<qmlc> node compile/build.mjs <app> <out>
//
// The clone needs `mise run packages`, `build:compiler` and
// `build:wasm-compiler`. Ljós's own QML modules (Ljos.Controls, Ljos.Design)
// are the runtime's library and are compiled ahead of time by the plugin,
// as build:site does; only the app is compiled in the page.
import { cpSync, existsSync, mkdirSync, readdirSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const here = import.meta.dirname;
const [app, out] = process.argv.slice(2).map((p) => resolve(p));
if (!app || !out) throw new Error("usage: build.mjs <app> <out>");
const clone = process.env.LJOS_WEB_DIR;
if (!clone) throw new Error("LJOS_WEB_DIR names the ljos-web clone");
const qmlc = process.env.QMLC;
if (!qmlc) throw new Error("QMLC names the clone's qmlc");
const runtime = join(clone, "packages/runtime");
if (!existsSync(join(runtime, "compiler/ljos_web_compiler.wasm"))) throw new Error("no compiler wasm: mise run build:wasm-compiler in the clone");

// The page imports `ljos-web/…`: the clone's runtime package, linked.
const link = join(here, "host/node_modules/ljos-web");
if (!existsSync(link)) {
  mkdirSync(dirname(link), { recursive: true });
  symlinkSync(runtime, link);
}

const { build } = await import(pathToFileURL(join(runtime, "node_modules/vite/dist/node/index.js")).href);
const { default: qml } = await import(pathToFileURL(join(runtime, "vite.js")).href);
await build({
  configFile: false,
  root: join(here, "host"),
  base: "./",
  logLevel: "warn",
  plugins: [qml({ qmlc, styles: "ljos" })],
  resolve: {
    alias: {
      // Solid's signals, the default kernel, as build:site picks it.
      "#kernel": join(runtime, "kernel/solid.js"),
      "ljos-host:languages": join(runtime, "site-languages.js"),
      "ljos-web/style.css": join(runtime, "style.css"),
    },
    dedupe: ["solid-js", "@solidjs/web", "@solidjs/signals"],
  },
  build: { outDir: out, emptyOutDir: true, target: "es2022" },
});

// Every Ljós, QML, TypeScript (.ts and .lts) and catalogue file of the app, by its path in it.
function walk(dir, prefix = "") {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? walk(join(dir, e.name), `${prefix}${e.name}/`) : [`${prefix}${e.name}`],
  );
}
const files = walk(app).filter((p) => /\.(ljos|qml|l?ts|po)$/.test(p) || p.endsWith("qmldir")).sort();
const src = join(out, "src");
for (const p of files) {
  mkdirSync(dirname(join(src, p)), { recursive: true });
  cpSync(join(app, p), join(src, p));
}
writeFileSync(join(src, "files.json"), JSON.stringify(files.filter((p) => !p.endsWith(".po"))));
console.log(`built ${out}: ${files.length} source files`);
