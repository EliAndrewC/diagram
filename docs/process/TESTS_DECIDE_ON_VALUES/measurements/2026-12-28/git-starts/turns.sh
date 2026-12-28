#!/usr/bin/env bash
# old (check tree) and new (b7) test programs of one crate by turns, 8 threads: wall and processor seconds a run. turns.sh <crate> <rounds>
c=$1; for r in $(seq $2); do for s in check b7 ; do
exe=$(ls -S $HOME/.cache/l7r-cargo-target/$s/debug/deps/l7r_gate_$c-* | grep -v "[.][a-z]*$" | head -1); t=$(mktemp -d /tmp/standalone-s2301-tn.XXXX)
cd /diagram/.worktrees/$s/rust/gate/crates/$c; TIMEFORMAT='%R %U %S'
s1=$( { time env PATH="$HOME/.cargo/bin:$PATH" TMPDIR=$t CARGO_MANIFEST_DIR=$PWD CARGO_PKG_NAME=l7r_gate_$c MAKELEVEL=1 MAKEFLAGS= GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none $exe --test-threads=8 </dev/null >$t.out 2>&1; } 2>&1 | tail -1)
echo "$c $s $s1 $(grep -o 'ok\. [0-9]* passed; [0-9]* failed\|FAILED.*failed' $t.out | head -1)"; rm -rf $t $t.out; done; done
