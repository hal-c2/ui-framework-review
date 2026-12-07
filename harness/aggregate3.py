#!/usr/bin/env python3
"""RESULTS.json and results-tables.md from the round-3 (mail) reports.

    aggregate3.py [results dir] [out dir]

The results dir (default results/r3, or $RESULTS) holds what the interleaved runs wrote:

  like-<pass>/session/round-N/report.json   native/like2.sh (LIKE_TAG empty, RESULTS=results/r3)
  like-<pass>/scroll/round-N/report.json
  like-shown-<pass>.json                     native/shown.py, the list shown and still
  web/round-N/<entry>.<browser>.json          web/like.sh

The step names come from harness/session.json, so the tables follow the session
the runs played. Every metric is {values, n, median, min, max, spread_pct}, where
spread_pct is (max - min) / median: how far apart the runs landed, not a
confidence interval. Only runs whose outcome is Ok count; the others are listed
under `failed`. Each entry's code measures (<entry>/code-measures.json, from
code-measures.py) and its facts (ENTRIES-3.json) go in as they are.
EARLIER_RESULTS=<RESULTS.json> with EARLIER_WHY="…" keeps that file's run of each
native pass measured again under the pass's `earlier_runs`.
"""
import json
import os
import statistics
import sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# What a number in these tables does not show, written down where it is known: a step the harness
# cannot time for some UIs, a machine effect, a known flaw in one entry's port. It goes into
# RESULTS.json and at the head of the tables; FROM_RESULTS takes the file's current notes.
CAVEATS_PATH = os.path.join(REPO, "harness", "caveats3.json")
CAVEATS = json.load(open(CAVEATS_PATH)) if os.path.exists(CAVEATS_PATH) else {}
R = sys.argv[1] if len(sys.argv) > 1 else os.environ.get("RESULTS", f"{REPO}/results/r3")
out_dir = sys.argv[2] if len(sys.argv) > 2 else REPO
BASE = "__EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json VK_LOADER_DRIVERS_DISABLE=*nvidia*"
PASSES = {
    "gpu": {"label": "GPU", "renderer": "the machine's GPU (AMD Radeon 8060S, Mesa radeonsi), each app's default renderer on it",
            "env": f"{BASE} LP_NUM_THREADS=32"},
    "sw-default": {"label": "Software, llvmpipe", "renderer": "Mesa llvmpipe for every app, at its default of one thread per CPU (32 here)",
                   "env": f"{BASE} LJOS_PAINTER=gl LP_NUM_THREADS=32"},
    "sw-4": {"label": "Software, llvmpipe, 4 threads", "renderer": "Mesa llvmpipe for every app, LP_NUM_THREADS=4",
             "env": f"{BASE} LJOS_PAINTER=gl LP_NUM_THREADS=4"},
    "sw-own": {"label": "Software, each toolkit's own", "renderer": "each toolkit's own CPU renderer where it has one (Ljós's, Slint's software renderer, Iced's tiny-skia, Qt Quick's software adaptation); the others on llvmpipe at its default",
               "env": f"{BASE} LP_NUM_THREADS=32 SLINT_BACKEND=winit-software ICED_BACKEND=tiny-skia QT_QUICK_BACKEND=software"},
}
WEB_RENDERERS = {"chromium-gpu": "Chromium headless shell on the GPU (ANGLE on EGL, radeonsi)",
                 "chromium": "Chromium headless shell, its default software path (SwiftShader)",
                 "firefox": "Firefox headless, its default (WebRender; WebGL renderer string masked)"}
MIB = 1024 * 1024
LOADED = 15  # a run whose load average went over this is marked as measured on a loaded machine

SESSION = json.load(open(os.path.join(REPO, "harness", "session.json")))
_steps = SESSION["steps"] if isinstance(SESSION, dict) else SESSION
STEP_NAMES = [s["name"] for s in _steps if s.get("name") and "wait" not in s and s["name"] != "idle"]
TYPED = [s["name"] for s in _steps if s.get("name") and "type" in s]
SCROLL_STEP = next(s["name"] for s in _steps if s.get("repeat"))
WAIT_STEPS = [s["name"] for s in _steps if s.get("name") and "wait" in s and s["name"] != "idle"]
# ljos bench's own phases before the session (crates/ljos_bench measure.rs): it waits `--settle`
# (3 s, run.sh keeps the default) after the window answers, idles for the idle span, then waits for
# the window to be still for at most QUIET_LIMIT (`quiet_ms`, none when it hit the limit) before the
# first step. Step times are from the session's start, so these place a step on the process's clock.
BENCH_SETTLE_MS = 3000
QUIET_LIMIT_MS = 5000
# Why a step has no settle or no frames, for the page to show; the first reason that applies wins.
NOT_RECORDED = {
    "wait": "a wait step: it sends no input, so it has no lag or settle",
    "failed": "the run failed",
    "exited": "the app exited",
    "inside_load": "the step fell inside the store's load: it started before the list was shown",
    "no_frames_counted": "the frames were not counted on this run",
    "no_frame": "no frame within the settle limit: nothing changed before the next step's input",
}


def stat(values):
    xs = [v for v in values if v is not None]
    if not xs:
        return {"values": [], "n": 0, "median": None, "min": None, "max": None, "spread_pct": None}
    med = statistics.median(xs)
    return {"values": [round(v, 3) for v in xs], "n": len(xs), "median": round(med, 3), "min": round(min(xs), 3),
            "max": round(max(xs), 3), "spread_pct": round((max(xs) - min(xs)) / med * 100, 1) if med else None}


def pooled(lists):
    """Every key's lag of a typed step, pooled over the runs."""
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


def reports(kind, root):
    """The rounds of run.sh (round-N/report.json), merged."""
    base = os.path.join(root, kind)
    paths = [os.path.join(base, "report.json")]
    if os.path.isdir(base):
        paths += [os.path.join(base, d, "report.json") for d in sorted(os.listdir(base)) if d.startswith("round-")]
    paths = [p for p in paths if os.path.exists(p)]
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


def step_stats(rows):
    return {"lag_ms": stat([get(st, "lag_ms") for st in rows]),
            "settle_ms": stat([get(st, "settle_ms") for st in rows]),
            "every_input_lag_ms": pooled([get(st, "lags_ms") for st in rows])}


def scroll_stats(rows):
    return {"frame_p95_ms": stat([get(st, "p95_ms") for st in rows]), "frame_max_ms": stat([get(st, "max_ms") for st in rows]),
            "long_frames": stat([get(st, "long") for st in rows]), "frames": stat([get(st, "frames") for st in rows])}


def timeline(run):
    """Where the run's idle window ended and its session started, in ms from the process's start
    (ljos bench's gate), from the bench's own phases; None when the run did not get that far."""
    base = run.get("input_ready_ms") or run.get("first_frame_ms")
    idle_s = get(run, "idle", "seconds")
    if base is None or idle_s is None:
        return None, None
    idle_end = base + BENCH_SETTLE_MS + idle_s * 1000
    return idle_end, idle_end + (run.get("quiet_ms") if run.get("quiet_ms") is not None else QUIET_LIMIT_MS)


def why_not(run, row, shown_ms, starts):
    """The NOT_RECORDED code for a step with no settle or no frames, else None."""
    outcome = str(run.get("outcome", "")).lower()
    if outcome != "ok":
        return "exited" if "exit" in outcome else "failed"
    if row is None:
        return "failed"
    if row.get("settle_ms") is not None and row.get("frames") is not None:
        return None
    if shown_ms is not None and starts is not None and starts + (row.get("started_ms") or 0) < shown_ms:
        return "inside_load"
    if row.get("frames") is None:
        return "no_frames_counted"
    return "no_frame"


def not_recorded(codes):
    """{why, code, runs, of, reasons} for a step some runs could not time, else None."""
    hit = [c for c in codes if c]
    if not hit:
        return None
    counts = {c: hit.count(c) for c in NOT_RECORDED if c in hit}
    code = max(counts, key=lambda c: counts[c])
    return {"code": code, "why": NOT_RECORDED[code], "runs": len(hit), "of": len(codes), "reasons": counts}


def native(root, shown=None):
    out, meta = {}, {}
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
            # A full session cannot use less CPU than the app's own start; a reading below that missed
            # the app's process. Such readings are counted and shown, not averaged in.
            bad = [x for x in ok if get(x, "load", "cpu_ms") is not None and x.get("startup_cpu_ms") is not None
                   and get(x, "load", "cpu_ms") < x["startup_cpu_ms"]]
            s["session_cpu_ms"] = stat([get(x, "load", "cpu_ms") for x in ok if x not in bad])
            if bad:
                s["session_cpu_ms_dropped"] = {"n": len(bad), "values": [round(get(x, "load", "cpu_ms"), 1) for x in bad],
                                               "why": "below the run's own startup CPU: the reading missed the app's CPU"}
            s["threads"] = stat([get(x, "loaded", "threads") for x in ok])
            # When the list was shown (like-shown-<pass>.json, the same app on the same pass) against
            # this run's own timeline: steps that started before it timed the store's load, not the
            # step, and an idle window that ended before it was the load's CPU, not idle.
            shown_ms = get(shown, "runtimes", name, "shown_ms", "median")
            lines = {id(x): timeline(x) for x in runs}
            if shown_ms is not None:
                idle_ends = [lines[id(x)][0] for x in ok if lines[id(x)][0] is not None]
                starts = [lines[id(x)][1] for x in ok if lines[id(x)][1] is not None]
                before = [w for w in STEP_NAMES + WAIT_STEPS
                          if sum(1 for x in ok for st in (x.get("steps") or []) if st.get("name") == w
                                 and lines[id(x)][1] is not None and lines[id(x)][1] + (st.get("started_ms") or 0) < shown_ms) * 2 > len(ok)]
                idle_during = bool(idle_ends) and statistics.median(idle_ends) < shown_ms
                s["list_shown"] = {
                    "shown_ms": round(shown_ms, 1),
                    "idle_ended_ms": round(statistics.median(idle_ends), 1) if idle_ends else None,
                    "session_started_ms": round(statistics.median(starts), 1) if starts else None,
                    "steps_before": [w for w in [x.get("name") for x in (ok[0].get("steps") or [])] if w in before] if ok else [],
                    "idle_during_load": idle_during,
                    "how": f"median of like-shown's list shown against each run's own start: window answered + {BENCH_SETTLE_MS} ms settle"
                           f" + the idle span, then quiet_ms (or its {QUIET_LIMIT_MS} ms limit) to the session; a step is before when"
                           " more than half the runs started it before the list was shown",
                }
                if idle_during:
                    s["idle_cpu_note"] = "during the store's load"
            steps = {}
            for want in STEP_NAMES:
                rows = [next((st for st in (x.get("steps") or []) if st.get("name") == want), None) for x in ok]
                steps[want] = step_stats(rows)
                if want == SCROLL_STEP:
                    steps[want].update(scroll_stats(rows))
                all_rows = [next((st for st in (x.get("steps") or []) if st.get("name") == want), None) for x in runs]
                nr = not_recorded([why_not(x, row, shown_ms, lines[id(x)][1]) for x, row in zip(runs, all_rows)])
                if nr:
                    steps[want]["not_recorded"] = nr
                if shown_ms is not None and want in s["list_shown"]["steps_before"]:
                    steps[want]["before_list_shown"] = True
            s["wait_steps"] = {w: {"code": "wait", "why": NOT_RECORDED["wait"]} for w in WAIT_STEPS}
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


def shown_of(path):
    if not os.path.exists(path):
        return None
    d = json.load(open(path))
    by = {}
    for x in d["runs"]:
        by.setdefault(x["runtime"], []).append(x)
    return {"gpu": d.get("gpu"), "driver_env": d.get("driver_env"), "runtimes": {n: {
        "runs": len(xs), "mapped_ms": stat([x.get("mapped_ms") for x in xs]), "shown_ms": stat([x.get("shown_ms") for x in xs]),
        "capture_ms_p50": stat([x.get("capture_ms_p50") for x in xs]), "changes": stat([x.get("changes") for x in xs])}
        for n, xs in by.items()}}


def load_of(nat):
    return load_note([v for r in nat.values() for k in ("session", "scroll")
                      for v in ((r.get(k) or {}).get("load_average") or {}).get("values", []) if v is not None])


def load_note(vals):
    vals = [v for v in vals if v is not None]
    if not vals:
        return None
    lo, hi = min(vals), max(vals)
    out = {"min": lo, "max": hi, "loaded": hi > LOADED}
    if hi > LOADED:
        out["note"] = f"measured on a loaded machine: load average {lo:.1f}-{hi:.1f} over the runs"
    return out


def web_reports(web_dir):
    """{(entry, browser): report}, web/like.sh's rounds merged."""
    dirs = [web_dir] + [os.path.join(web_dir, d) for d in sorted(os.listdir(web_dir)) if d.startswith("round-")]
    merged = {}
    for d in dirs:
        for f in sorted(os.listdir(d)):
            if not f.endswith(".json"):
                continue
            key = tuple(f[:-5].rsplit(".", 1))
            r = json.load(open(os.path.join(d, f)))
            if key not in merged:
                merged[key] = r
            else:
                for k in ["startups", "runs", "wheels"]:
                    merged[key][k] = merged[key].get(k, []) + r.get(k, [])
                merged[key]["renderer"] = merged[key].get("renderer") or r.get("renderer")
    return merged


def web(web_dir):
    out = {}
    if not os.path.isdir(web_dir):
        return out
    for (fw, browser), r in sorted(web_reports(web_dir).items()):
        ups, runs, wheels = r.get("startups", []), r.get("runs", []), r.get("wheels", [])
        m = {"version": r.get("version"), "renderer": r.get("renderer"), "gpu": r.get("gpu"), "runs": len(runs), "cannot": r.get("cannot")}
        m["fcp_ms"] = stat([x.get("fcp_ms") for x in ups])
        m["first_frame_ms"] = stat([x.get("first_frame_ms") for x in ups])
        m["first_answering_frame_ms"] = stat([x.get("input_ready_ms") for x in ups])
        # The app's own bytes; the mail store is the same for every entry and counted apart.
        m["startup_transfer_kib"] = stat([x["transfer"] / 1024 if x.get("transfer") is not None else None for x in ups])
        m["store_transfer_kib"] = stat([x["store"] / 1024 if x.get("store") is not None else None for x in ups])
        m["requests"] = stat([x.get("requests") for x in ups])
        # The session run's load as it started (the native rows' own), as it ended, and every reading
        # of the entry's records (startup, session and wheel runs, each at its start and end).
        m["load_average"] = stat([x.get("load_average") for x in runs])
        m["load_average_end"] = stat([x.get("load_average_end") for x in runs])
        m["load_average_all_records"] = stat([x.get(k) for x in [*ups, *runs, *wheels] for k in ("load_average", "load_average_end")])
        m["idle_cpu_percent_browser_tree"] = stat([get(x, "idle", "cpu_percent") for x in runs])
        m["pss_after_session_mib_browser_tree"] = stat([get(x, "idle", "pss_kib") / 1024 if get(x, "idle", "pss_kib") else None for x in runs])
        # Read on the wheel run's page (the whole Inbox); older reports kept it on the session's.
        m["a11y_rows"] = stat([x.get("a11y_rows") for x in (wheels if any("a11y_rows" in x for x in wheels) else runs)])
        m["page_errors"] = sum(len(x.get("errors") or []) for x in [*ups, *runs, *wheels])
        # Scripts a sandboxed message frame refused (the sanitiser at work), apart from errors.
        m["sandbox_blocked_scripts"] = sum(x.get("blocked_scripts") or 0 for x in [*ups, *runs, *wheels])
        steps = {}
        for want in STEP_NAMES:
            rows = [next((st for st in (x.get("steps") or []) if st.get("name") == want), None) for x in runs]
            steps[want] = step_stats(rows)
            if want == SCROLL_STEP:
                steps[want].update(scroll_stats(rows))
            # The web session starts only once the page answered a click on row 0 (session.mjs), so
            # no web step falls inside the store's load; a record that could not run has failed.
            codes = [why_not({"outcome": "ok"}, row, None, None) for row in rows] if runs else \
                (["failed"] if r.get("cannot") else [])
            nr = not_recorded(codes)
            if nr:
                steps[want]["not_recorded"] = nr
        m["steps"] = steps
        m["wait_steps"] = {w: {"code": "wait", "why": NOT_RECORDED["wait"]} for w in WAIT_STEPS}
        m["wheel"] = {k: stat([x.get(k) for x in wheels]) for k in ["p50_ms", "p95_ms", "p99_ms", "max_ms", "long", "frames", "px_per_notch"]}
        out.setdefault(fw, {})[browser] = m
    return out


def code_measures():
    """<entry>/code-measures.json for every entry directory that has one."""
    out = {}
    for d in sorted(os.listdir(REPO)):
        p = os.path.join(REPO, d, "code-measures.json")
        if os.path.isfile(p):
            out[d] = json.load(open(p))
    return out


def build():
    """RESULTS.json from the reports under R; what the tables are drawn from."""
    passes = {}
    for p, info in PASSES.items():
        d = f"{R}/like-{p}"
        if not os.path.isdir(d):
            continue
        shown = shown_of(f"{R}/like-shown-{p}.json")
        meta, nat = native(d, shown)
        # The list-shown probe reads "still" off the screen; an app whose session never changed a frame
        # (every step no_frame) may be still on a window that never drew, so its time is not the list's.
        for n, one in ((shown or {}).get("runtimes") or {}).items():
            st = get(nat, n, "session", "steps") or {}
            if st and all(get(v, "not_recorded", "code") == "no_frame" for v in st.values()):
                one["shown_ms_withheld"], one["shown_ms"] = one["shown_ms"], None
                one["not_recorded"] = {"code": "no_frame", "why": "no step of the session changed a frame, so its still"
                                       " window cannot be told from a shown list", "runs": one["runs"], "of": one["runs"]}
        passes[p] = {**info, "meta": meta, "runtimes": nat, "list_shown": shown, "load": load_of(nat)}
    # A pass that ran no app at all (its sandbox never came up) keeps its place: every runtime the other
    # passes measured is marked not recorded there, with the cause caveats3.json gives, so the gap shows
    # as a gap and not as a pass that was never planned.
    names = list(dict.fromkeys(n for d in passes.values() for n in d["runtimes"]))
    for p, why in (CAVEATS.get("passes_not_recorded") or {}).items():
        if p in PASSES and not (passes.get(p) or {}).get("runtimes"):
            nr = {"code": "pass_not_run", "why": why}
            passes[p] = {**PASSES[p], "meta": {}, "list_shown": None, "load": None, "not_recorded": nr, "runtimes": {
                n: {"session": {"runs": 0}, "scroll": {"runs": 0}, "failed": [], "not_recorded": nr} for n in names}}
    # EARLIER_RESULTS=<RESULTS.json> (with EARLIER_WHY="…"): a pass measured again keeps the earlier
    # file's run of it under earlier_runs, as aggregate2.py kept a rerun's first run, so the numbers
    # it replaces stay in this file and not only in git history. A pass the earlier file did not
    # run has nothing to keep.
    if os.environ.get("EARLIER_RESULTS"):
        why = os.environ.get("EARLIER_WHY") or sys.exit("aggregate3: EARLIER_RESULTS needs EARLIER_WHY")
        earlier = json.load(open(os.environ["EARLIER_RESULTS"]))["native"]
        for p, e in earlier.items():
            if p not in passes or not passes[p].get("runtimes") or passes[p].get("not_recorded"):
                continue
            if e.get("not_recorded") or not e.get("runtimes"):
                continue
            kept = {k: e[k] for k in ("meta", "load", "runtimes", "list_shown", "remeasured") if e.get(k) is not None}
            passes[p]["earlier_runs"] = list(e.get("earlier_runs") or []) + [{"why": why, **kept}]
    wb = web(f"{R}/web")
    # Every reading of every web record; records from before session.mjs read the load have none, and
    # then there is no web_load.
    web_load = load_note([v for bs in wb.values() for m in bs.values() for v in m["load_average_all_records"]["values"]])
    web_load_by_browser = {b: load_note([v for bs in wb.values() if b in bs for v in bs[b]["load_average_all_records"]["values"]])
                           for b in WEB_RENDERERS}
    entries_path = os.path.join(REPO, "ENTRIES-3.json")
    results = {
        "generated_by": "harness/aggregate3.py",
        "session": "harness/session.json",
        "spread": "spread_pct = (max - min) / median * 100 over the runs listed in values",
        "native": passes,
        "web_renderers": WEB_RENDERERS,
        "web": wb,
        "web_load": web_load,
        "web_load_by_browser": web_load_by_browser,
        "web_not_recorded": {b: {"code": "browser_not_run", "why": why} for b, why in (CAVEATS.get("browsers_not_recorded") or {}).items()
                             if b in WEB_RENDERERS and not any(b in bs for bs in wb.values())},
        "code": code_measures(),
        "caveats": CAVEATS,
        "entries": json.load(open(entries_path)) if os.path.exists(entries_path) else None,
    }
    os.makedirs(out_dir, exist_ok=True)
    json.dump(results, open(os.path.join(out_dir, "RESULTS.json"), "w"), indent=1, ensure_ascii=False)
    return passes, wb, web_load_by_browser, results


# FROM_RESULTS=<RESULTS.json> draws the tables from a RESULTS.json already written (the reports it
# came from need not be on this machine), writing no RESULTS.json.
if os.environ.get("FROM_RESULTS"):
    results = json.load(open(os.environ["FROM_RESULTS"]))
    passes, wb, web_load_by_browser = results["native"], results["web"], results["web_load_by_browser"]
    results["caveats"] = CAVEATS
else:
    passes, wb, web_load_by_browser, results = build()


def cell(s, fmt="{:.0f}", runs=None, nr=None):
    if not s or s.get("median") is None:
        return "—"
    return f"{fmt.format(s['median'])} ({fmt.format(s['min'])}–{fmt.format(s['max'])})" + runs_note(s, runs, nr)


def runs_note(s, runs, nr=None):
    """' [n of N runs; not timed: k code]' for a number only some of the runs gave, the same for every
    entry: its median is of those runs alone, so the cell says how many, and why the others gave none."""
    n = (s or {}).get("n") or 0
    if not runs or not n or n >= runs:
        return ""
    why = ", ".join(f"{k} {c}" for c, k in ((nr or {}).get("reasons") or {}).items())
    return f" [{n} of {runs} runs; not timed: " + (why or f"{runs - n}, no reason recorded") + "]"


def pcell(p):
    if not p or not p.get("n"):
        return "—"
    return f"{p['p50']:.1f} / {p['p95']:.1f} / {p['max']:.1f} ({p['n']})"


def settle_cell(step, runs=None):
    """A settle cell; with no settle in any run, why not (NOT_RECORDED's code)."""
    nr = get(step, "not_recorded")
    out = cell(get(step, "settle_ms"), runs=runs, nr=nr)
    if out == "—" and nr:
        out += f" ({nr['code']})"
    return out + (" *" if get(step, "before_list_shown") else "")


def remeasured_lines(recs, where, browser=None):
    """What supersede3.py put in: which entries a later run replaced, why, under what load, and what
    the same load did to an unchanged entry run alongside; the replaced numbers stay in RESULTS.json,
    at `where` with <entry> in it. For a web record, `browser` picks that browser's entries, load and
    control."""
    out = []
    for r in recs or []:
        entries = r["browsers"].get(browser, []) if browser else r["entries"]
        load = ((r.get("load_by_browser") or {}).get(browser) if browser else None) or r.get("load") or {}
        s = (f"\n**Re-measured{' on ' + r['date'] if r.get('date') else ''}: {', '.join(entries)}.** {r['reason']}"
             f" Their earlier numbers are kept in RESULTS.json under `{where}`.")
        if load.get("note"):
            s += f" The new run was {load['note']}."
        for c, cs in (r.get("control") or {}).items():
            pairs = [(None, cs)] if "lag_ratio_median" in cs else [(b, x) for b, x in cs.items() if not browser or b == browser]
            for b, x in pairs:
                s += (f" {c}{' (' + b + ')' if b else ''}, unchanged and run alongside as a control, had step lags of"
                      f" {x['lag_ratio_median']:.2f}× its earlier ones (median over steps; {x['lag_ratio_min']:.2f}–"
                      f"{x['lag_ratio_max']:.2f}×), so differences of that size are the machine, not the change.")
        out.append(s)
    return out


def table(lines, title, cols, rows, getter):
    lines.append(f"\n### {title}\n")
    lines.append("| | " + " | ".join(cols) + " |")
    lines.append("|---|" + "---|" * len(cols))
    for label, f in rows:
        lines.append(f"| {label} | " + " | ".join(f(getter(n)) for n in cols) + " |")


NATIVE_ORDER = ["ljos", "ljos-aot", "ljos-rust", "qtquick", "qtquick-jit", "cxx-qt", "qt-bridge", "slint", "egui", "iced", "gpui-x11",
                "flutter", "dioxus-desktop", "dioxus-native"]
lines = ["# Round 3 tables (mail)", "", "Generated by harness/aggregate3.py from the reports under " + os.path.relpath(R, REPO) + "."]
if CAVEATS.get("notes"):
    lines.append("\n## Read these numbers with these notes\n")
    for c in CAVEATS["notes"]:
        who = ", ".join(c["entries"]) if c.get("entries") else "every entry"
        lines.append(f"- **{c['where']}, {who}:** {c['text']}")
for p, d in passes.items():
    nat = d["runtimes"]
    order = [n for n in NATIVE_ORDER if n in nat] + [n for n in nat if n not in NATIVE_ORDER]
    lines.append(f"\n## Native, {d['label']}\n\nRenderer: {d['renderer']}. Environment, the same for every app: `{d['env']}`.")
    if d.get("not_recorded"):
        lines.append(f"\n**Not recorded for any entry ({', '.join(order)}):** {d['not_recorded']['why']}")
        continue
    if (d.get("load") or {}).get("note"):
        lines.append(f"\n**{d['load']['note'][0].upper() + d['load']['note'][1:]}.**")
    lines += remeasured_lines(d.get("remeasured"), f"native.{p}.runtimes.<entry>.superseded")
    for i, e in enumerate(d.get("earlier_runs") or []):
        el = (e.get("load") or {})
        load = f", load average {el['min']:.1f}-{el['max']:.1f}" if el.get("min") is not None else ""
        lines.append(f"\n**An earlier run of this pass ({(e.get('meta') or {}).get('date') or 'undated'}{load}) is kept in"
                     f" RESULTS.json under `native.{p}.earlier_runs[{i}]`.** {e.get('why') or ''}".rstrip())
    g = lambda n: nat[n]
    table(lines, f"Native, {d['label']}: start, memory, idle (median (min–max))", order, [
        ("runs (session)", lambda m: str(m["session"].get("runs", 0))),
        ("open the folder cold: first frame, ms", lambda m: cell(m["session"].get("first_frame_ms"), runs=m["session"].get("runs"))),
        ("first answering frame, ms", lambda m: cell(m["session"].get("first_answering_frame_ms"), runs=m["session"].get("runs"))),
        ("startup CPU, ms", lambda m: cell(m["session"].get("startup_cpu_ms"), runs=m["session"].get("runs"))),
        ("peak memory, MiB", lambda m: cell(m["session"].get("peak_memory_mib"), runs=m["session"].get("runs"))),
        ("PSS after start, MiB", lambda m: cell(m["session"].get("pss_after_start_mib"), runs=m["session"].get("runs"))),
        ("PSS after session, MiB", lambda m: cell(m["session"].get("pss_after_session_mib"), runs=m["session"].get("runs"))),
        ("anon PSS after session, MiB", lambda m: cell(m["session"].get("anon_pss_after_session_mib"), runs=m["session"].get("runs"))),
        ("idle CPU after start, %", lambda m: cell(m["session"].get("idle_cpu_percent"), "{:.2f}", m["session"].get("runs"))
         + (f" [{m['session']['idle_cpu_note']}]" if m["session"].get("idle_cpu_note") else "")),
        ("frames in the final 10 s idle", lambda m: cell(m["session"].get("frames_in_final_idle_10s"), runs=m["session"].get("runs"))),
        ("CPU for the whole session, ms", lambda m: cell(m["session"].get("session_cpu_ms"), runs=m["session"].get("runs")) + (f" [{m['session']['session_cpu_ms_dropped']['n']} dropped]" if m["session"].get("session_cpu_ms_dropped") else "")),
        ("load average", lambda m: cell(m["session"].get("load_average"), "{:.1f}")),
    ], g)
    table(lines, f"Native, {d['label']}: session steps, lag ms (median (min–max))", order,
          [(st, lambda m, st=st: cell(get(m, "session", "steps", st, "lag_ms"), "{:.1f}", get(m, "session", "runs"),
                                       get(m, "session", "steps", st, "not_recorded"))) for st in STEP_NAMES], g)
    table(lines, f"Native, {d['label']}: session steps, settle ms (median (min–max))", order,
          [(st, lambda m, st=st: settle_cell(get(m, "session", "steps", st), get(m, "session", "runs"))) for st in STEP_NAMES], g)
    lines.append("\nA step no run settled shows why: " + "; ".join(f"{k}, {v}" for k, v in NOT_RECORDED.items() if k != "wait")
                 + ". * the step started before the list was shown (like-shown), so it timed the store's load too."
                 + " [n of N runs; not timed: k code] a number only some of the runs gave: its median is of those n"
                 " runs alone, and the k others are counted with their reason. A run not timed had no settle, or no"
                 " frames counted, so it had no time to give; every time a run measured is in its cell.")
    table(lines, f"Native, {d['label']}: typing, every key's lag pooled over the runs, ms (p50 / p95 / max, n keys)", order,
          [(st, lambda m, st=st: pcell(get(m, "session", "steps", st, "every_input_lag_ms"))) for st in TYPED], g)
    table(lines, f"Native, {d['label']}: frames ({SCROLL_STEP} in the session; wheel run separately)", order, [
        ("PageDown: frames", lambda m: cell(get(m, "session", "steps", SCROLL_STEP, "frames"), runs=m["session"].get("runs"))),
        ("PageDown: frame p95, ms", lambda m: cell(get(m, "session", "steps", SCROLL_STEP, "frame_p95_ms"), "{:.1f}", m["session"].get("runs"))),
        ("PageDown: frame max, ms", lambda m: cell(get(m, "session", "steps", SCROLL_STEP, "frame_max_ms"), "{:.1f}", m["session"].get("runs"))),
        ("PageDown: frames > 50 ms", lambda m: cell(get(m, "session", "steps", SCROLL_STEP, "long_frames"), runs=m["session"].get("runs"))),
        ("runs (wheel)", lambda m: str(m["scroll"].get("runs", 0))),
        ("wheel: frame p95, ms", lambda m: cell(m["scroll"].get("frame_p95_ms"), "{:.1f}", m["scroll"].get("runs"))),
        ("wheel: frame max, ms", lambda m: cell(m["scroll"].get("frame_max_ms"), "{:.1f}", m["scroll"].get("runs"))),
        ("wheel: CPU, ms", lambda m: cell(m["scroll"].get("cpu_ms"), runs=m["scroll"].get("runs"))),
    ], g)
    sh = d.get("list_shown")
    if sh:
        cols = [n for n in order if n in sh["runtimes"]]
        table(lines, f"Native, {d['label']}: inbox shown and still (median (min–max), ms from process start)", cols, [
            ("runs", lambda v: str(v["runs"])), ("window mapped, ms", lambda v: cell(v["mapped_ms"], runs=v["runs"])),
            ("list shown and still, ms", lambda v: cell(v["shown_ms"], runs=v["runs"]))], lambda n: sh["runtimes"][n])
        before = [(n, nat[n]["session"]["list_shown"]) for n in order if get(nat[n], "session", "list_shown", "steps_before")]
        if before:
            lines.append("\nSteps that started before the list was shown: " + "; ".join(
                f"{n}: {', '.join(ls['steps_before'])}" + (" (and the idle window)" if ls["idle_during_load"] else "") for n, ls in before) + ".")
    fails = [(n, nat[n]["failed"]) for n in order if nat[n]["failed"]]
    if fails:
        lines.append("\nFailed runs (left out of the medians): " + "; ".join(f"{n}: {', '.join(f)}" for n, f in fails))

WEB_ORDER = ["ljos-web", "ljos-web-wasm", "ljos-web-compile", "qt-wasm", "solid", "declare", "declare-canvas", "yew", "sycamore",
             "dioxus", "leptos", "egui-web", "iced-web", "slint-wasm", "flutter-web-canvaskit", "flutter-web-skwasm"]
worder = [n for n in WEB_ORDER if n in wb] + sorted(n for n in wb if n not in WEB_ORDER)
for browser in WEB_RENDERERS:
    cols = [n for n in worder if browser in wb[n]]
    if not cols:
        nr = (results.get("web_not_recorded") or {}).get(browser)
        if nr:
            lines.append(f"\n## Web, {browser}\n\n{WEB_RENDERERS[browser]}.\n\n**Not recorded for any entry ({', '.join(worder)}):** {nr['why']}")
        continue
    g = lambda n, b=browser: wb[n][b]
    version = next((wb[n][browser]["version"] for n in cols if wb[n][browser].get("version")), "")
    lines.append(f"\n## Web, {browser} {version}\n\n{WEB_RENDERERS[browser]}. WebGL renderer seen: "
                 f"{next((wb[n][browser]['renderer'] for n in cols if wb[n][browser].get('renderer')), 'not recorded')}.")
    if (web_load_by_browser.get(browser) or {}).get("note"):
        note = web_load_by_browser[browser]["note"]
        lines.append(f"\n**{note[0].upper() + note[1:]}.**")
    lines += remeasured_lines([r for r in results.get("web_remeasured") or [] if browser in r.get("browsers", {})],
                              f"web.<entry>.{browser}.superseded", browser)
    absent = [n for n in worder if browser not in wb[n]]
    if absent:
        why = (CAVEATS.get("not_measured") or {}).get(browser) or "no report for them in this browser"
        lines.append(f"\nNot measured in {browser}: {', '.join(absent)}. {why}")
    table(lines, f"Web, {browser}: start, memory, idle (median (min–max))", cols, [
        ("runs", lambda m: str(m["runs"])),
        ("first contentful paint, ms", lambda m: cell(m["fcp_ms"])),
        ("first answering frame, ms", lambda m: cell(m["first_answering_frame_ms"])),
        ("app transfer (gzip, mail store not counted), KiB", lambda m: cell(m["startup_transfer_kib"])),
        ("mail store transfer, KiB", lambda m: cell(m["store_transfer_kib"])),
        ("idle CPU, whole browser, %", lambda m: cell(m["idle_cpu_percent_browser_tree"], "{:.2f}")),
        ("PSS after session, whole browser, MiB", lambda m: cell(m["pss_after_session_mib_browser_tree"])),
        ("PageDown: frame p95, ms", lambda m: cell(get(m, "steps", SCROLL_STEP, "frame_p95_ms"), "{:.1f}")),
        ("PageDown: frames > 50 ms", lambda m: cell(get(m, "steps", SCROLL_STEP, "long_frames"))),
        ("wheel: frame p95, ms", lambda m: cell(get(m, "wheel", "p95_ms"), "{:.1f}")),
        ("wheel: px per notch", lambda m: cell(get(m, "wheel", "px_per_notch"))),
        ("a11y rows exposed", lambda m: cell(m["a11y_rows"])),
        ("page errors", lambda m: str(m["page_errors"])),
        ("load average, session run start", lambda m: cell(m["load_average"], "{:.1f}")),
    ], g)
    table(lines, f"Web, {browser}: session steps, lag ms (median (min–max))", cols,
          [(st, lambda m, st=st: cell(get(m, "steps", st, "lag_ms"), "{:.1f}", m["runs"], get(m, "steps", st, "not_recorded"))) for st in STEP_NAMES], g)
    table(lines, f"Web, {browser}: session steps, settle ms (median (min–max))", cols,
          [(st, lambda m, st=st: settle_cell(get(m, "steps", st), m["runs"])) for st in STEP_NAMES], g)

code = results["code"]
if code:
    cols = list(code)
    table(lines, "Code measures (harness/code-measures.py: comments stripped, each language's formatter)", cols, [
        ("tokens", lambda c: str(c["tokens"])), ("formatted characters", lambda c: str(c["chars"])),
        ("gzip bytes", lambda c: str(c["gzip"])), ("files", lambda c: str(c["files"]))], lambda n: code[n])

open(os.path.join(out_dir, "results-tables.md"), "w").write("\n".join(lines) + "\n")
print(f"wrote {out_dir}/results-tables.md" if os.environ.get("FROM_RESULTS") else f"wrote {out_dir}/RESULTS.json and {out_dir}/results-tables.md")
