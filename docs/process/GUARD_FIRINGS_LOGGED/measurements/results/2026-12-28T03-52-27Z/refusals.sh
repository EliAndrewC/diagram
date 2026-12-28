#!/usr/bin/env bash
# The refusals a day of each guard and the share of its firings escaped, from the listing on standard input.
# usage: make guard-log SINCE=2026-12-20 FULL=1 | bash refusals.sh 2026-12-20 2026-12-26 > refusals.tsv   (both days counted)
# Left out: rows with no session (the tests' and the Rust commands' rows) and clone-sync's of 2026-12-26T08, a test's (sessions "mine", "other", "s").
set -euo pipefail
from=$1 to=$2
days=$(( ($(date -ud "$to" +%s) - $(date -ud "$from" +%s)) / 86400 + 1 ))
awk -v from="$from" -v to="$to" -v days="$days" '
  $1 !~ /^20[0-9][0-9]-[0-9][0-9]-[0-9][0-9]T/ || $2 == "unknown" { next }
  { day = substr($1, 1, 10) }
  day < from || day > to { next }
  $3 == "clone-sync" && $1 ~ /^2026-12-26T08/ { next }
  { split($4, act, "/") }
  act[1] == "blocked" { refused[$3]++; seen[$3] = 1; rule[$3 "\t" act[2]]++ }
  act[1] == "escaped" { escaped[$3]++; seen[$3] = 1 }
  END {
    for (g in seen) if (refused[g]) {
      top = ""; most = 0
      for (k in rule) { split(k, p, "\t"); if (p[1] == g && rule[k] > most) { most = rule[k]; top = p[2] } }
      printf "%s\t%d\t%.1f\t%d\t%.0f%%\t%s=%d\n", g, refused[g], refused[g] / days, escaped[g], 100 * escaped[g] / (escaped[g] + refused[g]), top, most
    }
  }' | sort -t$'\t' -k2,2nr -k1,1 | { printf 'guard\trefused\ta day\tescaped\tshare escaped\tmost refused rule\n'; cat; }
