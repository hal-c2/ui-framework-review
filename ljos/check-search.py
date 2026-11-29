#!/usr/bin/env python3
"""Compares the app's `--search-check` output with corpus/search-cases.json.

usage: check-search.py <small|large> <log>

The log holds one `SEARCHCASE {json}` line per case of corpus/search.py's
CASES, as logic/check.ts prints them. A case passes when its count and its
first ten rows (every field search.py gives, marks in characters) equal the
reference's.
"""
import json
import sys
from pathlib import Path

store, log = sys.argv[1], sys.argv[2]
ref = json.loads((Path(__file__).resolve().parent.parent / "corpus" / "search-cases.json").read_text())[store]["cases"]
got = {}
for line in Path(log).read_text(encoding="utf-8", errors="replace").splitlines():
    at = line.find("SEARCHCASE ")
    if at >= 0:
        c = json.loads(line[at + len("SEARCHCASE "):])
        got[(c["folder"], c["query"])] = c

passed = 0
for want in ref:
    key = (want["folder"], want["query"])
    have = got.get(key)
    problems = []
    if have is None:
        problems.append("missing")
    else:
        if have["count"] != want["count"]:
            problems.append(f"count {have['count']} != {want['count']}")
        for i, w in enumerate(want["top"]):
            h = have["top"][i] if i < len(have["top"]) else None
            if h is None:
                problems.append(f"row {i} missing")
                continue
            for field, value in w.items():
                hv = h.get(field, None if field != "score" else -1)
                if hv != value:
                    problems.append(f"row {i} {field}: {hv!r} != {value!r}")
        if len(have["top"]) != len(want["top"]):
            problems.append(f"{len(have['top'])} rows != {len(want['top'])}")
    if problems:
        print(f"FAIL {key[0]} {key[1]!r}: " + "; ".join(problems[:4]))
    else:
        passed += 1
print(f"{store} {passed}/{len(ref)}")
sys.exit(0 if passed == len(ref) else 1)
