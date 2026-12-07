// Shared by every page. Everything drawn comes from data/entries.json (bin/site.py makes it from
// ENTRIES-3.json and what is on disk) and data/results.json (RESULTS.json, from harness/aggregate3.py),
// so a new entry or a new run is data, not code.

const $ = (sel) => document.querySelector(sel);
const el = (tag, attrs = {}, ...kids) => {
  const n = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v == null || v === false) continue;
    if (k === "text") n.textContent = v;
    else n.setAttribute(k, v);
  }
  for (const k of kids.flat(Infinity)) if (k != null && k !== false) n.append(k);
  return n;
};

async function load() {
  const [entries, results] = await Promise.all([
    fetch("data/entries.json").then((r) => r.json()),
    fetch("data/results.json").then((r) => (r.ok ? r.json() : null)).catch(() => null),
  ]);
  return { ...entries, results };
}

const blob = (data, path) => `${data.repo}/blob/main/${path}`;
const tree = (data, path) => `${data.repo}/tree/main/${path}`;
const byId = (data) => Object.fromEntries(data.entries.map((e) => [e.id, e]));
// RESULTS.json names a run by the entry's `results` key.
const byResults = (data) => Object.fromEntries(data.entries.map((e) => [e.results || e.id, e]));

function num(x) {
  if (x == null) return "";
  const a = Math.abs(x);
  const d = a >= 100 ? 0 : a >= 10 ? 1 : a >= 1 ? 2 : 3;
  return x.toLocaleString("en-GB", { maximumFractionDigits: d });
}

// A reading as the pages draw it. A stat is {n, median, min, max, spread_pct}; pooled key lags are
// {n, p50, p95, max}; a count is a plain number. null when there is no number to show.
function reading(s) {
  if (s == null) return null;
  if (typeof s === "number") return { value: s, text: num(s) };
  if (s.median != null) {
    const range = s.min !== s.max ? `${num(s.min)}–${num(s.max)}` : null;
    const spread = s.spread_pct ? `spread ${num(s.spread_pct)} %` : null;
    return { value: s.median, text: num(s.median), sub: [range, `${s.n} ${s.n === 1 ? "run" : "runs"}`, spread].filter(Boolean).join(" · ") };
  }
  if (s.p50 != null) {
    return { value: s.p95, text: `${num(s.p50)} / ${num(s.p95)}`, sub: `max ${num(s.max)} · ${s.n} keys` };
  }
  return null;
}

// The places a run happened: the native passes, then the browsers, each a column of the tables.
const BROWSERS = { "chromium-gpu": "Chromium, GPU", chromium: "Chromium, software", firefox: "Firefox" };
function environments(r) {
  const native = Object.entries(r?.native || {}).map(([k, p]) => ({
    kind: "native", key: k, label: p.label, about: p.renderer, env: p.env, load: p.load,
    runtimes: p.runtimes || {}, shown: p.list_shown?.runtimes || {}, notes: p.meta?.notes,
    // A pass that did not run at all: aggregate3.py keeps it, with why, and no numbers.
    notRun: p.not_recorded?.code === "pass_not_run" ? p.not_recorded.why : null,
  }));
  const web = Object.keys(r?.web_renderers || {}).map((b) => ({
    kind: "web", key: b, label: BROWSERS[b] || b, about: r.web_renderers[b],
    version: Object.values(r.web || {}).find((w) => w[b]?.version)?.[b]?.version,
  })).filter((b) => Object.values(r.web || {}).some((w) => w[b.key]));
  return { native, web };
}

// The runs that did not count, with their reason: a native run whose outcome was not ok, or a
// browser that could not run an entry.
function failures(r, data) {
  const names = byResults(data);
  const out = [];
  const { native, web } = environments(r);
  for (const p of native) for (const [k, rt] of Object.entries(p.runtimes))
    for (const why of rt.failed || []) out.push({ entry: names[k]?.name || k, id: names[k]?.id, where: p.label, why });
  for (const b of web) for (const [k, w] of Object.entries(r.web || {})) {
    const m = w[b.key];
    if (!m) continue;
    if (m.cannot) out.push({ entry: names[k]?.name || k, id: names[k]?.id, where: b.label, why: String(m.cannot) });
    else if (!m.runs) out.push({ entry: names[k]?.name || k, id: names[k]?.id, where: b.label, why: "no run finished" });
  }
  return out;
}

// One metric as a table: a row per entry that has a number, a column per place it ran. Native
// and web entries are two groups of the same table, each under its own column heads, because a
// native pass and a browser are not the same place. A group with no numbers is left out, and so
// is a column; a table with none is not drawn. `m.native(runtime, pass)` and `m.web(report)`
// pick the reading; `m.lower` false marks a metric where more is better.
function metricTable(data, m, opts = {}) {
  const r = data.results;
  const names = byResults(data);
  const { native, web } = environments(r);
  const groups = [];
  const build = (kind, envs, pick) => {
    if (!pick) return;
    const keys = new Set();
    for (const e of envs) for (const k of Object.keys(kind === "native" ? e.runtimes : r.web || {})) keys.add(k);
    const rows = [...keys].map((k) => ({
      key: k, entry: names[k],
      cells: envs.map((e) => {
        const src = kind === "native" ? e.runtimes[k] : r.web?.[k]?.[e.key];
        return src ? reading(pick(src, e, k)) : null;
      }),
    }));
    const cols = envs.map((_, i) => rows.some((row) => row.cells[i])).map((v, i) => (v ? i : -1)).filter((i) => i >= 0);
    const kept = rows.filter((row) => cols.some((i) => row.cells[i]));
    if (!kept.length) return;
    const sortBy = cols[0];
    const sign = m.lower === false ? -1 : 1;
    kept.sort((x, y) => {
      const a = x.cells[sortBy]?.value, b = y.cells[sortBy]?.value;
      if (a == null) return b == null ? 0 : 1;
      if (b == null) return -1;
      return sign * (a - b);
    });
    groups.push({ kind, envs: cols.map((i) => envs[i]), rows: kept.map((row) => ({ ...row, cells: cols.map((i) => row.cells[i]) })) });
  };
  build("native", native, m.native);
  build("web", web, m.web);
  if (!groups.length) return null;
  const width = Math.max(...groups.map((g) => g.envs.length));
  const body = [];
  for (const g of groups) {
    const best = g.envs.map((_, i) => {
      const vs = g.rows.map((row) => row.cells[i]?.value).filter((v) => v != null);
      return vs.length > 1 && !m.noBest ? (m.lower === false ? Math.max(...vs) : Math.min(...vs)) : null;
    });
    const top = g.envs.map((_, i) => Math.max(...g.rows.map((row) => Math.abs(row.cells[i]?.value ?? 0))));
    body.push(el("tr", { class: "group" },
      el("th", { scope: "col", text: g.kind === "native" ? "Native" : "Web" }),
      g.envs.map((e) => el("th", { scope: "col" }, e.label,
        e.load ? el("span", { class: "load" + (e.load.loaded ? " warn" : "") }, `load ${num(e.load.min)}–${num(e.load.max)}`) : null)),
      Array.from({ length: width - g.envs.length }, () => el("th", { "aria-hidden": "true" }))));
    for (const row of g.rows) {
      body.push(el("tr", {},
        el("th", { scope: "row" }, row.entry
          ? el("a", { href: `${row.entry.id}.html`, text: row.entry.name })
          : el("span", { text: row.key })),
        row.cells.map((c, i) => c == null ? el("td") : el("td", { class: "num" + (best[i] != null && c.value === best[i] ? " best" : "") },
          el("span", { class: "v" }, c.text, m.unit ? el("span", { class: "unit", text: ` ${m.unit}` }) : null),
          c.sub ? el("span", { class: "sub", text: c.sub }) : null,
          opts.bars !== false && top[i] > 0 ? el("span", { class: "bar", "aria-hidden": "true" },
            el("span", { style: `width:${Math.max(1, (Math.abs(c.value) / top[i]) * 100).toFixed(1)}%` })) : null)),
        Array.from({ length: width - row.cells.length }, () => el("td", { "aria-hidden": "true" }))));
    }
  }
  return el("div", { class: "scroll" }, el("table", { class: "metric" },
    el("caption", { class: "sr" }, m.title), el("tbody", {}, body)));
}

// An entry's pictures, light and dark side by side.
function pictures(data, e, names) {
  const want = names ? data.shots.filter(([n]) => names.includes(n)) : data.shots;
  const have = Object.fromEntries(e.pictures || []);
  const figs = [];
  for (const [n, caption] of want) for (const t of have[n] || []) {
    const src = `screenshots/${e.id}/${n}-${t}.png`;
    figs.push(el("figure", {}, el("a", { href: src },
      el("img", { src, alt: `${e.name}: ${caption.toLowerCase()}, ${t} theme`, width: 1280, height: 800, loading: "lazy" })),
      el("figcaption", { text: `${caption} · ${t}` })));
  }
  return figs.length ? el("div", { class: "shots" }, figs) : null;
}

// A word with a hyphen or a slash in it (off-screen, builds/qt-wasm, 7.2.15-1-omarchy) stays on one
// line: the browser would otherwise break it there, and a reader sees half a word. A long one is
// left free so that it cannot push a phone-width page sideways.
function keepWords(root) {
  const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  const nodes = [];
  for (let t; (t = walk.nextNode());) if (/\S[-/]\S/.test(t.data) && !t.parentElement.closest("pre,script,style,.nw")) nodes.push(t);
  for (const t of nodes) {
    const parts = t.data.split(/(\S*\S[-/]\S\S*)/);
    const frag = document.createDocumentFragment();
    parts.forEach((p, i) => {
      if (i % 2 && p.length <= 32) frag.append(el("span", { class: "nw", text: p }));
      else if (p) frag.append(p);
    });
    t.replaceWith(frag);
  }
}

const list = (xs, cls) => (xs?.length ? el("ul", { class: cls || null }, xs.map((x) => el("li", { text: x }))) : null);

window.site = { $, el, load, blob, tree, byId, byResults, num, reading, environments, failures, metricTable, pictures, list, keepWords };
