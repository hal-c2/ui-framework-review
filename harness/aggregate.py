#!/usr/bin/env python3
"""RESULTS.json and the tables of RESULTS.md from the Phase 4 reports.

    aggregate.py [native dir] [web dir] [out dir]

Native: <native>/session/report.json and <native>/scroll/report.json, written
by `ljos bench`. Web: <web>/<fw>.<browser>.json, written by session.mjs.
Every metric is {values, n, median, min, max, spread_pct}, where spread_pct is
(max - min) / median: how far apart the runs landed, not a confidence interval.
Only runs whose outcome is Ok count; the others are listed under `failed`.
"""
import json
import os
import statistics
import sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
R = os.path.join(REPO, "results")
# The measured runs give every app the driver environment Ljós gives itself (harness/native/fair.sh).
native_dir = sys.argv[1] if len(sys.argv) > 1 else f"{R}/native-fair"
web_dir = sys.argv[2] if len(sys.argv) > 2 else f"{R}/web"
out_dir = sys.argv[3] if len(sys.argv) > 3 else REPO
# The same native run on the machine's GPU, and shown.py's list-shown probe; each only if present.
gpu_dir = os.environ.get("GPU_DIR", f"{R}/native-gpu-fair")
shown_files = {"llvmpipe": os.environ.get("SHOWN", f"{R}/native-shown-fair.json"),
               "gpu": os.environ.get("SHOWN_GPU", f"{R}/native-shown-gpu-fair.json")}
# The same passes with the machine as it is configured: NVIDIA's user-space drivers installed and no
# NVIDIA card, so every app but Ljós (which leaves them out of itself) loads them.
asis_dirs = {"llvmpipe": os.environ.get("ASIS_DIR", f"{R}/native"),
             "gpu": os.environ.get("ASIS_GPU_DIR", f"{R}/native-gpu")}
asis_shown_files = {"llvmpipe": os.environ.get("ASIS_SHOWN", f"{R}/native-shown.json"),
                    "gpu": os.environ.get("ASIS_SHOWN_GPU", f"{R}/native-shown-gpu.json")}

MIB = 1024 * 1024


def stat(values):
    xs = [v for v in values if v is not None]
    if not xs:
        return {"values": [], "n": 0, "median": None, "min": None, "max": None, "spread_pct": None}
    med = statistics.median(xs)
    return {
        "values": [round(v, 3) for v in xs],
        "n": len(xs),
        "median": round(med, 3),
        "min": round(min(xs), 3),
        "max": round(max(xs), 3),
        "spread_pct": round((max(xs) - min(xs)) / med * 100, 1) if med else None,
    }


def pooled(lists):
    """Every input's lag of a step that sends several (typing), pooled over the runs."""
    xs = sorted(v for l in lists for v in (l or []) if v is not None)
    if not xs:
        return {"n": 0, "p50": None, "p95": None, "max": None}
    pick = lambda q: xs[min(len(xs) - 1, int(q * (len(xs) - 1) + 0.5))]
    return {"n": len(xs), "p50": round(pick(0.5), 3), "p95": round(pick(0.95), 3), "max": round(xs[-1], 3)}


def get(d, *path):
    for p in path:
        if d is None:
            return None
        d = d.get(p) if isinstance(d, dict) else None
    return d


def mib(v):
    return v / MIB if v is not None else None


STEP_NAMES = [
    "select row 0", "2000 rows down", "focus search", "search", "first result", "open it",
    "edit tab", "focus title", "title cleared", "title typed", "focus description",
    "description typed", "save", "theme", "settings", "japanese", "close settings",
    "close issue", "new issue",
]


def reports(kind, root):
    """One report, or one per round (run.sh's round-N), merged."""
    base = os.path.join(root, kind)
    paths = [os.path.join(base, "report.json")]
    if os.path.isdir(base):
        paths += [os.path.join(base, d, "report.json") for d in sorted(os.listdir(base)) if d.startswith("round-")]
    paths = [p for p in paths if os.path.exists(p)]
    if not paths:
        return None
    merged = None
    for i, p in enumerate(paths):
        r = json.load(open(p))
        for run in r["runs"]:
            run["round"] = i
        if merged is None:
            merged = r
        else:
            merged["runs"] += r["runs"]
            merged["notes"] = (merged.get("notes") or []) + [n for n in (r.get("notes") or []) if n.startswith("round ")]
    return merged


def native(root):
    out = {}
    meta = {}
    r = reports("session", root)
    if r:
        meta = {"date": r.get("date"), "machine": r.get("machine"), "notes": r.get("notes")}
        by = {}
        for run in r["runs"]:
            by.setdefault(run["runtime"], []).append(run)
        for name, runs in by.items():
            ok = [x for x in runs if str(x.get("outcome", "")).lower() == "ok"]
            m = out.setdefault(name, {"session": {}, "scroll": {}, "failed": []})
            m["failed"] += [f"session round {x['round']}: {x.get('outcome')} {x.get('exit') or ''}".strip() for x in runs if x not in ok]
            s = m["session"]
            s["runs"] = len(ok)
            s["load_average"] = stat([x.get("load_average") for x in ok])
            s["first_frame_ms"] = stat([x.get("first_frame_ms") for x in ok])
            s["first_answering_frame_ms"] = stat([x.get("input_ready_ms") for x in ok])
            s["startup_cpu_ms"] = stat([x.get("startup_cpu_ms") for x in ok])
            s["peak_memory_mib"] = stat([mib(x.get("peak_memory")) for x in ok])
            s["pss_after_start_mib"] = stat([mib(get(x, "idled", "pss")) for x in ok])
            s["pss_after_session_mib"] = stat([mib(get(x, "loaded", "pss")) for x in ok])
            s["anon_pss_after_start_mib"] = stat([mib(get(x, "idled", "pss_anon")) for x in ok])
            s["anon_pss_after_session_mib"] = stat([mib(get(x, "loaded", "pss_anon")) for x in ok])
            s["rss_after_session_mib"] = stat([mib(get(x, "loaded", "rss")) for x in ok])
            s["idle_cpu_percent"] = stat([get(x, "idle", "cpu_percent") for x in ok])
            s["idle_wakeups_per_s"] = stat([get(x, "idle", "wakeups_per_s") for x in ok])
            s["session_cpu_ms"] = stat([get(x, "load", "cpu_ms") for x in ok])
            s["threads"] = stat([get(x, "loaded", "threads") for x in ok])
            steps = {}
            for want in STEP_NAMES:
                rows = [next((st for st in (x.get("steps") or []) if st.get("name") == want), None) for x in ok]
                steps[want] = {
                    "lag_ms": stat([get(st, "lag_ms") for st in rows]),
                    "settle_ms": stat([get(st, "settle_ms") for st in rows]),
                    "every_input_lag_ms": pooled([get(st, "lags_ms") for st in rows]),
                }
                if want == "2000 rows down":
                    steps[want]["frame_p95_ms"] = stat([get(st, "p95_ms") for st in rows])
                    steps[want]["frame_max_ms"] = stat([get(st, "max_ms") for st in rows])
                    steps[want]["long_frames"] = stat([get(st, "long") for st in rows])
                    steps[want]["frames"] = stat([get(st, "frames") for st in rows])
            idle_rows = [next((st for st in (x.get("steps") or []) if st.get("name") == "idle"), None) for x in ok]
            s["frames_in_final_idle_10s"] = stat([get(st, "frames") for st in idle_rows])
            s["steps"] = steps
    r = reports("scroll", root)
    if r:
        by = {}
        for run in r["runs"]:
            by.setdefault(run["runtime"], []).append(run)
        for name, runs in by.items():
            ok = [x for x in runs if str(x.get("outcome", "")).lower() == "ok"]
            m = out.setdefault(name, {"session": {}, "scroll": {}, "failed": []})
            m["failed"] += [f"scroll round {x['round']}: {x.get('outcome')} {x.get('exit') or ''}".strip() for x in runs if x not in ok]
            sc = m["scroll"]
            sc["runs"] = len(ok)
            for k in ["p50_ms", "p95_ms", "p99_ms", "max_ms", "fps", "count", "latency_p50_ms", "latency_p95_ms"]:
                sc[f"frame_{k}"] = stat([get(x, "load", "frames", k) for x in ok])
            sc["cpu_ms"] = stat([get(x, "load", "cpu_ms") for x in ok])
    return meta, out


def web():
    out = {}
    if not os.path.isdir(web_dir):
        return out
    for f in sorted(os.listdir(web_dir)):
        if not f.endswith(".json"):
            continue
        fw, browser = f[:-5].rsplit(".", 1)
        r = json.load(open(os.path.join(web_dir, f)))
        ups, runs, wheels = r.get("startups", []), r.get("runs", []), r.get("wheels", [])
        m = {"version": r.get("version"), "runs": len(runs)}
        m["fcp_ms"] = stat([x.get("fcp_ms") for x in ups])
        m["first_answering_frame_ms"] = stat([x.get("input_ready_ms") for x in ups])
        m["startup_transfer_kib"] = stat([x.get("transfer") / 1024 if x.get("transfer") is not None else None for x in ups])
        m["requests"] = stat([x.get("requests") for x in ups])
        m["idle_cpu_percent_browser_tree"] = stat([get(x, "idle", "cpu_percent") for x in runs])
        m["pss_after_session_mib_browser_tree"] = stat([get(x, "idle", "pss_kib") / 1024 if get(x, "idle", "pss_kib") else None for x in runs])
        m["a11y_rows"] = stat([x.get("a11y_rows") for x in runs])
        m["page_errors"] = sum(len(x.get("errors") or []) for x in [*ups, *runs, *wheels])
        steps = {}
        for want in STEP_NAMES:
            rows = [next((st for st in (x.get("steps") or []) if st.get("name") == want), None) for x in runs]
            steps[want] = {"lag_ms": stat([get(st, "lag_ms") for st in rows]),
                           "settle_ms": stat([get(st, "settle_ms") for st in rows]),
                           "every_input_lag_ms": pooled([get(st, "lags_ms") for st in rows])}
            if want == "2000 rows down":
                steps[want]["frame_p95_ms"] = stat([get(st, "p95_ms") for st in rows])
                steps[want]["frame_max_ms"] = stat([get(st, "max_ms") for st in rows])
                steps[want]["long_frames"] = stat([get(st, "long") for st in rows])
        m["steps"] = steps
        m["wheel"] = {k: stat([x.get(k) for x in wheels]) for k in ["p50_ms", "p95_ms", "p99_ms", "max_ms", "long", "frames", "px_per_notch"]}
        out.setdefault(fw, {})[browser] = m
    return out


meta, nat = native(native_dir)
gmeta, gnat = native(gpu_dir) if os.path.isdir(gpu_dir) else ({}, {})
def shown_of(files):
  shown = {}
  for label, path in files.items():
    if os.path.exists(path):
        d = json.load(open(path))
        by = {}
        for x in d["runs"]:
            by.setdefault(x["runtime"], []).append(x)
        shown[label] = {"gpu": d.get("gpu"), "runtimes": {n: {
            "runs": len(xs),
            "mapped_ms": stat([x.get("mapped_ms") for x in xs]),
            "shown_ms": stat([x.get("shown_ms") for x in xs]),
            "capture_ms_p50": stat([x.get("capture_ms_p50") for x in xs]),
            "changes": stat([x.get("changes") for x in xs])} for n, xs in by.items()}}
  return shown


shown = shown_of(shown_files)
asis = {label: native(d)[1] for label, d in asis_dirs.items() if os.path.isdir(d)}
asis_shown = shown_of(asis_shown_files)
wb = web()
results = {
    "generated_by": "compare/harness/aggregate.py",
    "spread": "spread_pct = (max - min) / median * 100 over the runs listed in values",
    "native": {"meta": meta, "runtimes": nat},
    "native_gpu": {"meta": gmeta, "runtimes": gnat},
    "native_list_shown": shown,
    "native_as_configured": {"note": "NVIDIA's EGL vendor and Vulkan driver loaded by every app but Ljós",
                             "runtimes": asis, "list_shown": asis_shown},
    "web": wb,
}
json.dump(results, open(os.path.join(out_dir, "RESULTS.json"), "w"), indent=1, ensure_ascii=False)


def cell(s, fmt="{:.0f}"):
    if not s or s.get("median") is None:
        return "—"
    return f"{fmt.format(s['median'])} ({fmt.format(s['min'])}–{fmt.format(s['max'])})"


def pcell(p):
    if not p or not p.get("n"):
        return "—"
    return f"{p['p50']:.1f} / {p['p95']:.1f} / {p['max']:.1f} ({p['n']})"


TYPED = ["search", "title typed", "description typed"]
lines = []
def native_tables(nat, tag):
    order = [n for n in ["ljos", "qtquick", "slint", "egui", "iced", "gpui-x11", "gpui", "flutter"] if n in nat] + [n for n in nat if n not in ["ljos", "qtquick", "slint", "egui", "iced", "gpui-x11", "gpui", "flutter"]]
    if True:
        lines.append(f"### Native{tag}: startup, memory, idle (median (min–max), n = runs)\n")
        lines.append("| | " + " | ".join(order) + " |")
        lines.append("|---|" + "---|" * len(order))
        rows = [
            ("runs (session)", lambda m: str(m["session"].get("runs", 0))),
            ("first frame, ms", lambda m: cell(m["session"].get("first_frame_ms"))),
            ("first answering frame, ms", lambda m: cell(m["session"].get("first_answering_frame_ms"))),
            ("startup CPU, ms", lambda m: cell(m["session"].get("startup_cpu_ms"))),
            ("peak memory, MiB", lambda m: cell(m["session"].get("peak_memory_mib"))),
            ("PSS after start, MiB", lambda m: cell(m["session"].get("pss_after_start_mib"))),
            ("PSS after session, MiB", lambda m: cell(m["session"].get("pss_after_session_mib"))),
            ("anon PSS after start, MiB", lambda m: cell(m["session"].get("anon_pss_after_start_mib"))),
            ("anon PSS after session, MiB", lambda m: cell(m["session"].get("anon_pss_after_session_mib"))),
            ("idle CPU after start, %", lambda m: cell(m["session"].get("idle_cpu_percent"), "{:.2f}")),
            ("idle wakeups/s", lambda m: cell(m["session"].get("idle_wakeups_per_s"))),
            ("frames in the final 10 s idle", lambda m: cell(m["session"].get("frames_in_final_idle_10s"))),
            ("CPU for the whole session, ms", lambda m: cell(m["session"].get("session_cpu_ms"))),
            ("load average", lambda m: cell(m["session"].get("load_average"), "{:.1f}")),
        ]
        for label, f in rows:
            lines.append(f"| {label} | " + " | ".join(f(nat[n]) for n in order) + " |")
        lines.append(f"\n### Native{tag}: session steps, lag ms (median (min–max))\n")
        lines.append("| step | " + " | ".join(order) + " |")
        lines.append("|---|" + "---|" * len(order))
        for st in STEP_NAMES:
            lines.append(f"| {st} | " + " | ".join(cell(get(nat[n], "session", "steps", st, "lag_ms"), "{:.1f}") for n in order) + " |")
        lines.append(f"\n### Native{tag}: typing, every key's lag pooled over the runs, ms (p50 / p95 / max, n keys)\n")
        lines.append("| step | " + " | ".join(order) + " |")
        lines.append("|---|" + "---|" * len(order))
        for st in TYPED:
            lines.append(f"| {st} | " + " | ".join(pcell(get(nat[n], "session", "steps", st, "every_input_lag_ms")) for n in order) + " |")
        lines.append(f"\n### Native{tag}: session steps, settle ms (median (min–max))\n")
        lines.append("| step | " + " | ".join(order) + " |")
        lines.append("|---|" + "---|" * len(order))
        for st in STEP_NAMES:
            lines.append(f"| {st} | " + " | ".join(cell(get(nat[n], "session", "steps", st, "settle_ms")) for n in order) + " |")
        lines.append(f"\n### Native{tag}: frames (PageDown ×200 in the session; wheel run separately)\n")
        lines.append("| | " + " | ".join(order) + " |")
        lines.append("|---|" + "---|" * len(order))
        rows = [
            ("PageDown: frames", lambda m: cell(get(m, "session", "steps", "2000 rows down", "frames"))),
            ("PageDown: frame p95, ms", lambda m: cell(get(m, "session", "steps", "2000 rows down", "frame_p95_ms"), "{:.1f}")),
            ("PageDown: frame max, ms", lambda m: cell(get(m, "session", "steps", "2000 rows down", "frame_max_ms"), "{:.1f}")),
            ("PageDown: frames > 50 ms", lambda m: cell(get(m, "session", "steps", "2000 rows down", "long_frames"))),
            ("runs (wheel)", lambda m: str(m["scroll"].get("runs", 0))),
            ("wheel: frames", lambda m: cell(m["scroll"].get("frame_count"))),
            ("wheel: frame p50, ms", lambda m: cell(m["scroll"].get("frame_p50_ms"), "{:.1f}")),
            ("wheel: frame p95, ms", lambda m: cell(m["scroll"].get("frame_p95_ms"), "{:.1f}")),
            ("wheel: frame max, ms", lambda m: cell(m["scroll"].get("frame_max_ms"), "{:.1f}")),
            ("wheel: input to frame, p95, ms", lambda m: cell(m["scroll"].get("frame_latency_p95_ms"), "{:.1f}")),
            ("wheel: CPU, ms", lambda m: cell(m["scroll"].get("cpu_ms"))),
        ]
        for label, f in rows:
            lines.append(f"| {label} | " + " | ".join(f(nat[n]) for n in order) + " |")
        fails = [(n, nat[n]["failed"]) for n in order if nat[n]["failed"]]
        if fails:
            lines.append("\nFailed runs (left out of the medians): " + "; ".join(f"{n}: {', '.join(f)}" for n, f in fails))


native_tables(nat, "")
if gnat:
    lines.append("\n## Native, on the GPU\n")
    native_tables(gnat, ", GPU")
for label, sh in shown.items():
    cols = [n for n in ["ljos", "qtquick", "slint", "egui", "iced", "gpui-x11", "flutter"] if n in sh["runtimes"]]
    lines.append(f"\n### Native, {sh['gpu']}: list shown (median (min–max), ms from process start)\n")
    lines.append("| | " + " | ".join(cols) + " |")
    lines.append("|---|" + "---|" * len(cols))
    for key, lab in [("runs", "runs"), ("mapped_ms", "window mapped, ms"), ("shown_ms", "list shown and still, ms"), ("capture_ms_p50", "capture interval p50, ms")]:
        lines.append(f"| {lab} | " + " | ".join(str(sh["runtimes"][n]["runs"]) if key == "runs" else cell(sh["runtimes"][n][key]) for n in cols) + " |")

if asis:
    cols = ["ljos", "qtquick", "slint", "egui", "iced", "gpui-x11", "flutter"]
    lines.append("\n### Native, as configured (NVIDIA's drivers loaded by all but Ljós): startup (median (min–max))\n")
    lines.append("| | " + " | ".join(cols) + " |")
    lines.append("|---|" + "---|" * len(cols))
    for label in asis:
        nat_a, sh_a = asis[label], get(asis_shown, label, "runtimes") or {}
        rows = [(f"{label}: runs (session)", lambda n: str(get(nat_a, n, "session", "runs") or 0)),
                (f"{label}: first frame, ms", lambda n: cell(get(nat_a, n, "session", "first_frame_ms"))),
                (f"{label}: anon PSS after start, MiB", lambda n: cell(get(nat_a, n, "session", "anon_pss_after_start_mib"))),
                (f"{label}: PSS after start, MiB", lambda n: cell(get(nat_a, n, "session", "pss_after_start_mib"))),
                (f"{label}: list shown and still, ms (n = 5)", lambda n: cell(get(sh_a, n, "shown_ms")))]
        for lab, f in rows:
            lines.append(f"| {lab} | " + " | ".join(f(n) for n in cols) + " |")

worder = [n for n in ["ljos-web", "solid", "declare", "yew", "sycamore", "dioxus", "leptos"] if n in wb] + [n for n in wb if n not in ["ljos-web", "solid", "declare", "yew", "sycamore", "dioxus", "leptos"]]
for browser in ["chromium", "firefox"]:
    cols = [n for n in worder if browser in wb[n]]
    if not cols:
        continue
    lines.append(f"\n### Web, {browser} {next((wb[n][browser]['version'] for n in cols if wb[n][browser].get('version')), '')}: startup, memory, idle (median (min–max))\n")
    lines.append("| | " + " | ".join(cols) + " |")
    lines.append("|---|" + "---|" * len(cols))
    rows = [
        ("runs", lambda m: str(m["runs"])),
        ("first contentful paint, ms", lambda m: cell(m["fcp_ms"])),
        ("first answering frame, ms", lambda m: cell(m["first_answering_frame_ms"])),
        ("startup transfer (gzip, fixture included), KiB", lambda m: cell(m["startup_transfer_kib"])),
        ("idle CPU, whole browser, %", lambda m: cell(m["idle_cpu_percent_browser_tree"], "{:.2f}")),
        ("PSS after session, whole browser, MiB", lambda m: cell(m["pss_after_session_mib_browser_tree"])),
        ("PageDown: frame p95, ms", lambda m: cell(get(m, "steps", "2000 rows down", "frame_p95_ms"), "{:.1f}")),
        ("PageDown: frames > 50 ms", lambda m: cell(get(m, "steps", "2000 rows down", "long_frames"))),
        ("wheel: frame p95, ms", lambda m: cell(get(m, "wheel", "p95_ms"), "{:.1f}")),
        ("wheel: frame max, ms", lambda m: cell(get(m, "wheel", "max_ms"), "{:.1f}")),
        ("wheel: px per notch", lambda m: cell(get(m, "wheel", "px_per_notch"))),
        ("a11y rows exposed", lambda m: cell(m["a11y_rows"])),
        ("page errors", lambda m: str(m["page_errors"])),
    ]
    for label, f in rows:
        lines.append(f"| {label} | " + " | ".join(f(wb[n][browser]) for n in cols) + " |")
    lines.append(f"\n### Web, {browser}: session steps, lag ms (median (min–max))\n")
    lines.append("| step | " + " | ".join(cols) + " |")
    lines.append("|---|" + "---|" * len(cols))
    for st in STEP_NAMES:
        lines.append(f"| {st} | " + " | ".join(cell(get(wb[n][browser], "steps", st, "lag_ms"), "{:.1f}") for n in cols) + " |")
    # session.mjs times a typed step from its first key only; there is no per-key lag on the web.
    lines.append("\nA typed step's web lag is its first key's; the web session does not time every key.")

open(os.path.join(out_dir, "results-tables.md"), "w").write("\n".join(lines) + "\n")
print(f"wrote {out_dir}/RESULTS.json and {out_dir}/results-tables.md")
