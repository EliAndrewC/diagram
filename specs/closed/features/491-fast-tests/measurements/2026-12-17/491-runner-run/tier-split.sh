#!/usr/bin/env bash
# 491 T02 (plan D3, spec US2 scenarios 1 and 3): the correctness tier's step split over a window, read from the event log's
# check-tier Phase lines, each step with the host's mean 1-minute load over its lines (the sampler's load1, 10 s apart).
# Usage: tier-split.sh <window start, ISO> <window end, ISO> [<crate dir>]   (with a crate dir, its test-step runs alone: the suites and the build side are no crate's)
set -euo pipefail
echo -e "side\tstep\tlines (test: runs)\tminutes\tmean load1"
from=$1; to=$2; crate=${3:-}
ev=/diagram/.git/l7r-events; tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
cat "$ev"/samples/mem-samples.1.jsonl "$ev"/samples/mem-samples.jsonl 2>/dev/null |
  jq -r 'select(.load1 != null) | [(.utc|fromdateiso8601), .load1] | @tsv' | sort -n > "$tmp/load.tsv"
grep -ah '"make":"check-tier"' "$ev"/*.jsonl |
  jq -r --arg f "$from" --arg t "$to" 'def ep: sub("\\.[0-9]+Z$";"Z")|fromdateiso8601;
    select(.ev=="Phase" and .t0 >= $f and .t0 < $t) | [.step, (.t0|ep), (.t1|ep), .t0, ((.crates // [])|join(","))] | @tsv' | sort -t$'\t' -k2,2n > "$tmp/ph.tsv"
# Each line's mean load: the samples inside [t0, t1], or the nearest one before t1 where none falls inside.
awk -F'\t' -v crate="$crate" 'NR==FNR { lt[++n]=$1; lv[n]=$2; next }
  function load(a, b,   i, s, k, last) { s=0; k=0; last=-1
    for (i=lo; i<=n && lt[i] <= b; i++) { if (lt[i] >= a) { s+=lv[i]; k++ } last=lv[i] }
    return k ? s/k : last }
  { a=$2; b=$3; d=b-a; while (lo < n && lt[lo+1] < a-60) lo++
    l=load(a, b); step=$1
    if (step=="test") { if (d > tw[$4]) { tw[$4]=d; tl[$4]=l } if (crate!="" && index(","$5",", ","crate",")) hold[$4]=1; next }
    s[step]+=d; c[step]++; ls[step]+=l*d }
  END {
    for (r in tw) { if (crate!="" && !(r in hold)) continue; s["test"]+=tw[r]; c["test"]++; ls["test"]+=tl[r]*tw[r] }
    for (k in s) { if (crate!="" && k!="test") continue; side = (k=="test" || k=="suite" || k=="guard-cases") ? "test-side" : "build-side"
      printf "%s\t%s\t%d\t%.1f\t%s\n", side, k, c[k], s[k]/60, (s[k] && ls[k] >= 0) ? sprintf("%.1f", ls[k]/s[k]) : "-" } }' "$tmp/load.tsv" "$tmp/ph.tsv" | sort -k1,1r -k4,4nr
[ -z "$crate" ] || exit 0
# The suites of one run run several at once, so their summed minutes are not the tier's wall: their intervals merged.
awk -F'\t' '$1=="suite" { print $2 "\t" $3 }' "$tmp/ph.tsv" | sort -n |
  awk -F'\t' '{ if ($1 > e) { w += e - s; s=$1; e=$2 } else if ($2 > e) e=$2 } NR==1 { s=$1; e=$2; w=0 } END { w += e - s; printf "test-side\tsuite (merged wall)\t-\t%.1f\t-\n", w/60 }'
