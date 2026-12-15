#!/usr/bin/env bash
# 485 T59: the Phase lines of the given tasks' make builder-checks runs in feature 485's event log, one a line:
# task, start, step, seconds, exit code, crates cargo compiled afresh, the crates named. Usage: bash phases.sh T24 T33 T39
log="$(git rev-parse --git-common-dir)/l7r-events/485-task-procedures-by-kind.jsonl"
tasks="$(printf '"%s",' "$@")"
jq -r --argjson want "[${tasks%,}]" '
  select(.ev == "Phase" and .make == "builder-checks" and (.task as $t | $want | index($t)) and .t0 != null
         and .step != "format" and .step != "slot-tell")
  | [.task, .t0[5:19], .step,
     (((.t1[0:19] + "Z" | fromdate) - (.t0[0:19] + "Z" | fromdate))),
     .code, (.compiled // "-"), ((.crates // []) | join(" "))] | @tsv' "$log"
