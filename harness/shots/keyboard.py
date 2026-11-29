#!/usr/bin/env python3
"""Keys on a Wayland seat through one virtual keyboard (zwp_virtual_keyboard_v1).

wtype makes a new virtual keyboard per call, with a keymap of its own that puts each key it
types on an arbitrary keycode. Toolkits that read shortcuts from the keycode (Flutter's GTK
embedder) or that drop the first key after a keymap change (WebKitGTK) then miss keys: Ctrl+A
selects nothing and a query typed after it runs on from the last one. This client holds one
keyboard for the whole run with the US layout's real keymap (xkbcli compile-keymap) and sends
evdev keycodes, as a hardware keyboard does, so every client sees the same keys throughout.

    keyboard.py      then lines on stdin:
      key NAME         press and release a key: a keysym name (Return, BackSpace, Down, a),
                       with modifiers before it joined by "+" (ctrl+a)
      type DELAY TEXT  type ASCII text, one key every DELAY ms, with Shift where it needs it
    It answers each line with "ok" once done, and holds the keyboard until stdin ends.
    (WAYLAND_DISPLAY and XDG_RUNTIME_DIR name the compositor)
"""
import os, socket, struct, subprocess, sys, tempfile, time

DISPLAY, REGISTRY, SYNC, SEAT, MANAGER, KEYBOARD = 1, 2, 3, 4, 5, 6

# evdev codes (linux/input-event-codes.h) of the US layout's keys.
ROWS = {2: "1234567890-=", 16: "qwertyuiop[]", 30: "asdfghjkl;'`", 43: "\\zxcvbnm,./"}
SHIFTED = {2: "!@#$%^&*()_+", 16: "QWERTYUIOP{}", 30: 'ASDFGHJKL:"~', 43: "|ZXCVBNM<>?"}
CHARS = {" ": (57, False), "\n": (28, False), "\t": (15, False)}
for start, row in ROWS.items():
    for i, c in enumerate(row):
        CHARS[c] = (start + i, False)
for start, row in SHIFTED.items():
    for i, c in enumerate(row):
        CHARS[c] = (start + i, True)
NAMED = {"Escape": 1, "BackSpace": 14, "Tab": 15, "Return": 28, "space": 57, "Home": 102, "Up": 103,
         "Page_Up": 104, "Left": 105, "Right": 106, "End": 107, "Down": 108, "Page_Down": 109,
         "Delete": 111, "Control_L": 29, "Shift_L": 42, "Alt_L": 56}
# The modifier's own key and its bit in the keymap's modifier mask (Shift, Control, Mod1).
MODS = {"shift": (42, 1), "ctrl": (29, 4), "alt": (56, 8)}


def string(text):
    data = text.encode() + b"\0"
    return struct.pack("=I", len(data)) + data + b"\0" * (-len(data) % 4)


def request(sock, obj, opcode, body=b"", fds=()):
    msg = struct.pack("=II", obj, (8 + len(body)) << 16 | opcode) + body
    if fds:
        socket.send_fds(sock, [msg], list(fds))
    else:
        sock.sendall(msg)


def main():
    keymap = subprocess.run(["xkbcli", "compile-keymap", "--layout", "us"], check=True,
                            capture_output=True).stdout + b"\0"
    name = os.environ["WAYLAND_DISPLAY"]
    if not name.startswith("/"):
        name = os.path.join(os.environ["XDG_RUNTIME_DIR"], name)
    sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    sock.connect(name)

    def roundtrip():
        request(sock, DISPLAY, 0, struct.pack("=I", SYNC))
        buf = b""
        while True:
            data = sock.recv(65536)
            if not data:
                sys.exit("keyboard.py: the compositor closed the connection")
            buf += data
            while len(buf) >= 8:
                obj, word = struct.unpack_from("=II", buf)
                size = word >> 16
                if len(buf) < size:
                    break
                body, buf = buf[8:size], buf[size:]
                if obj == REGISTRY and word & 0xFFFF == 0:
                    (gname,) = struct.unpack_from("=I", body)
                    (n,) = struct.unpack_from("=I", body, 4)
                    globals_.setdefault(body[8:8 + n - 1].decode(), gname)
                elif obj == SYNC:
                    return
                elif obj == DISPLAY and word & 0xFFFF == 0:
                    sys.exit("keyboard.py: the compositor refused a request")

    globals_ = {}
    request(sock, DISPLAY, 1, struct.pack("=I", REGISTRY))
    roundtrip()
    for interface, new_id in (("wl_seat", SEAT), ("zwp_virtual_keyboard_manager_v1", MANAGER)):
        if interface not in globals_:
            sys.exit(f"keyboard.py: the compositor offers no {interface}")
        request(sock, REGISTRY, 0, struct.pack("=I", globals_[interface]) + string(interface)
                + struct.pack("=II", 1, new_id))
    request(sock, MANAGER, 0, struct.pack("=II", SEAT, KEYBOARD))  # create_virtual_keyboard
    with tempfile.TemporaryFile(dir=os.environ.get("TMPDIR")) as f:
        f.write(keymap)
        f.flush()
        request(sock, KEYBOARD, 0, struct.pack("=II", 1, len(keymap)), fds=[f.fileno()])  # keymap, xkb v1
        roundtrip()
    # The seat gains a keyboard now; give its clients a moment to bind theirs.
    time.sleep(0.3)
    ms = lambda: int(time.monotonic() * 1000) & 0xFFFFFFFF

    def press(code, down):
        request(sock, KEYBOARD, 1, struct.pack("=III", ms(), code, 1 if down else 0))

    def mods(mask):
        request(sock, KEYBOARD, 2, struct.pack("=IIII", mask, 0, 0, 0))

    def chord(code, held):
        # The modifier's own key goes down too, as a hand presses it: some toolkits (Slint's
        # winit backend) read modifiers from key events, not from the modifiers state alone.
        mask = 0
        for m in held:
            press(MODS[m][0], True)
            mask |= MODS[m][1]
            mods(mask)
            time.sleep(0.02)
        press(code, True)
        time.sleep(0.03)
        press(code, False)
        for m in reversed(held):
            time.sleep(0.02)
            press(MODS[m][0], False)
            mask &= ~MODS[m][1]
            mods(mask)
        roundtrip()

    print("ok", flush=True)
    for line in sys.stdin:
        word, _, rest = line.rstrip("\n").partition(" ")
        if word == "key":
            *held, k = rest.split("+")
            held = [m.lower() for m in held]
            code = NAMED.get(k) or CHARS[k.lower() if len(k) == 1 else k][0]
            chord(code, held)
        elif word == "type":
            delay, _, text = rest.partition(" ")
            for c in text:
                if c not in CHARS:
                    sys.exit(f"keyboard.py: no US key types {c!r}")
                code, shift = CHARS[c]
                chord(code, ["shift"] if shift else [])
                time.sleep(int(delay) / 1000)
        else:
            sys.exit(f"keyboard.py: no command {word!r}")
        print("ok", flush=True)
    request(sock, KEYBOARD, 3)  # destroy
    roundtrip()
    sock.close()


if __name__ == "__main__":
    main()
