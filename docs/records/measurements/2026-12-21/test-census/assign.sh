#!/usr/bin/env bash
# 491 T24: each test's task by assign.rules. Usage: assign.sh <assign.rules> <tests.tsv: crate, test, s> <spy.tsv>   (task key, crate, test, ms, starts)
awk -F'\t' -v OFS='\t' 'FILENAME==ARGV[1]{ if($0!~/^#/){ n++; k[n]=$1; c[n]=$2; t[n]=$3 } next }
  FILENAME==ARGV[2]{ g[$1 FS $2]=($3>0 ? "git " $3 : ($4>0 ? "sleep" : ($5>0 ? "other " $5 : "none"))); next }
  { cr=$1; sub(/^rust\/gate\/crates\//,"",cr); for(i=1;i<=n;i++) if(cr ~ c[i] && $2 ~ t[i]) { print k[i], $1, $2, sprintf("%.0f",$3*1000), (($1 FS $2) in g ? g[$1 FS $2] : "-"); next } }' "$1" "$3" "$2"
