#!/usr/bin/env bash
# git starts and processor seconds of every built test program of the check tree: crate, git starts, cpu s, tests, tests that start git outside e2e
# a survey cut short goes on where it stopped; NEW=1 starts one afresh, which a later look must, or it prints the old counts
o=/tmp/standalone-s2301-survey; [ -z "$NEW" ] || rm -rf $o; mkdir -p $o/bin; T=/diagram/.worktrees/check; dbg=$HOME/.cache/l7r-cargo-target/check/debug/deps
printf '#!/bin/dash\necho "SPY git" >> "$SPY_LOG"\nexec %s "$@"\n' "$(command -v git)" > $o/bin/git; chmod +x $o/bin/git
cd $T; for m in $(git ls-files 'rust/gate/*Cargo.toml' 'rust/guard/*Cargo.toml'); do d=$(dirname $m); p=$(sed -n 's/^name *= *"\(.*\)"/\1/p' $m | head -1)
grep -q "^$d	" $o/rows.tsv 2>/dev/null && continue
exe=$(ls -t $dbg/${p//-/_}-* 2>/dev/null | grep -v '[.][a-z]*$' | head -1); [ -x "$exe" ] || { printf '%s\tnone\n' $d >> $o/rows.tsv; continue; }
t=$(mktemp -d /tmp/standalone-s2301-sv.XXXX); : > $o/log; TIMEFORMAT='%U %S'
s=$( { time (cd $d; env SPY_LOG=$o/log PATH="$o/bin:$HOME/.cargo/bin:$PATH" TMPDIR=$t CARGO_TARGET_DIR=$HOME/.cache/l7r-cargo-target/check CARGO=$HOME/.cargo/bin/cargo CARGO_MANIFEST_DIR=$PWD/$d CARGO_PKG_NAME=$p MAKELEVEL=1 MAKEFLAGS= GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.fsync GIT_CONFIG_VALUE_0=none timeout 300 nice $exe --test-threads=1 </dev/null >> $o/log 2>/dev/null) ; } 2>&1 | tail -1)
cp $o/log $o/$p.log; awk -v d=$d -v s="$s" '/^SPY/{g++;G++;next} {if(t!=""&&g&&t!~/e2e/)u++; g=0;t=""} /^test /{t=$2;n++} END{split(s,a," ");printf "%s\t%d\t%.1f\t%d\t%d\n",d,G,a[1]+a[2],n,u}' $o/log >> $o/rows.tsv; rm -rf $t; done; echo done
