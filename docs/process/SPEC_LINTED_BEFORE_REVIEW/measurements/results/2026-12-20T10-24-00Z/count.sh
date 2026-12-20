#!/bin/sh
# spec-lint's runs by day and outcome, then the review ledger's spec rows that name NOT-REVIEWABLE.
# Run from the repository's root: sh count.sh <git common dir>
grep -h '"tool": "spec-lint"' "$1/tool-usage.jsonl" | jq -r '[.utc[0:10], .outcome] | @tsv' | sort | uniq -c | awk -v OFS='\t' '{print $2, $3, $1}'
(cd docs && grep -h 'spec-fidelity' records/review-ledger/*.md) | grep -c 'NOT-REVIEWABLE' | awk -v OFS='\t' '{print "ledger", "not-reviewable", $1}'
