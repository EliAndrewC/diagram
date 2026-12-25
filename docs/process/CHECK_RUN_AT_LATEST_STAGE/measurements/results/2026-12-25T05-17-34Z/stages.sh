#!/usr/bin/env bash
# stages.sh <from> <to>: what promotion and validation ran and went red on, from the lane's log, and what a hand-in took, from the
# event log. Read-only; run from any tree of the repository.
git=$(git rev-parse --git-common-dir)
runs() { jq -c --arg a "$1" --arg b "$2" 'select(.event=="run" and .utc>=$a and .utc<$b)' "$git/l7r-lane/lane.jsonl"; }
echo "promotion, whole runs: runs, red, median minutes, 90th percentile"
runs "$1" "$2" | jq -rs 'map(select(.tier=="check"))|(map(.minutes)|sort) as $m
  |[length,(map(select(.code!=0))|length),$m[(length/2|floor)],$m[(length*9/10|floor)]]|@tsv'
echo "promotion, red runs by the check that was red"
runs "$1" "$2" | jq -r 'select(.tier=="check" and .code!=0)|(.red//[])[]' | sort | uniq -c | sort -rn
echo "validation: attempts, red, first and last"
runs "$1" "$2" | jq -rs 'map(select(.batch!=null))|[length,(map(select(.code!=0))|length),.[0].utc,.[-1].utc]|@tsv'
echo "validation, red attempts holding a red of each kind (an attempt may hold several)"
runs "$1" "$2" | jq -r 'select(.batch!=null and .code!=0)|[(.red//[])[]
  |if startswith("first-pass") then "first pass (records, plan, push checks)"
   elif startswith("hooks ") then "guard suite"
   elif test("^[^ ]+ lint") then "lint" elif test("^[^ ]+ cover") then "coverage run, its tests among it"
   elif test("^[^ ]+ (test|build)") then "test or build" else "other" end]|unique[]' | sort | uniq -c | sort -rn
echo "hand-ins, whole: times, not finished (code not 0), median seconds, 90th percentile"
find "$git/l7r-events" -maxdepth 1 -name '*.jsonl' -newermt "$1" -print0 | xargs -0 grep -ah '"src":"hand-in","step":"end"' \
  | jq -rs --arg a "$1" --arg b "$2" 'def s: (.[0:19]+"Z"|fromdate);
  map(select(.t0>=$a and .t0<$b))|(map((.t1|s)-(.t0|s))|sort) as $m
  |[length,(map(select(.code!=0))|length),$m[(length/2|floor)],$m[(length*9/10|floor)]]|@tsv'
