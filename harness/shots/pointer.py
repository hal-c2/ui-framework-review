#!/usr/bin/env python3
"""Clicks on a Wayland seat through a virtual pointer (zwlr_virtual_pointer_v1).

A headless compositor's seat has no pointer, so its clients never bind one and a click the
compositor makes itself (swaymsg seat … cursor press) reaches no one. This client gives the
seat a pointer and clicks with it. It speaks the wire protocol with Python's standard library.

    pointer.py <screen width> <screen height>     then lines on stdin:
      click X Y        move there and click the left button
      move X Y         move there
    It answers each line with "ok" once done, and holds the pointer until stdin ends.
    (WAYLAND_DISPLAY and XDG_RUNTIME_DIR name the compositor)
"""
import os, socket, struct, sys, time

DISPLAY, REGISTRY, SYNC, SEAT, MANAGER, POINTER = 1, 2, 3, 4, 5, 6
BTN_LEFT = 0x110


def string(text):
    data = text.encode() + b"\0"
    return struct.pack("=I", len(data)) + data + b"\0" * (-len(data) % 4)


def request(sock, obj, opcode, body=b""):
    sock.sendall(struct.pack("=II", obj, (8 + len(body)) << 16 | opcode) + body)


def main():
    w, h = int(sys.argv[1]), int(sys.argv[2])
    name = os.environ["WAYLAND_DISPLAY"]
    if not name.startswith("/"):
        name = os.path.join(os.environ["XDG_RUNTIME_DIR"], name)
    sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    sock.connect(name)
    request(sock, DISPLAY, 1, struct.pack("=I", REGISTRY))
    request(sock, DISPLAY, 0, struct.pack("=I", SYNC))
    globals_, buf = {}, b""
    done = False
    while not done:
        data = sock.recv(65536)
        if not data:
            sys.exit("pointer.py: the compositor closed the connection")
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
                done = True
            elif obj == DISPLAY and word & 0xFFFF == 0:
                sys.exit("pointer.py: the compositor refused a request")
    for interface, new_id in (("wl_seat", SEAT), ("zwlr_virtual_pointer_manager_v1", MANAGER)):
        if interface not in globals_:
            sys.exit(f"pointer.py: the compositor offers no {interface}")
        request(sock, REGISTRY, 0, struct.pack("=I", globals_[interface]) + string(interface)
                + struct.pack("=II", 1, new_id))
    request(sock, MANAGER, 0, struct.pack("=II", SEAT, POINTER))  # create_virtual_pointer
    # The seat gains a pointer now; give its clients a moment to bind theirs.
    time.sleep(0.3)
    ms = lambda: int(time.monotonic() * 1000) & 0xFFFFFFFF
    print("ok", flush=True)
    for line in sys.stdin:
        word, x, y = line.split()
        request(sock, POINTER, 1, struct.pack("=IIIII", ms(), int(x), int(y), w, h))  # motion_absolute
        request(sock, POINTER, 4)  # frame
        if word == "tap":
            # As ljos bench clicks (crates/ljos_bench wayland.rs): 30 ms for the window to see the
            # pointer arrive, the press, 40 ms, the release, and nothing after, so a session's
            # pace can be kept (harness/shots/probe.py).
            time.sleep(0.03)
            request(sock, POINTER, 2, struct.pack("=III", ms(), BTN_LEFT, 1))
            request(sock, POINTER, 4)
            pressed = time.monotonic()
            time.sleep(0.04)
            request(sock, POINTER, 2, struct.pack("=III", ms(), BTN_LEFT, 0))
            request(sock, POINTER, 4)
            # The press's own time (CLOCK_MONOTONIC, the clock every process here shares), so a
            # caller logs when the click happened, not when it asked for it.
            print(f"ok {pressed}", flush=True)
            continue
        if word == "click":
            time.sleep(0.15)
            request(sock, POINTER, 2, struct.pack("=III", ms(), BTN_LEFT, 1))
            request(sock, POINTER, 4)
            time.sleep(0.08)
            request(sock, POINTER, 2, struct.pack("=III", ms(), BTN_LEFT, 0))
            request(sock, POINTER, 4)
        time.sleep(0.2)
        print("ok", flush=True)
    request(sock, POINTER, 5)  # destroy
    sock.close()


if __name__ == "__main__":
    main()
