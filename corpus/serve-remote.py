#!/usr/bin/env python3
"""Serves a store's remote/ images on http://localhost:8737/remote/, the only network a run uses.

  serve-remote.py <store> [--port 8737]

The corpus's HTML mail points its remote images at this address, so "Load
images" fetches real bytes during an off-screen run. It listens on the
loopback interface only, logs each request to stderr (a run's log then shows
whether an entry fetched images it should have blocked), and sends no
caching headers, so every Load images is a real fetch.
"""
import argparse
import functools
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path


class Handler(SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        # Web entries draw the images in a sandboxed frame; a canvas entry may fetch them.
        self.send_header("Access-Control-Allow-Origin", "*")
        super().end_headers()

    def do_GET(self):
        if not self.path.startswith("/remote/"):
            self.send_error(404)
            return
        super().do_GET()


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("store")
    ap.add_argument("--port", type=int, default=8737)
    args = ap.parse_args()
    root = Path(args.store).resolve()
    if not (root / "remote").is_dir():
        ap.error(f"{root} has no remote/ directory; is it a store generate.py wrote?")
    server = ThreadingHTTPServer(("127.0.0.1", args.port), functools.partial(Handler, directory=str(root)))
    print(f"serving {root / 'remote'} on http://localhost:{args.port}/remote/", flush=True)
    server.serve_forever()


if __name__ == "__main__":
    main()
