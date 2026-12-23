#!/usr/bin/env bash
# steps.sh <from> <to>: the hand-in's Phase lines of l7r-events between two UTC times: per step the count, red count, median, p90, the most and the sum in seconds
d=$(git rev-parse --git-common-dir)/l7r-events
grep -h '"src":"hand-in"' "$d"/*.jsonl | jq -r --arg a "$1" --arg b "$2" 'select(.t0>=$a and .t0<$b)|def s: (.[0:19]+"Z"|fromdate)+(.[20:23]|tonumber)/1000; [.step,((.t1|s)-(.t0|s)),.code]|@tsv' | sort -t$'\t' -k1,1 -k2,2n | awk -F'\t' '
function out(){ if(n) printf "%-22s n=%-5d red=%-4d med=%-8.1f p90=%-8.1f max=%-8.1f sum_min=%.1f\n",s,n,r,v[int((n+1)/2)],v[int(n*0.9)?int(n*0.9):1],v[n],t/60 }
$1!=s{out(); s=$1;n=r=t=0} {v[++n]=$2;t+=$2;if($3!=0)r++} END{out()}'
