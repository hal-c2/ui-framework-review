"""Reads an apps*.json and fills in its placeholders, so the files name no machine's paths.

  {repo}          this repository's root
  {target:<app>}  the cargo target directory <app> was built into: $TARGETS/<app> when TARGETS
                  is set (a target of its own per app, as each NOTES.md builds it), else
                  $CARGO_TARGET_DIR (one shared target for every app; their binaries have distinct
                  names), else <repo>/<app>/target, cargo's own default

As a program it prints the filled-in JSON:  python3 apps.py <apps.json>
"""
import json
import os
import re
import sys

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def target(app):
    if os.environ.get("TARGETS"):
        return os.path.join(os.environ["TARGETS"], app)
    return os.environ.get("CARGO_TARGET_DIR") or os.path.join(REPO, app, "target")


def fill(text):
    text = re.sub(r"\{target:([a-z0-9-]+)\}", lambda m: target(m.group(1)), text)
    return text.replace("{repo}", REPO)


def load(path):
    apps = json.load(open(path))
    for app in apps.values():
        app["command"] = [fill(part) for part in app["command"]]
    return apps


if __name__ == "__main__":
    json.dump(load(sys.argv[1]), sys.stdout, indent=1)
    print()
