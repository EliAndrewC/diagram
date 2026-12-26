#!/usr/bin/env bash
# suite.sh <rounds>: each crate's suite at 0 and at 2 by turns: level, crate, wall, user, sys, its result line
K=/diagram/.git/l7r-tmp-kept/builders/standalone-s1906-w; TIMEFORMAT='%R %U %S'; mkdir -p /tmp/standalone-s1906-tmp/home
for r in $(seq $1); do for c in run_state upkeep session builders questions tree_rules .; do n=l7r_guard; [ $c = . ] || n=l7r_guard_$c
for o in 0 2; do cd $K/src/rust/guard/$c
x=$( { time env -i HOME=/tmp/standalone-s1906-tmp/home PATH=$PATH TMPDIR=/tmp/standalone-s1906-tmp CARGO_MANIFEST_DIR=$PWD $K/bin-$o/deps/$n-0123456789abcde$o --test-threads=4 >$K/out-$o-$n 2>&1; } 2>&1 )
echo "o$o $n $x $(grep -a -o 'test result: .*ignored' $K/out-$o-$n)"; done; done; done
echo "DONE load $(cut -d' ' -f1-3 /proc/loadavg)"
