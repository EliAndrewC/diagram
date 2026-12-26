#!/bin/sh
# 472 T07: per lane cover run, the crates that could have stood on the cover-binary key (clean in the land tree's previous cover run,
# no key input moved - 472-t07-key-inputs.py's rs-moved), and the seconds their tests and reports took (the log's per-crate lines).
# usage: 472-t07-candidates.sh <attempts dir>
A=$1; D=$(dirname "$0")
for p in "lane-71.beside-2 lane-72.beside-1 lane-72" "lane-72.beside-1 lane-73.beside-1 lane-73" "lane-73.beside-1 lane-74.beside-1 lane-74"; do
  set -- $p
  failed=$(sed 's/\x1b\[[0-9;]*m//g' "$A/$1.log" | grep -o 'cover FAILED on [^ ]*' | awk '{print $4}')
  cands=$(awk -F'\t' '$2=="rs-moved"{print $1}' "$D/472-t07-$3-inputs.tsv" | grep -vxF "$failed")
  n=$(echo "$cands" | grep -c .)
  log=$(sed 's/\x1b\[[0-9;]*m//g' "$A/$2.log")
  cs=0; all=0
  for c in $cands; do t=$(echo "$log" | awk -v c="$(basename $c)" '$2=="cover" && ($3=="tests"||$3=="report") && $4==c {s+=$5} END{print s+0}'); cs=$(echo "$cs + $t" | bc); done
  all=$(echo "$log" | awk '$2=="cover" && ($3=="tests"||$3=="report") && NF==6 {s+=$5} END{print s+0}')
  wall=$(echo "$log" | grep -o 'tests and reports of [0-9]* crate(s), [0-9]* at a time [0-9.]* s')
  echo "$3: candidates $n, stood $(echo "$log" | grep -c 'stands - its instrumented'), candidates' tests+report ${cs} s of ${all} s summed; $wall"
  echo "  $(echo $cands | sed 's|rust/gate/crates/||g; s|rust/||g')"
done
