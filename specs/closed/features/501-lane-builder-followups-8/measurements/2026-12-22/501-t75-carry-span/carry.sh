#!/usr/bin/env bash
# carry.sh <from> <to>: each lost swap's carry of a hand-in, from the `Phase` lines of l7r-events/ (times as they stand there, ISO):
# the seconds from its `settle` line's end to its `tick` line's start, where the generated records are written and nothing else is
# timed but the crossed-change compile, said apart. One line a carry: task, tree, when, seconds, compile seconds; then the summary.
set -euo pipefail
cd "$(git rev-parse --git-common-dir)/l7r-events"
cat ./*.jsonl | jq -Rr --arg a "$1" --arg b "$2" '
  fromjson? | select(.ev=="Phase" and .src=="hand-in" and .t0>=$a and .t0<$b)
  | select(.step|IN("settle","tick","compile","swap","carry","end"))
  | def s: (.[0:19]+"Z"|fromdate) + (.[20:23]|tonumber/1000);
  [(.clone|sub(".*/";"")), .feature[0:3]+" "+(.task//""), (.t0|s), (.t1|s), .step, .code, .t0] | @tsv' \
  | sort -t$'\t' -k1,1 -k3,3n -k4,4n -u | awk -F'\t' '
  { k=$1 }
  $5=="carry" { on[k]=1; comp[k]=0; next }
  $5=="settle" { end[k]=$4; next }
  $5=="compile" { comp[k]+=$4-$3; next }
  $5=="tick" && on[k] { printf "%s\t%s\t%s\t%.0f\t%.0f\n",$2,k,$7,$3-end[k],comp[k]; v[++n]=$3-end[k]-comp[k]; on[k]=0; next }
  $5=="swap" { if ($6==0) won++; else { lost++; run[k]++ ; if (run[k]==4) stop++ } next }
  $5=="end" { run[k]=0; on[k]=0 }
  END { for(i=2;i<=n;i++){x=v[i];for(j=i-1;j>0&&v[j]>x;j--)v[j+1]=v[j];v[j+1]=x}
        printf "carries %d: median %.0f s, p90 %.0f s, most %.0f s, sum %.0f min; swaps won %d, lost %d; stopped at 4 lost %d\n",n,v[int((n+1)/2)],v[int(n*.9+.5)],v[n],s(n)/60,won,lost,stop }
  function s(n, i,t){for(i=1;i<=n;i++)t+=v[i];return t}'
