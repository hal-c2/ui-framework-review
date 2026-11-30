#!/usr/bin/env python3
"""When does each native mail app first show its list, data and all?

`ljos bench`'s first frame is when the compositor maps a drawn window, and an
app may map an empty window and load the 10 000 records afterwards (Ljós
does: it reads them a thousand per turn and shows the list once all are in).
This probe times what a person waits for: from process start to the first
screen capture of the list's rows from which every later capture is the same
as the last one, the list complete and still.

  shown.py [--runs 5] [--seconds 12] [--out shown.json] runtime[,runtime…]

Runtimes are `ljos` and the names in apps.json (APPS=<file> for another).
Runs rotate the order like run.sh. Each capture is `grim -g` of the rows'
region only (x 226–686, y 56–790 of the window: SPEC §2's list header with
its count, and the rows, clear of the scroll bar), hashed, so the resolution is one capture's time,
printed per run. LJOS_CUA_HOME picks the sandbox, as for run.sh.
"""
import argparse, hashlib, json, os, signal, subprocess, sys, time

import shutil

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, HERE)
import apps as apps_file

# The same environment as run.sh (harness/env.sh): LJOS_UI is a hal-c2/ljos-ui checkout, LJOS its
# `ljos` binary (default: `ljos` on PATH).
LJOS_UI = os.environ.get("LJOS_UI") or sys.exit("shown.py: set LJOS_UI to a checkout of hal-c2/ljos-ui")
LJOS = os.environ.get("LJOS") or shutil.which("ljos") or sys.exit("shown.py: set LJOS to the ljos binary")

ap = argparse.ArgumentParser()
ap.add_argument("runtimes")
ap.add_argument("--runs", type=int, default=5)
ap.add_argument("--seconds", type=float, default=60)
ap.add_argument("--save", help="write each runtime's last capture of its first run as <dir>/<runtime>.ppm")
ap.add_argument("--out", default=os.path.join(REPO, "results", "native-shown.json"))
a = ap.parse_args()

apps = apps_file.load(os.environ.get("APPS", os.path.join(HERE, "apps.json")))
names = a.runtimes.split(",")
apps_file.check(apps, [n for n in names if n != "ljos"], "shown.py")
# Ljós's mail app takes the store as arguments (its dialect reads no environment, ljos/NOTES.md G1).
cmd = {n: ([os.path.join(REPO, "ljos", "run.sh"), "--size", "1280x800"]
           if n == "ljos" else apps[n]["command"]) for n in names}

sandbox = os.path.join(LJOS_UI, "scripts", "cua-sandbox.sh")
subprocess.run([sandbox, "exec", "true"], check=True, stdout=subprocess.DEVNULL)
senv = dict(l.split("=", 1) for l in subprocess.run([sandbox, "env"], check=True, capture_output=True,
                                                     text=True).stdout.splitlines() if "=" in l)
# What `ljos bench` gives an app (run.sh's --app-env), over this process's own environment.
app_env = dict(os.environ)
for k in ["WAYLAND_DISPLAY", "DBUS_SESSION_BUS_ADDRESS", "XDG_CONFIG_HOME", "XDG_DATA_HOME",
          "XDG_STATE_HOME", "LJOS_SCREEN_READER"]:
    app_env[k] = senv[k]
app_env.pop("DISPLAY", None)
# run.sh's DRIVER_ENV: the same driver environment for every runtime, Ljós included.
for kv in os.environ.get("DRIVER_ENV", "").split():
    k, v = kv.split("=", 1)
    app_env[k] = v
# SPEC §1: the large store, and drafts and saved files somewhere of their own.
import tempfile
scratch = tempfile.mkdtemp(prefix="mail-shown.", dir=os.environ["TMPDIR"])
app_env.update(MAIL_STORE=os.path.abspath(os.environ.get("MAIL_STORE", os.path.join(REPO, "store", "large"))),
               MAIL_DRAFTS_DIR=os.path.join(scratch, "drafts"), MAIL_SAVE_DIR=os.path.join(scratch, "saved"),
               LJOS=LJOS)
os.makedirs(app_env["MAIL_DRAFTS_DIR"])
os.makedirs(app_env["MAIL_SAVE_DIR"])
tool_env = dict(os.environ, WAYLAND_DISPLAY=senv["WAYLAND_DISPLAY"], SWAYSOCK=senv["SWAYSOCK"])


def views():
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], env=tool_env,
                                     capture_output=True, text=True).stdout or "{}")
    found = []

    def walk(n):
        if n.get("type") in ("con", "floating_con") and n.get("pid") and n.get("visible"):
            found.append(n)
        for k in ("nodes", "floating_nodes"):
            for c in n.get(k, []):
                walk(c)
    walk(tree)
    return found


def one(name):
    if views():
        sys.exit("shown.py: the sandbox already shows a window")
    t0 = time.monotonic()
    p = subprocess.Popen(cmd[name], env=app_env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                         start_new_session=True)
    mapped = rect = None
    caps = []
    last = None
    try:
        while time.monotonic() - t0 < a.seconds:
            if rect is None:
                v = views()
                if v:
                    mapped = time.monotonic() - t0
                    r = v[0]["rect"]
                    rect = (r["x"], r["y"])
                else:
                    time.sleep(0.005)
                continue
            t = time.monotonic() - t0
            img = subprocess.run(["grim", "-t", "ppm", "-g", f"{rect[0] + 226},{rect[1] + 56} 460x734", "-"],
                                 env=tool_env, capture_output=True).stdout
            caps.append((t, time.monotonic() - t0, hashlib.sha1(img).hexdigest() if img else None))
            last = img
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
            p.wait()
        while views():
            time.sleep(0.05)
    if not caps or caps[-1][2] is None:
        return {"runtime": name, "mapped_ms": mapped and mapped * 1000, "shown_ms": None, "captures": len(caps)}
    if a.save and last and not os.path.exists(os.path.join(a.save, name + ".ppm")):
        os.makedirs(a.save, exist_ok=True)
        open(os.path.join(a.save, name + ".ppm"), "wb").write(last)
    final = caps[-1][2]
    i = len(caps) - 1
    while i > 0 and caps[i - 1][2] == final:
        i -= 1
    # The capture began before the list was complete only if the one before it differed; the
    # first equal capture's start is the bound we know, the previous capture's end the other.
    lo = caps[i - 1][1] if i > 0 else mapped
    changes = sum(1 for j in range(1, len(caps)) if caps[j][2] != caps[j - 1][2])
    gaps = sorted(c[1] - c[0] for c in caps)
    return {"runtime": name, "mapped_ms": mapped * 1000, "shown_ms": caps[i][0] * 1000,
            "shown_after_ms": lo * 1000, "still_for_ms": (caps[-1][0] - caps[i][0]) * 1000,
            "captures": len(caps), "capture_ms_p50": gaps[len(gaps) // 2] * 1000, "changes": changes}


runs = []
for r in range(a.runs):
    order = names[r % len(names):] + names[:r % len(names)]
    for n in order:
        x = one(n)
        x["round"] = r
        runs.append(x)
        print(f"{n} #{r}: mapped {x['mapped_ms'] or 0:.0f} ms, list shown {x.get('shown_ms') or 0:.0f} ms "
              f"(after {x.get('shown_after_ms') or 0:.0f}), still {x.get('still_for_ms') or 0:.0f} ms, "
              f"{x['captures']} captures of {x.get('capture_ms_p50') or 0:.0f} ms, {x.get('changes')} changes",
              flush=True)
        time.sleep(1)
json.dump({"driver_env": os.environ.get("DRIVER_ENV", ""), "sandbox": senv.get("LJOS_CUA_HOME"), "gpu": os.environ.get("LJOS_CUA_GPU") or "pixman/llvmpipe",
           "runs": runs}, open(a.out, "w"), indent=1)
print(f"shown.py: {a.out}")
