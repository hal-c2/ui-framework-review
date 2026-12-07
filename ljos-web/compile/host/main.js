// ljos-web-compile: the mail app's QML and TypeScript compiled in the page
// by ljos-web's wasm compiler (`ljos-web/compiler`), then mounted. The page
// ships the runtime only; it fetches the app's sources from src/ (listed by
// src/files.json) and compiles them before the first paint.
import "ljos-web/style.css";
import { mount } from "ljos-web/object";
import { createCompiler } from "ljos-web/compiler";
import { modules } from "ljos-web/compiler/modules";
import { startInSource, startLanguages } from "ljos-host:languages";

const base = new URL("src/", document.baseURI).href;
const text = (path) =>
  fetch(new URL(path, base)).then((answer) => {
    if (!answer.ok) throw new Error(`${path}: ${answer.status}`);
    return answer.text();
  });

startInSource("en");

const compiler = createCompiler({
  // The default module list leaves Ljós's controls out: a module the page
  // gives is one the compile may import.
  modules: {
    ...modules,
    "ljos-web/Ljos/Controls": () => import("ljos-web/Ljos/Controls"),
    "ljos-web/Ljos/Controls/Basic": () => import("ljos-web/Ljos/Controls/Basic"),
    "ljos-web/Ljos/Design": () => import("ljos-web/Ljos/Design"),
  },
  base,
});

const paths = JSON.parse(await text("files.json"));
const files = Object.fromEntries(await Promise.all(paths.map(async (path) => [path, await text(path)])));
const started = performance.now();
const made = await compiler.compile({ files, entry: "Main.ljos", aliases: [] });
globalThis.__ljosCompileMs = performance.now() - started;
console.log(`compiled in the page: ${Math.round(globalThis.__ljosCompileMs)} ms`);
if (made.diagnostics) {
  const shown = made.diagnostics.map((d) => `${d.file}:${d.line}:${d.column}: ${d.message}`).join("\n");
  document.getElementById("app").textContent = shown;
  throw new Error(`compile failed:\n${shown}`);
}
for (const warning of made.warnings ?? []) console.warn(warning);
mount(made.component, document.getElementById("app"));
startLanguages({ source: "en", key: "ljos-mail:language", catalogs: { ja: () => text("i18n/ja.po") } });
