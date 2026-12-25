#!/bin/bash
# The fix-ups their builders merged into staging, and the takings of main, clean and stopped. Read-only.
#   fixup-merges.sh <since> <until, not included>   (UTC days, YYYY-MM-DD)
set -euo pipefail
common=$(git rev-parse --path-format=absolute --git-common-dir)
subjects=$(TZ=UTC git log refs/heads/staging --first-parent --since="$1T00:00:00Z" --until="$2T00:00:00Z" --format=%s | grep '^take fix-up: batch ' || true)
count() { printf '%s\t%s\n' "$1" "$2"; }
printf 'what\tcount\n'
count 'fix-ups merged by their builder' "$(grep -c . <<<"$subjects" || true)"
count 'of them a conflict resolved' "$(grep -c 'its conflict resolved' <<<"$subjects" || true)"
jq -r --arg s "$1" --arg u "$2" 'select(.event=="take-main" and .utc >= $s and .utc < $u) | if ((.conflict // [])|length) > 0 then "stopped" else "clean" end' "$common/l7r-lane/lane.jsonl" \
  | sort | uniq -c | awk 'BEGIN{OFS="\t"} {print "takings of main " $2, $1}'
