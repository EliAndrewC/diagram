#!/usr/bin/env bash
# 477 T624: the per-crate table - serial per-test spread, serial and parallel binary walls, correctness-tier runs.
S=$1  # the scratch directory holding ser-tests.tsv, ser/walls.tsv, par2/walls.tsv, par/walls.tsv, checktier-test.tsv
awk -F'\t' '{c=$1; t=$5+0; n[c]++; s[c]+=t; if(t>=1){a[c]++; sa[c]+=t} if(t>=0.1){b[c]++; sb[c]+=t} if(t>=0.01){d[c]++; sd[c]+=t}}
  END {for(c in n) printf "%s\t%d\t%.1f\t%d (%.0f%%)\t%d (%.0f%%)\t%d (%.0f%%)\n", c, n[c], s[c], a[c], (s[c]?100*sa[c]/s[c]:0), b[c], (s[c]?100*sb[c]/s[c]:0), d[c], (s[c]?100*sd[c]/s[c]:0)}' "$S/ser-tests.tsv" | sort > "$S/t-spread"
for r in ser par2 par; do awk -F'\t' '{w[$1]+=$4} END{for(c in w) printf "%s\t%.1f\n", c, w[c]}' "$S/$r/walls.tsv" | sort > "$S/t-$r"; done
awk -F'\t' '{n[$1]++; s[$1]+=$2} END{for(c in n) printf "%s\t%d\t%.0f\n", c, n[c], s[c]}' "$S/checktier-test.tsv" | sort > "$S/t-ct"
echo "| crate | tests | serial sum s | >=1 s (share of sum) | >=100 ms | >=10 ms | serial wall s | parallel wall s, load 12-29 | parallel wall s, load 50-100 | tier runs | tier s |"
echo "|---|---|---|---|---|---|---|---|---|---|---|"
join -t$'\t' "$S/t-spread" "$S/t-ser" | join -t$'\t' - "$S/t-par2" | join -t$'\t' - "$S/t-par" | join -t$'\t' -a1 -e 0 -o auto - "$S/t-ct" |
  sort -t$'\t' -k3 -gr | awk -F'\t' '{printf "| %s |", $1; for(i=2;i<=NF;i++) printf " %s |", $i; print ""}'
