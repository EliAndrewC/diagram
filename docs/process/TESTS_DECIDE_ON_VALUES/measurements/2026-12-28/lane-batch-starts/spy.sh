#!/usr/bin/env bash
# spy.sh <exe> <tag>: real git and make starts of lane_batch's test program by test, one at a time; its processor seconds in a second run with no stand-in
exe=$1; o=/tmp/standalone-s2314-spy-$2; rm -rf $o; mkdir -p $o/bin $o/tmp; d=/diagram/.worktrees/b6/rust/gate/crates/lane_batch; cd $d
for p in git make; do printf '#!/bin/dash\necho "SPY %s" >> "$SPY_LOG"\nexec %s "$@"\n' $p "$(command -v $p)" > $o/bin/$p; chmod +x $o/bin/$p; done
run() { env "$@" TMPDIR=$o/tmp CARGO_MANIFEST_DIR=$d CARGO_PKG_NAME=l7r_gate_lane_batch MAKELEVEL=1 MAKEFLAGS= GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none $exe --test-threads=${TH:-1} </dev/null; }
P="$HOME/.cargo/bin:$PATH"; : > $o/log
[ -n "$NOSPY" ] || { run SPY_LOG=$o/log PATH="$o/bin:$P" >> $o/log 2>$o/err; grep "test result" $o/log
awk '/^test result/{next} /^test /{if(g)print g,t; g=0;t=$2} /SPY git$/{g++;G++} /SPY make$/{M++} END{if(g)print g,t; print "TOTAL git",G+0,"make",M+0}' $o/log | sort -rn > $o/rows; grep TOTAL $o/rows; }
TIMEFORMAT='cpu %U + %S wall %R'; time run PATH="$P" > $o/plain 2>&1; grep "test result" $o/plain; cat /proc/loadavg
rm -rf $o/tmp
