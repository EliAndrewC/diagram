#!/bin/bash
# usage: t575-with-writers.sh <writers> <command...>  - the command beside <writers> loops dirtying pages on the scratch disk
n=$1; shift; here=$(cd $(dirname $0); pwd)
w=()
for i in $(seq 1 $n); do ( exec setsid bash -c "while :; do dd if=/dev/zero of=$here/t575-dirty.$i bs=1M count=1500 2>/dev/null; done" ) & w+=($!); done
trap 'for p in "${w[@]}"; do kill -- -$p 2>/dev/null; kill $p 2>/dev/null; done; sleep 0.5; rm -f $here/t575-dirty.*' EXIT
sleep 3
"$@"
echo "writers=$n $(grep -E '^Dirty:' /proc/meminfo | tr -s ' ') io-pressure: $(head -1 /proc/pressure/io)"
