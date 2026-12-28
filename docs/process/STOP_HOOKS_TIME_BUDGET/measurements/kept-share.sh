#!/usr/bin/env bash
# kept-share.sh: of the tool calls logged in the last two hours, or since task-starts.jsonl last grew where that is later, the share that named
# their task from the kept starts with nothing read again. Every write of the kept file is a call that read some of the log, so the calls
# answered by it are those since its last write; a guard that read the whole log at each call would write it at each, and show about 0. It is 0
# too where the file is missing or stops short of the log's end. It says something only once the guard that keeps the file has shipped.
set -euo pipefail
common=$(git rev-parse --path-format=absolute --git-common-dir)
log=$common/task-starts.jsonl
kept=$(ls -t "$common"/l7r-kept-starts "$common"/worktrees/*/l7r-kept-starts 2>/dev/null | head -1 || true)
iso() { date -u -d "@$1" +%FT%TZ; }
from=$(( $(date +%s) - 7200 )); grown=$(stat -c %Y "$log"); [ "$grown" -le "$from" ] || from=$grown
[ -z "$kept" ] || written=$(stat -c %Y "$kept")
if [ -z "$kept" ] || [ "$(head -1 "$kept" | cut -d' ' -f4)" != "$(stat -c %s "$log")" ]; then written=$(date +%s); fi
find "$common/l7r-events" -name '*.jsonl' -newermt "@$from" -exec cat {} + |
  awk -F'"' -v from="$(iso "$from")" -v written="$(iso "$written")" '
    /"ev":"(Pre|Post)ToolUse"/ && $4 >= from { all++; if ($4 > written) answered++ }
    END { printf "KEPT %.2f: %d of %d calls answered from the kept starts, from %s, last written %s\n", all ? answered / all : 0, answered, all, from, written }'
