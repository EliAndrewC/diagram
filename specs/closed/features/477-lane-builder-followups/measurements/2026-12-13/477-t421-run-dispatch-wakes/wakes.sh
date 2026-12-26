#!/usr/bin/env bash
# 477 T421: the coordinator's wakes beside the tasks ticked, over a window, read-only - the method of 477 T416's baseline
# (plan-done.md, T416): a wake is a `user` entry of the coordinator's transcript with no tool result, classified by its text
# (classify.jq beside this file); tasks are counted from the `ticked` commits of origin/main and develop (a commit naming
# several tasks counts each); the lane log's run-dispatch moves are listed whole.
# Run: A=<ISO UTC> B=<ISO UTC> [TRANSCRIPT=<coordinator .jsonl>] bash wakes.sh   (from any tree of the repo)
set -euo pipefail
A=${A:?start, ISO UTC}; B=${B:?end, ISO UTC}
TRANSCRIPT=${TRANSCRIPT:-$HOME/.claude/projects/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51.jsonl}
HERE=$(cd "$(dirname "$0")" && pwd)
TOP=$(git rev-parse --show-toplevel)
LANE=$(cd "$TOP" && cd "$(git rev-parse --git-common-dir)" && pwd)/l7r-lane/lane.jsonl
TMP=$(mktemp)
grep '"type":"user"' "$TRANSCRIPT" | jq -c --arg a "$A" --arg b "$B" 'select(.type=="user" and .timestamp>=$a and .timestamp<$b)
  | {t:.timestamp, c:(if (.message.content|type)=="string" then .message.content
       else ([.message.content[]|select(.type!="tool_result")|(.text//.type)]|join(" ")) end),
     tr:(if (.message.content|type)=="array" then ([.message.content[]|select(.type=="tool_result")]|length) else 0 end)}' > "$TMP"
echo "window $A .. $B ($(echo "scale=2; ($(date -u -d "$B" +%s) - $(date -u -d "$A" +%s)) / 3600" | bc) h)"
echo "-- wakes by kind"
jq -r --arg a "$A" --arg b "$B" -f "$HERE/classify.jq" "$TMP" | sort | uniq -c
echo "   total $(jq -r --arg a "$A" --arg b "$B" -f "$HERE/classify.jq" "$TMP" | wc -l)"
ticks() { git -C "$TOP" log "$1" --since="$A" --until="$B" --format=%s | grep ' ticked' || true; }
for r in origin/main develop; do
  echo "-- $r: $(ticks $r | wc -l) ticked commits, $(ticks $r | sed 's/ ticked.*//' | tr ',' '\n' | grep -c 'T[0-9]' || true) tasks"
done
echo "-- develop's promotions (tasks reaching develop by the correctness tier)"
ticks develop | grep 'promoted onto develop' || true
echo "-- the lane log's run-list moves"
jq -r --arg a "$A" --arg b "$B" 'select(.utc>=$a and .utc<$b and .event=="move" and (.move|test("^run-")))
  | [.utc, .move, .task, (.owes|tostring), (.said // "" | .[0:120])] | @tsv' "$LANE"
rm -f "$TMP"
