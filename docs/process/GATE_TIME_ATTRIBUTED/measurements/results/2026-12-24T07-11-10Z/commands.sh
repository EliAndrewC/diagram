#!/usr/bin/env bash
# The compile lines (build, cover-build, lint) of every feature's event log over the days given as an ERE of dates, and how often
# cargo's own count and the 1.0 s span say different things. Read-only. From the repository root:
#   bash <this file> '2026-12-(1[7-9]|2[0-3])'
set -euo pipefail
logs="$(git rev-parse --path-format=absolute --git-common-dir)/l7r-events"
LC_ALL=C grep -ahE "\"ev\":\"Phase\",\"src\":\"rust\",\"step\":\"(build|cover-build|lint)\",\"t0\":\"$1" "$logs"/*.jsonl |
  jq -r 'def s: (.[0:19]+"Z"|fromdate) + ("0"+.[19:23]|tonumber);
    [.t0[0:10], (.t1|s)-(.t0|s), (.compiled // -1), .code, ((.crates // [])|length), (.task // "-")]|@tsv' |
  awk -F'\t' '
    { n++; all[$1]++; if ($5 == 0) bare++; if ($6 == "-") none++ }
    $3 < 0 { left++; if ($4 != 0) red++; if ($2 < 1.0) under++; next }
    { said[$1]++; if ($3 > 0 && $2 < 1.0) { quick++; off[$1]++ } if ($3 == 0 && $2 >= 1.0) { slow++; off[$1]++ } }
    END {
      printf "lines %d; naming no crate %d; naming no task %d\n", n, bare, none
      printf "with no count %d, of a failed run %d, under 1.0 s %d\n", left, red, under
      printf "with a count: compiled something under 1.0 s %d, nothing at 1.0 s or more %d\n", quick, slow
      for (d in said) printf "%s: %d with a count, %d disagree, %.1f%%\n", d, said[d], off[d], 100 * off[d] / said[d] | "sort"
    }'
