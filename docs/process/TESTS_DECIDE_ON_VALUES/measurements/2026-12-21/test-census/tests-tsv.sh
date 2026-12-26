#!/usr/bin/env bash
# 491 T24 (477 T624's script): one row a test from one or more passes of run-binaries.sh: crate, test, serial seconds (the least of
# the passes: a loaded host only adds), event of the last pass. Usage: tests-tsv.sh <pass dir>...
for d in "$@"; do while IFS=$'\t' read -r c b rc wall l0 l1; do
  grep '^{' "$d/$b.json" | jq -r --arg c "$c" 'select(.type=="test" and (.event=="ok" or .event=="failed")) | [$c, .name, (.exec_time // -1), .event] | @tsv'
done < "$d/walls.tsv"; done |
  awk -F'\t' -v OFS='\t' '{k=$1 OFS $2; if (!(k in t) || $3+0 < t[k]) t[k]=$3+0; e[k]=$4} END {for (k in t) printf "%s\t%.4f\t%s\n", k, t[k], e[k]}' | sort -t$'\t' -k3,3gr
