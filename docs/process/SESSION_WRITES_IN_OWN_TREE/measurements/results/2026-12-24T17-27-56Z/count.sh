#!/usr/bin/env bash
# The main-tree guard's firings by rule, and what its refusals of a named mirror named. Read-only.
# Usage: count.sh <since YYYY-MM-DD> <until YYYY-MM-DD, that day left out>, from the root of a project tree.
set -euo pipefail
full=$(mktemp); trap 'rm -f "$full"' EXIT
make -s guard-log GUARD=main-tree SINCE="$1" FULL=1 | awk -v u="$2" '/^[0-9]{4}-/ { on = ($1 < u) } on' > "$full"
rows=$(grep -E '^[0-9]{4}-.*main-tree' "$full")
printf 'what\tcount\n'
printf 'first firing in the log read\t%s\n' "$(awk 'NR == 1 { print $1 }' <<<"$rows")"
printf 'firings\t%s\n' "$(wc -l <<<"$rows")"
grep -oE '(blocked|rewrote|escaped)/[A-Za-z_-]+' <<<"$(cut -c1-90 <<<"$rows")" | sort | uniq -c | awk '{ print $2 "\t" $1 }'
grep -E '^ +context: ' "$full" | sed 's/^ *context: //' \
  | jq -r 'select(.reason == "named-main") | [.context.targets[] | select(.class == "main" and .how == "named") | .path // "unplaced"][0]' \
  | sed -E 's#^/diagram/\.git/page-sessions/.*#the page runner records, .git/page-sessions/#; s#^/diagram/\.git/l7r-.*#records under .git/l7r-#; s#^/diagram/\.git/worktrees/.*#a tree own directory, .git/worktrees/#; s#^/diagram/\.git/.*#another file of .git/#; s#^/diagram/\.tooling/.*#.tooling/#; s#^/diagram/.*#another file of the mirror#' \
  | sort | uniq -c | awk '{ n = $1; $1 = ""; print "named-main, first target:" $0 "\t" n }'
printf 'tasks named by the subjects of the commits on develop in the window\t%s\n' \
  "$(git log develop --since="$1T00:00:00Z" --until="$2T00:00:00Z" --format=%s | grep -oE '\b[0-9]{3} T[0-9]+' | sort -u | wc -l)"
