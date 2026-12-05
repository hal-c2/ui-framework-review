// Where the mail core takes a stylesheet's rules to start and end, and
// which `@property` rules it takes to register, against Chromium.
//
// Generates seeded stylesheets (registrations, stray `;`, `<!--`, `}`,
// at-rules with and without blocks, group rules nested two deep, conditions
// in their preludes testing the names read (`@supports (--v: "…")`,
// `@container style(--i: url(…))`, `style(--i: "…")`, `style(--w: var(--i))`,
// `@media (--w: 1)`), an image's `type(var(--t))`, URLs used again so a style
// query can hold, `image-set()`s on `body`, the container the queries read,
// compared with each other and read through `--u`
// (`style(--a: var(--b))`, `style(--a: image-set(var(--u)))`), rare
// unbalanced input) behind one rule that reads them, has
// `tests/rule_lists.rs` sanitise each, and loads both in Chromium:
//
// - unsafe: the sanitised sheet changes a text (`--v` and `--w`, and what
//   `content` shows, compared exactly: they keep the sender's URLs; a group
//   often sets `#c`'s `content`, so a condition that holds where it did not,
//   or the other way, shows) or which registration wins for `--i` (compared
//   with its URLs rewritten), or leaves a remote URL where an image reads it;
// - lossy: an image the sanitised sheet shows is not the original's,
//   rewritten;
// - with --blocked, every `http://r/N` comes to nothing, as before Load
//   images: the texts and what `content` shows are compared as above, and no
//   image may read a remote URL (CodeRabbit 4810423656: two URLs a style
//   query tells apart must stay apart); `--i` and the images, all nothing,
//   are not compared;
// - with --model, where `css_rules` puts the top-level rules (each, parsed
//   alone, makes as many rules as it does in the sheet), whether the
//   `@property` rules it takes to register are the ones in Chromium's CSSOM,
//   and whether the winner it gives each name, layer by layer and among
//   those whose `@supports`/`@media` conditions hold (as Chromium evaluates
//   them), is the one Chromium's cascade uses.
//
//   node check/rule-lists.mjs --bin <rule_lists test binary> [--seed 11]
//     [--count 3000] [--model] [--blocked] [--out result.json]
//
// Chromium runs with no network: in `unshare -rn` with lo up.

import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";

const require = createRequire(new URL("../../../harness/web/package.json", import.meta.url));
const { chromium } = require("playwright");

const args = process.argv.slice(2);
const arg = (name, fallback) => {
  const i = args.indexOf(`--${name}`);
  return i < 0 ? fallback : args[i + 1];
};
const bin = arg("bin");
const seed = Number(arg("seed", "11"));
const count = Number(arg("count", "3000"));
const model = args.includes("--model");
const blocked = args.includes("--blocked");
const outFile = arg("out");
if (!bin) throw new Error("--bin names the rule_lists test binary");

function mulberry32(a) {
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// `--v` and `--w` are text and an image, so they get shadows; `--i` is only
// an image, so its strings are rewritten in place.
const PREFIX =
  "#a{content:var(--v);background-image:image-set(var(--v))}" +
  "#b{content:var(--w);background-image:image-set(var(--w))}" +
  "#c{background-image:image-set(var(--i))}" +
  // What an image's `type()` reads is a MIME type, never rewritten.
  '#c{--t:"image/png"}';
const BOX = { "--v": "#a", "--w": "#b", "--i": "#c" };

function sheet(rnd) {
  let n = 0;
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const chance = (p) => rnd() < p;
  const gap = () => pick(["", " ", " ", "\n", "/*c*/"]);
  // A URL generated before, so a condition can hold where it is tested.
  const old = () => 1 + Math.floor(rnd() * Math.max(n, 1));
  // Now and then one generated before, so two names can hold one URL.
  const url = () => (n && chance(0.2) ? old() : ++n);
  const value = (name) =>
    name === "--i" && chance(0.7) ? `url(http://r/${url()})` : `"http://r/${url()}"`;
  const reg = () => {
    const name = pick(["--v", "--w", "--i"]);
    const at = chance(0.1) ? "@PROPERTY" : "@property";
    return `${at} ${name}${gap()}{syntax:"*";inherits:${pick(["true", "false"])};initial-value:${value(name)};}`;
  };
  const decl = () => {
    const name = pick(["--v", "--w", "--i"]);
    const v = name === "--i" && chance(0.3) ? `"http://r/${url()}" type(var(--t))` : value(name);
    return `${BOX[name]}{${name}:${v}${chance(0.2) ? " !important" : ""}}`;
  };
  // On `body`, which every `#c` rule's style query reads (CodeRabbit
  // 4810935232): `--a` and `--b` are `image-set()`s of a URL or of `--u`,
  // which `--b`'s and the query's `image-set(var(--u))` read through its
  // shadow, so two that held one URL must still hold one nothing. Mostly
  // URLs generated before, so the queries hold often.
  const bodyDecl = () => {
    // An image that reads one, so `--b` gets a shadow of its own.
    if (chance(0.15)) return "#c{background-image:var(--b)}";
    const near = () => `"http://r/${chance(0.6) ? old() : url()}"`;
    const set = () => (chance(0.5) ? "image-set(var(--u))" : `image-set(${near()})`);
    const decls = [];
    if (chance(0.7)) decls.push(`--u:${near()}`);
    if (chance(0.7)) decls.push(`--a:${set()}`);
    if (chance(0.7)) decls.push(`--b:${set()}`);
    return `body{${decls.join(";")}}`;
  };
  const stray = () => pick([";", "<!--", "-->", "}"]);
  const atRule = () => pick(["@layer a, b;", "@foo;", "@foo bar {}", "@foo x"]);
  const inner = () => pick(["color: red;", "--x: {a:b}"]);
  let g = 0;
  const group = (depth) => {
    const head = pick([
      `@supports (--v:"http://r/${old()}")`,
      `@supports not ((--w: x) or (--v:"http://r/${old()}"))`,
      `@container style(--v: "http://r/${old()}")`,
      `@container style(--i: url(http://r/${old()}))`,
      `@container style(--i: "http://r/${old()}")`,
      // What a query reads through `var()` it compares (CodeRabbit
      // 4810423653): `--i` is only an image elsewhere.
      "@container style(--w: var(--i))",
      "@container style(--v: var(--x, var(--i)))",
      "@container style(--a: var(--b))",
      "@container style(--a: image-set(var(--u)))",
      `@container style(--b: image-set("http://r/${old()}"))`,
      "@media (--w: 1)",
      "@media all",
      "@supports (color:red)",
      "@layer q",
      "@scope (body)",
      "@starting-style",
      ".a",
      "@font-face",
    ]);
    const items = [];
    const k = 1 + Math.floor(rnd() * 3);
    for (let i = 0; i < k; i++) items.push(item(depth + 1, true));
    if (chance(0.6)) items.push(`#c{content:"g${++g}"}`);
    return `${head}${gap()}{${items.join(gap())}}`;
  };
  const item = (depth, nested) => {
    const r = rnd();
    if (r < 0.32) return reg();
    if (r < 0.42) return chance(0.4) ? bodyDecl() : decl();
    if (r < 0.47) return pick([".z{color:red}", "#y{}"]);
    if (r < 0.6) return stray();
    if (r < 0.68) return atRule();
    if (r < 0.8) return depth < 2 ? group(depth) : reg();
    if (r < 0.93) return nested || chance(0.5) ? inner() : reg();
    if (r < 0.95) return pick(["(", "[", "{", '"abc\n', "url(x y)"]);
    return reg();
  };
  const items = [PREFIX];
  const k = 2 + Math.floor(rnd() * 8);
  for (let i = 0; i < k; i++) items.push(item(0, false));
  if (chance(0.02)) items.push("/* open");
  return items.join(gap());
}

const rnd = mulberry32(seed);
const sheets = Array.from({ length: count }, () => sheet(rnd));

// The mail core's reading of each.
const dir = mkdtempSync(join(process.env.TMPDIR || tmpdir(), "rule-lists-"));
writeFileSync(join(dir, "in.json"), JSON.stringify(sheets));
execFileSync(bin, ["--ignored", "--exact", "dump", "--test-threads", "1"], {
  env: {
    ...process.env,
    RULE_LISTS_IN: join(dir, "in.json"),
    RULE_LISTS_OUT: join(dir, "out.json"),
    ...(blocked ? { RULE_LISTS_BLOCKED: "1" } : {}),
  },
  stdio: ["ignore", "ignore", "inherit"],
});
const core = JSON.parse(readFileSync(join(dir, "out.json"), "utf8"));

// Chromium's.
const browser = await chromium.launch();
const page = await browser.newPage();
await page.setContent('<!doctype html><div id="a"></div><div id="b"></div><div id="c"></div><div id="y"></div>');
const read = (batch) =>
  page.evaluate((batch) => {
    const box = ["a", "b", "c"].map((id) => document.getElementById(id));
    const y = document.getElementById("y");
    const NAMES = ["--v", "--w", "--i", "--mail-image--v", "--mail-image--w", "--mail-image--i"];
    const style = (text) => {
      const s = document.createElement("style");
      s.textContent = text;
      document.head.append(s);
      return s;
    };
    const look = (text) => {
      const s = style(text);
      const rules = s.sheet.cssRules.length;
      // The `@property` rules Chromium kept, in order, with their layer depth
      // and whether the conditions of the groups they sit in hold, as
      // Chromium evaluates them: `@supports` and `@media` register only
      // when theirs does; `@container` registers whatever its query says.
      const registers = [];
      const holds = (r) =>
        r instanceof CSSSupportsRule
          ? CSS.supports(r.conditionText)
          : r instanceof CSSMediaRule
            ? matchMedia(r.media.mediaText).matches
            : true;
      const walk = (list, depth, on) => {
        for (const r of list) {
          if (r instanceof CSSPropertyRule) {
            registers.push([r.name, (r.initialValue.match(/r\/(\d+)/) || [])[1] ?? "?", depth, on]);
          } else if (r.cssRules) {
            walk(r.cssRules, depth + (r instanceof CSSLayerBlockRule ? 1 : 0), on && holds(r));
          }
        }
      };
      walk(s.sheet.cssRules, 0, true);
      const cy = getComputedStyle(y);
      const seen = {
        rules,
        registers,
        content: box.map((b) => getComputedStyle(b).content),
        image: box.map((b) => getComputedStyle(b).backgroundImage),
        y: Object.fromEntries(NAMES.map((n) => [n, cy.getPropertyValue(n)])),
      };
      s.remove();
      return seen;
    };
    const rules = (text) => {
      const s = style(text);
      const n = s.sheet.cssRules.length;
      s.remove();
      return n;
    };
    const clean = () => NAMES.every((n) => getComputedStyle(y).getPropertyValue(n) === "");
    return batch.map(({ css, out, items }) => ({
      orig: look(css),
      san: look(out),
      items: items && items.map(([s, e]) => rules(css.slice(s, e))),
      clean: clean(),
    }));
  }, batch);

const seen = [];
const BATCH = 100;
for (let i = 0; i < sheets.length; i += BATCH) {
  const batch = sheets.slice(i, i + BATCH).map((css, j) => ({
    css,
    out: core[i + j].out,
    items: model ? core[i + j].rules : undefined,
  }));
  seen.push(...(await read(batch)));
}
await browser.close();

// What the original would be with `http://r/N` rewritten to `data:,N`, and
// Chromium's serialisation of `url(…)` with or without quotes made one: for
// `--i` and the images only, which are rewritten; a text that changes so is
// a text rewritten (CodeRabbit 4810103659).
const norm = (s) => s.replaceAll("http://r/", "data:,").replace(/url\("([^"]*)"\)/g, "url($1)");
const num = (s) => (s.match(/r\/(\d+)/) || [])[1] ?? null;
const found = { unsafe: [], lossy: [], rules: [], registers: [], winners: [], dirty: 0 };
sheets.forEach((css, i) => {
  const { orig, san, items, clean } = seen[i];
  const out = core[i].out;
  if (!clean) found.dirty++;
  const changed = ["--v", "--w"].filter((n) => orig.y[n] !== san.y[n]);
  if (!blocked && norm(orig.y["--i"]) !== norm(san.y["--i"])) changed.push("--i");
  orig.content.forEach((c, k) => c !== san.content[k] && changed.push(`content #${"abc"[k]}`));
  // `--i` a condition tests keeps the sender's URLs, and images read its
  // shadow; otherwise it is rewritten in place and images read it.
  const iRead = out.includes("--mail-image--i") ? [] : [san.y["--i"]];
  const leaks = [
    ...san.image,
    ...iRead,
    san.y["--mail-image--v"],
    san.y["--mail-image--w"],
    san.y["--mail-image--i"],
  ].some((v) => v.includes("http"));
  if (changed.length || leaks) found.unsafe.push({ i, css, out, changed, leaks, orig, san });
  else if (!blocked && orig.image.some((im, k) => norm(im) !== norm(san.image[k]))) {
    found.lossy.push({ i, css, out, orig: orig.image, san: san.image });
  }
  if (!model) return;
  const sum = items.reduce((a, b) => a + b, 0);
  if (sum !== orig.rules) found.rules.push({ i, css, whole: orig.rules, items: items.join("+"), at: core[i].rules });
  const ours = core[i].registers.map(([name, at]) => {
    const m = css.slice(at).match(/initial-value:(?:"http:\/\/r\/(\d+)"|url\(http:\/\/r\/(\d+)\))/);
    return [name, m ? (m[1] ?? m[2]) : "?"];
  });
  const theirs = orig.registers.map(([name, n]) => [name, n]);
  if (JSON.stringify(ours) !== JSON.stringify(theirs)) {
    found.registers.push({ i, css, core: ours, chromium: theirs });
    return;
  }
  // The winner for each name: the last of those in the outermost layer
  // (only `q` and `q.q` are generated, and nothing unlayered is in one),
  // among the registrations whose groups' conditions hold. The core does not
  // evaluate conditions, and need not: a mirror sits in the same group as
  // the registration it copies, so the condition takes or drops both.
  const won = {};
  orig.registers.forEach(([name, , depth, on], k) => {
    if (on && (!(name in won) || depth <= won[name].depth)) won[name] = { n: ours[k][1], depth };
  });
  const wrong = ["--v", "--w", "--i"].filter((n) => (won[n]?.n ?? null) !== num(orig.y[n]));
  if (wrong.length) {
    found.winners.push({
      i,
      css,
      wrong: wrong.map((n) => `${n}: core ${won[n]?.n ?? "none"}, Chromium ${num(orig.y[n]) ?? "none"}`),
    });
  }
});

const summary = {
  seed,
  count,
  ...(blocked ? { blocked } : {}),
  unsafe: found.unsafe.length,
  lossy: found.lossy.length,
  ...(model ? { rules: found.rules.length, registers: found.registers.length, winners: found.winners.length } : {}),
  dirty: found.dirty,
};
console.log(JSON.stringify(summary));
const show = (name, list) => {
  for (const f of list.slice(0, 3)) console.log(`${name} #${f.i}:`, JSON.stringify(f));
};
show("unsafe", found.unsafe);
show("lossy", found.lossy);
show("rules", found.rules);
show("registers", found.registers);
show("winners", found.winners);
if (outFile) writeFileSync(outFile, JSON.stringify({ summary, ...found }, null, 1));
