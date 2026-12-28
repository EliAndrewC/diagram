#!/usr/bin/env bash
# git (and other) starts and processor seconds of one test program. Usage: spy.sh <crate dir name> [nospy]
c=$1; T=/diagram/.worktrees/b7; dbg=$HOME/.cache/l7r-cargo-target/b7/debug/deps
for exe in $(ls -S $dbg/l7r_gate_$c-* | grep -v '[.]d$' | head -${N:-1}); do
o=/tmp/standalone-s2301-spy-$c; rm -rf $o; mkdir -p $o/bin $o/tmp
if [ "$2" != nospy ]; then for p in git make sh bash flock ps date pgrep sleep cat timeout find grep cp; do r=$(command -v $p)
printf '#!/bin/dash\necho "SPY %s $*" >> "$SPY_LOG"\nexec %s "$@"\n' $p $r > $o/bin/$p; chmod +x $o/bin/$p; done; fi
cd $T/rust/gate/crates/$c; : > $o/log
TIMEFORMAT='%U user %S sys %R wall'; time env SPY_LOG=$o/log PATH="$o/bin:$HOME/.cargo/bin:$PATH" TMPDIR=$o/tmp CARGO_MANIFEST_DIR=$PWD CARGO_PKG_NAME=l7r_gate_$c MAKELEVEL=1 MAKEFLAGS= GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none $exe --test-threads=1 >> $o/log 2>$o/err
grep "test result" $o/log
awk '/^SPY git/{g++;G++;next}/^SPY/{o++;O++;next} {if(t!=""&&g+o)print g+0,o+0,t; g=o=0; t=""} /^test /{t=$2}  END{print "TOTAL git",G+0,"other",O+0}' $o/log | sort -rn > $o/rows; awk 1 $o/rows | head -${H:-60}
rm -rf $o/tmp; done
