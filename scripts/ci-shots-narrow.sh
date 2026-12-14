#!/bin/bash
# The narrow tour: every page at the smallest window the app allows, driven by the left rail.
#
# scripts/ci-shots.sh clicks page furniture at coordinates that only line up at its own
# 1024x700 screen, so a small window needs its own tour. The left rail is a fixed 180px wide
# with one item every 38px, so clicking it lands the same at any size, and the pages
# themselves are photographed without touching anything inside them.
#
# Usage: scripts/ci-shots-narrow.sh BINARY OUTDIR [WIDTHxHEIGHT]
set -u
if ! bash "$(dirname "$0")/preflight.sh"; then echo "ci-shots-narrow: not enough disk space"; exit 2; fi
BIN=$(realpath "$1"); OUT=$(realpath -m "$2"); SIZE=${3:-760x480}
mkdir -p "$OUT"
export DISPLAY=:95
Xvfb :95 -screen 0 "${SIZE}x24" >/dev/null 2>&1 &
XV=$!; sleep 2
# A fixed data dir, not mktemp: the about page prints the data dir, so a random path made
# that screen differ on every run and the screenshot guard failed on a render that had not
# changed at all. Removed first so a rerun starts from the same empty state.
D=/tmp/kokomc-shots-data; rm -rf "$D"; mkdir -p "$D"; K="$BIN --data-dir $D"
$K account add-offline Steve >/dev/null 2>&1
$K create "Survival" --mc 1.21.1 >/dev/null 2>&1
$K create "Second" --mc 1.21.1 >/dev/null 2>&1
cd "$D"; KOKOMC_SHOT_STATE=1 "$BIN" --data-dir "$D" >"$OUT/app.log" 2>&1 &
APP=$!; sleep 5
W=$(xdotool search --onlyvisible --name kokomc | tail -1)
# There is no window manager under Xvfb, so nothing resizes the window to the screen: it
# opens at its preferred 980x640 and a smaller screen silently crops it. scrot then
# photographs the top-left corner of a bigger window, which reads as pages overflowing
# the right edge. Ask for the size the tour claims and refuse to shoot if it did not take.
WANT_W=${SIZE%x*}; WANT_H=${SIZE#*x}
xdotool windowsize "$W" "$WANT_W" "$WANT_H"; sleep 1.5
GOT=$(xdotool getwindowgeometry "$W" | sed -n 's/.*Geometry: \([0-9]*x[0-9]*\).*/\1/p')
if [ "$GOT" != "$SIZE" ]; then echo "ci-shots-narrow: window is $GOT, asked for $SIZE"; kill $XV 2>/dev/null; exit 3; fi
echo "ci-shots-narrow: window geometry $GOT"
xdotool windowfocus "$W" 2>/dev/null; sleep 1
shot() { scrot -o "$OUT/$1.png"; echo "SHOT $1 $(state_line)"; }
# The same state check the wide tour uses: the app prints its page, sheet, instance and tab, and a
# step that does not land where it meant to stops the tour with its own name. Without it the narrow
# tour named screens after clicks it never verified, which is how the wide tour spent an afternoon
# capturing the wrong page under seven names.
state_line() { grep '^STATE' "$OUT/app.log" | tail -1; }
state_ok() { # state_ok PAGE [SHEET [INSTANCE [TAB]]]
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
  echo "ci-shots-narrow: step $1 landed on $(state_line | sed 's/^STATE //'), expected page=$2${3:+ sheet=$3}${4:+ instance=$4}${5:+ tab=$5}" >&2
  kill $APP $XV 2>/dev/null
  exit 4
}
shot 01-instances
# The eight rail items, top to bottom, with the page each one is: instances 0, accounts 1, java 5,
# bedrock 6, activity 7, server 8, settings 2, about 3. The rail starts at y=102, not 140 - starting
# at 140 put every screen one item below the page it was named for, and nothing noticed because the
# tour never checked where a click landed.
i=1
for pair in 102:0 140:1 178:5 216:6 254:7 292:8 330:2 368:3; do
  y=${pair%%:*}; page=${pair##*:}
  n=$(printf '%02d' $((i+1)))
  xdotool mousemove 60 "$y" click 1; sleep 1.2
  expect_state "$n-page-$y" "$page" none
  shot "$n-page-$y"
  i=$((i+1))
done
xdotool mousemove 60 102 click 1; sleep 1; expect_state back-to-instances 0 none
xdotool key ctrl+n; sleep 1.5; expect_state 10-new-instance 0 new; shot 10-new-instance
xdotool key Escape; sleep 1.2; expect_state 10b-escape 0 none
xdotool key ctrl+k; sleep 1.5; expect_state 11-palette 0 palette; shot 11-palette
xdotool key Escape; sleep 1.2; expect_state 11b-palette-closed 0 none
echo "ci-shots-narrow: $STEPS steps checked, $RETRIES click retries"
echo "alive: $(kill -0 $APP 2>/dev/null && echo yes || echo no)"
kill $APP $XV 2>/dev/null
echo "ci-shots-narrow: wrote $(ls "$OUT"/*.png | wc -l) screens at $SIZE"
