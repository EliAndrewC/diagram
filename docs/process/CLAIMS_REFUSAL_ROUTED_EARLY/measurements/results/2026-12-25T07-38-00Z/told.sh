#!/usr/bin/env bash
# The hand-ins told as owing a claims check, and the hold files of batches that held a change out for one: told.sh <the lane's directory>.
L="${1:?the lane directory}"
printf 'utc\ttask\tclaims\n'
jq -Rr 'fromjson? | select(.event == "owed" and .handed_in != null and .claims != null)
  | [.utc, "\(.feature) \(.tasks | join(","))", (.claims | length)] | @tsv' "$L/lane.jsonl"
printf 'hold files\t-\t%s\n' "$(find "$L/attempts" -name '*.claims-*.log' | wc -l)"
