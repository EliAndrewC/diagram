#!/bin/bash
# usage: t575-io.sh <exe> <runs> <writers> <outdir>   - the profile script beside <writers> loops dirtying pages on the same disk
exe=$1; runs=$2; writers=$3; out=$4; here=$(dirname $0)
w=()
for i in $(seq 1 $writers); do ( exec setsid bash -c "while :; do dd if=/dev/zero of=$here/t575-dirty.$i bs=1M count=1500 2>/dev/null; done" ) & w+=($!); done
trap 'for p in "${w[@]}"; do kill -- -$p 2>/dev/null; kill $p 2>/dev/null; done; sleep 0.5; rm -f $here/t575-dirty.*' EXIT
sleep 3
$here/t575-prof.sh $exe $runs 0 $out
grep -E "^(Dirty|Writeback):" /proc/meminfo; cat /proc/pressure/io
