#!/bin/bash
# Measure a GUI binary: time until its window is mapped, idle memory, binary size.
# usage: qa/measure.sh BIN [ARGS...]   (needs Xvfb, xdotool; run on an otherwise idle machine)
# Prints one JSON line. Startup is the median of 11 runs; memory is read after 8 s idle.
BIN=$1; shift
export DISPLAY=:96 LIBGL_ALWAYS_SOFTWARE=1 XDG_RUNTIME_DIR=/tmp/xdg-measure
mkdir -p $XDG_RUNTIME_DIR; chmod 700 $XDG_RUNTIME_DIR
pgrep -f "[X]vfb :96" >/dev/null || { Xvfb :96 -screen 0 1280x800x24 >/dev/null 2>&1 & sleep 1; }
D=$(mktemp -d); export KOKOMC_DATA_DIR=$D HOME=$D
mkdir -p "$D/.config"
times=(); rss=0; pss=0
for n in 1 2 3 4 5 6 7 8 9 10 11; do
  t0=$(date +%s%N)
  "$BIN" "$@" >/dev/null 2>&1 & P=$!
  until xdotool search --pid $P >/dev/null 2>&1; do
    kill -0 $P 2>/dev/null || break
    sleep 0.005
  done
  t1=$(date +%s%N); times+=($(( (t1 - t0) / 1000000 )))
  if [ $n -eq 4 ]; then
    sleep 8
    rss=$(awk '/VmRSS/{print int($2/1024)}' /proc/$P/status)
    pss=$(awk '/^Pss:/{print int($2/1024)}' /proc/$P/smaps_rollup)
  fi
  kill $P 2>/dev/null; wait $P 2>/dev/null; sleep 0.7
done
med=$(printf '%s\n' "${times[@]}" | sort -n | sed -n 6p); min=$(printf '%s\n' "${times[@]}" | sort -n | sed -n 1p)
echo "{\"bin\":\"$(basename "$BIN")\",\"size_mb\":$(( $(stat -c %s "$BIN") / 1000000 )),\"startup_ms_median\":$med,\"startup_ms_min\":$min,\"startup_ms_all\":\"${times[*]}\",\"idle_rss_mb\":$rss,\"idle_pss_mb\":$pss}"
rm -rf "$D"
