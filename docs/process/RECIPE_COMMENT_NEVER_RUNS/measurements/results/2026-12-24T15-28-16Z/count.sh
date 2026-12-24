#!/usr/bin/env bash
# The refusals of a recipe comment that would run, and the recipe comments the tracked Makefiles hold. Read-only.
# Usage: count.sh <since YYYY-MM-DD> <until YYYY-MM-DD, that day left out>, from the root of a project tree.
set -euo pipefail
rows=$(make -s guard-log GUARD=guard-file SINCE="$1" | grep -E '^[0-9]{4}-' | awk -v u="$2" '$1 < u')
printf 'what\tcount\n'
printf 'first firing of the guard in the log read\t%s\n' "$(awk 'NR == 1 { print $1 }' <<<"$rows")"
printf 'firings of the guard, every rule\t%s\n' "$(wc -l <<<"$rows")"
printf 'refusals, recipe-comment-substitution\t%s\n' "$(awk '$4 == "blocked/recipe-comment-substitution"' <<<"$rows" | wc -l)"
mapfile -t files < <(git ls-files -- Makefile '*/Makefile' '*.mk')
printf 'Makefiles tracked (*.mk with them)\t%s\n' "${#files[@]}"
comments=$(grep -hP '^\t\s*@?\s*:\s+"' "${files[@]}" || true)
printf 'recipe comments in double quotes\t%s\n' "$(grep -c . <<<"$comments" || true)"
printf 'of them, not closed on their own line\t%s\n' "$(grep -cvP '^\t\s*@?\s*:\s+"(?:[^"\\]|\\.)*"' <<<"$comments" || true)"
printf 'of them, holding an unescaped backtick, $$( or $${ in the string\t%s\n' \
  "$(grep -cP '^\t\s*@?\s*:\s+"(?:[^"\\]|\\.)*?(?:`|(?<!\\)\$\$[({])' <<<"$comments" || true)"
printf 'tasks named by the subjects of the commits on develop in the window\t%s\n' \
  "$(git log develop --since="$1T00:00:00Z" --until="$2T00:00:00Z" --format=%s | grep -oE '\b[0-9]{3} T[0-9]+' | sort -u | wc -l)"
