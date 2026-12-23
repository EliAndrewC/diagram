#!/usr/bin/env bash
# The minutes of each lane attempt an owed claim with no check in flight stopped: minutes.sh <the lane's directory>.
L="${1:?the lane directory}"
jq -Rr 'fromjson? | select(.event == "run" and .attempt != null) | [.attempt, .minutes] | @tsv' "$L/lane.jsonl" |
  while IFS=$'\t' read -r f m; do
    grep -qsF 'a claim is owed a check and none is in flight' "$f" && printf '%s\t%s\n' "$(basename "$f")" "$m"
  done | sort -t$'\t' -k2,2n
