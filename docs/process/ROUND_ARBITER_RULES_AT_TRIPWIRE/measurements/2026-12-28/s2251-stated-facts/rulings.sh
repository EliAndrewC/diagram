#!/usr/bin/env bash
# The round arbiter's rulings since a UTC time, one JSON row each, from every file that holds them, and beside each the later
# rulings that name it: the list S2251 read for rulings that rested on a fact that did not hold. Run from a checkout's root:
#   bash rulings.sh 2026-11-28T04:22 > rulings.jsonl
#   bash rulings.sh 2026-11-28T04:22 pairs
set -euo pipefail
since="$1"
rows() {
  { git ls-files 'specs/*arbiter.jsonl' 'specs/*rulings/*.jsonl' | xargs cat
    git grep -l '^## Rulings' -- specs | xargs grep -h '^{"trigger"'; } |
    jq -c -R 'fromjson? | select(.ruling != null)' |
    jq -sc --arg since "$since" 'map(select(.utc >= $since)) | unique_by(.trigger, .utc) | sort_by(.utc) | .[]'
}
if [ "${2:-}" = pairs ]; then
  rows | jq -s -r '. as $a | range(0; length) as $i | $a[$i] as $r
    | [$a[$i + 1:][] | select(.trigger != $r.trigger)
       | select(((.asked // "") + " " + .why + " " + .what) | contains($r.trigger)) | .trigger] | unique
    | select(length > 0) | "\($r.trigger)\t\($r.ruling)\t\(join(" "))"'
else
  rows
fi
