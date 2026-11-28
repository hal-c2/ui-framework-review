#!/usr/bin/env python3
"""Screenshots of the native entries, off-screen, for the site.

  harness/shots/native.py [entry,entry…]      default: ljos and every entry of APPS

For every entry it starts the release app in a headless sway sandbox of its own (Ljós's
scripts/cua-sandbox.sh, LJOS_CUA_HOME), sets its window to 1280x800 at the screen's corner,
waits for it to be still, and drives it with the session's own clicks (SPEC §9):

  row 0    [0.3594, 0.1500]   -> screenshots/<entry>/light.png   (list, row 0 selected, its detail)
  settings [0.0859, 0.9550]   -> screenshots/<entry>/settings-light.png
  close    [0.6406, 0.6850]
  theme    [0.9703, 0.0350]   -> screenshots/<entry>/dark.png

Clicks go through the compositor's own seat (swaymsg seat … cursor), which reaches Wayland
and XWayland clients alike. Each picture is grim's PNG of the window's rectangle.

Environment:
  APPS     the commands, {"<entry>": {"command": [...]}} (default harness/native/apps-fair.json;
           several files colon separated)
  LJOS     the ljos binary; LJOS_MAIN the inbox's Main.qml (entry `ljos` is `ljos run LJOS_MAIN`)
  SANDBOX  cua-sandbox.sh of a Ljós checkout; LJOS_CUA_HOME its home (use one of its own)
  OUT      the screenshots directory (default screenshots/ in the repository)
"""
import hashlib, json, os, signal, subprocess, sys, time

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
APPS = os.environ.get("APPS", os.path.join(REPO, "harness", "native", "apps-fair.json"))
LJOS = os.environ.get("LJOS", "ljos")
LJOS_MAIN = os.environ.get("LJOS_MAIN", "bench/inbox/Main.qml")
SANDBOX = os.environ.get("SANDBOX", "scripts/cua-sandbox.sh")
OUT = os.environ.get("OUT", os.path.join(REPO, "screenshots"))
W, H = 1280, 800

apps = {}
for f in APPS.split(":"):  # several files, colon separated, as PATH
    apps.update(json.load(open(f)))
names = sys.argv[1].split(",") if len(sys.argv) > 1 else ["ljos", *apps]
cmd = {n: ([LJOS, "run", LJOS_MAIN, "--size", f"{W}x{H}"] if n == "ljos" else apps[n]["command"])
       for n in names}

subprocess.run([SANDBOX, "exec", "true"], check=True, stdout=subprocess.DEVNULL)
senv = dict(l.split("=", 1) for l in subprocess.run([SANDBOX, "env"], check=True, capture_output=True,
                                                     text=True).stdout.splitlines() if "=" in l)
app_env = dict(os.environ)
for k in ["WAYLAND_DISPLAY", "DBUS_SESSION_BUS_ADDRESS", "XDG_CONFIG_HOME", "XDG_DATA_HOME",
          "XDG_STATE_HOME", "LJOS_SCREEN_READER"]:
    if k in senv:
        app_env[k] = senv[k]
app_env.pop("DISPLAY", None)  # as the measurements ran them: Wayland clients
tool_env = dict(os.environ, WAYLAND_DISPLAY=senv["WAYLAND_DISPLAY"], SWAYSOCK=senv["SWAYSOCK"])


def sway(*args):
    return subprocess.run(["swaymsg", *args], env=tool_env, capture_output=True, text=True).stdout


def views():
    tree = json.loads(sway("-t", "get_tree", "-r") or "{}")
    found = []

    def walk(n):
        if n.get("type") in ("con", "floating_con") and n.get("pid") and n.get("visible"):
            found.append(n)
        for k in ("nodes", "floating_nodes"):
            for c in n.get(k, []):
                walk(c)
    walk(tree)
    return found


def grab(rect):
    x, y, w, h = rect
    return subprocess.run(["grim", "-l", "9", "-g", f"{x},{y} {w}x{h}", "-"], env=tool_env,
                          capture_output=True).stdout


def still(rect, quiet=1.5, limit=25.0):
    """Waits until the window's picture stays the same for `quiet` seconds."""
    t0 = time.monotonic()
    last, since = None, time.monotonic()
    while time.monotonic() - t0 < limit:
        h = hashlib.sha1(grab(rect)).hexdigest()
        if h != last:
            last, since = h, time.monotonic()
        elif time.monotonic() - since >= quiet:
            return True
        time.sleep(0.2)
    return False


# One virtual pointer for the whole run, made before any app starts, so every app binds it.
outputs = json.loads(sway("-t", "get_outputs", "-r") or "[]")
SW, SH = outputs[0]["rect"]["width"], outputs[0]["rect"]["height"]
pointer = subprocess.Popen([sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), "pointer.py"),
                            str(SW), str(SH)], env=dict(tool_env, XDG_RUNTIME_DIR=senv.get("XDG_RUNTIME_DIR", "")),
                           stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
assert pointer.stdout.readline().strip() == "ok", "pointer.py did not start"


def point(word, x, y):
    pointer.stdin.write(f"{word} {x} {y}\n")
    pointer.stdin.flush()
    pointer.stdout.readline()


def luminance(rect):
    """The window's mean grey level, 0–255, from a PPM capture (every 7th pixel)."""
    x, y, w, h = rect
    ppm = subprocess.run(["grim", "-t", "ppm", "-g", f"{x},{y} {w}x{h}", "-"], env=tool_env,
                         capture_output=True).stdout
    # Header: P6\n<w> <h>\n255\n
    parts = ppm.split(b"\n", 3)
    px = parts[3]
    step = 3 * 7
    n = len(px) // step
    return sum(px[i * step] + px[i * step + 1] + px[i * step + 2] for i in range(n)) / (3 * n) if n else 0


# Where an entry's settings dialog has its Close button, when not at the session's point
# (SPEC §9 step 15): a click there would miss it.
CLOSE = {"slint": (0.6094, 0.6800)}


def click(rect, fx, fy):
    point("click", rect[0] + round(fx * W), rect[1] + round(fy * H))
    time.sleep(0.3)


def save(name, shot, rect):
    os.makedirs(os.path.join(OUT, name), exist_ok=True)
    path = os.path.join(OUT, name, shot + ".png")
    open(path, "wb").write(grab(rect))
    print(f"  {path} ({os.path.getsize(path) // 1024} KB)", flush=True)


def one(name):
    if views():
        sys.exit("native.py: the sandbox already shows a window")
    print(f"== {name}", flush=True)
    p = subprocess.Popen(cmd[name], env=app_env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                         start_new_session=True)
    try:
        t0 = time.monotonic()
        while not views():
            if time.monotonic() - t0 > 30 or p.poll() is not None:
                print(f"  no window (exit {p.poll()})")
                return False
            time.sleep(0.05)
        con = views()[0]
        sway(f"[con_id={con['id']}]", "floating", "enable")
        sway(f"[con_id={con['id']}]", "resize", "set", str(W), str(H))
        sway(f"[con_id={con['id']}]", "move", "position", "0", "0")
        time.sleep(0.5)
        r = views()[0]["rect"]
        rect = (r["x"], r["y"], W, H)
        if (r["width"], r["height"]) != (W, H):
            print(f"  window is {r['width']}x{r['height']}, not {W}x{H}")
        still(rect, quiet=2.0)
        # An entry that follows the system's theme may start dark (the sandbox says nothing);
        # its theme toggle brings it to light first.
        if luminance(rect) < 110:
            print("  starts dark: toggling to light first", flush=True)
            click(rect, 0.9703, 0.0350)
            still(rect)
            point("move", SW - 5, SH - 5)
            still(rect)
        click(rect, 0.3594, 0.1500)
        still(rect)
        save(name, "light", rect)
        click(rect, 0.0859, 0.9550)
        still(rect)
        save(name, "settings-light", rect)
        click(rect, *CLOSE.get(name, (0.6406, 0.6850)))
        still(rect)
        click(rect, 0.9703, 0.0350)
        still(rect)
        save(name, "dark", rect)
        if luminance(rect) >= 110:
            print("  dark.png is not dark", flush=True)
            return False
        return True
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
            p.wait()
        t0 = time.monotonic()
        while views() and time.monotonic() - t0 < 10:
            time.sleep(0.05)
        # Park the pointer off the window, so the next app starts with no hover.
        point("move", SW - 5, SH - 5)


failed = [n for n in names if not one(n)]
if failed:
    sys.exit(f"native.py: no pictures of {', '.join(failed)}")
