#!/usr/bin/env bash
# kept-share.sh: of the tool calls logged in the last two hours, or since task-starts.jsonl last grew where that is later, the share that named
# their task from the kept starts with nothing read again. Every session's hook calls read by one tree, the coordinator's as the pool's
# registry names it (`tree_of`, event_log_hooks.rs), so only that tree's file says anything of them: a builder tree's is written by its make
# steps. Every write of it is a call that read some of the log, so the calls answered by it are those since its last write; a guard that
# read the whole log at each call would write it at each, and show about 0. It is 0 too where the file is missing or stops short of the log's end.
# It says something only once the guard that keeps the file has shipped. NOW=<epoch seconds> ends the two hours there and not at this moment.
set -euo pipefail
common=$(git rev-parse --path-format=absolute --git-common-dir)
log=$common/task-starts.jsonl
tree=$(jq -r 'first(.trees[] | select(.tasks | index("coordinator")) | .tree)' "$common/builder-pool.json")
kept=$(git -C "$tree" rev-parse --path-format=absolute --git-dir)/l7r-kept-starts
iso() { date -u -d "@$1" +%FT%TZ; }
now=${NOW:-$(date +%s)}
from=$(( now - 7200 )); grown=$(stat -c %Y "$log"); [ "$grown" -le "$from" ] || from=$grown
written=none
if [ -f "$kept" ] && [ "$(head -1 "$kept" | cut -d' ' -f4)" = "$(stat -c %s "$log")" ]; then
  written=$(TZ=UTC stat -c %y "$kept"); written=${written:0:10}T${written:11:12}Z
fi
find "$common/l7r-events" -name '*.jsonl' -newermt "@$from" -exec cat {} + |
  awk -F'"' -v from="$(iso "$from")" -v to="$(iso "$now")" -v written="$written" '
    /"ev":"(Pre|Post)ToolUse"/ && $4 >= from && $4 <= to { all++; if (written != "none" && $4 > written) answered++ }
    END { printf "KEPT %.2f: %d of %d calls answered from the kept starts, from %s, last written %s\n", all ? answered / all : 0, answered, all, from, written }'
