#!/usr/bin/env bash
# The owed passes against a ref's ledger, by day and by check, and the guards' firings. Run from a tree: measure.sh <ref> <out dir>
set -euo pipefail
ref=$1 out=$2 joined=$(mktemp --suffix=.md)
root=$(git rev-parse --show-toplevel) common=$(git rev-parse --git-common-dir)
for f in $(git ls-tree --name-only "$ref" -- "$root/docs/records/review-ledger/" | sed 's#.*/##' | grep '^20.*\.md$'); do
  git show "$ref:docs/records/review-ledger/$f"; done > "$joined"
listed=$(mktemp)
"$root/scripts/gates/l7r-gate.sh" reviews ledger-owed --ledger "$joined" > "$listed"
{ printf 'ref\t%s\n' "$(git rev-parse --short=10 "$ref")"
  printf 'logged\t%s\n' "$(wc -l < "$common/check-passes.jsonl")"
  printf 'logged since 2026-11-23\t%s\n' "$(grep -cE '"date": "2026-(11-(2[3-9]|30)|12-)' "$common/check-passes.jsonl")"
  printf 'owed\t%s\n' "$(grep -c '^  | 20' "$listed" || true)"
  printf 'left to open tasks\t%s\n' "$(sed -n 's/.*passes of \([0-9]*\) open task(s).*/\1/p' "$listed")"
  awk -F' *[|] *' '/^  \| 20/ {d[$2]++; c[$3]++} END {for (k in d) print "owed on\t" k "\t" d[k]; for (k in c) print "owed check\t" k "\t" c[k]}' "$listed" | sort
} > "$out/counts.tsv"
{ make -s guard-log GUARD=ledger SINCE=2026-10-10; make -s guard-log GUARD=sync-with-main SINCE=2026-10-10 | grep -i ledger; } > "$out/firings.txt" || true
rm -f "$joined" "$listed"
