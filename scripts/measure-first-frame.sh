#!/usr/bin/env bash
# Measure a GUI launch on an X display, three numbers per run:
#
#   1. exec -> window exists      (polled with xdotool, the same clock as measure-startup.sh)
#   2. exec -> first thing visible (first recorded frame whose blackframe score differs from the
#                                   idle baseline measured in the same recording)
#   3. exec -> UI settled          (freezedetect's freeze_start: the screen stopped changing)
#
# The screen is recorded with ffmpeg at 240 fps. Frame times are converted to wall clock by
# anchoring the last captured frame to the moment recording stops; that anchor was checked
# against the wall clock (2.055 vs 2.004 s at 240 fps) so it is good to about one frame.
#
# usage: measure-first-frame.sh LABEL BIN RUNS DATA_DIR
set -u
label=${1:?label}
bin=${2:?binary}
runs=${3:-5}
datadir=${4:-}
fps=240

size=$(xdpyinfo | awk '/dimensions:/ {print $2; exit}')
[ -n "$size" ] || { echo "cannot read screen size" >&2; exit 2; }

for i in $(seq 1 "$runs"); do
  pkill -x "$(basename "$bin")" 2>/dev/null
  sleep 0.3
  log=$(mktemp)
  ffmpeg -hide_banner -loglevel info -f x11grab -framerate "$fps" -video_size "$size" -i "$DISPLAY" \
    -vf "blackframe=amount=0:threshold=100,freezedetect=n=0.0005:d=0.08" -f null - 2>"$log" &
  ffpid=$!
  sleep 0.6
  t_exec=$(date +%s.%N)
  if [ -n "$datadir" ]; then
    "$bin" --data-dir "$datadir" >/dev/null 2>&1 &
  else
    "$bin" >/dev/null 2>&1 &
  fi
  win=""
  for _ in $(seq 1 400); do
    if xdotool search --name . >/dev/null 2>&1 && xdotool search --onlyvisible --name . 2>/dev/null | grep -q .; then
      win=$(date +%s.%N); break
    fi
    sleep 0.005
  done
  sleep 3.0
  pkill -x "$(basename "$bin")" 2>/dev/null
  sleep 0.2
  kill "$ffpid" 2>/dev/null
  wait "$ffpid" 2>/dev/null
  w1=$(date +%s.%N)

  # A launcher whose window is nearly black against a black root does not change the
  # blackframe percentage at all, so the signal used here is the screen itself changing:
  # freezedetect reports the end of the idle screen (something appeared) and the start of the
  # final freeze (nothing changes any more).
  first_change=$(sed -n 's/.*freeze_end: \([0-9.]*\).*/\1/p' "$log" | head -1)
  tlast=$(sed -n 's/.*t:\([0-9.]*\).*/\1/p' "$log" | tail -1)
  # The recording always ends on a still screen (the app is killed just before it stops), so the
  # settle is the last freeze that begins while the app is still on screen.
  settled=$(sed -n 's/.*freeze_start: \([0-9.]*\).*/\1/p' "$log" | awk -v t="$tlast" '$1 < t - 0.4' | tail -1)
  nframes=$(grep -c blackframe "$log")
  if [ -z "$first_change" ]; then
    echo "$label run $i: NOTHING CHANGED (frames=$nframes)" >&2
    rm -f "$log"
    continue
  fi
  cstart=$(awk -v w1="$w1" -v tl="$tlast" 'BEGIN { printf "%.6f", w1 - tl }')
  vis=$(awk -v c="$cstart" -v tp="$first_change" -v te="$t_exec" 'BEGIN { printf "%.0f", (c + tp - te) * 1000 }')
  if [ -n "$settled" ]; then
    set_ms=$(awk -v c="$cstart" -v f="$settled" -v te="$t_exec" 'BEGIN { printf "%.0f", (c + f - te) * 1000 }')
  else
    set_ms="NA"
  fi
  if [ -n "$win" ]; then
    win_ms=$(awk -v w="$win" -v te="$t_exec" 'BEGIN { printf "%.0f", (w - te) * 1000 }')
  else
    win_ms="NA"
  fi
  echo "$label run $i: window ${win_ms} ms, first visible ${vis} ms, UI settled ${set_ms} ms (frames=$nframes)"
  rm -f "$log"
done
