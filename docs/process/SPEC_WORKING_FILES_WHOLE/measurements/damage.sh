#!/bin/bash
# The damage standing in specs/ by rule, then the snapshots held for a task id on a second line, by UTC day. Read-only.
#   damage.sh    (from the repository's root)
set -euo pipefail
common=$(git rev-parse --path-format=absolute --git-common-dir)
found=$(mktemp)
trap 'rm -f "$found"' EXIT
bash scripts/gates/l7r-gate.sh check spec-lint specs/*/ >"$found" 2>&1 || true
grep -q '^spec-lint: ' "$found" || { echo "the lint did not run" >&2; exit 1; }
printf 'what\tcount\n'
count() { printf '%s\t%s\n' "$1" "$(grep -cF -- "$2" "$found" || true)"; }
count task_id_on_one_line ' is taken ('
count plan_section_stands_once "'s plan section stands twice"
count stub_keeps_its_body ' has nothing under it'
count archive_entry_has_file ', which is no file'
count research_line_ends_at_value ' past its value'
jq -r 'select(.event=="owed" and .why=="taken-ids") | "new_double_id_stops_a_move, owed lines " + .utc[0:10]' "$common/l7r-lane/lane.jsonl" |
  sort | uniq -c | awk 'BEGIN{OFS="\t"} {n=$1; $1=""; sub(/^[ \t]+/,""); gsub(/\t/," "); print $0, n}'
