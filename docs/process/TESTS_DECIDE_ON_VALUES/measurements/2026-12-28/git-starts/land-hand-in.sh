#!/usr/bin/env bash
# git and other starts by test, and processor seconds, of land_hand_in's test program in the tree $1 (check: before; b7: after); one test at a time
s=$1; T=/diagram/.worktrees/$s; exe=$(ls -t $HOME/.cache/l7r-cargo-target/$s/debug/deps/l7r_gate_land_hand_in-* | grep -v '[.][a-z]*$' | head -1)
o=/tmp/standalone-s2313-spy-$s; rm -rf $o; mkdir -p $o/bin $o/tmp; [ -n "$2" ] || for p in git make sh bash flock; do r=$(command -v $p)
printf '#!/bin/dash\necho "SPY %s" >> "$SPY_LOG"\nexec %s "$@"\n' $p $r > $o/bin/$p; chmod +x $o/bin/$p; done
cd $T/rust/gate/crates/land_hand_in; TIMEFORMAT='%U user %S sys %R wall'; echo "$s $exe"
time env SPY_LOG=$o/log PATH="$o/bin:$HOME/.cargo/bin:$PATH" TMPDIR=$o/tmp CARGO=$HOME/.cargo/bin/cargo CARGO_TARGET_DIR=$HOME/.cache/l7r-cargo-target/$s CARGO_MANIFEST_DIR=$PWD CARGO_PKG_NAME=l7r_gate_land_hand_in MAKELEVEL=1 MAKEFLAGS= GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none $exe --test-threads=1 >> $o/log 2>$o/err </dev/null
grep 'test result' $o/log
awk '/^test result/{next} /^test /{if(t!="")print g+0,h+0,t; t=$2; g=h=0; if(/SPY/){if(/SPY git/)g++;else h++}; next} /SPY git$/{g++;G++;next} /SPY/{h++;H++} END{print g+0,h+0,t}' $o/log | sort -rn > $o/rows; awk '{g+=$1;h+=$2} END{print "git",g,"other",h}' $o/rows; [ -n "$2" ] || head -${H:-22} $o/rows; rm -rf $o/tmp
