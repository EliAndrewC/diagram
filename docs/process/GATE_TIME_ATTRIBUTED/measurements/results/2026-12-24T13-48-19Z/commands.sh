#!/usr/bin/env bash
# The compile lines (build, cover-build, lint) that carry no count of cargo's, the only ones the 1.0 s span still decides: how many a
# day, their share of that day's compile lines, their exit and how many the span tells a no-op. Read-only. From the repository root:
#   bash <this file> '2026-12-(1[7-9]|2[0-3])'
set -euo pipefail
logs="$(git rev-parse --path-format=absolute --git-common-dir)/l7r-events"
LC_ALL=C grep -ahE "\"ev\":\"Phase\",\"src\":\"rust\",\"step\":\"(build|cover-build|lint)\",\"t0\":\"$1" "$logs"/*.jsonl |
  jq -r 'def s: (.[0:19]+"Z"|fromdate) + ("0"+.[19:23]|tonumber);
    [.t0[0:10], (.t1|s)-(.t0|s), (.compiled // -1), .code]|@tsv' |
  awk -F'\t' '
    { all[$1]++; n++ }
    $3 < 0 { left[$1]++; m++; if ($4 == 0) ok++; if ($2 < 1.0) under++ }
    END {
      printf "lines %d; with no count %d, of a run that exited 0 %d, under 1.0 s %d\n", n, m, ok, under
      for (d in all) printf "%s: %d lines, %d with no count, %.1f%%\n", d, all[d], left[d], 100 * left[d] / all[d] | "sort"
    }'
