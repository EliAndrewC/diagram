#!/bin/sh
# What the sweeps removed since a day, by the reason the guard log gives (removals and GB, largest first), the removals by what
# started them, and the share of the build cache's disk free now. Run from the repository's root: sh count.sh <YYYY-MM-DD>
make -s guard-log GUARD=scratch-sweep SINCE="$1" FULL=1 | sed -n 's/^    context: //p' |
  jq -r 'select(.why) | ["why", .why, .bytes // 0], ["by", .by // "the sweep", .bytes // 0] | @tsv' |
  awk -F'\t' -v OFS='\t' '{ n[$1 FS $2]++; b[$1 FS $2] += $3 } END { for (k in n) printf "%s\t%d\t%.1f\n", k, n[k], b[k] / 1e9 }' |
  sort -t"$(printf '\t')" -k1,1r -k4,4nr
df -B1 --output=size,avail "$HOME/.cache/l7r-cargo-target" | awk -v OFS='\t' 'NR == 2 { printf "free\tpercent of the disk\t-\t%.1f\n", 100 * $2 / $1 }'
