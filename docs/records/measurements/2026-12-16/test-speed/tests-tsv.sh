#!/usr/bin/env bash
# 477 T624: one row a test from a run directory's libtest JSON: crate, binary, test, event, seconds.
d=$1
while IFS=$'\t' read -r c b rc wall l0 l1; do
  grep '^{' "$d/$b.json" | jq -r --arg c "$c" --arg b "$b" 'select(.type=="test" and (.event=="ok" or .event=="failed")) | [$c, $b, .name, .event, (.exec_time // -1)] | @tsv' 2>/dev/null
done < "$d/walls.tsv"
