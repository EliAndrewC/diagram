#!/bin/bash
# How the lane's red changes were taken off a shared branch, by UTC day. Read-only.
#   ejections.sh <since> <until, not included>   (UTC days, YYYY-MM-DD)
set -euo pipefail
common=$(git rev-parse --path-format=absolute --git-common-dir)
within='select(.utc >= $s and .utc < $u) | .utc[0:10] as $d'
{
  jq -r --arg s "$1" --arg u "$2" "select(.event==\"revert\") | $within | [\$d, \"reverted\"], (if (.with|length)>0 then [\$d, \"reverted-with-later\"] else empty end) | @tsv" "$common/l7r-lane/lane.jsonl"
  jq -r --arg s "$1" --arg u "$2" "select(.event==\"owed\" and .why==\"reverts-develop\") | $within | [\$d, \"develop-held-red\"] | @tsv" "$common/l7r-lane/lane.jsonl"
  jq -r --arg s "$1" --arg u "$2" "select(.event==\"held-out\") | $within | [\$d, \"held-out\"], (if (.built_on|length)>0 then [\$d, \"held-out-with-later\"] else empty end) | @tsv" "$common/l7r-lane/lane.jsonl"
  jq -r --arg s "$1" --arg u "$2" "select(.why==\"on-top\") | $within | [\$d, (if (.attempt|test(\"develop holds the change\")) then \"on-top-develop-holds\" else \"on-top-foreign-file\" end)] | @tsv" "$common/l7r-lane/repairs.jsonl"
  jq -r --arg s "$1" --arg u "$2" "select(.why==\"revert\") | $within | [\$d, \"revert-not-made\"] | @tsv" "$common/l7r-lane/repairs.jsonl"
  jq -r --arg s "$1" --arg u "$2" "select(.why==\"with\") | $within | [\$d, \"ejected-with\"] | @tsv" "$common/l7r-lane/repairs.jsonl"
} | sort | uniq -c | awk 'BEGIN{OFS="\t"; print "day","what","count"} {print $2,$3,$1}'
