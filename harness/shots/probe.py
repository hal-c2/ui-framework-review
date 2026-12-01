#!/usr/bin/env python3
"""Where a session's inputs went: plays harness/session.json against one native entry, off-screen,
at the session's own pace, and keeps every picture of the window from one step to another.

  harness/shots/probe.py <entry> <from step> <to step> [out dir]

The steps before <from step> run as `ljos bench` sends them (each input KEY_EVERY = 80 ms after the
last, or the step's own "every"; a wait waits), so the app is in the same state, at the same moment,
as in a measured run. From <from step> through <to step>, a thread grabs the window with grim as
fast as it can, and each picture is saved as <out>/<ms since from>-<step>.png when it differs from
the one before (…-<step>-or-<next step>.png when an input was sent while that picture was being
grabbed, so either could be in it). inputs.txt lists when each input was sent on the same clock. This is for finding
out why a step showed no frame (a click that missed, a key that went to another control); it
measures nothing, and the grabs take CPU of their own, so its times are not lags.

The store is MAIL_STORE (default store/large, as the measured runs read it); the app is APPS's
command for <entry> (default harness/native/apps-like.json). The sandbox is SANDBOX (a Ljós
checkout's scripts/cua-sandbox.sh) with LJOS_CUA_HOME as its home, as harness/shots/native.py.
"""
import hashlib, json, os, signal, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.join(REPO, "harness", "native"))
import apps as apps_file  # noqa: E402

KEY_EVERY = 0.080
# session.json's key names (ljos bench's) that keyboard.py spells as X keysyms.
ALIAS = {"PageDown": "Page_Down", "PageUp": "Page_Up"}
W, H = 1280, 800
entry, first, last = sys.argv[1:4]
out = sys.argv[4] if len(sys.argv) > 4 else os.path.join(REPO, "results", "probe", entry)
apps = apps_file.load(os.environ.get("APPS", os.path.join(REPO, "harness", "native", "apps-like.json")))
store = os.path.abspath(os.environ.get("MAIL_STORE", os.path.join(REPO, "store", "large")))
sandbox = os.environ.get("SANDBOX", "scripts/cua-sandbox.sh")
steps = json.load(open(os.environ.get("SESSION", os.path.join(REPO, "harness", "session.json"))))
steps = steps["steps"] if isinstance(steps, dict) else steps
names = [s.get("name") for s in steps]
if first not in names or last not in names or names.index(first) > names.index(last):
    sys.exit(f"probe.py: no steps {first!r} … {last!r} in harness/session.json")

subprocess.run([sandbox, "exec", "true"], check=True, stdout=subprocess.DEVNULL)
senv = dict(l.split("=", 1) for l in subprocess.run([sandbox, "env"], check=True, capture_output=True,
                                                     text=True).stdout.splitlines() if "=" in l)
app_env = dict(os.environ)
for k in ["WAYLAND_DISPLAY", "DBUS_SESSION_BUS_ADDRESS", "XDG_CONFIG_HOME", "XDG_DATA_HOME",
          "XDG_STATE_HOME", "LJOS_SCREEN_READER"]:
    if k in senv:
        app_env[k] = senv[k]
app_env.pop("DISPLAY", None)
scratch = tempfile.mkdtemp(prefix="mail-probe.", dir=os.environ["TMPDIR"])
app_env.update(MAIL_STORE=store, MAIL_DRAFTS_DIR=os.path.join(scratch, "drafts"),
               MAIL_SAVE_DIR=os.path.join(scratch, "saved"))
os.makedirs(app_env["MAIL_DRAFTS_DIR"])
os.makedirs(app_env["MAIL_SAVE_DIR"])
tool_env = dict(os.environ, WAYLAND_DISPLAY=senv["WAYLAND_DISPLAY"], SWAYSOCK=senv["SWAYSOCK"],
                XDG_RUNTIME_DIR=senv.get("XDG_RUNTIME_DIR", os.environ.get("XDG_RUNTIME_DIR", "")))


def sway(*args):
    return subprocess.run(["swaymsg", *args], env=tool_env, capture_output=True, text=True).stdout


def views():
    found = []

    def walk(n):
        if n.get("type") in ("con", "floating_con") and n.get("pid") and n.get("visible"):
            found.append(n)
        for k in ("nodes", "floating_nodes"):
            for c in n.get(k, []):
                walk(c)
    walk(json.loads(sway("-t", "get_tree", "-r") or "{}"))
    return found


def grab(rect, fmt="ppm"):
    x, y, w, h = rect
    return subprocess.run(["grim", "-t", fmt, "-g", f"{x},{y} {w}x{h}", "-"], env=tool_env,
                          capture_output=True).stdout


outputs = json.loads(sway("-t", "get_outputs", "-r") or "[]")
SW, SH = outputs[0]["rect"]["width"], outputs[0]["rect"]["height"]
pointer = subprocess.Popen([sys.executable, os.path.join(HERE, "pointer.py"), str(SW), str(SH)], env=tool_env,
                           stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
assert pointer.stdout.readline().strip() == "ok", "pointer.py did not start"
keyboard = subprocess.Popen([sys.executable, os.path.join(HERE, "keyboard.py")], env=tool_env,
                            stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
assert keyboard.stdout.readline().strip() == "ok", "keyboard.py did not start"


def line(proc, text):
    proc.stdin.write(text + "\n")
    proc.stdin.flush()
    return proc.stdout.readline()


if views():
    sys.exit("probe.py: the sandbox already shows a window")
os.makedirs(out, exist_ok=True)
p = subprocess.Popen(apps[entry]["command"], env=app_env, stdout=open(os.path.join(out, "app.log"), "w"),
                     stderr=subprocess.STDOUT, start_new_session=True)
frames, recording, t0 = [], threading.Event(), [0.0]
try:
    start = time.monotonic()
    while not views():
        if time.monotonic() - start > 30 or p.poll() is not None:
            sys.exit(f"probe.py: no window (exit {p.poll()})")
        time.sleep(0.05)
    con = views()[0]
    sway(f"[con_id={con['id']}]", "floating", "enable")
    sway(f"[con_id={con['id']}]", "resize", "set", str(W), str(H))
    sway(f"[con_id={con['id']}]", "move", "position", "0", "0")
    time.sleep(0.5)
    r = views()[0]["rect"]
    rect = (r["x"], r["y"], W, H)
    # As ljos bench does before a session: the window answers, then is still.
    quiet, last_hash, since = time.monotonic(), None, time.monotonic()
    while time.monotonic() - quiet < 60:
        h = hashlib.sha1(grab(rect)).hexdigest()
        if h != last_hash:
            last_hash, since = h, time.monotonic()
        elif time.monotonic() - since >= 2.0:
            break
        time.sleep(0.2)
    def tap(fx, fy):
        return float(line(pointer, f"tap {rect[0] + round(fx * W)} {rect[1] + round(fy * H)}").split()[1])

    # A grab can hold any moment between asking grim and getting the picture back, so each kept
    # picture carries both times. Only a picture unlike the one before it is kept, and it goes to
    # disk at once, so a long range does not fill memory with identical pictures.
    raw = os.path.join(scratch, "frames")
    os.makedirs(raw)

    def record():
        prev = None
        while recording.is_set():
            asked = time.monotonic()
            ppm = grab(rect)
            got = time.monotonic()
            h = hashlib.sha1(ppm).hexdigest()
            if h == prev:
                continue
            prev = h
            path = os.path.join(raw, f"{len(frames)}.ppm")
            with open(path, "wb") as f:
                f.write(ppm)
            frames.append((asked, got, path))
    sent = []
    rec = None
    # Each step starts when the one before it has sent its inputs at its cadence (or waited), and
    # each input is sent at its own place on that clock, as ljos bench schedules a session.
    clock = time.monotonic()

    def at(t):
        time.sleep(max(0, t - time.monotonic()))
    for s in steps:
        if s.get("name") == first:
            at(clock)
            t0[0] = clock
            recording.set()
            rec = threading.Thread(target=record)
            rec.start()
        name = s.get("name") or "-"
        every = s.get("every", KEY_EVERY * 1000) / 1000
        if "wait" in s:
            clock += s["wait"] / 1000
        elif "click" in s:
            for _ in range(s.get("repeat", 1)):
                at(clock)
                sent.append((tap(*s["click"]), name, "click"))
                clock += every
        elif "key" in s:
            for _ in range(s.get("repeat", 1)):
                at(clock)
                sent.append((time.monotonic(), name, s["key"]))
                line(keyboard, "key " + "+".join(ALIAS.get(k, k) for k in s["key"].split("+")))
                clock += every
        elif "type" in s:
            for c in s["type"]:
                at(clock)
                sent.append((time.monotonic(), name, c))
                line(keyboard, f"type 0 {c}")
                clock += KEY_EVERY
        if s.get("name") == last:
            at(clock + 1.0)
            break
    recording.clear()
    if rec:
        rec.join()
    with open(os.path.join(out, "inputs.txt"), "w") as f:
        for at, name, what in sent:
            if at >= t0[0]:
                f.write(f"{(at - t0[0]) * 1000:9.1f}  {name}  {what}\n")
    for asked, got, ppm in frames:
        step = next((n for a, n, _ in reversed(sent) if a <= asked), "-")
        # An input sent while grim was grabbing may or may not be in the picture: say so in its name.
        between = [n for a, n, _ in sent if asked < a <= got]
        name = f"{(asked - t0[0]) * 1000:07.0f}-{step.replace(' ', '_')}"
        if between:
            name += f"-or-{between[-1].replace(' ', '_')}"
        subprocess.run(["magick", "ppm:" + ppm, os.path.join(out, name + ".png")], check=True)
    print(f"probe.py: {len(frames)} distinct pictures in {out}")
finally:
    recording.clear()
    os.killpg(p.pid, signal.SIGTERM)
    try:
        p.wait(5)
    except subprocess.TimeoutExpired:
        os.killpg(p.pid, signal.SIGKILL)
        p.wait()
