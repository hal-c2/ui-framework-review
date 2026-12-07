// Writes <dir>/ljos-site.json (default app/), the manifest `ljos-web build-site` asks for,
// of app/ as it stands. Same shape as ljos-web's own site tests write
// (packages/runtime/site-tests/bundle.js): every file with its size, the
// modules its qmldirs name, the imports its QML and Ljós files name, ljos-web's commit.
// Run again after any change under app/ — the builder refuses a file the
// manifest does not say, or one whose size changed.
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const dir = process.argv[2] ?? join(import.meta.dirname, "app");
const clone = process.env.LJOS_WEB_DIR ?? "";
const head = spawnSync("git", ["-C", clone, "rev-parse", "HEAD"], { encoding: "utf8" });
const commit = head.status === 0 ? head.stdout.trim() : "0".repeat(40);

function files(directory, prefix = "") {
  return readdirSync(directory, { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory() ? files(join(directory, entry.name), `${prefix}${entry.name}/`) : [`${prefix}${entry.name}`],
  );
}

const paths = files(dir).filter((path) => path !== "ljos-site.json").sort();
const modules = [];
const blocks = [];
for (const path of paths.filter((path) => path.endsWith("qmldir"))) {
  const text = readFileSync(join(dir, path), "utf8");
  const module = text.match(/^module\s+(\S+)/m)?.[1];
  if (module) modules.push({ module, qmldir: path });
  for (const [, name, file] of text.matchAll(/^# block (\S+) \S+ (\S+)/gm)) {
    blocks.push({ block: `${module}.${name}`, file: path.replace(/qmldir$/, file) });
  }
}
const own = new Set(modules.map(({ module }) => module));
const imports = new Set();
for (const path of paths.filter((path) => /\.(?:qml|ljos)$/.test(path))) {
  for (const [, uri] of readFileSync(join(dir, path), "utf8").matchAll(/^\s*import\s+([A-Za-z_][\w.]*)/gm)) {
    if (!own.has(uri)) imports.add(uri);
  }
}
const written = {
  format: "ljos-site",
  version: 1,
  target: "web",
  entry: "Main.ljos",
  ...(paths.includes("theme.json") ? { theme: "theme.json" } : {}),
  blocks,
  files: paths.map((path) => ({ path, bytes: statSync(join(dir, path)).size })),
  left_out: [],
  modules,
  imports: [...imports].sort(),
  ljos_web: commit,
};
writeFileSync(join(dir, "ljos-site.json"), `${JSON.stringify(written, null, 2)}\n`);
console.log(`app/ljos-site.json: ${paths.length} files, imports: ${written.imports.join(", ")}`);
