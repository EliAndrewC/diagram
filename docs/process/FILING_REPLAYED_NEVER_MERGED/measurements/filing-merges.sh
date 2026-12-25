#!/usr/bin/env bash
# Each filing of a filing tree that staging took as a merge, by UTC day, and how many of those merges had two merge bases or more.
# Run: bash filing-merges.sh <since, ISO UTC> <until, ISO UTC> [<ref, staging>]
set -euo pipefail
export TZ=UTC
git log "${3:-staging}" --first-parent --merges --since="$1" --until="$2" --date=format-local:%Y-%m-%d --format='%cd %P %s' \
  | grep -E '^[0-9-]+ [0-9a-f]+ [0-9a-f]+ file-staged: the clone.s [0-9a-f]+ filed onto staging ' \
  | while read -r day tip head _; do
      echo "$day $(git merge-base --all "$tip" "$head" | wc -l)"
    done | awk '{n[$1]++; if ($2 > 1) c[$1]++} END {for (d in n) print d "\t" n[d] "\t" c[d] + 0}' | sort
