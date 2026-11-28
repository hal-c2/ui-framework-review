// Shared by every page: loads the entries and the results, and draws what the page asks for.
// Everything comes from data/entries.json and data/RESULTS.json, so a new entry is data, not code.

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
    fetch("data/RESULTS.json").then((r) => r.json()).catch(() => null),
  ]);
  return { ...entries, results };
}

const byId = (data) => Object.fromEntries(data.entries.map((e) => [e.id, e]));
const blob = (data, path) => `${data.repo}/blob/main/${path}`;
const tree = (data, path) => `${data.repo}/tree/main/${path}`;

// A measured value as RESULTS.md writes it: median (min–max).
function fmt(stat) {
  if (stat == null) return null;
  if (typeof stat === "number") return { text: num(stat), median: stat };
  if (typeof stat !== "object") return { text: String(stat) };
  if ("median" in stat && stat.median != null) {
    const range = stat.min !== stat.max ? `${num(stat.min)}–${num(stat.max)}` : null;
    return { text: num(stat.median), range, median: stat.median, n: stat.n };
  }
  if ("p50" in stat && stat.p50 != null) {
    return { text: num(stat.p50), range: `p95 ${num(stat.p95)}`, median: stat.p50, n: stat.n };
  }
  return null;
}
function num(x) {
  if (x == null) return "–";
  const a = Math.abs(x);
  const d = a >= 100 ? 0 : a >= 10 ? 1 : a >= 1 ? 2 : 3;
  return x.toLocaleString("en-GB", { maximumFractionDigits: d });
}

// Flattens one runtime's results into path -> stat, e.g. "session · steps · select row 0 · lag_ms".
function flatten(obj, prefix = [], out = new Map()) {
  for (const [k, v] of Object.entries(obj || {})) {
    if (k === "values") continue;
    if (v && typeof v === "object" && !Array.isArray(v)) {
      if ("median" in v || "p50" in v) out.set([...prefix, k].join(" · "), v);
      else flatten(v, [...prefix, k], out);
    } else if (typeof v === "number") {
      out.set([...prefix, k].join(" · "), v);
    }
  }
  return out;
}

// Lower is better for every metric here except these.
const higherBetter = /(fps|a11y_rows|frame_count)$/;
const noBest = /(runs|load_average|threads|requests|version|n)$/;

// One table: rows are metrics, columns are runtimes. Cells are median (min–max).
function resultTable(runtimes, names = {}) {
  const cols = Object.keys(runtimes);
  const flat = cols.map((c) => flatten(runtimes[c]));
  const rows = [];
  for (const f of flat) for (const k of f.keys()) if (!rows.includes(k)) rows.push(k);
  const head = el("tr", {}, el("th", { text: "metric" }), cols.map((c) => el("th", { scope: "col" }, names[c] ? el("a", { href: `${names[c]}.html`, text: c }) : c)));
  const body = [];
  let group = null;
  for (const r of rows) {
    const parts = r.split(" · ");
    const g = parts.length > 1 ? parts.slice(0, -1).join(" · ") : "";
    if (g !== group) {
      group = g;
      if (g) body.push(el("tr", { class: "group" }, el("th", { colspan: cols.length + 1, text: g })));
    }
    const cells = flat.map((f) => fmt(f.get(r)));
    const metric = parts[parts.length - 1];
    let best = null;
    if (!noBest.test(metric)) {
      const ms = cells.map((c) => (c && typeof c.median === "number" ? c.median : null)).filter((x) => x != null);
      if (ms.length > 1) best = higherBetter.test(metric) ? Math.max(...ms) : Math.min(...ms);
    }
    body.push(
      el("tr", {}, el("th", { scope: "row", text: metric }),
        cells.map((c) => c == null
          ? el("td", { class: "num muted", text: "–" })
          : el("td", { class: "num" + (best != null && c.median === best ? " best" : "") }, c.text,
              c.range ? el("span", { class: "range" }, ` (${c.range})`) : null))),
    );
  }
  return el("div", { class: "scroll" }, el("table", {}, el("thead", {}, head), el("tbody", {}, body)));
}

// The results key of an entry, and the reverse: results key -> entry id.
function resultNames(data) {
  const m = {};
  for (const e of data.entries) m[e.results || e.id] = e.id;
  return m;
}

// Which pictures an entry has: all three unless `shots` lists fewer.
const SHOTS = [
  ["light", "Light theme, row 0 selected with its detail"],
  ["dark", "Dark theme, row 0 selected"],
  ["settings-light", "The settings dialog"],
];
function shotList(e) {
  return SHOTS.filter(([k]) => !Array.isArray(e.shots) || e.shots.includes(k));
}

function shots(e) {
  const list = shotList(e);
  if (!list.length) return el("p", { class: "muted", text: "No screenshots: there is no build to take them from." });
  const fig = (file, caption) => el("figure", {},
    el("a", { href: `screenshots/${e.id}/${file}` },
      el("img", { src: `screenshots/${e.id}/${file}`, alt: `${e.name}: ${caption}`, width: 1280, height: 800, loading: "lazy" })),
    el("figcaption", { text: caption }));
  return el("div", { class: "shots" }, list.map(([k, c]) => fig(`${k}.png`, c)));
}

// An entry's other builds, each with its platform, as links.
function others(data, e) {
  const ids = Object.fromEntries(data.entries.map((x) => [x.id, x]));
  return (e.counterparts || []).map((c) => ids[c]).filter(Boolean);
}

window.site = { $, el, load, byId, blob, tree, fmt, num, resultTable, resultNames, shots, shotList, others };
