#!/usr/bin/env python3
"""Assembles the results site into one directory, as GitHub Pages serves it.

  python3 bin/site.py [out] [--results <RESULTS.json>] [--screenshots <dir>]

  out              default _site/
  --results        default RESULTS.json at the repository root, if there is one
  --screenshots    default screenshots/ in the repository

What goes in:
  site/                       the pages, styles and scripts, copied as they are
  data/entries.json           made here, never kept by hand: every entry of ENTRIES-3.json (the
                              facts, from each entry's NOTES.md), plus what this script finds on
                              disk: which pictures the entry has, whether its web build is served,
                              and its code measures (<entry>/code-measures.json). site/site.json adds
                              the few things only the site needs (a build laid over another, a
                              build that is not the round-3 app)
  data/session.json           harness/session.json, the steps the results page names
  data/results.json           RESULTS.json without the raw per-run values and the per-file code
                              counts, which the pages do not draw; data/RESULTS.json is the file
                              itself, for download. Neither is written when there is no RESULTS.json
  screenshots/<entry>/        <shot>-<light|dark>.png, as harness/shots/native.py and web.mjs write them
  run/<entry>/                every served web build (builds/<entry>/), with the small mail store's
                              web half (corpus/small: <Folder>.mbox, flags.json, remote/) placed in
                              run/<entry>/store/ (SPEC §1). An entry with `build_base` is stored as
                              only the files that differ from that other build: the other build is
                              copied first and this one over it
  <entry>.html                one page per entry, made from site/entry.html with the id filled in

Every build fetches the store as `store/…` relative to its page, so the builds cannot share one
copy without being rebuilt; each gets its own. The site runs on the small store (a visitor
downloads it); every measurement ran on the large one.
"""
import argparse
import json
import os
import shutil

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# The pictures harness/shots/plan.json takes, in its order, and what each shows (SPEC §9).
SHOTS = [
    ("inbox", "The Inbox, row 0 open"),
    ("newsletter", "The quarterly newsletter, remote images blocked"),
    ("newsletter-images", "The same newsletter after Load images"),
    ("survey", "The site survey: the attachment strip"),
    ("hostile", "The hostile message: scripts, forms and tracking removed"),
    ("composer-error", "Reply with no recipient: the composer's error"),
    ("settings-ja", "The settings dialog in Japanese"),
]
THEMES = ["light", "dark"]

ap = argparse.ArgumentParser()
ap.add_argument("out", nargs="?", default=os.path.join(REPO, "_site"))
ap.add_argument("--results", default=os.path.join(REPO, "RESULTS.json"))
ap.add_argument("--screenshots", default=os.path.join(REPO, "screenshots"))
a = ap.parse_args()
out = os.path.abspath(a.out)


def place_store(dest):
    store = os.path.join(REPO, "corpus", "small")
    os.makedirs(dest, exist_ok=True)
    for name in sorted(os.listdir(store)):
        if name.endswith(".mbox") or name == "flags.json":
            shutil.copy(os.path.join(store, name), os.path.join(dest, name))
    shutil.copytree(os.path.join(store, "remote"), os.path.join(dest, "remote"))


def slim(x):
    """RESULTS.json without what no page draws: the raw values and the per-file code counts."""
    if isinstance(x, dict):
        return {k: slim(v) for k, v in x.items() if k not in ("values", "per_file")}
    if isinstance(x, list):
        return [slim(v) for v in x]
    return x


facts = json.load(open(os.path.join(REPO, "ENTRIES-3.json"), encoding="utf-8"))
extra = json.load(open(os.path.join(REPO, "site", "site.json"), encoding="utf-8"))
entries = []
for f in facts["entries"]:
    e = {k: v for k, v in f.items() if k != "shots"}  # ENTRIES-3's `shots` is a note, not a list
    e.update(extra.get("entries", {}).get(e["id"], {}))
    shots = os.path.join(a.screenshots, e["id"])
    e["pictures"] = [[name, [t for t in THEMES if os.path.isfile(os.path.join(shots, f"{name}-{t}.png"))]]
                     for name, _ in SHOTS]
    e["pictures"] = [p for p in e["pictures"] if p[1]]
    build = os.path.join(REPO, "builds", e["id"])
    if e["kind"] == "web":
        e["run"] = e.get("run", True) and os.path.isdir(build)
    # The code an entry's build compiles: its own directory's measures, else its source directory's.
    for d in (e["id"], e.get("dir")):
        p = os.path.join(REPO, d or "", "code-measures.json")
        if d and os.path.isfile(p):
            c = json.load(open(p))
            e["code"] = {"dir": d, **{k: c[k] for k in ("tokens", "chars", "gzip", "files", "note") if k in c}}
            break
    entries.append(e)

if os.path.exists(out):
    shutil.rmtree(out)
shutil.copytree(os.path.join(REPO, "site"), out, ignore=shutil.ignore_patterns("site.json", "entry.html"))
os.makedirs(os.path.join(out, "data"), exist_ok=True)
data = {"repo": facts["repo"], "shots": SHOTS, "entries": entries}
json.dump(data, open(os.path.join(out, "data", "entries.json"), "w", encoding="utf-8"), indent=1, ensure_ascii=False)
shutil.copy(os.path.join(REPO, "harness", "session.json"), os.path.join(out, "data", "session.json"))
if os.path.isfile(a.results):
    results = json.load(open(a.results, encoding="utf-8"))
    results.pop("entries", None)  # entries.json carries them
    shutil.copy(a.results, os.path.join(out, "data", "RESULTS.json"))
    json.dump(slim(results), open(os.path.join(out, "data", "results.json"), "w", encoding="utf-8"), ensure_ascii=False)
template = open(os.path.join(REPO, "site", "entry.html"), encoding="utf-8").read()

for e in entries:
    shots = os.path.join(a.screenshots, e["id"])
    if e["pictures"]:
        os.makedirs(os.path.join(out, "screenshots", e["id"]))
        for name, themes in e["pictures"]:
            for t in themes:
                shutil.copy(os.path.join(shots, f"{name}-{t}.png"), os.path.join(out, "screenshots", e["id"]))
    if e.get("run"):
        run = os.path.join(out, "run", e["id"])
        if e.get("build_base"):
            shutil.copytree(os.path.join(REPO, "builds", e["build_base"]), run)
        shutil.copytree(os.path.join(REPO, "builds", e["id"]), run, dirs_exist_ok=True)
        place_store(os.path.join(run, "store"))
    page = template.replace('data-entry=""', f'data-entry="{e["id"]}"', 1)
    page = page.replace("<title>Entry", f"<title>{e['name']}", 1)
    open(os.path.join(out, f"{e['id']}.html"), "w", encoding="utf-8").write(page)

open(os.path.join(out, ".nojekyll"), "w").close()
pics = sum(len(t) for e in entries for _, t in e["pictures"])
print(f"site.py: {out} ({len(entries)} entries, {pics} pictures, "
      f"{sum(1 for e in entries if e.get('run'))} web builds, results: {'yes' if os.path.isfile(a.results) else 'none yet'})")
