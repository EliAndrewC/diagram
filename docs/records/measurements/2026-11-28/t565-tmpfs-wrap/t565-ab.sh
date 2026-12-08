#!/bin/bash
# t565: T563's four suites through the real runner, the wrap off and on interleaved (off,on,on,off,off,on), FRESH, built first
S=/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/t565-ab
cd /diagram/.clones/diagram-backlog-t271 || exit 9
export SPECIFY_FEATURE=462-efficiency-backlog SPECIFY_FEATURE_DIRECTORY=specs/462-efficiency-backlog
i=0
for arm in off on on off off on; do
  i=$((i+1)); v=1; [ $arm = off ] && v=0
  for c in rust/guard/shared rust/guard rust/gate/crates/lane rust/gate/crates/task; do
    n=$(echo $c | tr / _)
    l0=$(cut -d' ' -f1 /proc/loadavg); t0=$(date +%s.%N)
    L7R_TESTS_TMPFS=$v make rust-test CRATE=$c FRESH=1 REASON="t565 before and after" > $S/$i.$arm.$n.log 2>&1; rc=$?
    t1=$(date +%s.%N)
    fin=$(grep -o "finished in [0-9.]*s" $S/$i.$arm.$n.log | grep -o "[0-9.]*" | paste -sd+ | bc)
    echo -e "$i\t$arm\t$c\t$rc\t$(echo "$t1 - $t0" | bc)\t$fin\t$l0" >> $S/runs.tsv
  done
done
echo AB-DONE >> $S/runs.tsv
