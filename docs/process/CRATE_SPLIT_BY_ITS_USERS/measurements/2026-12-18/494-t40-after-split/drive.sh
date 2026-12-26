#!/usr/bin/env bash
# one call's worth of passes: each in order, none twice; a clean pass cut off is finished by its rest pass
W=$1; end=$(( $(date +%s) + 575 )); touch "$W/done"
for p in clean1 clean2 sharedt1 sharedt2 guardt1 guardt2 settle1 sharedws1 sharedws2; do
  grep -qx "$p" "$W/done" && continue
  left=$(( end - $(date +%s) )); case $p in clean*) need=60;; *) need=240;; esac
  [ $left -gt $need ] || { echo "next: $p"; exit 0; }
  q=$p; [ -e "$W/cut-$p" ] && q=rest${p#clean}
  timeout "$left" bash "$W/run.sh" "$W" "$q"; rc=$?
  if [ $rc = 0 ]; then echo "$p" >> "$W/done"; elif [ $rc = 124 ] && [[ $p == clean* ]]; then touch "$W/cut-$p"; echo "cut: $p"; exit 0; else echo "FAILED $q rc=$rc"; tail -5 "$W/build-$q.log"; exit 1; fi
done
echo ALL-DONE
