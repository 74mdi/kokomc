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
cd "$D"; "$BIN" --data-dir "$D" >"$OUT/app.log" 2>&1 &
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
shot() { scrot -o "$OUT/$1.png"; }
shot 01-instances
# The eight rail items, top to bottom: instances, accounts, java, bedrock, activity, server,
# settings, about.
i=1
for y in 140 178 216 254 292 330 368 406; do
  xdotool mousemove 60 "$y" click 1; sleep 1.2
  n=$(printf '%02d' $((i+1)))
  shot "$n-page-$y"
  i=$((i+1))
done
xdotool mousemove 60 140 click 1; sleep 1
xdotool key ctrl+n; sleep 1.5; shot 10-new-instance; xdotool key Escape; sleep 1.2
xdotool key ctrl+k; sleep 1.5; shot 11-palette; xdotool key Escape; sleep 1.2
echo "alive: $(kill -0 $APP 2>/dev/null && echo yes || echo no)"
kill $APP $XV 2>/dev/null
echo "ci-shots-narrow: wrote $(ls "$OUT"/*.png | wc -l) screens at $SIZE"
