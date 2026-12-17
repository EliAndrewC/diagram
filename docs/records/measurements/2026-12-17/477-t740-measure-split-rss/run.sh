#!/usr/bin/env bash
# 477 T740: measure and measure_time test builds at the tree's own profile, -j 1, each workspace rustc's peak RSS by wrap.sh
W=/tmp/claude-1000/-diagram--worktrees-b5/477-t740
pass=$1
cd $W/src/rust
export CARGO_TARGET_DIR=$W/target CARGO_TERM_COLOR=never RUSTC_WORKSPACE_WRAPPER=$W/wrap.sh T740_CFG=$pass T740_LOG=$W/rss.tsv
s=$(date +%s); l0=$(cut -d' ' -f1 /proc/loadavg); m0=$(awk '/MemAvailable/{print int($2/1048576)}' /proc/meminfo)
cargo +1.87.0 test -p l7r_gate_measure -p l7r_gate_measure_time --no-run -j 1 > $W/build-$pass.log 2>&1; rc=$?
echo "$pass rc=$rc wall=$(( $(date +%s) - s )) load $l0->$(cut -d' ' -f1 /proc/loadavg) memavail_gb $m0->$(awk '/MemAvailable/{print int($2/1048576)}' /proc/meminfo) start=$(date -u -d @$s +%H:%MZ)" >> $W/runs.txt
