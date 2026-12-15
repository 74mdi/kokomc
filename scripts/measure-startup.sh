#!/usr/bin/env bash
# How long a launcher takes from exec to a window you could use, and how much memory it holds.
#
# Method: start the binary under a display that is already running, poll for a window that is
# mapped and has a title, and stop the clock there. Repeat and report every run and the median,
# because a single start-up on a busy machine is noise. Peak memory is the process's own VmHWM
# after the window is up, which is what the kernel recorded rather than a sample that might miss
# a spike.
#
# Usage: scripts/measure-startup.sh <name> <binary> [runs] [extra args...]
#   DISPLAY must be set to an X server that is already running (Xvfb is fine).
set -eu
name="$1"; bin="$2"; runs="${3:-5}"; shift 3 || true
: "${DISPLAY:?set DISPLAY to a running X server}"
command -v xdotool >/dev/null || { echo "xdotool is needed to see the window"; exit 2; }

times=()
for i in $(seq 1 "$runs"); do
  start=$(date +%s%N)
  "$bin" "$@" >/dev/null 2>&1 &
  pid=$!
  win=""
  for _ in $(seq 1 600); do   # 600 * 20 ms = 12 s ceiling
    win=$(xdotool search --pid "$pid" 2>/dev/null | head -1 || true)
    [ -n "$win" ] && break
    sleep 0.02
  done
  end=$(date +%s%N)
  if [ -z "$win" ]; then
    echo "$name: no window within 12 s on run $i"
    kill "$pid" 2>/dev/null || true
    exit 1
  fi
  ms=$(( (end - start) / 1000000 ))
  times+=("$ms")
  # Idle memory after a settle, and the peak the kernel recorded, both from /proc: an idle
  # reading and a peak are different questions and the old numbers in docs/PERFORMANCE.md are
  # idle, so both are reported rather than one standing in for the other.
  sleep 8
  idle=$(awk '/VmRSS/ {print $2}' "/proc/$pid/status" 2>/dev/null || echo 0)
  peak=$(awk '/VmHWM/ {print $2}' "/proc/$pid/status" 2>/dev/null || echo 0)
  echo "$name run $i: ${ms} ms to a window, idle RSS ${idle} kB, peak ${peak} kB"
  kill "$pid" 2>/dev/null || true
  wait "$pid" 2>/dev/null || true
  sleep 0.5
done
printf '%s\n' "${times[@]}" | sort -n | awk -v n="$name" '{a[NR]=$1} END {printf "%s: median %d ms over %d runs (min %d, max %d)\n", n, a[int((NR+1)/2)], NR, a[1], a[NR]}'
