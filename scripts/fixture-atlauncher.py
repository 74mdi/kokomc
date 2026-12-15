#!/usr/bin/env python3
"""An ATLauncher stand-in for the branch no public pack was found to reach: a client-side extract.

An ATL pack's Configs.json lists files, and an entry of type "extract" is a zip that must be
unpacked where the entry says rather than dropped in mods/ as a jar the game would try to load.
SkyFactory4, the pack used for the live test, has only server-only extract entries, so the client
path was unit-tested and never run. This serves it.

Usage:
    python3 scripts/fixture-atlauncher.py [port]   # prints the two base URLs, then serves

    kokomc --data-dir /tmp/atlfix import atl:FixturePack \
        --atl-api http://127.0.0.1:PORT/v1 --atl-cdn http://127.0.0.1:PORT/containers/atl

The pack has three files: a client-side extract zip whose two files must land under
config/fixture/, a mod that must land in mods/, and a server-only file that must be reported and
not written. The instance that comes out should say so.

The entries are "direct" (a whole URL) rather than "server" (a path relative to the CDN), so the
fixture does not depend on the CDN base being reachable at all.
"""

import hashlib
import http.server
import io
import json
import sys
import zipfile

MOD_BYTES = b"fixture mod, not a real jar\n"
SERVER_BYTES = b"fixture server file, must not be installed\n"


def extract_zip():
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w") as z:
        z.writestr("fixture/one.cfg", "one\n")
        z.writestr("fixture/two.cfg", "two\n")
    return buf.getvalue()


EXTRACT_BYTES = extract_zip()


def md5(b):
    return hashlib.md5(b).hexdigest()


class Handler(http.server.BaseHTTPRequestHandler):
    port = 0

    def log_message(self, fmt, *args):
        sys.stderr.write("fixture-atl: " + (fmt % args) + "\n")

    def send_body(self, body, ctype="application/octet-stream"):
        self.send_response(200)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def send_json(self, obj):
        self.send_body(json.dumps(obj).encode(), "application/json")

    def do_GET(self):
        p = self.path.split("?")[0]
        if p == "/v1/pack/FixturePack":
            return self.send_json(
                {
                    "error": False,
                    "code": 200,
                    "message": None,
                    "data": {
                        "name": "Fixture Pack",
                        "safeName": "FixturePack",
                        "type": "public",
                        "versions": [
                            {"version": "1.0.0", "minecraft": "1.12.2", "published": 1700000000}
                        ],
                    },
                }
            )
        if p == "/containers/atl/packs/FixturePack/versions/1.0.0/Configs.json":
            base = f"http://127.0.0.1:{self.port}/containers/atl/packs/FixturePack/files/1.0.0"
            return self.send_json(
                {
                    "version": "1.0.0",
                    "minecraft": "1.12.2",
                    "loader": {"type": "forge", "metadata": {"minecraft": "1.12.2", "version": "14.23.5.2860"}},
                    "mods": [
                        {
                            "name": "Fixture Configs",
                            "version": "1.0.0",
                            "url": f"{base}/configs.zip",
                            "file": "configs.zip",
                            "download": "direct",
                            "md5": md5(EXTRACT_BYTES),
                            "filesize": len(EXTRACT_BYTES),
                            "type": "extract",
                            "extractFolder": "config",
                            "client": True,
                            "library": False,
                        },
                        {
                            "name": "Fixture Mod",
                            "version": "1.0",
                            "url": f"{base}/mod.jar",
                            "file": "mod.jar",
                            "download": "direct",
                            "md5": md5(MOD_BYTES),
                            "filesize": len(MOD_BYTES),
                            "type": "mods",
                            "client": True,
                            "library": False,
                        },
                        {
                            "name": "Server Only File",
                            "version": "1.0",
                            "url": f"{base}/server.jar",
                            "file": "server.jar",
                            "download": "direct",
                            "md5": md5(SERVER_BYTES),
                            "filesize": len(SERVER_BYTES),
                            "type": "mods",
                            "client": False,
                            "library": False,
                        },
                    ],
                }
            )
        if p.endswith("/configs.zip"):
            return self.send_body(EXTRACT_BYTES)
        if p.endswith("/mod.jar"):
            return self.send_body(MOD_BYTES)
        if p.endswith("/server.jar"):
            return self.send_body(SERVER_BYTES)
        self.send_error(404)


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8732
    Handler.port = port
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", port), Handler)
    print(f"http://127.0.0.1:{port}/v1", flush=True)
    print(f"http://127.0.0.1:{port}/containers/atl", flush=True)
    srv.serve_forever()


if __name__ == "__main__":
    main()
