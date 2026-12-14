#!/bin/bash
# Screenshot tour of every page and sheet on a virtual display. Used by .github/workflows/shots.yml
# (needs xvfb, xdotool, scrot). Usage: scripts/ci-shots.sh BINARY OUTDIR
set -u
# A full disk turns a screenshot into a zero-byte file, which reads like a crash.
if ! bash "$(dirname "$0")/preflight.sh"; then echo "ci-shots: not enough disk space"; exit 2; fi
BIN=$(realpath "$1"); OUT=$(realpath -m "$2"); mkdir -p "$OUT"
# The tour changes into the app's data dir later, so anything it runs by path has to be absolute.
REPO=$(cd "$(dirname "$0")/.." && pwd)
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
cd "$D"; KOKOMC_SHOT_STATE=1 "$BIN" --data-dir "$D" >"$OUT/app.log" 2>&1 &
APP=$!; sleep 4
W=$(xdotool search --name kokomc | tail -1); xdotool windowfocus "$W" 2>/dev/null
click() { xdotool mousemove "$1" "$2" mousedown 1 mouseup 1; sleep 1.2; }
shot() { scrot -o "$OUT/$1.png"; echo "SHOT $1 $(state_line)"; }
# A step that cannot say whether it landed is a check that cannot fail, so every step below
# declares the page (and sheet) it expects and the tour stops on the first one that does not
# match, naming the step and what the app actually reported. The app prints those lines only
# when KOKOMC_SHOT_STATE=1 (see docs/RUNBOOK.md).
state_line() { grep '^STATE' "$OUT/app.log" | tail -1; }
state_ok() { # state_ok PAGE [SHEET [INSTANCE [TAB]]]: true when the app's own report matches
  want_page=$1; want_sheet=${2:-}; want_inst=${3:-}; want_tab=${4:-}
  line=$(state_line)
  got_page=$(printf '%s' "$line" | sed -n 's/.*page=\([0-9]*\).*/\1/p')
  got_sheet=$(printf '%s' "$line" | sed -n 's/.*sheet=\([a-z]*\).*/\1/p')
  got_inst=$(printf '%s' "$line" | sed -n 's/.*instance=//p' | sed 's/ tab=[a-z]*$//')
  got_tab=$(printf '%s' "$line" | sed -n 's/.* tab=\([a-z]*\)$/\1/p')
  [ "$got_page" = "$want_page" ] || return 1
  [ -z "$want_sheet" ] || [ "$got_sheet" = "$want_sheet" ] || return 1
  [ -z "$want_inst" ] || [ "$got_inst" = "$want_inst" ] || return 1
  [ -z "$want_tab" ] || [ "$got_tab" = "$want_tab" ] || return 1
  return 0
}
STEPS=0; RETRIES=0
expect_state() { # expect_state STEP PAGE [SHEET [INSTANCE [TAB]]]
  STEPS=$((STEPS+1))
  if state_ok "$2" "${3:-}" "${4:-}" "${5:-}"; then return 0; fi
  line=$(state_line)
  echo "ci-shots: step $1 landed on $(printf '%s' "$line" | sed 's/^STATE //'), expected page=$2${3:+ sheet=$3}${4:+ instance=$4}${5:+ tab=$5}" >&2
  kill $APP $XV 2>/dev/null
  exit 4
}
# A click that does not register at all is a real thing on a virtual display and it is not the
# app misbehaving, so it is retried once - and only that. If the state changed to something else
# the click landed and went to the wrong place, which is a real fault and fails on the first try.
# Every retry is printed and counted, because a step that needs one every run is telling us about
# the app's focus handling, not about the runner, and the count is how that gets noticed.
clickto() { # clickto STEP X Y PAGE [SHEET [INSTANCE [TAB]]]
  before=$(state_line)
  click "$2" "$3"
  if ! state_ok "$4" "${5:-}" "${6:-}" "${7:-}" && [ "$(state_line)" = "$before" ]; then
    RETRIES=$((RETRIES+1))
    echo "ci-shots: step $1: the click at ($2,$3) did not register, retried once (retry $RETRIES)"
    click "$2" "$3"
  fi
  expect_state "$1" "$4" "${5:-}" "${6:-}" "${7:-}"
}
shot 01-instances
xdotool mousemove 945 14; sleep 0.8; shot 01b-hover-close
xdotool mousemove 823 14; sleep 0.8; shot 01c-hover-min
n=1
# rail order: instances 0, accounts 1, java 5, bedrock 6, activity 7, server 8, settings 2
# The rail starts at y=102 and steps 38px: the loop used to start at 140, so every screen in it
# was one page below the one it was meant to show.
for pair in 102:0 140:1 178:5 216:6 254:7 292:8 330:2 368:3; do
  y=${pair%%:*}; page=${pair##*:}; n=$((n+1)); clickto "0$n-page-$y" 60 "$y" "$page" none
  shot "0$n-page-$y"
done
xdotool key ctrl+4; sleep 1.2; expect_state 09-ctrl4-bedrock 6 none; shot 09-ctrl4-bedrock
xdotool key ctrl+7; sleep 1.2; expect_state 09b-ctrl7-settings 2 none; shot 09b-ctrl7-settings
xdotool key ctrl+1; sleep 1; expect_state ctrl1-back-to-instances 0 none
xdotool key ctrl+n; sleep 1.2; expect_state 10-new-instance 0 new; shot 10-new-instance; xdotool type --delay 40 "abc"; xdotool key Escape; sleep 1.2; shot 10b-escape-from-field
xdotool key ctrl+k; sleep 1.2; expect_state 11-palette 0 palette; shot 11-palette; xdotool type --delay 40 "set"; sleep 0.8; shot 11b-palette-typed; xdotool key Escape; sleep 1.2; shot 11c-palette-closed
xdotool key ctrl+n; sleep 1.2; expect_state 10c-sheet-loaders 0 new; shot 10c-sheet-loaders
# Measured off the rendered sheet: the loader chips sit at y=420, liteloader at x 578 and
# bedrock at x 650 (modpack, which opens the modpacks browser, is at 725).
click 578 420; expect_state 10d-liteloader-click 0 new; shot 10d-liteloader-click
click 650 420; expect_state 10e-bedrock-loader 0 new; shot 10e-bedrock-loader
# Close the sheet by its own cancel button: Escape is not taken by it, and leaving it open puts a
# scrim over every later screen.
clickto after-cancelling-the-new-instance-sheet 687 471 0 none
# The instance detail is its own page (4) in the app's page index, not a sheet. Tab positions below
# were measured, not guessed: the first run that printed the tab name showed the old coordinates
# landing on mods for overview and on pads for options.
clickto 12-instance-overview 300 130 4 none "Old school" overview; shot 12-instance-overview
for pair in 265:overview 320:mods 375:worlds 420:logs 462:shots; do
  x=${pair%%:*}; name=${pair##*:}
  clickto "13-tab-$name" "$x" 125 4 none "Old school" "$name"; shot "13-tab-$name"
done
clickto 14-mods-tab 320 125 4 none "Old school" mods; shot 14-mods-tab
clickto 16a-save-loadout-empty 540 236 4 none "Old school" mods; shot 16a-save-loadout-empty
clickto 16b-apply-loadout-empty 672 236 4 none "Old school" mods; shot 16b-apply-loadout-empty
# get mods sits at (304,185): the old (270,196) landed below the button.
clickto 15-get-mods-sheet 304 185 4 browse "Old school" mods; shot 15-get-mods-sheet
xdotool type --delay 40 "sodium"; xdotool key Return; sleep 6; shot 15b-get-mods-results
xdotool key Escape; sleep 1; shot 15c-get-mods-closed
clickto 17-worlds-with-data 375 125 4 none "Old school" worlds; shot 17-worlds-with-data
clickto 17b-logs-with-data 420 125 4 none "Old school" logs; shot 17b-logs-with-data
clickto 17c-shots 462 125 4 none "Old school" shots; shot 17c-shots
# bedrock instance detail: every tab with the seeded data
click 236 70; sleep 1.5
clickto 18-bedrock-overview 760 130 4 none "Pocket" overview; shot 18-bedrock-overview
clickto 18b-bedrock-worlds 327 140 4 none "Pocket" worlds; shot 18b-bedrock-worlds
clickto 18c-bedrock-packs 450 140 4 none "Pocket" packs; shot 18c-bedrock-packs
clickto 18d-bedrock-options 495 140 4 none "Pocket" options; shot 18d-bedrock-options
clickto 18e-bedrock-pads 550 140 4 none "Pocket" pads; shot 18e-bedrock-pads
click 240 140
# window chrome: the OS runs these, so they only do something with a window manager
if [ -n "$WM" ]; then
  # settle-press first: the first synthetic press after a jumped mousemove can land at the old spot
  xdotool mousemove 977 320; sleep 0.3; xdotool mousedown 1; sleep 0.15; xdotool mouseup 1; sleep 0.4
  xdotool mousedown 1; sleep 0.3; xdotool mousemove 850 320; sleep 0.5; xdotool mouseup 1; sleep 1; shot 19-after-edge-resize
  xdotool mousemove 400 14; sleep 0.3; xdotool mousedown 1; sleep 0.15; xdotool mouseup 1; sleep 0.4
  xdotool mousedown 1; sleep 0.3; xdotool mousemove 460 90; sleep 0.5; xdotool mouseup 1; sleep 1; shot 19b-after-titlebar-drag
fi
echo "ci-shots: $STEPS steps checked, $RETRIES click retries"
echo "idle RSS kB: $(grep VmRSS /proc/$APP/status)" >"$OUT/rss.txt"
kill "$APP" 2>/dev/null; [ -z "$WM" ] || kill "$WM" 2>/dev/null; kill "$XV" 2>/dev/null
ls "$OUT"
