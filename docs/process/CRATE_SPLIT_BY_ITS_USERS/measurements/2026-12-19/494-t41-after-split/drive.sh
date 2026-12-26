#!/usr/bin/env bash
# 494 T41, after 494 T40's drive.sh: one call's worth of passes, each in order, none twice, none beside another; a warm or clean pass cut
# off by the call's limit is finished by the next call with nothing wiped (a clean one as its rest pass). Run again until ALL-DONE.
W=$1; end=$(( $(date +%s) + 560 )); touch "$W/done"
for p in warm clean1 clean2 guardt1 guardt2 sessiont1 sessiont2; do
  grep -qx "$p" "$W/done" && continue
  left=$(( end - $(date +%s) )); case $p in warm|clean*) need=60;; *) need=200;; esac
  [ $left -gt $need ] || { echo "next: $p"; exit 0; }
  q=$p; [ -e "$W/cut-$p" ] && [[ $p == clean* ]] && q=rest${p#clean}
  timeout "$left" bash "$W/run.sh" "$W" "$q"; rc=$?
  if [ $rc = 0 ]; then echo "$p" >> "$W/done"; echo "done: $q"
  elif [ $rc = 124 ] && [[ $p == warm || $p == clean* ]]; then touch "$W/cut-$p"; echo "cut: $p"; exit 0
  else echo "FAILED $q rc=$rc"; tail -5 "$W/build-$q.log"; exit 1; fi
done
echo ALL-DONE
