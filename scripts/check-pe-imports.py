#!/usr/bin/env python3
"""Fail if a Windows exe depends on the Visual C++ runtime DLLs.

Usage: check-pe-imports.py kokomc.exe

Import tables store DLL names as plain ASCII, so a byte scan finds every DLL the exe
can load (normal and delay-loaded imports). The C runtime must be linked in statically
(.cargo/config.toml, crt-static); a runtime DLL here means the exe fails to start on a
machine without the Visual C++ Redistributable.
"""
import re
import sys

FORBIDDEN = re.compile(
    r"^(vcruntime|msvcp|msvcr|concrt|vcomp|vccorlib|ucrtbase|api-ms-win-crt-)", re.I
)


def dlls(data: bytes) -> list[str]:
    found = {m.decode("ascii").lower() for m in re.findall(rb"[A-Za-z0-9_.\-]{2,64}\.dll", data, re.I)}
    return sorted(found)


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    with open(sys.argv[1], "rb") as f:
        data = f.read()
    if data[:2] != b"MZ":
        print("not a PE file")
        return 2
    names = dlls(data)
    print(f"{len(names)} DLL names in {sys.argv[1]}:")
    for n in names:
        print("  " + n)
    bad = [n for n in names if FORBIDDEN.match(n)]
    if not names:
        print("no DLL names found: the scan is broken")
        return 2
    if bad:
        print("FAIL: depends on the C runtime DLLs: " + ", ".join(bad))
        return 1
    print("ok: no Visual C++ runtime or UCRT DLL dependency")
    return 0


if __name__ == "__main__":
    sys.exit(main())
