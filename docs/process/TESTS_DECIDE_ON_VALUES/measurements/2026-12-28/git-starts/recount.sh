#!/usr/bin/env bash
# rows.tsv's counts taken again from the kept logs: libtest writes `test <name> ... ` before the test runs, so its first start stands on that line. With
# `modules`: the tests that start git of each module instead
o=/tmp/standalone-s2301-survey; cd /diagram/.worktrees/check
for m in $(git ls-files 'rust/gate/*Cargo.toml' 'rust/guard/*Cargo.toml'); do d=$(dirname $m); p=$(sed -n 's/^name *= *"\(.*\)"/\1/p' $m | head -1); f=$o/$p.log
[ -f $f ] || { [ "$1" = modules ] || printf '%s\tnone\n' $d; continue; }
s=$(awk -F'\t' -v d=$d '$1==d{print $3}' $o/rows.tsv | tail -1)
awk -v d=$d -v s=$s -v w=$1 'function e(){if(t!=""&&g){m=t;sub(/::[^:]*$/,"",m);n[m]++;if(t!~/e2e/)u++} g=0} /^test result/{next} /^test /{e();t=$2;c++} /SPY git$/{g++;G++} END{e();if(w=="modules"){for(m in n)print d,m,n[m]}else printf "%s\t%d\t%s\t%d\t%d\n",d,G,s,c,u}' $f; done
