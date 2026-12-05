#!/bin/sh
# Parity: the old koko and the new kokomc must build the same launch plan.
# usage: tests/parity.sh OLD_BIN NEW_BIN MC LOADER[:VERSION]
# Compares `launch --print-command` after normalising the data dir and the program name.
OLD=$1; NEW=$2; MC=$3; LD=${4:-vanilla}
O=/tmp/par-old; N=/tmp/par-new
mkdir -p $O $N
for side in old new; do
  if [ $side = old ]; then B=$OLD; D=$O; else B=$NEW; D=$N; fi
  export KOKOMC_DATA_DIR=$D KOKO_DATA_DIR=$D
  $B account add-offline Steve >/dev/null 2>&1
  case $LD in vanilla) $B create p --mc $MC >/dev/null 2>&1;; *) $B create p --mc $MC --loader ${LD%%:*} --loader-version ${LD#*:} >/dev/null 2>&1;; esac
  timeout 600 $B launch p --print-command 2>&1 | sed -e "s#$D#DATA#g" -e "s/brand=koko-launcher/brand=BRAND/;s/brand=kokomc/brand=BRAND/;s/launcher.version=[0-9.]*/launcher.version=VER/" > /tmp/par-$side.txt
done
if grep -q "^error" /tmp/par-new.txt /tmp/par-old.txt; then echo "PARITY ERROR $MC $LD (a side failed)"; head -3 /tmp/par-new.txt; rm -rf $O/instances $N/instances; exit 1; fi
if diff -u /tmp/par-old.txt /tmp/par-new.txt > /tmp/par-diff.txt; then echo "PARITY OK $MC $LD ($(wc -l </tmp/par-new.txt) lines)"; else echo "PARITY DIFF $MC $LD"; head -20 /tmp/par-diff.txt | cut -c1-300; fi
rm -rf $O/instances $N/instances
