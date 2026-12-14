#!/bin/bash
# The launch path, end to end, without starting the game.
#
# `kokomc launch NAME --print-command` does everything a real launch does - resolve the version, fetch
# what is missing, pick a JRE, build the command line, the environment and the warnings - and stops
# before starting the process. That is the part that breaks when a version manifest, an asset index or
# a Java requirement changes, and until now nothing ran it: the GUI tour photographs pages, and the
# unit tests never resolve a real version.
#
# It costs the whole game (about 900 MB of assets for 1.21.1) and a JRE, so it runs on a schedule and
# on demand rather than on every push. Usage: scripts/launch-e2e.sh BINARY DATADIR
set -u
BIN=$(realpath "$1"); D=$(realpath -m "$2")
rm -rf "$D"; mkdir -p "$D"
K="$BIN --data-dir $D"
$K account add-offline Steve >/dev/null 2>&1 || { echo "launch-e2e: could not add an offline account"; exit 2; }
$K create Real --mc 1.21.1 >/dev/null 2>&1 || { echo "launch-e2e: could not create an instance"; exit 2; }
echo "launch-e2e: resolving 1.21.1 and building the command line (this downloads the game)"
if ! $K launch Real --print-command --json >"$D/plan.json" 2>"$D/plan.err"; then
  echo "launch-e2e: the launch plan failed:"
  tail -20 "$D/plan.err"
  exit 1
fi
python3 - "$D/plan.json" <<'PY'
import json, os, sys

plan = json.load(open(sys.argv[1]))
checks = []

def check(name, ok, detail=""):
    checks.append((name, ok, detail))

args = plan.get("args") or []
cmd = plan.get("command") or ""
prog = plan.get("program") or ""
java = plan.get("java") or ""
cwd = plan.get("cwd") or ""
env = plan.get("env") or {}

check("a command line was built", bool(cmd), cmd[:80])
check("the program is java and it exists", bool(prog) and os.path.isfile(prog), prog)
check("a JRE was resolved", bool(java) and os.path.isfile(java), java)
check("memory is on the command line", any(a.startswith("-Xmx") for a in args))
check("the main class is there", "net.minecraft.client.main.Main" in args)
check("the version is passed", "--version" in args and "1.21.1" in args)
check("assets are passed", "--assetIndex" in args and "--assetsDir" in args)
check("the classpath is not empty", any(a == "-cp" or a == "-classpath" for a in args))
check("the working folder exists", bool(cwd) and os.path.isdir(cwd), cwd)
check("an environment is returned", isinstance(env, dict) and len(env) > 0, str(list(env)[:4]))
check("warnings are a list", isinstance(plan.get("warnings"), list))
check("the access token is not printed", "<token>" in args or "token" not in cmd.lower(),
      "token redacted" if "<token>" in args else cmd[:60])

bad = [c for c in checks if not c[1]]
for name, ok, detail in checks:
    print(f"launch-e2e: {'ok  ' if ok else 'FAIL'} {name}{(': ' + detail) if detail else ''}")
if bad:
    print(f"launch-e2e: {len(bad)} of {len(checks)} checks failed")
    sys.exit(1)
print(f"launch-e2e: all {len(checks)} checks passed")
PY
