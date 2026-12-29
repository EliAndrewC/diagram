#!/usr/bin/env bash
# by-tree.sh <from> <to> [<tree> ...]: the build lines of a stretch (ISO UTC times) by the tree each ran in, with its minutes; last, how many
# of the builder trees' builds ran in the trees named (default b1 b2 b5), and how many builds the folders that never move had
# (check, check-develop, land). It says which builds a share would have put outside, not which of them waited on the disk.
set -euo pipefail
from=${1:?from, ISO UTC} to=${2:?to, ISO UTC}; shift 2
[ $# -gt 0 ] || set -- b1 b2 b5
events=${EVENTS:-$(git rev-parse --path-format=absolute --git-common-dir)/l7r-events}
cat "$events"/*.jsonl | jq -Rr --arg a "$from" --arg b "$to" '
  def at: sub("\\.[0-9]+Z$"; "Z") | fromdate;
  fromjson? | select(.ev == "Phase" and .clone != null and (.step | IN("build", "check", "cover-build", "lint", "tool-build")) and .t0[:19] >= $a[:19] and .t0[:19] < $b[:19])
  | "\(.clone | split("/") | last)\t\((.t1 | at) - (.t0 | at))"' |
  awk -F'\t' -v named=" $* " '
    { n[$1]++; s[$1] += $2 }
    $1 ~ /^b[0-9]+$/ { all++; alls += $2; if (index(named, " " $1 " ")) { out++; outs += $2 } }
    $1 ~ /^(check|check-develop|land)$/ { kept++ }
    END {
      for (k in n) printf "%s\t%d builds\t%d min\n", k, n[k], s[k] / 60 | "sort"
      close("sort")
      printf "outside with%s: %d of %d builder builds, %d of %d min; the folders that never move: %d builds\n", named, out, all, outs / 60, alls / 60, kept
    }'
