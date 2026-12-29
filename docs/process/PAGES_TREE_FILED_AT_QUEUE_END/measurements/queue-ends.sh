#!/bin/bash
# How each page-session queue's own filing went, by UTC day: queue-ends.sh <since YYYY-MM-DD> <until YYYY-MM-DD, that day included>
set -eu
cd "$(git rev-parse --path-format=absolute --git-common-dir)/page-sessions"
printf 'day\toutcome\tcount\n'
for f in run-*.log; do
  day=$(date -u -r "$f" +%F)
  if [[ $day < $1 || $day > $2 ]]; then continue; fi
  line=$(grep -m1 -E '^filed( rc=|: not run)' "$f") || continue
  case $line in
    'filed rc=0:'*) how='filed' ;;
    'filed: not run'* | *'no subcommand land'*) how='the build could not run the filing' ;;
    *'is not the pages tree'* | *'is no tree that the project files'*) how='tree refused as no pages tree' ;;
    *'STOPPED - refs/heads/staging unmoved'*) how='stopped on a conflict' ;;
    *'refused - nothing filed'*) how='refused by a check of the filing' ;;
    *) how='other' ;;
  esac
  printf '%s\t%s\n' "$day" "$how"
done | sort | uniq -c | awk '{n=$1; sub(/^ *[0-9]+ /, ""); print $0 "\t" n}'
