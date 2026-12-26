#!/usr/bin/env bash
# spans.sh <from> <to>: from the hand-ins' Phase lines, one line a run that won its swap: the seconds of its last try, from its
# last apply/carry/resume line's start to its swap's end (what a turn would hold), and from its first line to its end; then the quantiles.
tsv=$(mktemp); trap 'rm -f "$tsv"' EXIT
cd "$(git rev-parse --git-common-dir)/l7r-events"
cat ./*.jsonl | jq -Rr --arg a "$1" --arg b "$2" '
  fromjson? | select(.ev=="Phase" and .src=="hand-in" and .t0>=$a and .t0<$b)
  | def s: (.[0:19]+"Z"|fromdate) + (.[20:23]|tonumber/1000);
  [(.clone|sub(".*/";"")), .feature[0:3]+" "+(.task//""), (.t0|s), (.t1|s), .step, .code] | @tsv' \
  | sort -t$'\t' -k1,1 -k3,3n -k4,4n -u | awk -F'\t' '
  $5=="found"{t0[$1]=$3; a[$1]=$3; lost[$1]=0} $5=="apply"||$5=="carry"||$5=="resume"{a[$1]=$3}
  $5=="swap"{ if($6!=0){lost[$1]++} else {printf "%s\t%s\t%.0f\t%.0f\t%d\n",$2,$1,$4-a[$1],$4-t0[$1],lost[$1]} }' > "$tsv"
for c in 3 4; do cut -f$c "$tsv" | sort -n | awk -v c=$c '{v[NR]=$1;s+=$1}END{printf "%s: n %d median %d p90 %d p99 %d most %d sum %.0f min\n",(c==3?"last try":"whole run"),NR,v[int((NR+1)/2)],v[int(NR*.9+.5)],v[int(NR*.99+.5)],v[NR],s/60}'; done
