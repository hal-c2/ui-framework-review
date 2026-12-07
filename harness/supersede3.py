#!/usr/bin/env python3
"""Puts a re-measurement of some entries into RESULTS.json, keeping what it replaces.

    supersede3.py <RESULTS.json> <new RESULTS.json> --entries a,b --reason "…" [--control c,d] [--web]

The new RESULTS.json is aggregate3.py's output for a later run of a few entries (with the same
session and passes), made in a directory of its own. For every pass (native) or browser (--web)
the new run has, each entry in --entries takes the new run's numbers, and what it had before is
kept under that entry's `superseded` with the reason and the date of the run it came from, so
nothing measured goes out of sight. The pass (or the web section) gains a `remeasured` record:
which entries, when, why, the load the new run saw, and, for each --control entry (one that did not
change, run alongside), how its step lags in the new run compare with its own in the old one, so a
reader can see what a different machine load alone did. A control entry's numbers are not replaced.

aggregate3.py with FROM_RESULTS=<RESULTS.json> then draws results-tables.md from the result.
"""
import argparse
import json
import statistics

ap = argparse.ArgumentParser()
ap.add_argument("results")
ap.add_argument("new")
ap.add_argument("--entries", required=True)
ap.add_argument("--reason", required=True)
ap.add_argument("--control", default="")
ap.add_argument("--web", action="store_true")
ap.add_argument("--old-date", help="the date of the run being replaced, where its record does not say")
ap.add_argument("--date", help="the date of the new run, where its record does not say")
a = ap.parse_args()
entries = [e for e in a.entries.split(",") if e]
replaced = set()
controls = [e for e in a.control.split(",") if e]
old, new = json.load(open(a.results)), json.load(open(a.new))


def med(s):
    return (s or {}).get("median")


def ratios(o_steps, n_steps):
    """new / old median lag, step by step, where both runs timed the step."""
    out = {}
    for st, n in (n_steps or {}).items():
        o = (o_steps or {}).get(st) or {}
        lo, ln = med(o.get("lag_ms")), med((n or {}).get("lag_ms"))
        if lo and ln:
            out[st] = round(ln / lo, 2)
    return out


def control_summary(o_steps, n_steps):
    r = ratios(o_steps, n_steps)
    if not r:
        return None
    v = sorted(r.values())
    return {"lag_ratio_by_step": r, "lag_ratio_median": statistics.median(v), "lag_ratio_min": v[0], "lag_ratio_max": v[-1]}


def replace(slot_old, slot_new, e, date, new_date):
    """`date` is the date of the run the slot's numbers came from when the slot does not say; an
    entry replaced before carries its own (`measured`), since the pass's date is still the first
    run's."""
    # A pass that did not run (aggregate3.py's `pass_not_run`) has a placeholder for every entry,
    # with no runs: it measured nothing, so it replaces nothing.
    if e not in slot_new or (slot_new[e].get("not_recorded") or {}).get("code") == "pass_not_run":
        return False
    before = slot_old.get(e)
    after = dict(slot_new[e])
    kept = list((before or {}).get("superseded") or [])
    if before is not None:
        prior = {k: v for k, v in before.items() if k not in ("superseded", "measured")}
        kept.append({"reason": a.reason, "date": before.get("measured") or date, "numbers": prior})
    after["superseded"] = kept
    if new_date:
        after["measured"] = new_date
    slot_old[e] = after
    return True


if a.web:
    # A control's ratio is taken against its earlier numbers first, so a control may be replaced
    # too: then every entry in a table comes from the same run.
    control = {}
    for c in controls:
        for b, m in (new["web"].get(c) or {}).items():
            s = control_summary(((old["web"].get(c) or {}).get(b) or {}).get("steps"), m.get("steps"))
            if s:
                control.setdefault(c, {})[b] = s
    done = {}
    for e in entries:
        for b, m in (new["web"].get(e) or {}).items():
            old["web"].setdefault(e, {})
            if replace(old["web"][e], {b: m}, b, a.old_date, a.date):
                done.setdefault(b, []).append(e)
                replaced.add(e)
    rec = {"entries": entries, "reason": a.reason, "date": a.date, "browsers": done, "load": new.get("web_load"),
           "load_by_browser": new.get("web_load_by_browser"), "control": control}
    old.setdefault("web_remeasured", []).append(rec)
else:
    for p, d in new["native"].items():
        if p not in old["native"]:
            continue
        o = old["native"][p]
        old_date = (o.get("meta") or {}).get("date") or a.old_date
        new_date = (d.get("meta") or {}).get("date") or a.date
        ctl = {}
        for c in controls:
            s = control_summary(((o["runtimes"].get(c) or {}).get("session") or {}).get("steps"),
                                ((d["runtimes"].get(c) or {}).get("session") or {}).get("steps"))
            if s:
                ctl[c] = s
        got = [e for e in entries if replace(o["runtimes"], d["runtimes"], e, old_date, new_date)]
        if not got:
            continue
        replaced.update(got)
        if o.get("not_recorded"):
            # The pass did not run before, and now has numbers: it is a pass that ran. Entries the
            # new run did not measure keep their own `not_recorded`.
            del o["not_recorded"]
            for k in ("meta", "load"):
                if not o.get(k):
                    o[k] = d.get(k)
        if d.get("list_shown"):
            # A pass aggregated without the list-shown probe takes the new run's probe as it is,
            # with only the replaced entries in it.
            if not o.get("list_shown"):
                o["list_shown"] = {**{k: v for k, v in d["list_shown"].items() if k != "runtimes"}, "runtimes": {}}
            for e in got:
                replace(o["list_shown"]["runtimes"], d["list_shown"]["runtimes"], e, old_date, new_date)
        rec = {"entries": got, "reason": a.reason, "date": new_date,
               "load": d.get("load"), "notes": ((d.get("meta") or {}).get("notes") or [])[:3], "control": ctl}
        o.setdefault("remeasured", []).append(rec)

skipped = [e for e in entries if e not in replaced]
if not replaced:
    raise SystemExit(f"supersede3: the new run has none of {', '.join(entries)}; {a.results} is unchanged")
json.dump(old, open(a.results, "w"), indent=1, ensure_ascii=False)
print(f"supersede3: {', '.join(e for e in entries if e in replaced)} re-measured into {a.results}"
      + (f"; not in the new run, so unchanged: {', '.join(skipped)}" if skipped else ""))
