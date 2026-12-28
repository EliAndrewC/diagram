#!/bin/sh
# The answers in which a closed task says what it is judged by, to be read for a second thing that must not get worse.
# Run from the repository's root: sh second-thing.sh [<how many tasks>] | bytes
lists=docs/process/question-lists
if [ "$1" = bytes ]; then
  for l in measurements speed-ups token-efficiency; do
    printf '%s\t%s\n' "$l" "$(grep 'NO_SINGLE_MEASURE_IS_THE_AIM' "$lists/$l.md" | wc -c)"
  done
  exit
fi
git log --format= --name-only --diff-filter=AR -- specs/closed/standalone-tasks | awk 'NF && !seen[$0]++' | while read -r f; do
  [ -f "$f" ] || continue
  awk -v f="$f" '
    /^[0-9]+\. \*\*/ { on = /What will be decided from it|What does the faster way give up|What is lost where less is read/ }
    on && /\*\*Answer\*\*/ && !/\*\*Answer\*\*: </ { sub(/^ *- \*\*Answer\*\*: /, ""); print f "\t" $0 }' "$f"
done | awk -F '\t' -v n="${1:-10}" '!($1 in seen) { if (++k > n) exit; seen[$1] = 1 } { print }'
