#!/bin/bash
# each run's build seconds, net of slot waits: the gate's own Phase build rows between the run's start and the next run's in the same tree
W=/tmp/standalone-s158
while IFS=$'\t' read -r label t tgt mode cr rc wall cpu load iso env; do
  end=$(date -u -d "$iso UTC + $(echo "${wall#wall=}+0.999" | bc | cut -d. -f1) seconds" +%Y-%m-%dT%H:%M:%S)
  b=$(jq -r --arg a "$iso" --arg z "$end" 'def s: (.[0:19]+"Z"|fromdateiso8601)+(("0."+.[20:23])|tonumber); select(.ev=="Phase" and .step=="build" and .t0>=$a and .t0<=$z) | "\((.t1|s)-(.t0|s)) \(.compiled)"' $W-$t/.git/l7r-events/*.jsonl | awk '{s+=$1;n+=$2} END{printf "%.1f\t%d",s,n}')
  h=$(awk '/^Cache hits  /{h=$3} /^Cache misses  /{m=$3} END{if(h!="")print h"/"h+m; else print "-"}' $W-stats-$label.txt 2>/dev/null)
  printf '%-20s %s %-4s %s build=%s cpu=%s hits=%s %s\n' "$label" "$t" "$tgt" "$rc" "$b" "${cpu#cpu=}" "${h:--}" "$load"
done < $W-raw.tsv
