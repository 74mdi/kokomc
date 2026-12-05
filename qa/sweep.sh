#!/bin/bash
# Real launch sweep for kokomc under Xvfb + Mesa software GL.
# usage: qa/sweep.sh LIST [OUT]   LIST lines: "VERSION" or "VERSION LOADER LOADER_VERSION [MODRINTH_SLUG]" or "pack PATH.mrpack"
# A pass means: the game reached its main menu (log marker), stayed alive 20 more seconds,
# and left no crash report. Every row also keeps a screenshot so a human can eye-check it.
# Resumable: rows already in OUT/results.jsonl are skipped.
BIN=${BIN:-$HOME/kokomc/target/release/kokomc}
DATA=${DATA:-/data/home/ksweep}
LIST=$1; OUT=${2:-$HOME/ksweep-out}
mkdir -p "$OUT" "$DATA"
export DISPLAY=:95 XDG_RUNTIME_DIR=/tmp/xdg-sweep LIBGL_ALWAYS_SOFTWARE=1
mkdir -p $XDG_RUNTIME_DIR; chmod 700 $XDG_RUNTIME_DIR
pgrep -f "Xvfb :95" >/dev/null || { Xvfb :95 -screen 0 1024x768x24 >/dev/null 2>&1 & sleep 1; }
export KOKOMC_DATA_DIR=$DATA
$BIN account add-offline Steve >/dev/null 2>&1
MARK='Created:|Sound engine|Backend library|OpenAL initialized|Loading Minecraft|Reloading ResourceManager|atlas'
while read -r V LD LV MOD; do
  [ -z "$V" ] && continue
  ID="${LD:-vanilla}-$V${MOD:+-$MOD}"
  [ "$V" = pack ] && ID="pack-$(basename "$LD" .mrpack)"
  grep -q "\"id\":\"$ID\"" "$OUT/results.jsonl" 2>/dev/null && continue
  rm -rf "$DATA/instances" "$DATA/crash-seen"; T0=$SECONDS
  if [ "$V" = pack ]; then $BIN import "$LD" > "$OUT/$ID.import.txt" 2>&1; N=$(ls "$DATA/instances" 2>/dev/null | head -1); [ -n "$N" ] && [ "$N" != s ] && mv "$DATA/instances/$N" "$DATA/instances/s"
  elif [ -z "$LD" ]; then $BIN create s --mc "$V" >/dev/null 2>&1; else $BIN create s --mc "$V" --loader "$LD" --loader-version "$LV" >/dev/null 2>&1; fi
  [ -n "$MOD" ] && { $BIN mods add s "$MOD" > "$OUT/$ID.mods.txt" 2>&1 || echo "mod install failed" >> "$OUT/$ID.mods.txt"; }
  mkdir -p "$DATA/instances/s/minecraft"; echo "onboardAccessibility:false" > "$DATA/instances/s/minecraft/options.txt"   # skip the narrator welcome overlay
  L="$OUT/$ID.log"; : > "$L"
  setsid $BIN launch s > "$L" 2>&1 & LP=$!
  GL="$DATA/instances/s/minecraft/logs/latest.log"
  reached=0; seen=0
  for i in $(seq 1 120); do          # up to 10 minutes including downloads
    sleep 5
    if grep -qE "$MARK" "$L" "$GL" 2>/dev/null; then reached=1; break; fi
    # Old versions log nothing useful: accept a mapped Minecraft window whose screenshot is
    # clearly not blank (a solid frame compresses far below 50 KB). Screenshots are eye-checked later.
    if xdotool search --name '^Minecraft' >/dev/null 2>&1; then
      seen=$((seen+1))
      if [ $seen -ge 6 ]; then scrot -o /tmp/sweep-probe.png; [ "$(stat -c %s /tmp/sweep-probe.png)" -gt 50000 ] && { reached=1; break; }; fi
    fi
    kill -0 $LP 2>/dev/null || break
  done
  alive=0; shot=null
  if [ $reached -eq 1 ]; then
    sleep 20
    kill -0 $LP 2>/dev/null && alive=1
    scrot -o "$OUT/$ID.png"
    # loading screens and fade-ins are not a main menu: wait up to 4 more minutes for the menu buttons
    for k in $(seq 1 48); do
      python3 "$(dirname "$0")/splashcheck.py" "$OUT/$ID.png" >/dev/null && break
      sleep 5; scrot -o "$OUT/$ID.png"
    done
    python3 "$(dirname "$0")/splashcheck.py" "$OUT/$ID.png" >/dev/null && shot="\"$ID.png\"" || { reached=0; mv "$OUT/$ID.png" "$OUT/$ID-fail.png"; }
    kill -0 $LP 2>/dev/null && alive=1 || alive=0
  else
    scrot -o "$OUT/$ID-fail.png"
  fi
  CR=$(find "$DATA/instances/s" -name 'crash-*.txt' 2>/dev/null | head -1)
  crashed=0; [ -n "$CR" ] && { crashed=1; cp "$CR" "$OUT/$ID-crash.txt"; }
  RES=fail; [ $reached -eq 1 ] && [ $alive -eq 1 ] && [ $crashed -eq 0 ] && RES=pass
  pkill -TERM -P $LP 2>/dev/null; kill -TERM $LP 2>/dev/null; sleep 3
  pkill -9 -f "$DATA/instances/s" 2>/dev/null; kill -9 $LP 2>/dev/null
  echo "{\"id\":\"$ID\",\"result\":\"$RES\",\"menu_reached\":$reached,\"alive_20s\":$alive,\"crashed\":$crashed,\"secs\":$((SECONDS-T0)),\"shot\":$shot}" >> "$OUT/results.jsonl"
  rm -rf "$DATA/instances"
done < "$LIST"
echo SWEEP-DONE >> "$OUT/results.jsonl"
