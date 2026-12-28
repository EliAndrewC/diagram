#!/usr/bin/env bash
# walls.sh <from> [<to>]: the wall seconds of each whole run of lane_tier's tests, by the event logs: runs, middle, a day
cd "$(git -C /diagram rev-parse --path-format=absolute --git-common-dir)/l7r-events"
grep -ah '"ev":"Phase"' ./*.jsonl | jq -Rrc --arg a "$1" --arg b "${2:-9}" '(fromjson? // empty) | select(.t0>=$a and .t0<$b and .step=="test" and .code==0 and (.only|not) and .crates==["rust/gate/crates/lane_tier"]) |
 ((.t1|sub("\\.[0-9]+Z";"Z")|fromdate)-(.t0|sub("\\.[0-9]+Z";"Z")|fromdate))' | sort -n | awk '$1>1{v[++n]=$1;s+=$1} END{print n" runs over 1 s, middle "v[int((n+1)/2)]" s, sum "s" s"}'
