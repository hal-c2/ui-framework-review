#!/usr/bin/env python3
"""Assembles the static results site into one directory, as GitHub Pages serves it.

  python3 bin/site.py [out]        default out: _site/

What goes in:
  site/                       the pages, styles and scripts, copied as they are
  site/data/entries.json      the entries; every page reads it, so a new entry is data, not code
  RESULTS.json                copied to data/RESULTS.json for results.html
  screenshots/<entry>/        copied to screenshots/<entry>/
  builds/<entry>/             every web build, copied to run/<entry>/, with the fixture placed in
                              run/<entry>/data/ (or the entry's `data_dir`) the way bin/data.sh
                              places it for that app. An entry with `build_base` is stored as only
                              the files that differ from that other build: the other build is copied
                              first and this one over it.
  <entry>.html                one page per entry, made from site/entry.html with the id filled in

Every build fetches its data as `data/issues.json` relative to its page, so the builds cannot
share one copy of the fixture without being rebuilt; each gets its own.
"""
import json
import os
import shutil
import sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
out = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.join(REPO, "_site"))


def place_fixture(dest, form):
    fixture = os.path.join(REPO, "fixture")
    os.makedirs(os.path.join(dest, "avatars"), exist_ok=True)
    for name in sorted(os.listdir(os.path.join(fixture, "avatars"))):
        if name.endswith(".png"):
            shutil.copy(os.path.join(fixture, "avatars", name), os.path.join(dest, "avatars", name))
    raw = open(os.path.join(fixture, "issues.json"), "rb").read()
    if form == "wrapped":
        # Declare's DataSource reads a named root: the same records as {"issues":[...]} (bin/data.sh).
        raw = b'{"issues":' + raw.strip().replace(b"\n", b"") + b"}"
    open(os.path.join(dest, "issues.json"), "wb").write(raw)


if os.path.exists(out):
    shutil.rmtree(out)
shutil.copytree(os.path.join(REPO, "site"), out)
shutil.copy(os.path.join(REPO, "RESULTS.json"), os.path.join(out, "data", "RESULTS.json"))
entries = json.load(open(os.path.join(REPO, "site", "data", "entries.json")))["entries"]
template = open(os.path.join(REPO, "site", "entry.html"), encoding="utf-8").read()

for e in entries:
    shots = os.path.join(REPO, "screenshots", e["id"])
    if os.path.isdir(shots):
        shutil.copytree(shots, os.path.join(out, "screenshots", e["id"]))
    build = os.path.join(REPO, "builds", e["id"])
    if e.get("kind") == "web" and os.path.isdir(build):
        run = os.path.join(out, "run", e["id"])
        if e.get("build_base"):
            shutil.copytree(os.path.join(REPO, "builds", e["build_base"]), run)
        shutil.copytree(build, run, dirs_exist_ok=True)
        if e.get("data", "plain"):
            place_fixture(os.path.join(run, e.get("data_dir", "data")), e.get("data", "plain"))
    page = template.replace('data-entry=""', f'data-entry="{e["id"]}"', 1)
    page = page.replace("<title>Entry", f"<title>{e['name']}", 1)
    open(os.path.join(out, f"{e['id']}.html"), "w", encoding="utf-8").write(page)

open(os.path.join(out, ".nojekyll"), "w").close()
print(f"site.py: {out} ({len(entries)} entries)")
