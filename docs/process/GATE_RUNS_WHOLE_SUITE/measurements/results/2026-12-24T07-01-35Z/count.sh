#!/usr/bin/env bash
# The gate guard's firings by event and rule, whose token each escape carried, and the tasks landed in the window. Read-only.
# Usage: count.sh <since YYYY-MM-DD> <until YYYY-MM-DD, that day left out>, from the root of a project tree.
set -euo pipefail
full=$(make -s guard-log GUARD=gate SINCE="$1" FULL=1)
rows=$(grep -E '^[0-9]{4}-' <<<"$full" | awk -v u="$2" '$1 < u')
printf 'event/rule\tcount\n'
awk 'NF { n[$4]++ } END { for (k in n) printf "%s\t%d\n", k, n[k] }' <<<"$rows" | sort
# an escape is the guard's own where GATE_OK stands in its command as a whole token, not only as the tail of a longer one
awk -v u="$2" '
  function done_row() { if (esc) { if (body ~ /(^|[^A-Z_])GATE_OK/) own++; else tail++ } esc = 0; body = "" }
  /^[0-9][0-9][0-9][0-9]-/ { done_row(); esc = ($1 < u && $4 ~ /^escaped/); next }
  esc { body = body "\n" $0 }
  END { done_row(); printf "escapes on GATE_OK itself\t%d\nescapes on a longer token ending in it\t%d\n", own, tail }' <<<"$full"
printf 'tasks named by the subjects of the commits on develop in the window\t%s\n' \
  "$(git log develop --since="$1T00:00:00Z" --until="$2T00:00:00Z" --format=%s | grep -oE '\b[0-9]{3} T[0-9]+' | sort -u | wc -l)"
