#!/usr/bin/env bash
# The builder-stop guard's log entries by owner, event and rule: all of them, then those in the span of the last 50 landed tasks.
# Run from a tree of the repository: bash firings.sh
set -uo pipefail
L=~/.claude/guard-log; T=$(mktemp); trap 'rm -f "$T"' EXIT
{ for f in "$L"/archive/*.tar.gz; do tar -xzOf "$f" | jq -c 'select(.guard=="builder-stop")'; done
  find "$L" -maxdepth 1 -name '2026*.json' -print0 | xargs -0 cat | jq -c 'select(.guard=="builder-stop")'; } > "$T"
START=$(git log develop --format='%ct %s' | grep -E '^[0-9]+ [0-9]{3} T[0-9]+:' | sed -n '50p' | cut -d' ' -f1)
SINCE=$(date -u -d "@$START" +%FT%TZ)
count() { jq -r --arg s "$1" 'select(.utc>=$s)|(if (.transcript|startswith("/tmp")) then "test" else "agent" end)+" "+.event+"/"+.rule' "$T" | sort | uniq -c; }
echo "all, $(jq -r .utc "$T" | sort | sed -n '1p;$p' | paste -sd' ' | sed 's/ / to /')"; count 0
echo "the last 50 landed tasks, since $SINCE"; count "$SINCE"
