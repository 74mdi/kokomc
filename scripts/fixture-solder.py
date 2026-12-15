#!/usr/bin/env python3
"""A Solder stand-in for the one branch no public pack can reach: a build that ships its Forge jar.

Every pack Technic's own Solder serves leaves the `forge` field empty and carries the loader as a
file instead. `forge_from_files` reads the version out of that file's name, and if it gets it wrong
the instance is made with the wrong loader, or vanilla, and the pack will not start. There is no
public pack to try it against, so this serves one.

Usage:
    python3 scripts/fixture-solder.py [port]      # prints the base URL, then serves until killed

    kokomc --data-dir /tmp/fixture import technic:fixture --solder http://127.0.0.1:PORT/api

Two packs are served, because the point is that the two branches differ:

  fixture        1.12.2, no `forge` field, and the Forge universal jar in its file list with
                 14.23.5.2860 in the name. The instance must come out Forge 14.23.5.2860, taken
                 from that file, with no "names no Forge version" warning.
  fixture-nojar  1.12.2, no `forge` field and no Forge jar at all. The instance falls back to the
                 newest Forge for 1.12.2 and its notes say so. If both packs produced the same
                 loader, the first result would prove nothing.
"""

import hashlib
import http.server
import json
import sys

MOD_BYTES = b"fixture mod, not a real jar\n"
FORGE_BYTES = b"fixture forge universal, not a real jar\n"


def md5(b):
    return hashlib.md5(b).hexdigest()


def file_entry(name, version, path, body, port):
    return {
        "name": name,
        "version": version,
        "url": f"http://127.0.0.1:{port}/files/{path}",
        "md5": md5(body),
        "filesize": len(body),
    }


class Handler(http.server.BaseHTTPRequestHandler):
    port = 0

    def log_message(self, fmt, *args):
        sys.stderr.write("fixture-solder: " + (fmt % args) + "\n")

    def send_json(self, obj):
        body = json.dumps(obj).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def send_bytes(self, body):
        self.send_response(200)
        self.send_header("Content-Type", "application/octet-stream")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        p = self.path.split("?")[0]
        if p == "/api/modpack":
            return self.send_json(
                {"modpacks": {"fixture": "Fixture Pack", "fixture-nojar": "Fixture Pack, no jar"}}
            )
        if p == "/api/modpack/fixture":
            return self.send_json(
                {
                    "name": "fixture",
                    "display_name": "Fixture Pack",
                    "recommended": "1.0.0",
                    "latest": "1.0.0",
                    "builds": ["1.0.0"],
                }
            )
        if p == "/api/modpack/fixture/1.0.0":
            # No "forge" key at all: the loader travels as a file, which is the branch under test.
            return self.send_json(
                {
                    "minecraft": "1.12.2",
                    "mods": [
                        file_entry(
                            "forge-1.12.2-14.23.5.2860-universal",
                            "14.23.5.2860",
                            "forge.jar",
                            FORGE_BYTES,
                            self.port,
                        ),
                        file_entry("Fixture Mod", "1.0", "mod.jar", MOD_BYTES, self.port),
                    ],
                }
            )
        if p == "/api/modpack/fixture-nojar":
            return self.send_json(
                {
                    "name": "fixture-nojar",
                    "display_name": "Fixture Pack, no jar",
                    "recommended": "1.0.0",
                    "latest": "1.0.0",
                    "builds": ["1.0.0"],
                }
            )
        if p == "/api/modpack/fixture-nojar/1.0.0":
            return self.send_json(
                {
                    "minecraft": "1.12.2",
                    "mods": [
                        file_entry("Fixture Mod", "1.0", "mod.jar", MOD_BYTES, self.port),
                    ],
                }
            )
        if p == "/files/mod.jar":
            return self.send_bytes(MOD_BYTES)
        if p == "/files/forge.jar":
            return self.send_bytes(FORGE_BYTES)
        self.send_error(404)


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8731
    Handler.port = port
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", port), Handler)
    print(f"http://127.0.0.1:{port}/api", flush=True)
    srv.serve_forever()


if __name__ == "__main__":
    main()
