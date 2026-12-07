#!/bin/bash
# Screenshot tour of every page and sheet on a virtual display. Used by .github/workflows/shots.yml
# (needs xvfb, xdotool, scrot). Usage: scripts/ci-shots.sh BINARY OUTDIR
set -u
BIN=$(realpath "$1"); OUT=$(realpath -m "$2"); mkdir -p "$OUT"
export DISPLAY=:96
Xvfb :96 -screen 0 1024x700x24 >/dev/null 2>&1 &
XV=$!; sleep 2
D=$(mktemp -d); K="$BIN --data-dir $D"
$K account add-offline Steve >/dev/null 2>&1
$K create "Old school" --mc 1.8.9 >/dev/null 2>&1
$K create "Survival" --mc 1.21.1 >/dev/null 2>&1
# seed data so worlds, mods, logs and screenshots show real rows
IDIR=$(dirname "$(grep -rl '"Old school"' "$D" --include='*.json' 2>/dev/null | head -1)")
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
cd "$D"; "$BIN" --data-dir "$D" >"$OUT/app.log" 2>&1 &
APP=$!; sleep 4
W=$(xdotool search --name kokomc | tail -1); xdotool windowfocus "$W" 2>/dev/null
click() { xdotool mousemove "$1" "$2" mousedown 1 mouseup 1; sleep 1.2; }
shot() { scrot -o "$OUT/$1.png"; }
shot 01-instances
xdotool mousemove 719 14; sleep 0.8; shot 01b-hover-close
xdotool mousemove 575 14; sleep 0.8; shot 01c-hover-min
xdotool mousemove 400 14 mousedown 1; sleep 0.3; xdotool mousemove 520 120 mouseup 1; sleep 1; shot 01d-after-titlebar-drag
n=1
for y in 140 178 216 254 292 330 368; do n=$((n+1)); click 60 "$y"; shot "0$n-page-$y"; done
click 60 102
xdotool key ctrl+4; sleep 1.2; shot 09-ctrl4-bedrock; xdotool key ctrl+7; sleep 1.2; shot 09b-ctrl7-settings; xdotool key ctrl+1; sleep 1
xdotool key ctrl+n; sleep 1.2; shot 10-new-instance; xdotool type --delay 40 "abc"; xdotool key Escape; sleep 1.2; shot 10b-escape-from-field
xdotool key ctrl+k; sleep 1.2; shot 11-palette; xdotool type --delay 40 "set"; sleep 0.8; shot 11b-palette-typed; xdotool key Escape; sleep 1.2; shot 11c-palette-closed
xdotool key ctrl+n; sleep 1.2; shot 10c-sheet-loaders; click 580 388; shot 10d-liteloader-click; xdotool key Escape; sleep 1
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
echo "idle RSS kB: $(grep VmRSS /proc/$APP/status)" >"$OUT/rss.txt"
kill "$APP" 2>/dev/null; kill "$XV" 2>/dev/null
ls "$OUT"
