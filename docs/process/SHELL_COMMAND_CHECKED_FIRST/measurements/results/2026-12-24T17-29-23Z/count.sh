#!/usr/bin/env bash
# count.sh - the shell-check entries of the guard log, live and archived, as the table of counts.tsv. Read-only; run from anywhere.
L=~/.claude/guard-log
{ for f in "$L"/archive/*.tar.gz; do tar -xzOf "$f"; done; find "$L" -maxdepth 1 -name '2026*.json' -print0 | xargs -0 cat; } |
  jq -r 'select(.guard == "shell-check") | [.utc[0:10], .event, .rule] | @tsv' |
  awk -F'\t' '{n[$2 "\t" $3]++; if (!a || $1 < a) a = $1; if ($1 > b) b = $1}
    END {for (k in n) print k "\t" n[k]; print "days\t" a " to " b "\t-"}' | sort
