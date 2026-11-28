#!/bin/bash
# t565: each crate not yet run under the wrap, the wrap on (FRESH), one at a time; a red one rerun with the wrap off to attribute it
S=/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/t565-sweep
mkdir -p $S
cd /diagram/.clones/diagram-backlog-t271 || exit 9
export SPECIFY_FEATURE=462-efficiency-backlog SPECIFY_FEATURE_DIRECTORY=specs/462-efficiency-backlog
for c in "$@"; do
  n=$(echo $c | tr / _)
  for arm in on off; do
    v=1; [ $arm = off ] && v=0
    l0=$(cut -d' ' -f1 /proc/loadavg); t0=$(date +%s.%N)
    L7R_TESTS_TMPFS=$v make rust-test CRATE=$c FRESH=1 REASON="t565 sweep of the wrap" > $S/$n.$arm.log 2>&1; rc=$?
    t1=$(date +%s.%N); l1=$(cut -d' ' -f1 /proc/loadavg)
    fb=$(grep -c "stays on the disk\|did not mount" $S/$n.$arm.log)
    echo "$c $arm rc=$rc fallback=$fb secs=$(echo "$t1 - $t0" | bc) load=$l0..$l1" >> $S/summary.txt
    [ $rc = 0 ] && break
  done
done
echo SWEEP-DONE >> $S/summary.txt
