#!/usr/bin/env bash
# count.sh - what the approach gate was owed and answered, as the table of counts.tsv. Read-only; run in the repository.
cd "$(git rev-parse --show-toplevel)" || exit 1
C=$(git rev-parse --path-format=absolute --git-common-dir)
jq -r '.[] | ["owed", (.trigger | split("@")[0] | split(":")[0]), .part] | @tsv' "$C/approach-owed.json" | sort | uniq -c
jq -r '"owed\tlast\t" + (map(.utc) | max)' "$C/approach-owed.json"
jq -rR 'fromjson? | select(.tool == "approach_gate") | ["verb", .utc[0:7], .outcome] | @tsv' "$C/tool-usage.jsonl" | sort | uniq -c
printf 'written\tpart B headings\t%s\n' "$(git grep -hE '^#{3,4} [ST][0-9].* part B \(' -- 'specs/*.md' | wc -l)"
printf 'written\tApproach headings\t%s\n' "$(git grep -hE '^#{3,4} [ST][0-9].* Approach\b' -- 'specs/*.md' | wc -l)"
