#!/bin/bash
# Screenshot tour of every page and sheet on a virtual display. Used by .github/workflows/shots.yml
# (needs xvfb, xdotool, scrot). Usage: scripts/ci-shots.sh BINARY OUTDIR
set -u
# A full disk turns a screenshot into a zero-byte file, which reads like a crash.
if ! bash "$(dirname "$0")/preflight.sh"; then echo "ci-shots: not enough disk space"; exit 2; fi
BIN=$(realpath "$1"); OUT=$(realpath -m "$2"); mkdir -p "$OUT"
export DISPLAY=:96
Xvfb :96 -screen 0 1024x700x24 >/dev/null 2>&1 &
XV=$!; sleep 2
# A window manager is needed for the window-chrome shots at the end (title-bar drag and
# edge resize are handed to the OS; without a WM they are no-ops).
WM=
if command -v xfwm4 >/dev/null 2>&1; then xfwm4 >/dev/null 2>&1 & WM=$!; sleep 3; fi
# A fixed data dir, not mktemp: the about page prints the data dir, so a random path made
# that screen differ on every run and the screenshot guard failed on a render that had not
# changed at all. Removed first so a rerun starts from the same empty state.
D=/tmp/kokomc-shots-data; rm -rf "$D"; mkdir -p "$D"; K="$BIN --data-dir $D"
$K account add-offline Steve >/dev/null 2>&1
$K create "Old school" --mc 1.8.9 >/dev/null 2>&1
$K create "Survival" --mc 1.21.1 >/dev/null 2>&1
# seed data so worlds, mods, logs and screenshots show real rows
IDIR=$(dirname "$(grep -rl 'Old school' "$D/instances" 2>/dev/null | head -1)")
if [ -d "$IDIR" ]; then
  G="$IDIR/minecraft"; mkdir -p "$G/saves/Survival Island" "$G/saves/Hardcore Run" "$G/mods" "$G/logs" "$G/screenshots"
  head -c 40000 /dev/urandom >"$G/saves/Survival Island/level.dat"; head -c 9000 /dev/urandom >"$G/saves/Hardcore Run/level.dat"
  printf 'x' >/dev/null
  python3 - "$G" <<'PY'
import sys, zipfile
g = sys.argv[1]
for n, t in (("demo-mod-1.0.jar", "Demo Mod"), ("other-lib-2.3.jar", "Other Lib")):
    with zipfile.ZipFile(f"{g}/mods/{n}", "w") as z:
        z.writestr("fabric.mod.json", '{"schemaVersion":1,"id":"%s","name":"%s","version":"1.0"}' % (n.split("-")[0], t))
PY
  printf '[12:00:01] [main/INFO]: Setting user: Steve\n[12:00:03] [main/INFO]: Loaded 2 mods\n[12:00:09] [main/WARN]: Something odd happened\n' >"$G/logs/latest.log"
fi
# seed a bedrock instance so its tabs show real rows
$K create "Pocket" --bedrock >/dev/null 2>&1
$K bedrock-options "Pocket" --set gfx_fancyskies=0 >/dev/null 2>&1
BDIR=$(dirname "$(grep -rl 'Pocket' "$D/instances" 2>/dev/null | head -1)")
if [ -d "$BDIR" ]; then
  B="$BDIR/minecraft/games/com.mojang"; mkdir -p "$B/minecraftWorlds/MyWorld/db" "$B/minecraftWorlds/MyWorld2/db" "$B/resource_packs/TestPack"
  head -c 9000 /dev/urandom >"$B/minecraftWorlds/MyWorld/level.dat"; printf 'My World' >"$B/minecraftWorlds/MyWorld/levelname.txt"
  head -c 9000 /dev/urandom >"$B/minecraftWorlds/MyWorld2/level.dat"; printf 'My World copy' >"$B/minecraftWorlds/MyWorld2/levelname.txt"
  printf '%s' '{"format_version":2,"header":{"name":"Test Pack","uuid":"11111111-2222-3333-4444-555555555555","version":[1,2,0]},"modules":[{"type":"resources","uuid":"aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee","version":[1,2,0]}]}' >"$B/resource_packs/TestPack/manifest.json"
fi
cd "$D"; "$BIN" --data-dir "$D" >"$OUT/app.log" 2>&1 &
APP=$!; sleep 4
W=$(xdotool search --name kokomc | tail -1); xdotool windowfocus "$W" 2>/dev/null
click() { xdotool mousemove "$1" "$2" mousedown 1 mouseup 1; sleep 1.2; }
shot() { scrot -o "$OUT/$1.png"; }
shot 01-instances
xdotool mousemove 945 14; sleep 0.8; shot 01b-hover-close
xdotool mousemove 823 14; sleep 0.8; shot 01c-hover-min
n=1
for y in 140 178 216 254 292 330 368; do n=$((n+1)); click 60 "$y"; shot "0$n-page-$y"; done
click 60 102
xdotool key ctrl+4; sleep 1.2; shot 09-ctrl4-bedrock; xdotool key ctrl+7; sleep 1.2; shot 09b-ctrl7-settings; xdotool key ctrl+1; sleep 1
xdotool key ctrl+n; sleep 1.2; shot 10-new-instance; xdotool type --delay 40 "abc"; xdotool key Escape; sleep 1.2; shot 10b-escape-from-field
xdotool key ctrl+k; sleep 1.2; shot 11-palette; xdotool type --delay 40 "set"; sleep 0.8; shot 11b-palette-typed; xdotool key Escape; sleep 1.2; shot 11c-palette-closed
xdotool key ctrl+n; sleep 1.2; shot 10c-sheet-loaders; click 580 388; shot 10d-liteloader-click
click 727 388; shot 10e-bedrock-loader; xdotool key Escape; sleep 1
click 300 130; shot 12-instance-overview
for x in 320 384 448 508 248; do click "$x" 125; shot "13-tab-$x"; done
click 320 125; shot 14-mods-tab
click 540 236; sleep 1; shot 16a-save-loadout-empty
click 672 236; sleep 1; shot 16b-apply-loadout-empty
click 270 196; sleep 2; shot 15-get-mods-sheet
xdotool type --delay 40 "sodium"; xdotool key Return; sleep 6; shot 15b-get-mods-results
xdotool key Escape; sleep 1; shot 15c-get-mods-closed
click 384 125; shot 17-worlds-with-data
click 448 125; shot 17b-logs-with-data
click 508 125; shot 17c-shots
# bedrock instance detail: every tab with the seeded data
click 236 70; sleep 1.5
click 760 130; sleep 2; shot 18-bedrock-overview
click 327 140; shot 18b-bedrock-worlds
click 450 140; shot 18c-bedrock-packs
click 525 140; shot 18d-bedrock-options
click 590 140; shot 18e-bedrock-pads
click 240 140
# window chrome: the OS runs these, so they only do something with a window manager
if [ -n "$WM" ]; then
  # settle-press first: the first synthetic press after a jumped mousemove can land at the old spot
  xdotool mousemove 977 320; sleep 0.3; xdotool mousedown 1; sleep 0.15; xdotool mouseup 1; sleep 0.4
  xdotool mousedown 1; sleep 0.3; xdotool mousemove 850 320; sleep 0.5; xdotool mouseup 1; sleep 1; shot 19-after-edge-resize
  xdotool mousemove 400 14; sleep 0.3; xdotool mousedown 1; sleep 0.15; xdotool mouseup 1; sleep 0.4
  xdotool mousedown 1; sleep 0.3; xdotool mousemove 460 90; sleep 0.5; xdotool mouseup 1; sleep 1; shot 19b-after-titlebar-drag
fi
echo "idle RSS kB: $(grep VmRSS /proc/$APP/status)" >"$OUT/rss.txt"
kill "$APP" 2>/dev/null; [ -z "$WM" ] || kill "$WM" 2>/dev/null; kill "$XV" 2>/dev/null
ls "$OUT"
