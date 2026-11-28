#!/usr/bin/env python3
"""RESULTS.md from aggregate.py's results-tables.md and the hand-written parts.

    assemble.py            (after aggregate.py)

Order: RESULTS.head.md; native tables and RESULTS.native-notes.md; the
list-shown tables and RESULTS.shown-notes.md; the GPU tables and
RESULTS.gpu-notes.md; the as-configured startup table and RESULTS.nvidia-notes.md; web tables
and RESULTS.web-notes.md; RESULTS.tail.md.
A part that does not exist is left out.
"""
import os
import re

C = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def part(name):
    p = os.path.join(C, name)
    return open(p).read().strip() + "\n" if os.path.exists(p) else ""


tables = open(os.path.join(C, "results-tables.md")).read()
# Split the tables at their headings into native, GPU, list shown and web.
chunks = re.split(r"(?m)^(?=### |## )", tables)
native, gpu, shown, asis, web = [], [], [], [], []
for c in chunks:
    if not c.strip():
        continue
    if c.startswith("## Native, on the GPU"):
        continue
    if c.startswith("### Native, as configured"):
        asis.append(c)
    elif "list shown" in c.split("\n", 1)[0]:
        shown.append("#" + c)
    elif c.startswith("### Native, GPU"):
        gpu.append(c)
    elif c.startswith("### Web"):
        web.append(c)
    else:
        native.append(c)

out = [part("RESULTS.head.md"), "## Native\n", "".join(native).strip() + "\n", part("RESULTS.native-notes.md")]
if shown:
    out += ["### When the list is shown\n", part("RESULTS.shown-notes.md"), "".join(shown).strip() + "\n"]
if gpu:
    out += ["## Native, on the machine's GPU\n", part("RESULTS.gpu-notes.md"), "".join(gpu).strip() + "\n"]
if asis:
    out += ["## Native, with the machine's NVIDIA drivers loaded\n", part("RESULTS.nvidia-notes.md"), "".join(asis).strip() + "\n"]
out += ["## Web\n", "".join(web).strip() + "\n", part("RESULTS.web-notes.md"), part("RESULTS.tail.md")]
open(os.path.join(C, "RESULTS.md"), "w").write("\n".join(x for x in out if x))
print("wrote RESULTS.md")
