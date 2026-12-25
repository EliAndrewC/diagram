#!/usr/bin/env bash
# The commits on main that a landing made itself, by UTC month: those whose subject carries the landing's mark, "(make land)" or
# "(make land, ...", reverts and commits headed by a task id left out.
# Run: bash landing-commits.sh <since, ISO UTC> <until, ISO UTC> [<ref, origin/main>]
set -euo pipefail
export TZ=UTC
git log "${3:-origin/main}" --since="$1" --until="$2" --date=format-local:%Y-%m --format='%cd %s' \
  | awk '/\(make land[,)]/ && $2 != "Revert" && !($2 ~ /^[0-9][0-9][0-9]$/ && $3 ~ /^T[0-9]/) {n[$1]++}
         {all[$1]++}
         END {for (m in all) print m "\t" n[m] + 0 "\t" all[m]}' | sort
