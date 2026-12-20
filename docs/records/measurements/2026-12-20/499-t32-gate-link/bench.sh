#!/bin/bash
# 499 T32: bench.sh <label> <program: whole|land|checks> - one tool-profile build with --timings in that program's own target
label=$1; prog=$2
case $prog in
  whole) pkg=(-p l7r_gate --bin l7r-gate);;
  land) pkg=(-p l7r_t32_land --bin t32-land);;
  checks) pkg=(-p l7r_t32_checks --bin t32-checks);;
esac
cd /tmp/499-t32-src/rust || exit 1
l0=$(cut -d' ' -f1 /proc/loadavg); t0=$(date +%s.%N)
CARGO_TARGET_DIR=/tmp/499-t32-t-$prog ~/.cargo/bin/cargo build --offline --profile tool -j ${J:-4} "${pkg[@]}" --timings > /tmp/499-t32-logs/$label-$prog.log 2>&1
rc=$?; t1=$(date +%s.%N); l1=$(cut -d' ' -f1 /proc/loadavg)
cp /tmp/499-t32-t-$prog/cargo-timings/cargo-timing.html /tmp/499-t32-logs/$label-$prog.html 2>/dev/null
printf '%s\t%s\t%.2f\t%s\t%s\t%s\n' "$label" "$prog" "$(echo "$t1 - $t0" | bc)" "$rc" "$l0" "$l1" >> /tmp/499-t32-results.tsv
